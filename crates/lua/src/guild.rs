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
//!
//! A `Game.Guild` (`FUN_140433470`) holds a guild id; its getters look the guild up each call and return nothing
//! once it has gone. Methods are registered by `FUN_140695c20`, which also registers `GuildTypeLib`.
//!
//! **PROVISIONAL / not built:** the roster, ranks, bank, perks, event log and the other guild messages (they decode
//! but are not applied), the guild chat channels `FUN_14057b840` joins, and every method not listed in
//! `GUILD_NOT_BUILT`'s complement.

use mlua::{Lua, MultiValue, Table, UserData, UserDataMethods, Value};
use openstar_wire::{AnyMessage, GuildInfo};

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, Units};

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
}

impl Guild {
    fn from_info(info: &GuildInfo, is_nameplate: bool) -> Guild {
        Guild {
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

/// The guild list, in descending id order.
#[derive(Debug, Clone, Default)]
pub struct Guilds {
    list: Vec<Guild>,
}

impl Guilds {
    /// The guilds in the client's order.
    pub fn list(&self) -> &[Guild] {
        &self.list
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

    fn motd_events(&self, ids: &[u64]) {
        for &id in ids {
            let has_motd = self.guilds.borrow().get(id).is_some_and(|g| !g.message_of_the_day.is_empty());
            if has_motd {
                self.fire("GuildMessageOfTheDay", vec![EventArg::Guild(id)]);
            }
        }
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
                        g.upsert(Guild::from_info(info, nameplate));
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
                self.guilds.borrow_mut().upsert(Guild::from_info(&m.info, m.is_nameplate));
                self.fire("GuildChange", vec![]);
                self.motd_events(&[id]);
            }
            AnyMessage::GuildLeft(m) => {
                self.guilds.borrow_mut().remove(m.guild.guild_id);
                self.fire("GuildChange", vec![]);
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
    ("GetRanks", 0x1406973d0),
    ("GetFlags", 0x140698310),
    ("SetFlags", 0x14069c540),
    ("GetChannel", 0x140698440),
    ("RequestMembers", 0x140698610),
    ("GetMyRank", 0x1406984d0),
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
    ("GetMoney", 0x140698b80),
    ("GetBankMoneyWithdrawnToday", 0x140698c80),
    ("GetBankMoneyRepairToday", 0x140698d80),
    ("GetBankMoneyRepairRemaining", 0x140698e80),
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
    ("RepairItemVendor", 0x14069c6d0),
    ("RepairAllItemsVendor", 0x14069c760),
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
        // `0x14075c270`: whether a guild invite is pending (`DAT_140c7de28`, the inviting guild's id, which 0x0491
        // GuildInviteNotify sets and the static setup `FUN_140581260` zeroes). 0x0491 is not handled yet, so none is.
        t.set("IsLoading", lua.create_function(|_, ()| Ok(false))?)?;
        // FUN_14075c2a0: `CanCreate(eGuildType)`, whether the integer reward property `GuildCreate` (21) for object
        // 0 plus the one for the guild type (`FUN_1403abfe0`) is non-zero.
        t.set(
            "CanCreate",
            lua.create_function(|lua, kind: Option<f64>| {
                let kind = kind.map_or(0, |k| k as i64 as u32);
                Ok(units(lua).is_some_and(|u| {
                    u.reward_property_int(GUILD_CREATE, 0).wrapping_add(u.reward_property_int(GUILD_CREATE, kind)) != 0
                }))
            })?,
        )?;
        Ok(t)
    }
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
