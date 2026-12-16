//! The client's groups (`CGroupManager`, `world + 0x6c10`, `spec/protocol/_GROUPS.md`) and the `GroupLib` getters
//! that read them.
//!
//! The manager holds two groups: the primary one (`mgr + 0x40`, `world + 0x6c50`), which every `GroupLib` call
//! reads, and a secondary one (`mgr + 0x48`) stowed while a matchmade instance group is primary. 0x0427 GroupJoined
//! (`FUN_140602320`) builds a group: one with flag 0x1 clear, or any group when there is no primary, becomes the
//! primary and the old primary moves to the secondary slot; one with flag 0x1 set while a primary exists replaces
//! the secondary. 0x042D GroupLeft (`FUN_140602ae0`) destroys the primary and promotes the secondary, or silently
//! drops a matching secondary. Members are kept sorted by (character id, realm) (`FUN_14079ee60`).
//!
//! 0x042F GroupLootRulesChanged (`FUN_140603560`) sets a group's loot rules; 0x044C GroupReadyCheckStarted
//! (`FUN_140603970`) starts the primary's ready-check timer, which `GroupLib.IsReadyCheckOnCooldown` reports.
//!
//! 0x045B GroupTargetMarkerSet and 0x0427's marks set the target marks `Unit:GetTargetMarker` reads.
//!
//! `GroupLib.GetUnitForGroupMember` finds a member's unit through the world's player-unit map; `GroupLib.Invite`
//! sends 0x0416 GroupInvite and `GroupLib.SetLootRules` 0x042E GroupSetLootRules. `Kick`, `Promote`, `LeaveGroup`,
//! `SetRoleDPS` / `SetRoleHealer` / `SetRoleTank`, `AcceptMentoring` and `CancelMentoring` send 0x0428, 0x0446,
//! 0x042B, 0x0408, 0x043E and 0x043B.
//!
//! 0x0436 GroupMemberMatchPenalties sets a member's matchmaking penalties, which
//! `MatchMakingLib.GetPenalizedPartyMembers` (`matching`) reads.
//!
//! Not yet: member flags and stats (0x0437, 0x0466), received invites, the mentoring state (0x0441), and the other
//! requests `GroupLib` sends.

use mlua::{Lua, Table, Value};
use openstar_wire::{
    CharacterIdentity, GroupAcceptMentoring, GroupCancelMentoring, GroupFlagsChanged, GroupInstanceDifficultyChanged,
    GroupInvite, GroupJoined, GroupKick, GroupLeaderChanged, GroupLeave, GroupLeft, GroupLootRulesChanged,
    GroupMaxSizeChanged, GroupMember, GroupMemberAdded, GroupMemberMatchPenalties, GroupMemberRemoved, GroupPromote,
    GroupReadyCheckStarted, GroupSetLootRules, GroupSetMemberFlags, GroupTargetMarkerSet, ItemCharacterIdentity,
    WString,
};

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{push_unit, units, ClientRequest, LuaUnit, Units};

/// A member's key (`member + 0x10` realm, `+ 0x18` character id).
pub type Identity = (u16, u64);

fn identity(i: &CharacterIdentity) -> Identity {
    (i.realm_id, i.character_id)
}

/// The sort key `FUN_14079ee60` searches by: character id, then realm.
fn sort_key(i: Identity) -> (u64, u16) {
    (i.1, i.0)
}

/// Group flag 0x1: an ordinary (open-world) group.
pub const FLAG_OPEN_WORLD: u32 = 0x1;
/// Group flag 0x2: a raid.
pub const FLAG_RAID: u32 = 0x2;
/// Group flag 0x100, which the client sets itself when the members' factions differ.
pub const FLAG_CROSS_FACTION: u32 = 0x100;

/// `GameFormula.tbl` row whose `dataint0` is the ready-check cooldown in ms (`FUN_140603970`).
const READY_CHECK_FORMULA: u32 = 1128;
/// The cooldown when that row is missing.
const READY_CHECK_FALLBACK_MS: u32 = 60_000;

/// `GroupLib.GetLootRules` without a primary group (`0x140744210`): eNormalRule, eThresholdRule,
/// eThresholdQuality, eHarvestRule.
pub const DEFAULT_LOOT_RULES: [u32; 4] = [1, 2, 3, 0];

/// One member (the 0xC8-byte record `FUN_140607120` fills).
#[derive(Debug, Clone, PartialEq)]
pub struct Member {
    pub identity: Identity,
    /// `member + 0x08`.
    pub flags: u32,
    /// `member + 0x0c`.
    pub order: u32,
    /// `member + 0x20`, at most 32 characters.
    pub name: String,
    pub faction: u32,
    pub race: u32,
    pub class_id: u32,
    pub level: u32,
    pub path: u32,
    /// `member + 0x134..+0x170`: the member's matchmaking penalty per `MatchType` in ms (0x0436), 0 until sent.
    pub penalties_ms: [u32; 16],
}

impl Member {
    fn from_wire(m: &GroupMember) -> Member {
        Member {
            identity: identity(&m.identity),
            flags: m.flags,
            order: m.order,
            name: m.info.name.to_string_lossy().chars().take(32).collect(),
            faction: m.info.faction_id.into(),
            race: m.info.race_id.into(),
            class_id: m.info.class_id.into(),
            level: m.info.level.into(),
            path: m.info.path.into(),
            penalties_ms: [0; 16],
        }
    }
}

/// A group object (`FUN_140602320` allocates 0x88 bytes).
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    /// `+0x48`: every later message is matched against it.
    pub id: u64,
    /// `+0x08`.
    pub flags: u32,
    /// `+0x10` / `+0x18`.
    pub leader: Identity,
    /// `+0x24`: `GroupLib.Difficulty`.
    pub difficulty: u32,
    /// `+0x28..+0x34`: normal rule, threshold rule, threshold quality, harvest rule.
    pub loot_rules: [u32; 4],
    /// `+0x50`.
    pub max_size: u32,
    /// `+0x58`, sorted by (character id, realm).
    pub members: Vec<Member>,
    /// `+0x70` / `+0x78`: target marks as (`TargetMarker.tbl` id, unit id), in the order first set; a mark keeps
    /// its slot when cleared (unit 0).
    pub marks: Vec<(u32, u32)>,
}

impl Group {
    fn find(&self, who: Identity) -> Result<usize, usize> {
        self.members.binary_search_by_key(&sort_key(who), |m| sort_key(m.identity))
    }

    /// `FUN_14079ec20`: adds `m` unless the group is full or has it, then recomputes the cross-faction flag.
    fn add(&mut self, m: Member) {
        if self.members.len() as u64 >= u64::from(self.max_size) {
            return;
        }
        let Err(at) = self.find(m.identity) else { return };
        self.members.insert(at, m);
        self.flags &= !FLAG_CROSS_FACTION;
        if self.members.iter().any(|x| x.faction != self.members[0].faction) {
            self.flags |= FLAG_CROSS_FACTION;
        }
    }

    /// `FUN_1406014b0` / `FUN_140607310`: puts `unit` under `marker` (`FUN_1406017b0` finds the marker's slot or
    /// appends one). `TargetMarker.tbl` has rows 1..8 (spec/protocol/0x045B); other markers are ignored.
    fn set_mark(&mut self, marker: u32, unit: u32) -> bool {
        if !(1..=8).contains(&marker) {
            return false;
        }
        match self.marks.iter_mut().find(|(m, _)| *m == marker) {
            Some(slot) => slot.1 = unit,
            None => self.marks.push((marker, unit)),
        }
        true
    }

    fn member(&self, who: Identity) -> Option<&Member> {
        self.find(who).ok().map(|i| &self.members[i])
    }
}

/// The group manager (`world + 0x6c10`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Groups {
    pub primary: Option<Group>,
    pub secondary: Option<Group>,
    /// `mgr + 0x50`: the receiving character, from the last 0x0427.
    pub me: Option<Identity>,
    /// `mgr + 0x60`: the ready-check timer, as (client clock at its start, length in ms).
    pub ready_check: Option<(u32, u32)>,
}

impl Groups {
    /// The group a message's id names: the primary (true) or the secondary (false).
    fn by_id(&mut self, id: u64) -> Option<(&mut Group, bool)> {
        if let Some(g) = self.primary.as_mut().filter(|g| g.id == id) {
            return Some((g, true));
        }
        self.secondary.as_mut().filter(|g| g.id == id).map(|g| (g, false))
    }

    /// The test the matching natives inline (`FUN_14076b5c0`, `FUN_14076b6e0`, `FUN_14076abb0`): a primary group
    /// with members whose own member row (`group + 0x58[group + 0x68]`, [`member_at`] position 0) has the leader's
    /// identity (`group + 0x10` / `+0x18`).
    pub fn player_is_leader(&self) -> bool {
        let Some(g) = self.primary.as_ref() else { return false };
        member_at(g, self.me, 0).is_some_and(|(g, m, _)| m.identity == g.leader)
    }

    /// The primary group's member at a 1-based Lua index, as `GroupLib.GetGroupMember` orders them ([`member_at`]).
    pub fn primary_member(&self, idx: i64) -> Option<&Member> {
        member_at(self.primary.as_ref()?, self.me, idx.saturating_sub(1)).map(|(_, m, _)| m)
    }
}

impl Units {
    /// The groups.
    pub fn groups(&self) -> std::cell::Ref<'_, Groups> {
        self.groups.borrow()
    }

    /// 0x0427 (`FUN_140602320`): the new group (module docs). `Group_Join` fires when it became the primary.
    pub(crate) fn group_joined(&self, m: &GroupJoined) {
        let info = &m.group;
        let mut g = Group {
            id: info.group_id,
            flags: info.flags,
            leader: identity(&info.leader),
            difficulty: 0,
            loot_rules: [info.loot_rule.into(), info.threshold_rule.into(), info.threshold_quality.into(), info.harvest_rule.into()],
            max_size: info.max_size,
            members: Vec::new(),
            marks: Vec::new(),
        };
        for member in &info.members {
            g.add(Member::from_wire(member));
        }
        let primary = {
            let mut groups = self.groups.borrow_mut();
            groups.me = Some(identity(&m.self_identity));
            if info.flags & FLAG_OPEN_WORLD == 0 || groups.primary.is_none() {
                groups.secondary = groups.primary.take();
                // A group id of 0 (or a member array the client cannot allocate) leaves no primary.
                groups.primary = (info.group_id != 0).then_some(g);
                groups.primary.is_some()
            } else {
                groups.secondary = Some(g);
                false
            }
        };
        // FUN_140607310 then applies the marks to the primary group (`mgr + 0x40`). **PROVISIONAL**: read as applied
        // after the group is placed and before `Group_Join`.
        for mark in &info.marks {
            self.set_group_mark(None, mark.marker_id, mark.unit_id);
        }
        if primary {
            self.fire("Group_Join", Vec::new());
        }
    }

    /// 0x045B (`FUN_1406014b0` on the group with that id): the mark, then `Group_SetMark(eMarker, unitId)` (format
    /// `ii`) for the primary when the unit is 0 or known. **PROVISIONAL**: the client also wants the unit's model
    /// loaded (`unit + 0x16e8`); units have no models here, so a known unit counts.
    pub(crate) fn group_target_marker_set(&self, m: &GroupTargetMarkerSet) {
        self.set_group_mark(Some(m.group_id), m.marker_id, m.unit_id);
    }

    /// Sets a mark on the group with `group_id`, or on the primary for `None`, and fires `Group_SetMark`.
    fn set_group_mark(&self, group_id: Option<u64>, marker: u32, unit: u32) {
        let primary = {
            let mut groups = self.groups.borrow_mut();
            let target = match group_id {
                Some(id) => groups.by_id(id),
                None => groups.primary.as_mut().map(|g| (g, true)),
            };
            let Some((g, primary)) = target else { return };
            g.set_mark(marker, unit) && primary
        };
        if primary && (unit == 0 || self.get(unit).is_some()) {
            self.fire("Group_SetMark", vec![EventArg::Int(marker.into()), EventArg::Int(unit.into())]);
        }
    }

    /// `Unit:GetTargetMarker` (`FUN_1406616c0`): the marker the primary group's first mark holding `unit` has.
    pub fn target_marker(&self, unit: u32) -> Option<u32> {
        let groups = self.groups.borrow();
        let (marker, _) = groups.primary.as_ref()?.marks.iter().find(|(_, u)| *u == unit)?;
        (*marker != 0).then_some(*marker)
    }

    /// 0x042D (`FUN_140602ae0`): the primary goes and the secondary takes its place, with `Group_Left(eReason)`;
    /// a matching secondary is dropped silently.
    pub(crate) fn group_left(&self, m: &GroupLeft) {
        let left = {
            let mut groups = self.groups.borrow_mut();
            if groups.primary.as_ref().is_some_and(|g| g.id == m.group_id) {
                groups.primary = groups.secondary.take();
                true
            } else {
                if groups.secondary.as_ref().is_some_and(|g| g.id == m.group_id) {
                    groups.secondary = None;
                }
                false
            }
        };
        if left {
            self.fire("Group_Left", vec![EventArg::Int(m.reason.into())]);
        }
    }

    /// 0x0405 (`FUN_1406026e0`): adds the member; for the primary, `Group_Add(strName)` even when it was not added.
    pub(crate) fn group_member_added(&self, m: &GroupMemberAdded) {
        let primary = {
            let mut groups = self.groups.borrow_mut();
            let Some((g, primary)) = groups.by_id(m.group_id) else { return };
            g.add(Member::from_wire(&m.member));
            primary
        };
        if primary {
            self.fire("Group_Add", vec![EventArg::Str(m.member.info.name.to_string_lossy())]);
        }
    }

    /// 0x0436 (`FUN_1406029b0`): the member's matchmaking penalties (`member + 0x134..+0x170`), in the primary or
    /// secondary group the id names; `MatchingPenaltyUpdated` when the member was found.
    pub(crate) fn group_member_match_penalties(&self, m: &GroupMemberMatchPenalties) {
        {
            let mut groups = self.groups.borrow_mut();
            let Some((g, _)) = groups.by_id(m.group_id) else { return };
            let Ok(i) = g.find((m.member.realm_id, m.member.character_id)) else { return };
            g.members[i].penalties_ms = m.penalties_ms;
        }
        self.fire("MatchingPenaltyUpdated", Vec::new());
    }

    /// 0x0450 (`FUN_1406027e0`): removes the member; for the primary, `Group_Remove(strName, eReason)`.
    pub(crate) fn group_member_removed(&self, m: &GroupMemberRemoved) {
        let removed = {
            let mut groups = self.groups.borrow_mut();
            let Some((g, primary)) = groups.by_id(m.group_id) else { return };
            match g.find(identity(&m.member)) {
                Ok(i) => {
                    let gone = g.members.remove(i);
                    primary.then_some(gone.name)
                }
                Err(_) => None,
            }
        };
        if let Some(name) = removed {
            self.fire("Group_Remove", vec![EventArg::Str(name), EventArg::Int(m.reason.into())]);
        }
    }

    /// 0x0447 (`FUN_1406031d0`): the new leader; for the primary, `Group_MemberPromoted(strName, bSelf)` when the
    /// new leader is a member.
    pub(crate) fn group_leader_changed(&self, m: &GroupLeaderChanged) {
        let promoted = {
            let mut groups = self.groups.borrow_mut();
            let me = groups.me;
            let Some((g, primary)) = groups.by_id(m.group_id) else { return };
            g.leader = identity(&m.leader);
            let name = g.member(g.leader).map(|x| x.name.clone());
            name.filter(|_| primary).map(|n| (n, me == Some(identity(&m.leader))))
        };
        if let Some((name, me)) = promoted {
            self.fire("Group_MemberPromoted", vec![EventArg::Str(name), EventArg::Bool(me)]);
        }
    }

    /// 0x0410 (`FUN_140602ca0`): the flags; for the primary, `Group_FlagsChanged`.
    pub(crate) fn group_flags_changed(&self, m: &GroupFlagsChanged) {
        let primary = {
            let mut groups = self.groups.borrow_mut();
            let Some((g, primary)) = groups.by_id(m.group_id) else { return };
            g.flags = m.flags;
            primary
        };
        if primary {
            self.fire("Group_FlagsChanged", Vec::new());
        }
    }

    /// 0x0462 (`FUN_140602c30`): the maximum size (`FUN_14079eb90`). **PROVISIONAL**: for the primary the client
    /// also marks the addons' `+0x11b8` queue (`FUN_1400a8020`), taken to be `Group_Updated` (`_GROUPS.md`); no
    /// event is fired here.
    pub(crate) fn group_max_size_changed(&self, m: &GroupMaxSizeChanged) {
        if let Some((g, _)) = self.groups.borrow_mut().by_id(m.group_id) {
            g.max_size = m.max_size;
        }
    }

    /// 0x042F (`FUN_140603560`): the loot rules (`+0x28..+0x34`); for the primary, `Group_LootRulesChanged`.
    pub(crate) fn group_loot_rules_changed(&self, m: &GroupLootRulesChanged) {
        let primary = {
            let mut groups = self.groups.borrow_mut();
            let Some((g, primary)) = groups.by_id(m.group_id) else { return };
            g.loot_rules = [m.loot_rule.into(), m.threshold_rule.into(), m.threshold_quality.into(), m.harvest_rule.into()];
            primary
        };
        if primary {
            self.fire("Group_LootRulesChanged", Vec::new());
        }
    }

    /// 0x044C (`FUN_140603970`), primary group only: (re)starts the ready-check timer for `GameFormula` row 1128
    /// `dataint0` ms (60000 without the row) and fires `Group_ReadyCheck(nMemberIdx, strMessage)`, the index being
    /// the initiator's 1-based position in the member list (`FUN_140605420` + 1, so 0 for a non-member).
    pub(crate) fn group_ready_check_started(&self, m: &GroupReadyCheckStarted) {
        let index = {
            let mut groups = self.groups.borrow_mut();
            let Some(g) = groups.primary.as_ref().filter(|g| g.id == m.group_id) else { return };
            let index = g.find(identity(&m.initiator)).map_or(0, |i| i as i64 + 1);
            let ms = self.formulas().int(READY_CHECK_FORMULA, 0, READY_CHECK_FALLBACK_MS);
            groups.ready_check = Some((self.clock(), ms));
            index
        };
        self.fire("Group_ReadyCheck", vec![EventArg::Int(index), EventArg::Str(m.message.to_string_lossy())]);
    }

    /// Ends the ready-check timer once the clock passes it, with `Group_ReadyCheckCooldownExpired` (the timer's
    /// callback, `LAB_140603a30`, per `spec/protocol/_GROUPS.md`).
    pub(crate) fn expire_ready_check(&self) {
        let clock = self.clock();
        let expired = {
            let mut groups = self.groups.borrow_mut();
            let done = groups.ready_check.is_some_and(|(start, ms)| clock.wrapping_sub(start) >= ms);
            if done {
                groups.ready_check = None;
            }
            done
        };
        if expired {
            self.fire("Group_ReadyCheckCooldownExpired", Vec::new());
        }
    }

    /// 0x0414 (inline at `0x1403f06a7`): the primary's difficulty (`+0x24`). PROVISIONAL: as 0x0462, no event.
    pub(crate) fn group_difficulty_changed(&self, m: &GroupInstanceDifficultyChanged) {
        let mut groups = self.groups.borrow_mut();
        if let Some(g) = groups.primary.as_mut().filter(|g| g.id == m.group_id) {
            g.difficulty = m.difficulty.into();
        }
    }
}

/// `GroupLib` (preloaded, `FUN_140744d60`). Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct GroupLib;

/// `member + 0x08`'s bits as `FUN_1406054d0` names them (`PTR_DAT_140c39100`, 15 names, bit 0 named "").
const MEMBER_FLAG_NAMES: [&str; 15] = [
    "",
    "bCanInvite",
    "bCanKick",
    "bDisconnected",
    "bPending",
    "bTank",
    "bHealer",
    "bDPS",
    "bMainTank",
    "bMainAssist",
    "bRaidAssistant",
    "bReady",
    "bRoleLocked",
    "bCanMark",
    "bHasSetReady",
];

/// The member at 0-based position `n` in the client's order (`FUN_1406054d0`): the player's own row first, then
/// the others in slot order. `group + 0x68` holds the player's slot: 0x0427's handler (`FUN_140602320`) stores
/// `FUN_14079ee60(group, self identity, group + 0x68)`, the self identity also going to `mgr + 0x50`. With no
/// self identity (`me`), or one not in the group, the slot is where it would sort (`FUN_14079ee60`'s miss).
/// Out of range gives `None`.
///
/// PROVISIONAL: the client sets `+0x68` when the group is joined; whether member adds and removes later move it
/// is not traced, so it is found again from `me` on each call.
fn member_at(g: &Group, me: Option<Identity>, n: i64) -> Option<(&Group, &Member, i64)> {
    let n_u = usize::try_from(n).ok().filter(|&n| n < g.members.len())?;
    let own = me.map_or(0, |me| g.find(me).unwrap_or_else(|i| i));
    let slot = match n_u {
        0 => own,
        n if n <= own => n - 1,
        n => n,
    };
    g.members.get(slot).map(|m| (g, m, n))
}

/// The table `FUN_1406054d0` builds for member `m`, shown at 0-based position `n`.
///
/// PROVISIONAL: the client reads the live unit's level and vitals when it knows the member's unit
/// (`FUN_1403d9500` by character identity) and the member record's `+0x78..+0xf8` otherwise; this store keeps
/// neither, so those are the record's level and 0. The race and class names (`Race.tbl` / `Class.tbl` text by
/// the member's sex at `+0x74`) are empty, the marker id 0, and the mentoring fields (`+0x110..+0x128`) empty.
fn member_table(lua: &Lua, g: &Group, m: &Member, n: i64) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.set("nMemberIdx", n + 1)?;
    t.set("nOrder", m.order + 1)?;
    t.set("eRaceId", m.race)?;
    t.set("eClassId", m.class_id)?;
    t.set("strCharacterName", m.name.as_str())?;
    t.set("strRaceName", "")?;
    t.set("strClassName", "")?;
    t.set("ePathType", m.path)?;
    t.set("bIsLeader", m.identity == g.leader)?;
    t.set("bIsOnline", m.flags & 0x8 == 0)?;
    t.set("nLevel", m.level)?;
    t.set("nEffectiveLevel", 0)?;
    for key in [
        "nHealth",
        "nHealthMax",
        "nShield",
        "nShieldMax",
        "nInterruptArmor",
        "nInterruptArmorMax",
        "nAbsorption",
        "nAbsorptionMax",
        "nMana",
        "nManaMax",
        "nMarkerId",
        "nHealingAbsorb",
        "nHealingAbsorbMax",
        "nMenteeIdx",
    ] {
        t.set(key, 0)?;
    }
    t.set("bIsMentoring", false)?;
    t.set("bIsMentored", false)?;
    t.set("tMentoredBy", lua.create_table()?)?;
    for (bit, name) in MEMBER_FLAG_NAMES.iter().enumerate() {
        t.set(*name, m.flags & (1 << bit) != 0)?;
    }
    Ok(t)
}

/// A loot rule argument as `FUN_140743ff0` reads it: a number, or a string that converts to one (`FUN_14005ac80`),
/// truncated to an int; anything else is 0.
fn rule_arg(v: &Value) -> i32 {
    match v {
        Value::Integer(i) => *i as i32,
        Value::Number(n) => *n as i32,
        Value::String(s) => s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok()).map_or(0, |n| n as i32),
        _ => 0,
    }
}

/// A member index as `FUN_1400f26a0` reads it: a number, or a string that converts to one, truncated; anything else
/// is 0.
fn index_arg(v: &Value) -> i64 {
    match v {
        Value::Integer(i) => *i,
        Value::Number(n) => *n as i64,
        Value::String(s) => s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok()).map_or(0, |n| n as i64),
        _ => 0,
    }
}

fn wire_identity(who: Identity) -> CharacterIdentity {
    CharacterIdentity { realm_id: who.0, character_id: who.1 }
}

/// The primary group's id and the identity of the member at a 1-based Lua index, resolved as
/// `FUN_140601ad0` / `FUN_140601b80` / `FUN_140601d20` do with `nMemberIdx - 1` (an index of 0 wraps and fails their
/// `< count` check). The slot mapping is [`member_at`]'s, the one `GetGroupMember` uses.
fn target_member(u: &Units, idx: i64) -> Option<(u64, Member)> {
    let groups = u.groups();
    let g = groups.primary.as_ref()?;
    let (_, m, _) = member_at(g, groups.me, idx - 1)?;
    Some((g.id, m.clone()))
}

/// `FUN_140601d20(mgr, nMemberIdx - 1, bOn, mask)`: the member's flags with `mask` set or cleared, sent as 0x0408
/// with the changed bits; nothing is sent (false) without a primary group or the member, or when no bit changes
/// (`spec/protocol/0x0408-GroupSetMemberFlags.md`). `bOn` is anything but nil and false.
fn set_member_flag(lua: &Lua, idx: &Value, on: &Value, mask: u32) -> bool {
    let Some(u) = units(lua) else { return false };
    let Some((group_id, m)) = target_member(&u, index_arg(idx)) else { return false };
    let on = !matches!(on, Value::Nil | Value::Boolean(false));
    let flags = if on { m.flags | mask } else { m.flags & !mask };
    let changed = flags ^ m.flags;
    if changed == 0 {
        return false;
    }
    let target = wire_identity(m.identity);
    u.push_request(ClientRequest::GroupSetMemberFlags(GroupSetMemberFlags { group_id, target, flags, changed }));
    true
}

/// The mentoring requests' common checks (`FUN_1406050e0` / `FUN_140605210`): a primary group with members and the
/// player's own member in it (`FUN_14079ee60(group, mgr + 0x50, &idx)`); gives the group id and the player.
///
/// **PROVISIONAL**: before that the client fires `Group_Operation_Result(strName, 23)` (MentoringNotAllowed) for the
/// player and stops when `world + 0x7258` is set with a non-zero `+0x14`; what that state is is not known, so it is
/// taken as never set here.
fn mentoring_group(u: &Units) -> Option<(u64, Identity)> {
    let groups = u.groups();
    let g = groups.primary.as_ref().filter(|g| !g.members.is_empty())?;
    let me = groups.me.filter(|&me| g.member(me).is_some())?;
    Some((g.id, me))
}

/// Reads the primary group.
fn with_primary<R>(lua: &Lua, f: impl FnOnce(Option<&Group>, Option<Identity>) -> R) -> R {
    match units(lua) {
        Some(u) => {
            let groups = u.groups();
            f(groups.primary.as_ref(), groups.me)
        }
        None => f(None, None),
    }
}

impl ApiModule for GroupLib {
    fn name(&self) -> &'static str {
        "GroupLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // 0x140742450: a primary group exists.
        t.set("InGroup", lua.create_function(|lua, ()| Ok(with_primary(lua, |g, _| g.is_some())))?)?;
        // 0x140742480: its flag 0x2.
        t.set(
            "InRaid",
            lua.create_function(|lua, ()| Ok(with_primary(lua, |g, _| g.is_some_and(|g| g.flags & FLAG_RAID != 0))))?,
        )?;
        // 0x1407424d0: a group without flag 0x1.
        t.set(
            "InInstance",
            lua.create_function(|lua, ()| {
                Ok(with_primary(lua, |g, _| g.is_some_and(|g| g.flags & FLAG_OPEN_WORLD == 0)))
            })?,
        )?;
        // 0x140742510: the player's own member row (`+0x68`, found by `mgr + 0x50`) is the leader.
        t.set(
            "AmILeader",
            lua.create_function(|lua, ()| {
                Ok(with_primary(lua, |g, me| {
                    g.zip(me).and_then(|(g, me)| g.member(me)).is_some_and(|m| Some(m.identity) == g.map(|g| g.leader))
                }))
            })?,
        )?;
        // 0x140742580 / 0x1407425c0 / 0x140743ee0: member count, `+0x50`, `+0x24`; 0 without a group.
        t.set(
            "GetMemberCount",
            lua.create_function(|lua, ()| Ok(with_primary(lua, |g, _| g.map_or(0, |g| g.members.len() as u32))))?,
        )?;
        t.set(
            "GetGroupMaxSize",
            lua.create_function(|lua, ()| Ok(with_primary(lua, |g, _| g.map_or(0, |g| g.max_size))))?,
        )?;
        t.set(
            "GetInstanceDifficulty",
            lua.create_function(|lua, ()| Ok(with_primary(lua, |g, _| g.map_or(0, |g| g.difficulty))))?,
        )?;
        // 0x140743d30: a primary group and a running ready-check timer (`world + 0x6c80`, inside the `mgr + 0x60`
        // timer).
        t.set(
            "IsReadyCheckOnCooldown",
            lua.create_function(|lua, ()| {
                Ok(units(lua).is_some_and(|u| {
                    let groups = u.groups();
                    groups.primary.is_some() && groups.ready_check.is_some()
                }))
            })?,
        )?;
        // 0x140744210: the primary's `+0x28..+0x34`, or fixed defaults without one.
        t.set(
            "GetLootRules",
            lua.create_function(|lua, ()| {
                let rules = with_primary(lua, |g, _| g.map_or(DEFAULT_LOOT_RULES, |g| g.loot_rules));
                let r = lua.create_table()?;
                for (key, value) in ["eNormalRule", "eThresholdRule", "eThresholdQuality", "eHarvestRule"].iter().zip(rules) {
                    r.set(*key, value)?;
                }
                Ok(r)
            })?,
        )?;
        // 0x1407426d0 -> FUN_1406054d0: the primary group's member at a 1-based index, nil without one.
        t.set(
            "GetGroupMember",
            lua.create_function(|lua, idx: f64| {
                with_primary(lua, |g, me| match g.and_then(|g| member_at(g, me, idx as i64 - 1)) {
                    Some((g, m, n)) => member_table(lua, g, m, n).map(mlua::Value::Table),
                    None => Ok(mlua::Value::Nil),
                })
            })?,
        )?;
        // 0x140742600: the primary group's member at a 1-based index (as `GetGroupMember` orders them), then its unit
        // by character identity (`FUN_1403d9500`, 0 for a zero realm or id) pushed by `FUN_140649870`: nil without
        // a group, a member or a known unit.
        t.set(
            "GetUnitForGroupMember",
            lua.create_function(|lua, idx: f64| {
                let Some(u) = units(lua) else { return Ok(Value::Nil) };
                let who = with_primary(lua, |g, me| {
                    g.and_then(|g| member_at(g, me, idx as i64 - 1)).map(|(_, m, _)| m.identity)
                });
                let unit = who.filter(|&(realm, id)| realm != 0 && id != 0).and_then(|who| u.unit_of_character(who));
                match unit {
                    Some(id) => push_unit(lua, &u, id),
                    None => Ok(Value::Nil),
                }
            })?,
        )?;
        // 0x140743ff0: `(eNormalRule, eThresholdRule, eThresholdQuality, eHarvestRule)` -> 0x042E for the primary
        // group's id (`+0x48`); nothing without one. The writer (`FUN_140083580`) keeps each rule's low 3, 3, 4 and
        // 2 bits.
        t.set(
            "SetLootRules",
            lua.create_function(|lua, (a, b, c, d): (Value, Value, Value, Value)| {
                let Some(u) = units(lua) else { return Ok(()) };
                let Some(group_id) = u.groups().primary.as_ref().map(|g| g.id) else { return Ok(()) };
                u.push_request(ClientRequest::GroupSetLootRules(GroupSetLootRules {
                    group_id,
                    loot_rule: (rule_arg(&a) & 0x7) as u8,
                    threshold_rule: (rule_arg(&b) & 0x7) as u8,
                    threshold_quality: (rule_arg(&c) & 0xf) as u8,
                    harvest_rule: (rule_arg(&d) & 0x3) as u8,
                }));
                Ok(())
            })?,
        )?;
        // 0x140742950: `(strName[, strRealm])`, each "" when nil or missing -> 0x0416, unless the name is empty. No
        // group is needed.
        t.set(
            "Invite",
            lua.create_function(|lua, (name, realm): (Option<mlua::LuaString>, Option<mlua::LuaString>)| {
                let text = |s: Option<mlua::LuaString>| s.map(|s| s.to_string_lossy()).unwrap_or_default();
                let (name, realm) = (text(name), text(realm));
                if let (false, Some(u)) = (name.is_empty(), units(lua)) {
                    let (name, realm) = (WString::from(name.as_str()), WString::from(realm.as_str()));
                    u.push_request(ClientRequest::GroupInvite(GroupInvite { name, realm }));
                }
                Ok(())
            })?,
        )?;
        // 0x140742b40 -> FUN_140601ad0: `(nMemberIdx)` -> 0x0428 for that member, unless the index is 0, there is no
        // such member, or it is the player.
        t.set(
            "Kick",
            lua.create_function(|lua, idx: Value| {
                let Some(u) = units(lua) else { return Ok(()) };
                let idx = index_arg(&idx);
                if idx == 0 {
                    return Ok(());
                }
                let me = u.groups().me;
                if let Some((group_id, m)) = target_member(&u, idx).filter(|(_, m)| Some(m.identity) != me) {
                    let target = wire_identity(m.identity);
                    u.push_request(ClientRequest::GroupKick(GroupKick { group_id, target }));
                }
                Ok(())
            })?,
        )?;
        // 0x140742bd0 -> FUN_140601b80: `(nMemberIdx)` -> 0x0446 for that member, unless the index is 0 or there is
        // no such member. No self check.
        t.set(
            "Promote",
            lua.create_function(|lua, idx: Value| {
                let Some(u) = units(lua) else { return Ok(()) };
                let idx = index_arg(&idx);
                if idx == 0 {
                    return Ok(());
                }
                if let Some((group_id, m)) = target_member(&u, idx) {
                    let target = wire_identity(m.identity);
                    u.push_request(ClientRequest::GroupPromote(GroupPromote { group_id, target }));
                }
                Ok(())
            })?,
        )?;
        // 0x140743070: 0x042B `{group_id, disband = 0}` for the primary group; nothing without one.
        t.set(
            "LeaveGroup",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(()) };
                let Some(group_id) = u.groups().primary.as_ref().map(|g| g.id) else { return Ok(()) };
                u.push_request(ClientRequest::GroupLeave(GroupLeave { group_id, disband: false }));
                Ok(())
            })?,
        )?;
        // 0x140743420 / 0x140743520 / 0x140743620: `(nMemberIdx, bOn)` -> `FUN_140601d20` with `bDPS` 0x80, `bHealer`
        // 0x40, `bTank` 0x20; whether 0x0408 was sent.
        for (name, mask) in [("SetRoleDPS", 0x80u32), ("SetRoleHealer", 0x40), ("SetRoleTank", 0x20)] {
            t.set(
                name,
                lua.create_function(move |lua, (idx, on): (Value, Value)| Ok(set_member_flag(lua, &idx, &on, mask)))?,
            )?;
        }
        // 0x140742f20 -> FUN_1406050e0: `(unit)` -> 0x043E for the unit's character (`unit + 0x1a0`), unless it is the
        // player or the member the player already mentors (own member `+0x110`). **PROVISIONAL**: the mentoring pairs
        // (0x0427's `mentor`, 0x0441) are not kept, so the player is taken to mentor no one; a non-unit or unknown
        // unit, or a unit with no character identity, sends nothing.
        t.set(
            "AcceptMentoring",
            lua.create_function(|lua, unit: Value| {
                let Some(u) = units(lua) else { return Ok(()) };
                let id = match &unit {
                    Value::UserData(ud) => ud.borrow::<LuaUnit>().ok().map(|x| x.0),
                    _ => None,
                };
                let Some(who) = id.and_then(|id| u.get(id).and_then(|s| s.character)) else { return Ok(()) };
                let Some((group_id, me)) = mentoring_group(&u) else { return Ok(()) };
                if who != me {
                    let target = ItemCharacterIdentity { realm_id: who.0, character_id: who.1 };
                    u.push_request(ClientRequest::GroupAcceptMentoring(GroupAcceptMentoring { group_id, target }));
                }
                Ok(())
            })?,
        )?;
        // 0x140742fa0 -> FUN_140605210: 0x043B for the primary group (`mentoring_group`'s checks).
        t.set(
            "CancelMentoring",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(()) };
                if let Some((group_id, _)) = mentoring_group(&u) {
                    u.push_request(ClientRequest::GroupCancelMentoring(GroupCancelMentoring { group_id }));
                }
                Ok(())
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "GroupLib")?;
        Ok(t)
    }
}
