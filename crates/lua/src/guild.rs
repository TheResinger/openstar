//! The local player's guilds, circles, war parties, arena teams and communities (`DAT_140c7de18`, count
//! `DAT_140c7de20`), `GuildLib.GetGuilds` and the `Game.Guild` object (`spec/protocol/0x0497-GuildSnapshot.md`).
//!
//! The list is kept in descending `guild_id` order: every lookup is a binary search on the id (`FUN_1405845f0`), and
//! an id not found is inserted where the search ended (`FUN_1405848f0`).
//!
//! - 0x0497 GuildSnapshot (`FUN_140583ca0`): adds or updates each listed guild (the one at `nameplate_index` is the
//!   nameplate's), removes the ones it does not list (`FUN_140584b00`), fires `GuildChange`, then
//!   `GuildMessageOfTheDay(guild)` for each guild it added whose message of the day is not empty.
//! - 0x0493 GuildJoined (`FUN_140584190`): adds or updates the guild, `GuildChange`, then `GuildMessageOfTheDay`
//!   when its message of the day is not empty.
//! - 0x0495 GuildLeft (`FUN_140584b00`): removes the guild by `guild_id` (the realm is not compared), then
//!   `GuildChange`.
//! - 0x0491 GuildInviteNotify (`FUN_140583a20`): keeps the invite as the pending one (inviter name `DAT_140c7de38`,
//!   guild name `DAT_140c7de40`, guild id `DAT_140c7de48`) and fires `GuildInvite(strGuildName, strInvitorName,
//!   eGuildType, tFlags)` (`spec/protocol/0x0491-GuildInviteNotify.md`). Only the static setup `FUN_140581260`
//!   clears it: accepting or declining leaves it until the next invite. `PrepareInfractionReportInvite`
//!   (`FUN_14075d640`) reports it.
//!
//! A `Game.Guild` (`FUN_140433470`) holds a guild id; its getters look the guild up each call and return nothing
//! once it has gone. Methods are registered by `FUN_140695c20`, which also registers `GuildTypeLib`.
//!
//! `GuildLib` also has `CanCreate` / `CanInvite` (one native, `FUN_14075c2a0`), `Accept` / `Decline` (0x0490),
//! `GetCreateCost`, `GetAlternateCreateCost`, `GetMinimumLevel`, `GetPermissions` (`GuildPermission.tbl`),
//! `GetBannerBackgroundIcons` / `GetBannerForegroundIcons` / `GetBannerScanLines` (`GuildStandardPart.tbl`),
//! `GetHolomarkModifyCost`, `GetGuildInfluenceLimit`, `GetGuildInfluenceDailyBonus` and `GetBankWithdrawLimits`
//! (`GameFormula.tbl`) and `Create` (0x0481); see the functions below.
//!
//! Each guild keeps its ranks' permission masks and, from the own member entry the list messages carry (0x0497's
//! `self_members`, 0x0493's `self_member`; `FUN_140580d70` copies `rank_index` to `+0x304`), the player's rank and
//! reserved community plot, for the community natives in `HousingLib`.
//!
//! **PROVISIONAL / not built:** the roster, the bank's tabs, perks, event log and the other guild messages (they decode
//! but are not applied), the guild chat channels `FUN_14057b840` joins, and every method not listed in
//! `GUILD_NOT_BUILT`'s complement.

use mlua::{Lua, MultiValue, Table, UserData, UserDataMethods, Value};
use openstar_wire::{
    AnyMessage, GuildBankWithdrawLimits, GuildCharterData, GuildCreate, GuildInfo, GuildInviteRespond, GuildMemberEntry,
    GuildRankData, GuildStandard, GuildStandardPartGroup,
};

use crate::activation::rows;
use crate::module::ApiModule;
use crate::money::Money;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};

/// One guild (`CGuild`): the fields the built getters read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Guild {
    /// `+0x00`.
    pub id: u64,
    /// `+0x08`.
    pub name: String,
    /// `+0x10`: `GuildLib.GuildType_*`.
    pub kind: u32,
    /// `+0x14`.
    pub flags: u32,
    /// `+0x1d8`.
    pub member_count: u32,
    /// `+0x1e0`.
    pub online_member_count: u32,
    /// `+0x220`.
    pub message_of_the_day: String,
    /// `+0x300`: shown on the player's nameplate.
    pub is_nameplate: bool,
    /// The ranks' `GuildPermission.tbl` masks (`+0x20 + rank * 0x28`).
    pub rank_permissions: [u32; 10],
    /// `+0x304`: the player's 0-based rank, the own member entry's `rank_index` (`FUN_140580d70`).
    pub my_rank: u32,
    /// The own roster entry's `community_reserved_plot_index` (`member + 0x50`), `u32::MAX` for none.
    /// **PROVISIONAL**: kept from the own member entry the list messages carry, as the roster is not built.
    pub my_reserved_plot: u32,
    /// `+0x18 + rank * 0x28`: the ten ranks (`GuildRankData`); one with no name is not in use.
    pub ranks: Vec<GuildRankData>,
    /// `+0x1f0`: the bank's credits.
    pub bank_money: u64,
    /// `+0x260` / `+0x268`: the credits the player took from the bank and spent of it on repairs today.
    pub withdrawn_today: u64,
    pub repairs_today: u64,
}

impl Guild {
    /// Whether the player's rank has permission bit `bit` (`FUN_1407378a0`): false past the tenth rank.
    pub fn my_rank_has(&self, bit: u32) -> bool {
        self.rank_permissions.get(self.my_rank as usize).is_some_and(|p| p & (1 << bit) != 0)
    }

    fn set_ranks(&mut self, ranks: &[GuildRankData; 10]) {
        self.rank_permissions = std::array::from_fn(|i| ranks[i].permissions);
        self.ranks = ranks.to_vec();
    }

    fn set_withdrawn(&mut self, limits: &GuildBankWithdrawLimits) {
        self.withdrawn_today = limits.money_withdrawn_today;
        self.repairs_today = limits.repair_money_used_today;
    }

    /// `FUN_14069c760`: what is left today of the player's rank's repair allowance.
    pub fn repair_allowance_left(&self) -> i64 {
        let limit = self.ranks.get(self.my_rank as usize).map_or(0, |r| r.bank_repair_limit);
        clamped(limit).saturating_sub(clamped(self.repairs_today))
    }

    fn from_info(
        info: &GuildInfo,
        me: Option<&GuildMemberEntry>,
        limits: Option<&GuildBankWithdrawLimits>,
        is_nameplate: bool,
    ) -> Guild {
        Guild {
            ranks: info.ranks.to_vec(),
            bank_money: info.bank_money,
            withdrawn_today: limits.map_or(0, |l| l.money_withdrawn_today),
            repairs_today: limits.map_or(0, |l| l.repair_money_used_today),
            rank_permissions: std::array::from_fn(|i| info.ranks[i].permissions),
            my_rank: me.map_or(0, |m| m.rank_index),
            my_reserved_plot: me.map_or(u32::MAX, |m| m.community_reserved_plot_index),
            id: info.guild_id,
            name: info.name.to_string_lossy(),
            kind: u32::from(info.guild_type),
            flags: info.flags,
            member_count: info.member_count,
            online_member_count: info.online_member_count,
            message_of_the_day: info.message_of_the_day.to_string_lossy(),
            is_nameplate,
        }
    }
}

/// A bank amount as a `Game.Money`'s; the unlimited `u64::MAX` is `i64::MAX` (**PROVISIONAL**).
fn clamped(amount: u64) -> i64 {
    i64::try_from(amount).unwrap_or(i64::MAX)
}

/// A `GuildPermission.tbl` row, as `GuildLib.GetPermissions` reads it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildPermission {
    /// `ID`: the bit of a rank's permission mask it is.
    pub id: u32,
    /// `luaVariable` (`+0x10`).
    pub lua_variable: String,
    /// `localizedTextIdName` (`+0x04`) as text, "" without one.
    pub name: String,
    /// `localizedTextIdDescription` (`+0x08`) as text, "" without one.
    pub description: String,
    /// `guildTypeEnumFlags` (`+0x1c`): bit `GuildType_*` set for each type it applies to, 0 for all.
    pub type_flags: u32,
    /// `displayIndex` (`+0x20`).
    pub display_index: u32,
}

/// The guild tables the natives read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildTables {
    /// `GuildPermission.tbl` in row order.
    pub permissions: Vec<GuildPermission>,
    /// `GuildStandardPart.tbl`'s `ID`s (`FUN_140202860`).
    pub standard_parts: std::collections::HashSet<u32>,
    /// `GuildStandardPart.tbl` in row order, for the banner icon lists.
    pub standard_part_rows: Vec<GuildStandardPartRow>,
}

/// A `GuildStandardPart.tbl` row, as `FUN_14075c660` reads it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildStandardPartRow {
    /// `ID` (`+0x00`).
    pub id: u32,
    /// `guildStandardPartTypeEnum` (`+0x04`).
    pub part_type: u32,
    /// `localizedTextIdName` (`+0x08`) as text.
    pub name: String,
}

/// The pending guild invite 0x0491 keeps.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GuildInvite {
    /// `DAT_140c7de38`: the message's string at `+0x00`, the inviter's name.
    pub inviter_name: String,
    /// `DAT_140c7de40`: the string at `+0x08`, the guild's name.
    pub guild_name: String,
    /// `DAT_140c7de48`: the inviting guild's id, 0 for none.
    pub guild_id: u64,
}

/// The names `FUN_1400fafe0` gives a guild's flag bits 0..3 (`PTR_u_bTax_140c39558`, 4 UTF-16 names).
pub const GUILD_FLAG_NAMES: [&str; 4] = ["bTax", "bRecruiting", "bMercenary", "bRename"];

/// `FUN_1400fafe0(t, flags, names, 4)`: each name set to whether its bit is set.
fn flags_arg(flags: u32) -> EventArg {
    let bit = |b: usize| EventArg::Bool(flags >> b & 1 != 0);
    EventArg::Table(GUILD_FLAG_NAMES.iter().enumerate().map(|(b, &n)| (n, bit(b))).collect())
}

/// The guild list, in descending id order.
#[derive(Debug, Clone, Default)]
pub struct Guilds {
    list: Vec<Guild>,
    tables: GuildTables,
    invite: GuildInvite,
}

impl Guilds {
    /// The guilds in the client's order.
    pub fn list(&self) -> &[Guild] {
        &self.list
    }

    /// The pending invite, `None` until 0x0491 sets one (`DAT_140c7de48` not 0).
    pub fn invite(&self) -> Option<&GuildInvite> {
        (self.invite.guild_id != 0).then_some(&self.invite)
    }

    /// `FUN_1405845f0`.
    pub fn get(&self, id: u64) -> Option<&Guild> {
        self.search(id).ok().map(|i| &self.list[i])
    }

    fn search(&self, id: u64) -> Result<usize, usize> {
        self.list.binary_search_by(|g| id.cmp(&g.id))
    }

    /// `FUN_1405848f0`: returns whether the guild is new.
    fn upsert(&mut self, guild: Guild) -> bool {
        match self.search(guild.id) {
            Ok(i) => {
                self.list[i] = guild;
                false
            }
            Err(i) => {
                self.list.insert(i, guild);
                true
            }
        }
    }

    /// `FUN_140584b00`.
    fn remove(&mut self, id: u64) {
        if let Ok(i) = self.search(id) {
            self.list.remove(i);
        }
    }
}

impl Units {
    /// The guild list.
    pub fn guilds(&self) -> std::cell::Ref<'_, Guilds> {
        self.guilds.borrow()
    }

    /// The guild tables (`GuildPermission.tbl`, `GuildStandardPart.tbl`).
    pub fn with_guild_tables(self, tables: GuildTables) -> Units {
        self.guilds.borrow_mut().tables = tables;
        self
    }

    fn motd_events(&self, ids: &[u64]) {
        for &id in ids {
            let has_motd = self.guilds.borrow().get(id).is_some_and(|g| !g.message_of_the_day.is_empty());
            if has_motd {
                self.fire("GuildMessageOfTheDay", vec![EventArg::Guild(id)]);
            }
        }
    }

    /// The bank's credits of a guild of the list; false if it is not in it.
    pub(crate) fn set_guild_money(&self, id: u64, credits: u64) -> bool {
        let mut guilds = self.guilds.borrow_mut();
        let Ok(at) = guilds.search(id) else { return false };
        guilds.list[at].bank_money = credits;
        true
    }

    /// Changes a guild of the list, if it is in it, and fires `event(guild)`.
    fn guild_updated(&self, id: u64, event: &'static str, f: impl FnOnce(&mut Guild)) {
        {
            let mut guilds = self.guilds.borrow_mut();
            let Ok(at) = guilds.search(id) else { return };
            f(&mut guilds.list[at]);
        }
        self.fire(event, vec![EventArg::Guild(id)]);
    }

    /// Applies the guild list messages; returns whether `msg` was one.
    pub(crate) fn apply_guild(&self, msg: &AnyMessage) -> bool {
        match msg {
            AnyMessage::GuildSnapshot(m) => {
                let mut added = Vec::new();
                {
                    let mut g = self.guilds.borrow_mut();
                    let stale: Vec<u64> =
                        g.list.iter().map(|x| x.id).filter(|id| !m.guilds.iter().any(|i| i.guild_id == *id)).collect();
                    for (i, info) in m.guilds.iter().enumerate() {
                        let nameplate = u32::try_from(i).is_ok_and(|i| i == m.nameplate_index);
                        let was = g.get(info.guild_id).is_some();
                        g.upsert(Guild::from_info(info, m.self_members.get(i), m.withdraw_limits.get(i), nameplate));
                        if !was && !added.contains(&info.guild_id) {
                            added.push(info.guild_id);
                        }
                    }
                    for id in stale {
                        g.remove(id);
                    }
                }
                self.fire("GuildChange", vec![]);
                // FUN_140583ca0 walks the added ids in ascending order.
                added.sort_unstable();
                self.motd_events(&added);
            }
            AnyMessage::GuildJoined(m) => {
                let id = m.info.guild_id;
                let guild = Guild::from_info(&m.info, Some(&m.self_member), Some(&m.withdraw_limits), m.is_nameplate);
                self.guilds.borrow_mut().upsert(guild);
                self.fire("GuildChange", vec![]);
                self.motd_events(&[id]);
            }
            AnyMessage::GuildLeft(m) => {
                self.guilds.borrow_mut().remove(m.guild.guild_id);
                self.fire("GuildChange", vec![]);
            }
            // FUN_14057d880, FUN_14057c830: the player's bank use today, and the ranks.
            AnyMessage::GuildBankWithdrawUpdate(m) => {
                self.guild_updated(m.guild.guild_id, "GuildBankWithdraw", |g| g.set_withdrawn(&m.withdraw_limits));
            }
            AnyMessage::GuildRanksUpdate(m) => {
                self.guild_updated(m.guild.guild_id, "GuildRankChange", |g| g.set_ranks(&m.ranks));
            }
            // FUN_140583a20: the event passes the string at +0x08 (the guild's name) before the one at +0x00.
            AnyMessage::GuildInviteNotify(m) => {
                let (inviter, guild) = (m.inviter_name.to_string_lossy(), m.guild_name.to_string_lossy());
                self.guilds.borrow_mut().invite =
                    GuildInvite { inviter_name: inviter.clone(), guild_name: guild.clone(), guild_id: m.guild_id };
                let args = vec![
                    EventArg::Str(guild),
                    EventArg::Str(inviter),
                    EventArg::Int(i64::from(m.guild_type)),
                    flags_arg(m.guild_flags),
                ];
                self.fire("GuildInvite", args);
            }
            other => return self.apply_housing(other),
        }
        true
    }
}

/// A `Game.Guild` object: a guild id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaGuild(pub u64);

fn guild_of(v: &Value) -> Option<LuaGuild> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaGuild>().ok().map(|g| *g)
}

/// The guild `this` names, if it is still in the list.
fn with_guild<R>(lua: &Lua, this: &Value, f: impl FnOnce(&Guild) -> R) -> Option<R> {
    let id = guild_of(this)?.0;
    let u = units(lua)?;
    let guilds = u.guilds();
    guilds.get(id).map(f)
}

impl UserData for LuaGuild {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_1406959c0: the two objects' guild ids.
        m.add_meta_function("__eq", |_, (a, b): (Value, Value)| {
            Ok(matches!((guild_of(&a), guild_of(&b)), (Some(a), Some(b)) if a == b))
        });
        // FUN_1406968d0.
        m.add_function("GetType", |lua, this: Value| Ok(with_guild(lua, &this, |g| g.kind)));
        // FUN_140696950.
        m.add_function("GetName", |lua, this: Value| Ok(with_guild(lua, &this, |g| g.name.clone())));
        // FUN_140698590: false for a guild that has gone.
        m.add_function("IsNameplate", |lua, this: Value| {
            Ok(with_guild(lua, &this, |g| g.is_nameplate).unwrap_or(false))
        });
        // FUN_140698650 / FUN_1406986d0.
        m.add_function("GetMemberCount", |lua, this: Value| Ok(with_guild(lua, &this, |g| g.member_count)));
        m.add_function("GetOnlineMemberCount", |lua, this: Value| {
            Ok(with_guild(lua, &this, |g| g.online_member_count))
        });
        // FUN_1406984d0: 1-based.
        m.add_function("GetMyRank", |lua, this: Value| Ok(with_guild(lua, &this, |g| g.my_rank + 1)));
        m.add_function("GetRanks", |lua, this: Value| ranks(lua, &this));
        // FUN_140698b80, FUN_140698c80, FUN_140698d80, FUN_140698e80.
        type Amount = fn(&Guild) -> i64;
        let mut bank = |name: &str, amount: Amount| {
            m.add_function(name, move |lua, this: Value| {
                Ok(with_guild(lua, &this, |g| Money::credits(amount(g))))
            });
        };
        bank("GetMoney", |g| clamped(g.bank_money));
        bank("GetBankMoneyWithdrawnToday", |g| clamped(g.withdrawn_today));
        bank("GetBankMoneyRepairToday", |g| clamped(g.repairs_today));
        bank("GetBankMoneyRepairRemaining", Guild::repair_allowance_left);
        // FUN_14069c6d0 / FUN_14069c760 (`crate::vendor`).
        let payer = |lua: &Lua, this: &Value| with_guild(lua, this, |g| (g.id, g.repair_allowance_left()));
        m.add_function("RepairItemVendor", move |lua, (this, location): (Value, Option<f64>)| {
            if let Some(guild) = payer(lua, &this) {
                crate::vendor::repair(lua, Some(location.unwrap_or(0.0) as i64 as i32), Some(guild));
            }
            Ok(())
        });
        m.add_function("RepairAllItemsVendor", move |lua, this: Value| {
            if let Some(guild) = payer(lua, &this) {
                crate::vendor::repair(lua, None, Some(guild));
            }
            Ok(())
        });
        for &(name, addr) in GUILD_NOT_BUILT {
            m.add_function(name, move |_, _: MultiValue| -> mlua::Result<()> {
                Err(mlua::Error::runtime(format!("Guild:{name} is not implemented (client FUN_{addr:x})")))
            });
        }
    }
}

/// The `Game.Guild` methods (`FUN_140695c20`) not built here.
const GUILD_NOT_BUILT: &[(&str, u64)] = &[
    ("Modify", 0x140696a00),
    ("Kick", 0x140696b70),
    ("Invite", 0x140696c00),
    ("Leave", 0x140696c90),
    ("Promote", 0x140696cd0),
    ("PromoteMaster", 0x140696d60),
    ("Demote", 0x140696df0),
    ("AddRank", 0x140696e80),
    ("ModifyRank", 0x140696f30),
    ("RenameRank", 0x140697150),
    ("RemoveRank", 0x140697200),
    ("Vote", 0x140697270),
    ("Nominate", 0x140697300),
    ("Disband", 0x140697390),
    ("GetFlags", 0x140698310),
    ("SetFlags", 0x14069c540),
    ("GetChannel", 0x140698440),
    ("RequestMembers", 0x140698610),
    ("SetAsNameplate", 0x140698550),
    ("GetStandard", 0x140698750),
    ("SetStandard", 0x140698880),
    ("GetInfluence", 0x140698a80),
    ("GetBonusInfluenceRemaining", 0x140698b00),
    ("BeginBankItemTransfer", 0x1406990b0),
    ("EndBankItemTransfer", 0x140699230),
    ("MoveBankItemToInventory", 0x1406992d0),
    ("OpenBankTab", 0x1406993a0),
    ("CloseBankTab", 0x140699420),
    ("GetBankTab", 0x140699470),
    ("RenameBankTab", 0x1406999c0),
    ("GetBankTabName", 0x140699770),
    ("GetBankTabCount", 0x1406998a0),
    ("GetBankTabSlots", 0x140699920),
    ("ListBossTokens", 0x140699aa0),
    ("GetBossTokens", 0x140699ae0),
    ("UseBossToken", 0x140699d40),
    ("IsArenaTeam", 0x140699dd0),
    ("GetBankTabItemWithdrawnToday", 0x140698f50),
    ("DepositMoney", 0x14069a980),
    ("WithdrawMoney", 0x14069aa30),
    ("GetWarCoins", 0x140699030),
    ("SetBankTabPermissions", 0x140699e60),
    ("SetRankBankMoneyLimit", 0x14069a780),
    ("SetRankBankMoneyLimitToAll", 0x14069a810),
    ("SetRankBankRepairLimit", 0x14069a880),
    ("SetRankBankRepairLimitToAll", 0x14069a910),
    ("IsUnitMember", 0x14069aae0),
    ("GetPvpRatings", 0x14069ac50),
    ("GetMyPvpRatings", 0x14069ae80),
    ("GetQueueState", 0x14069abd0),
    ("GetPerks", 0x14069b140),
    ("GetPerk", 0x14069b3b0),
    ("PurchasePerk", 0x14069b520),
    ("ActivatePerk", 0x14069b590),
    ("GetMessageOfTheDay", 0x14069b690),
    ("SetMessageOfTheDay", 0x14069b600),
    ("GetInfoMessage", 0x14069b840),
    ("SetInfoMessage", 0x14069b740),
    ("SetMemberNoteSelf", 0x14069b8f0),
    ("GetCreationDate", 0x14069b980),
    ("RequestEventLogList", 0x14069ba10),
    ("GetEventLogs", 0x14069ba90),
    ("RequestRepairLogs", 0x14069c4f0),
    ("RequestMoneyLogs", 0x14069c4a0),
    ("RequestBankLogs", 0x14069c420),
    ("Rename", 0x14069c7a0),
    ("SetRecruitmentDescription", 0x14069c8a0),
    ("GetRecruitmentDescription", 0x14069c9a0),
    ("SetRecruitmentDemand", 0x14069ca50),
    ("GetRecruitmentDemands", 0x14069cb10),
    ("SetGuildClassification", 0x14069cf90),
    ("GetGuildClassification", 0x14069d070),
    ("SetRecruitmentMinLevel", 0x14069d0f0),
    ("GetRecruitmentMinLevel", 0x14069d1d0),
    ("SetMyRecruitmentAvailability", 0x14069d250),
    ("GetMyRecruitmentAvailability", 0x14069d350),
];

/// `Guild:GetRanks` (`FUN_1406973d0`): the ten ranks, numbered from 1, each with whether it is in use (`bValid`), its
/// name, its permissions under the rows' `luaVariable`s and its daily bank limits. **PROVISIONAL**: a permission's bit
/// is its row's `ID`, as the community natives use them, and the bank tabs' permissions are not given.
fn ranks(lua: &Lua, this: &Value) -> mlua::Result<Option<Table>> {
    let Some((u, id)) = units(lua).zip(guild_of(this)) else { return Ok(None) };
    let guilds = u.guilds();
    let Some(guild) = guilds.get(id.0) else { return Ok(None) };
    let out = lua.create_table()?;
    for rank in &guild.ranks {
        let name = rank.name.to_string_lossy();
        let t = lua.create_table()?;
        t.set("bValid", !name.is_empty())?;
        t.set("strName", name)?;
        for p in &guilds.tables.permissions {
            t.set(p.lua_variable.as_str(), rank.permissions.checked_shr(p.id).unwrap_or(0) & 1 != 0)?;
        }
        t.set("monBankWithdrawLimit", Money::credits(clamped(rank.bank_money_limit)))?;
        t.set("monBankRepairLimit", Money::credits(clamped(rank.bank_repair_limit)))?;
        out.raw_push(t)?;
    }
    Ok(Some(out))
}

/// `GuildLib.GetGuilds` (`FUN_14075c0d0`): a `Game.Guild` per guild, in the list's order.
fn get_guilds(lua: &Lua) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    if let Some(u) = units(lua) {
        for g in u.guilds().list() {
            out.push(LuaGuild(g.id))?;
        }
    }
    Ok(out)
}

/// `RewardProperty.tbl` row 21, which `GuildLib.CanCreate` reads.
const GUILD_CREATE: u32 = 21;

/// `GuildLib.GuildType_Guild` / `GuildType_WarParty` / `GuildType_Community`.
const TYPE_GUILD: u32 = 1;
const TYPE_WAR_PARTY: u32 = 3;
const TYPE_COMMUNITY: u32 = 7;
/// `GameFormula.tbl` rows whose `dataint0` is the minimum level to create a guild (`0x414`) or a war party
/// (`0x368`), 0 without the row (`FUN_14075d4f0`).
const GUILD_LEVEL_FORMULA: u32 = 0x414;
const WAR_PARTY_LEVEL_FORMULA: u32 = 0x368;
/// `GameFormula.tbl` row whose `dataint01` is a community's alternate creation cost (`FUN_14075d3f0`), 100 without
/// the row, in account currency 9.
const COMMUNITY_ALT_COST_FORMULA: u32 = 0x487;
const MISSING_ALT_COST: u32 = 100;
const ALT_COST_ACCOUNT_CURRENCY: i32 = 9;
/// `GameFormula.tbl` rows whose `dataint0` is the creation cost in copper (`FUN_14075d2a0`): a guild's
/// (`0x2fc`) and a community's (`0x487`), 1 000 000 without the row.
const GUILD_COST_FORMULA: u32 = 0x2fc;
const COMMUNITY_COST_FORMULA: u32 = 0x487;
const MISSING_COST: u32 = 1_000_000;

/// The `LocalizedText` ids `GuildLib.Create` (`FUN_14075bd20`) names the three initial ranks with when the caller
/// gives none, by guild type; types outside these are refused.
pub const CREATE_RANK_TEXTS: [(u32, [u32; 3]); 6] = [
    (1, [0x244ad, 0x38595, 0x38596]),
    (2, [0x3abbf, 0x3abc0, 0x3abc1]),
    (3, [0x44b50, 0x44b51, 0x44b52]),
    (4, [0x4d4b4, 0x4d968, 0x4d4b5]),
    (5, [0x4d4b4, 0x4d968, 0x4d4b5]),
    (6, [0x4d4b4, 0x4d968, 0x4d4b5]),
];

/// `FUN_14075c2a0`, both `CanCreate` and `CanInvite`: whether the integer reward property `GuildCreate` (21) for
/// object 0 plus the one for the guild type (`FUN_1403abfe0`) is non-zero.
fn can_create(lua: &Lua, kind: Option<f64>) -> bool {
    let kind = kind.map_or(0, |k| k as i64 as u32);
    units(lua).is_some_and(|u| {
        u.reward_property_int(GUILD_CREATE, 0).wrapping_add(u.reward_property_int(GUILD_CREATE, kind)) != 0
    })
}

/// `GuildLib.GetPermissions(eGuildType)` (`FUN_14075c980`): the `GuildPermission.tbl` rows that apply to the type
/// (`guildTypeEnumFlags` 0 or with bit `eGuildType` set), by `displayIndex` 0 to 31 and then row order, as
/// `{ strLuaVariable, strName, strDescription }` numbered from 1. The bit is taken modulo 32, as the client's shift
/// does.
fn get_permissions(lua: &Lua, kind: u32) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(out) };
    let guilds = u.guilds();
    let mut n = 0;
    for index in 0..32 {
        for p in guilds.tables.permissions.iter().filter(|p| p.display_index == index) {
            if p.type_flags != 0 && (p.type_flags >> (kind & 0x1f)) & 1 == 0 {
                continue;
            }
            let e = lua.create_table()?;
            e.set("strLuaVariable", p.lua_variable.as_str())?;
            e.set("strName", p.name.as_str())?;
            e.set("strDescription", p.description.as_str())?;
            n += 1;
            out.set(n, e)?;
        }
    }
    Ok(out)
}

/// `GuildLib.GetCreateCost(eGuildType)` (`FUN_14075d2a0`): a `Game.Money` of credits for a guild or a community,
/// nil for any other type.
fn create_cost(lua: &Lua, kind: u32) -> Option<Money> {
    let row = match kind {
        TYPE_GUILD => GUILD_COST_FORMULA,
        TYPE_COMMUNITY => COMMUNITY_COST_FORMULA,
        _ => return None,
    };
    let amount = units(lua).map_or(MISSING_COST, |u| u.formulas().int(row, 0, MISSING_COST));
    Some(Money::credits(i64::from(amount as i32)))
}

/// `GuildLib.GetMinimumLevel(eGuildType)` (`FUN_14075d4f0`): the level a guild or a war party needs, nil for any
/// other type.
fn minimum_level(lua: &Lua, kind: u32) -> Option<u32> {
    let row = match kind {
        TYPE_GUILD => GUILD_LEVEL_FORMULA,
        TYPE_WAR_PARTY => WAR_PARTY_LEVEL_FORMULA,
        _ => return None,
    };
    Some(units(lua).map_or(0, |u| u.formulas().int(row, 0, 0)))
}

/// `GuildLib.GetAlternateCreateCost(eGuildType)` (`FUN_14075d3f0`): for a community, a `Game.Money` of account
/// currency 9 (the userdata `{ amount, 15, 0, 9 }`: money type 15, the group currency, as `Money:account` builds
/// it); nil for any other type or an amount of 0.
fn alternate_create_cost(lua: &Lua, kind: u32) -> Option<Money> {
    if kind != TYPE_COMMUNITY {
        return None;
    }
    let amount =
        units(lua).map_or(MISSING_ALT_COST, |u| u.formulas().int(COMMUNITY_ALT_COST_FORMULA, 1, MISSING_ALT_COST));
    (amount != 0).then(|| Money::account(ALT_COST_ACCOUNT_CURRENCY, i64::from(amount as i32)))
}

/// A number field of a standard part table as `FUN_14069dd00` reads it: `None` when absent, a number or numeric
/// string as an integer, 0 for anything else. **PROVISIONAL:** that a field of another type reads as 0 rather
/// than as absent (`FUN_1400fb720` is not traced).
fn part_field(t: &Table, key: &str) -> mlua::Result<Option<u32>> {
    Ok(match t.get::<Value>(key)? {
        Value::Nil => None,
        Value::Integer(i) => Some(i as i32 as u32),
        Value::Number(n) => Some(n as i32 as u32),
        Value::String(s) => {
            Some(s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok()).map_or(0, |n| n as i32 as u32))
        }
        _ => Some(0),
    })
}

/// `FUN_14069dd00`: one layer of a standard (`{ idPart, idColor1, idColor2, idColor3 }`). Zero unless `idPart` names
/// a `GuildStandardPart.tbl` row (`FUN_140202860`); the colours are read only then. The writer keeps 14 bits of
/// each.
fn standard_part(t: Option<&Table>, parts: &std::collections::HashSet<u32>) -> mlua::Result<GuildStandardPartGroup> {
    let mut g = GuildStandardPartGroup::default();
    let Some(t) = t else { return Ok(g) };
    let Some(part) = part_field(t, "idPart")? else { return Ok(g) };
    if !parts.contains(&part) {
        return Ok(g);
    }
    let bits = |v: u32| (v & 0x3fff) as u16;
    g.part_id = bits(part);
    g.dye_ramp_1 = bits(part_field(t, "idColor1")?.unwrap_or(0));
    g.dye_ramp_2 = bits(part_field(t, "idColor2")?.unwrap_or(0));
    g.dye_ramp_3 = bits(part_field(t, "idColor3")?.unwrap_or(0));
    Ok(g)
}

/// `FUN_14069d750`: a standard from `{ tBackgroundIcon, tForegroundIcon, tScanLines }`.
fn standard(t: &Table, parts: &std::collections::HashSet<u32>) -> mlua::Result<GuildStandard> {
    let layer = |key: &str| -> mlua::Result<GuildStandardPartGroup> {
        match t.get::<Value>(key)? {
            Value::Table(l) => standard_part(Some(&l), parts),
            _ => standard_part(None, parts),
        }
    };
    Ok(GuildStandard {
        background_icon: layer("tBackgroundIcon")?,
        foreground_icon: layer("tForegroundIcon")?,
        scan_lines: layer("tScanLines")?,
    })
}

/// `GuildLib.Create(strName, eGuildType[, strMaster[, strCouncil[, strMember[, bAlternate | tStandard]]]])`
/// (`FUN_14075bd20`). Only types 1 to 6 are taken (a community is not created here). A missing rank name is the
/// type's text ([`CREATE_RANK_TEXTS`]). The sixth argument is the alternate-cost flag when a boolean and the
/// standard when a table. `FUN_140584490` then fires `GuildResult(nil, strName, 0, 3)` for an empty name, else
/// sends 0x0481. Its registrar is the player's interaction unit (`world + 0x6640`) when the interaction
/// (`world + 0x6644`) is `0x46` for a guild or `0x47` for a war party, else 0.
fn create(lua: &Lua, args: mlua::MultiValue) -> mlua::Result<()> {
    let args: Vec<Value> = args.into_iter().collect();
    let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Nil);
    let name: mlua::LuaString = mlua::FromLua::from_lua(arg(0), lua)?;
    let name = name.to_string_lossy();
    let kind: f64 = mlua::FromLua::from_lua(arg(1), lua)?;
    let kind = kind as i64 as i32;
    let Some(&(_, texts)) = CREATE_RANK_TEXTS.iter().find(|(t, _)| i64::from(*t) == i64::from(kind)) else {
        return Ok(());
    };
    let Some(u) = units(lua) else { return Ok(()) };
    let mut ranks = [String::new(), String::new(), String::new()];
    for (i, rank) in ranks.iter_mut().enumerate() {
        *rank = match arg(2 + i) {
            Value::Nil => u.ui_texts.get(&texts[i]).cloned().unwrap_or_default(),
            v => <mlua::LuaString as mlua::FromLua>::from_lua(v, lua)?.to_string_lossy(),
        };
    }
    let (alternate, standard) = match arg(5) {
        Value::Boolean(b) => (b, GuildStandard::default()),
        Value::Table(t) => (false, standard(&t, &u.guilds().tables.standard_parts)?),
        _ => (false, GuildStandard::default()),
    };
    if name.is_empty() {
        u.fire(
            "GuildResult",
            vec![EventArg::Nil, EventArg::Str(name), EventArg::Int(0), EventArg::Int(RESULT_INVALID_NAME)],
        );
        return Ok(());
    }
    let registrar_unit_id = match (kind as u32, u.interaction()) {
        (TYPE_GUILD, (unit, rows::GUILD_REGISTRAR)) | (TYPE_WAR_PARTY, (unit, rows::WAR_PARTY_REGISTRAR)) => unit,
        _ => 0,
    };
    let [master, council, member] = ranks;
    u.push_request(ClientRequest::GuildCreate(GuildCreate {
        registrar_unit_id,
        charter: GuildCharterData {
            guild_type: kind as u8,
            name: name.as_str().into(),
            master_rank_name: master.as_str().into(),
            council_rank_name: council.as_str().into(),
            member_rank_name: member.as_str().into(),
            standard,
            use_alternate_cost: alternate,
        },
    }));
    Ok(())
}

/// `GuildLib.GuildResult_*` 3, which `FUN_140584490` raises for an empty name.
const RESULT_INVALID_NAME: i64 = 3;

/// `GuildLib` (preloaded).
pub struct GuildLib;

impl ApiModule for GuildLib {
    fn name(&self) -> &'static str {
        "GuildLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "GuildLib")?;
        t.set("GetGuilds", lua.create_function(|lua, ()| get_guilds(lua))?)?;
        // `0x14075c270`: whether `DAT_140c7de28` (a 32-bit compare) is not 0. 0x0491 does not set it (its guild id
        // goes to `DAT_140c7de48`); **PROVISIONAL**: what sets it is not traced, so it stays false.
        t.set("IsLoading", lua.create_function(|_, ()| Ok(false))?)?;
        // FUN_14075c2a0 is registered as both `CanCreate` and `CanInvite` (the catalogue's function table).
        t.set("CanCreate", lua.create_function(|lua, kind: Option<f64>| Ok(can_create(lua, kind)))?)?;
        t.set("CanInvite", lua.create_function(|lua, kind: Option<f64>| Ok(can_create(lua, kind)))?)?;
        // FUN_14075bcc0 / FUN_14075bcf0: 0x0490 accepting or declining the pending invite. The client sends it
        // whether or not one is pending.
        t.set(
            "Accept",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    u.push_request(ClientRequest::GuildInviteRespond(GuildInviteRespond { accepted: true }));
                }
                Ok(())
            })?,
        )?;
        t.set(
            "Decline",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    u.push_request(ClientRequest::GuildInviteRespond(GuildInviteRespond { accepted: false }));
                }
                Ok(())
            })?,
        )?;
        t.set("GetCreateCost", lua.create_function(|lua, kind: f64| Ok(create_cost(lua, kind as i64 as u32)))?)?;
        t.set("GetMinimumLevel", lua.create_function(|lua, kind: f64| Ok(minimum_level(lua, kind as i64 as u32)))?)?;
        t.set(
            "GetAlternateCreateCost",
            lua.create_function(|lua, kind: f64| Ok(alternate_create_cost(lua, kind as i64 as u32)))?,
        )?;
        t.set("GetPermissions", lua.create_function(|lua, kind: f64| get_permissions(lua, kind as i64 as u32))?)?;
        t.set("Create", lua.create_function(create)?)?;
        // 0x14075c960 / 0x14075c970 -> FUN_14075c660(L, 3 / 4).
        t.set("GetBannerBackgroundIcons", lua.create_function(|lua, ()| banner_parts(lua, 3))?)?;
        t.set("GetBannerForegroundIcons", lua.create_function(|lua, ()| banner_parts(lua, 4))?)?;
        // 0x14075c950 -> FUN_14075c660(L, 5).
        t.set("GetBannerScanLines", lua.create_function(|lua, ()| banner_parts(lua, 5))?)?;
        // FUN_14075d250 / FUN_14075d5a0 / FUN_14075d5f0: a `GameFormula.tbl` row's `dataint0`, 0 without the row.
        t.set(
            "GetHolomarkModifyCost",
            lua.create_function(|lua, ()| Ok(formula_int(lua, HOLOMARK_MODIFY_COST_FORMULA)))?,
        )?;
        t.set("GetGuildInfluenceLimit", lua.create_function(|lua, ()| Ok(formula_int(lua, INFLUENCE_LIMIT_FORMULA)))?)?;
        t.set(
            "GetGuildInfluenceDailyBonus",
            lua.create_function(|lua, ()| Ok(formula_int(lua, INFLUENCE_DAILY_BONUS_FORMULA)))?,
        )?;
        t.set("GetBankWithdrawLimits", lua.create_function(|lua, ()| bank_withdraw_limits(lua))?)?;
        t.set(
            "PrepareInfractionReportInvite",
            lua.create_function(|lua, ()| Ok(crate::incident_report::prepare_for_guild_invite(lua)))?,
        )?;
        Ok(t)
    }
}

/// `GameFormula.tbl` row of `GuildLib.GetHolomarkModifyCost` (`FUN_14075d250`, `FUN_140200220(0x3b1)`).
pub const HOLOMARK_MODIFY_COST_FORMULA: u32 = 0x3b1;
/// `GameFormula.tbl` row of `GuildLib.GetGuildInfluenceLimit` (`FUN_14075d5a0`, `FUN_140200220(0x2e8)`).
pub const INFLUENCE_LIMIT_FORMULA: u32 = 0x2e8;
/// `GameFormula.tbl` row of `GuildLib.GetGuildInfluenceDailyBonus` (`FUN_14075d5f0`, `FUN_140200220(0x3fc)`).
pub const INFLUENCE_DAILY_BONUS_FORMULA: u32 = 0x3fc;
/// The `GameFormula.tbl` rows of the guild bank's withdraw limits 2..7 (`FUN_1405814b0`: 0x2f5..0x2fa).
pub const BANK_WITHDRAW_LIMIT_FORMULAS: std::ops::RangeInclusive<u32> = 0x2f5..=0x2fa;

/// A `GameFormula.tbl` row's `dataint0`, 0 without the row (as `FUN_140200220`'s callers read a missing one).
fn formula_int(lua: &Lua, id: u32) -> i64 {
    units(lua).map_or(0, |u| u.formulas().int(id, 0, 0) as i64)
}

/// `FUN_14075cfe0`: the guild bank's withdraw limits as a sequence of 8 (`DAT_140c7de30`, which the guild system's
/// start `FUN_1405814b0` fills): 0, the `dataint0` of `GameFormula.tbl` rows 0x2f5..0x2fa, then -1 (no limit).
fn bank_withdraw_limits(lua: &Lua) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.raw_push(0)?;
    for id in BANK_WITHDRAW_LIMIT_FORMULAS {
        t.raw_push(formula_int(lua, id))?;
    }
    t.raw_push(-1)?;
    Ok(t)
}

/// `FUN_14075c660`: `{ idBannerPart, strName }` for each `GuildStandardPart.tbl` row of `part_type`, in row order.
fn banner_parts(lua: &Lua, part_type: u32) -> mlua::Result<Table> {
    let list = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(list) };
    for r in u.guilds().tables.standard_part_rows.iter().filter(|r| r.part_type == part_type) {
        let e = lua.create_table()?;
        e.set("idBannerPart", r.id)?;
        e.set("strName", r.name.as_str())?;
        list.raw_push(e)?;
    }
    Ok(list)
}

/// `GuildTypeLib` (`FUN_140695c20`): `is(value)`, whether `value` is a `Game.Guild` (`FUN_140695a60`).
pub struct GuildTypeLib;

impl ApiModule for GuildTypeLib {
    fn name(&self) -> &'static str {
        "GuildTypeLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        t.set("is", lua.create_function(|_, v: Value| Ok(guild_of(&v).is_some()))?)?;
        Ok(t)
    }
}
