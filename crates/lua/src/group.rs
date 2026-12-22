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
//! The manager also keeps the invite the player received (0x041F GroupInvited, `mgr + 0x00..+0x18`), which
//! `GetInvite`, `AcceptInvite` and `DeclineInvite` read, and the join request or referral the player is asked about
//! (0x0424 GroupJoinRequested and 0x044F GroupReferral, `mgr + 0x20..+0x38`), which `AcceptRequest` and
//! `DenyRequest` answer. A member keeps its location (0x0467), prime levels (0x0468), phase masks (0x0466) and the
//! member it mentors (0x0427's `mentor`).
//!
//! `PrepareInfractionReportInvite` (`FUN_140744b40`) builds a report from the pending invite (`incident_report`).
//!
//! Not yet: member flags and stats (0x0437, the rest of 0x0466) and the mentoring changes (0x0441).

use mlua::{Lua, Table, Value};
use openstar_wire::{
    CharacterIdentity, GroupAcceptMentoring, GroupCancelMentoring, GroupFlagsChanged, GroupGotoInstance,
    GroupInstanceDifficultyChanged, GroupInvite, GroupInviteResponse, GroupInviteResult, GroupInvited,
    GroupJoinRequest, GroupJoinRequested, GroupJoined, GroupKick, GroupLeaderChanged, GroupLeave, GroupLeft,
    GroupLootRulesChanged, GroupMaxSizeChanged, GroupMember, GroupMemberAdded, GroupMemberInfo,
    GroupMemberMatchPenalties, GroupMemberPlace, GroupMemberPrimeLevels, GroupMemberRemoved, GroupMemberStats,
    GroupMentorAreaDialogClosed, GroupPromote, GroupReadyCheckStart, GroupReferral, GroupReadyCheckStarted, GroupRequestResponse,
    GroupRequestResult, GroupSetFlags, GroupSetInstanceDifficulty, GroupSetLootRules, GroupSetMemberFlags,
    GroupSetMemberOrder, GroupSwapMemberOrder, GroupTargetMarkerSet, ItemCharacterIdentity, WString,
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
    /// `member + 0x110` / `+0x118`: the member this one mentors (GroupMemberInfo `mentor`), `None` when zero.
    pub mentee: Option<Identity>,
    /// `member + 0xD0`, `+0xD4`, `+0xD8`, `+0xE0`: the location block (realm, world id and the two values only
    /// `InInstanceWithMember` compares), from 0x0427 / 0x0405 and 0x0467.
    pub location: [u32; 4],
    /// `member + 0xE8`: in the group's instance (`IsMemberInGroupInstance`).
    pub in_group_instance: bool,
    /// `member + 0xEC` / `+0xF0`: the member's occupied and visible phase masks; only 0x0466 sets them (the add path
    /// leaves them 0, `_GROUPS.md` §5).
    pub phases: (u32, u32),
    /// `member + 0x100`: `(world id, prime level)` records, from 0x0427 / 0x0405 and 0x0468.
    pub prime_levels: Vec<(u32, u16)>,
}

impl Member {
    fn from_wire(m: &GroupMember) -> Member {
        let info = &m.info;
        let loc = &info.location;
        let mentor = identity(&info.mentor);
        Member {
            identity: identity(&m.identity),
            flags: m.flags,
            order: m.order,
            name: info.name.to_string_lossy().chars().take(32).collect(),
            faction: info.faction_id.into(),
            race: info.race_id.into(),
            class_id: info.class_id.into(),
            level: info.level.into(),
            path: info.path.into(),
            penalties_ms: [0; 16],
            mentee: (mentor != (0, 0)).then_some(mentor),
            location: [loc.realm_id.into(), loc.world_id.into(), loc.unknown_80, loc.unknown_88],
            in_group_instance: info.in_group_instance,
            phases: (0, 0),
            prime_levels: info.prime_levels.iter().map(|p| (u32::from(p.world_id), p.level)).collect(),
        }
    }

    /// `FUN_14079ef50`'s per-member value: the highest prime level the member has for `world`, at least 1.
    fn prime_level(&self, world: u32) -> u32 {
        self.prime_levels.iter().filter(|(w, _)| *w == world).map(|(_, l)| u32::from(*l)).fold(1, u32::max)
    }
}

/// One row of a received invite (GroupMemberInfo, 0xA8 bytes at `mgr + 0x18`).
#[derive(Debug, Clone, PartialEq)]
pub struct InviteMember {
    /// `+0x00`.
    pub name: String,
    /// `+0x08`.
    pub faction: u32,
    /// `+0x0C`.
    pub race: u32,
    /// `+0x10`.
    pub class_id: u32,
    /// `+0x14`: 1 picks `Class.tbl`'s `localizedTextIdNameFemale` for `strClassName`.
    pub name_variant: u32,
    /// `+0x18`.
    pub level: u32,
    /// `+0x1C`.
    pub path: u32,
}

impl InviteMember {
    fn from_wire(m: &GroupMemberInfo) -> InviteMember {
        InviteMember {
            name: m.name.to_string_lossy(),
            faction: m.faction_id.into(),
            race: m.race_id.into(),
            class_id: m.class_id.into(),
            name_variant: m.name_variant.into(),
            level: m.level.into(),
            path: m.path.into(),
        }
    }
}

/// The invite the player received (0x041F, `mgr + 0x00..+0x18`).
#[derive(Debug, Clone, PartialEq)]
pub struct Invite {
    /// `mgr + 0x00`, echoed in 0x041A; 0 counts as no invite.
    pub group_id: u64,
    /// `mgr + 0x08`: the leader's row.
    pub leader_index: u32,
    /// `mgr + 0x0C`: the inviter's row.
    pub inviter_index: u32,
    /// `mgr + 0x10` / `+0x18`.
    pub members: Vec<InviteMember>,
}

/// The join request or referral the player is asked to answer (`mgr + 0x20..+0x38`), sent back as 0x0453.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    /// `mgr + 0x20`; 0 counts as none.
    pub group_id: u64,
    /// `mgr + 0x30`: the requester (0x0424) or the referred player (0x044F).
    pub name: String,
    /// `mgr + 0x38`: 1 for a join request.
    pub is_join_request: bool,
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
    /// `mgr + 0x00..+0x18`: the received invite.
    pub invite: Option<Invite>,
    /// `mgr + 0x20..+0x38`: the pending join request.
    pub request: Option<Request>,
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
            // The handler clears the stored invite (`_GROUPS.md`, 0x0427).
            groups.invite = None;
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

    /// 0x0462 (`FUN_140602c30`): the maximum size (`FUN_14079eb90`), and for the primary the throttled
    /// `Group_Updated` (the UI manager's `+0x11b8`).
    pub(crate) fn group_max_size_changed(&self, m: &GroupMaxSizeChanged) {
        if let Some((g, primary)) = self.groups.borrow_mut().by_id(m.group_id) {
            g.max_size = m.max_size;
            self.group_updated(primary);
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

    /// The throttled `Group_Updated`, for a change to the primary group. **PROVISIONAL**: 0x0466 and 0x0467 are taken
    /// to ask for it only for the primary, as 0x0462 and 0x0468 do.
    fn group_updated(&self, primary: bool) {
        if primary {
            self.request_event(crate::ui_throttle::Throttled::GroupUpdated);
        }
    }

    /// 0x0414 (inline at `0x1403f06a7`): the primary's difficulty (`+0x24`), and the throttled `Group_Updated`.
    pub(crate) fn group_difficulty_changed(&self, m: &GroupInstanceDifficultyChanged) {
        let mut groups = self.groups.borrow_mut();
        if let Some(g) = groups.primary.as_mut().filter(|g| g.id == m.group_id) {
            g.difficulty = m.difficulty.into();
            self.group_updated(true);
        }
    }

    /// 0x041F (`FUN_1406021e0`): replaces the stored invite (`FUN_140606d90`) and fires
    /// `Group_Invited(strInviterName)` with the name of row `inviter_index`. **PROVISIONAL**: an `inviter_index` past
    /// the rows gives "" here; the client would read past its array.
    pub(crate) fn group_invited(&self, m: &GroupInvited) {
        let members: Vec<_> = m.members.iter().map(InviteMember::from_wire).collect();
        let inviter = members.get(m.inviter_index as usize).map(|r| r.name.clone()).unwrap_or_default();
        self.groups.borrow_mut().invite = Some(Invite {
            group_id: m.group_id,
            leader_index: m.leader_index,
            inviter_index: m.inviter_index,
            members,
        });
        self.fire("Group_Invited", vec![EventArg::Str(inviter)]);
    }

    /// 0x041D (`FUN_140602180`): `Group_Invite_Result(strName, eResult)`; result 10 (ExpiredInvitee) also forgets
    /// the stored invite.
    pub(crate) fn group_invite_result(&self, m: &GroupInviteResult) {
        if m.result == RESULT_EXPIRED_INVITEE {
            self.groups.borrow_mut().invite = None;
        }
        self.fire("Group_Invite_Result", vec![EventArg::Str(m.name.to_string_lossy()), EventArg::Int(m.result.into())]);
    }

    /// 0x0424 (inline at `0x1403f051e`): stores the request `{group_id, name, is_join_request = 1}` and fires
    /// `Group_JoinRequest(strName)`.
    pub(crate) fn group_join_requested(&self, m: &GroupJoinRequested) {
        let name = m.requester.info.name.to_string_lossy();
        let request = Request { group_id: m.group_id, name: name.clone(), is_join_request: true };
        self.groups.borrow_mut().request = Some(request);
        self.fire("Group_JoinRequest", vec![EventArg::Str(name)]);
    }

    /// 0x044F (`FUN_1406022c0`): stores the referral `{group_id, name, is_join_request = 0}` and fires
    /// `Group_Referral(nMemberIdx, strName)` (format `"iS"`). The index is `FUN_140605420`'s: the referrer's 0-based
    /// position in the primary group in [`member_at`]'s order (the player first), or -1 when there is no primary
    /// group or the referrer is not in it. Neither the handler nor that lookup checks the message's group id.
    pub(crate) fn group_referral(&self, m: &GroupReferral) {
        let name = m.name.to_string_lossy();
        let index = {
            let mut groups = self.groups.borrow_mut();
            groups.request = Some(Request { group_id: m.group_id, name: name.clone(), is_join_request: false });
            let who = (m.referrer.realm_id, m.referrer.character_id);
            groups.primary.as_ref().map_or(-1, |g| {
                (0..g.members.len() as i64)
                    .find(|&n| member_at(g, groups.me, n).is_some_and(|(_, mem, _)| mem.identity == who))
                    .unwrap_or(-1)
            })
        };
        self.fire("Group_Referral", vec![EventArg::Int(index), EventArg::Str(name)]);
    }

    /// 0x0456 (`FUN_140602240`): `Group_Request_Result(strName, eResult, bIsJoin)`; result 10 forgets the pending
    /// request.
    pub(crate) fn group_request_result(&self, m: &GroupRequestResult) {
        if m.result == RESULT_EXPIRED_INVITEE {
            self.groups.borrow_mut().request = None;
        }
        let name = EventArg::Str(m.name.to_string_lossy());
        let args = vec![name, EventArg::Int(m.result.into()), EventArg::Bool(m.is_join)];
        self.fire("Group_Request_Result", args);
    }

    /// 0x0466 (`FUN_140603380` -> `FUN_140607490`) on the member in the group the id names: its level, path and
    /// phase masks (`member + 0xEC` / `+0xF0`), and the throttled `Group_Updated`. **PROVISIONAL**: the effective
    /// level and the stats are not kept here.
    pub(crate) fn group_member_stats(&self, m: &GroupMemberStats) {
        let mut groups = self.groups.borrow_mut();
        let Some((g, primary)) = groups.by_id(m.group_id) else { return };
        let Ok(i) = g.find(identity(&m.member)) else { return };
        let x = &mut g.members[i];
        x.level = m.level.into();
        x.path = m.path.into();
        x.phases = (m.phases_occupied, m.phases_visible);
        self.group_updated(primary);
    }

    /// 0x0467 (`FUN_140603450`): the member's location block and `in_group_instance` (`member + 0xD0..+0xE8`), and
    /// the throttled `Group_Updated`.
    pub(crate) fn group_member_place(&self, m: &GroupMemberPlace) {
        let mut groups = self.groups.borrow_mut();
        let Some((g, primary)) = groups.by_id(m.group_id) else { return };
        let Ok(i) = g.find(identity(&m.member)) else { return };
        let loc = &m.location;
        g.members[i].location = [loc.realm_id.into(), loc.world_id.into(), loc.unknown_80, loc.unknown_88];
        g.members[i].in_group_instance = m.in_group_instance;
        self.group_updated(primary);
    }

    /// 0x0468 (`FUN_140604b70`): replaces the member's prime levels (`member + 0x100`), and for the primary the
    /// throttled `Group_Updated`.
    pub(crate) fn group_member_prime_levels(&self, m: &GroupMemberPrimeLevels) {
        let mut groups = self.groups.borrow_mut();
        let Some((g, primary)) = groups.by_id(m.group_id) else { return };
        let Ok(i) = g.find((m.member.realm_id, m.member.character_id)) else { return };
        g.members[i].prime_levels = m.entries.iter().map(|p| (u32::from(p.world_id), p.level)).collect();
        self.group_updated(primary);
    }

    /// `FUN_140604e20(mgr, who, result)`: `Group_Operation_Result(strName, eResult)` with the name of the primary
    /// group's member `who`; nothing when it is not a member.
    fn group_operation_result(&self, who: Identity, result: u32) {
        let name = self.groups.borrow().primary.as_ref().and_then(|g| g.member(who)).map(|m| m.name.clone());
        if let Some(name) = name {
            self.fire("Group_Operation_Result", vec![EventArg::Str(name), EventArg::Int(result.into())]);
        }
    }
}

/// `GroupLib.Result` 10 (ExpiredInvitee): 0x041D drops the invite, 0x0456 the request.
const RESULT_EXPIRED_INVITEE: u8 = 10;
/// `GroupLib.ActionResult` 23 (MentoringNotAllowed) and 29 (MentoringNoAction), which the client raises itself.
const ACTION_MENTORING_NOT_ALLOWED: u32 = 23;
const ACTION_MENTORING_NO_ACTION: u32 = 29;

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
pub(crate) fn member_at(g: &Group, me: Option<Identity>, n: i64) -> Option<(&Group, &Member, i64)> {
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
/// with the changed bits; nothing is sent (false) without a primary group or the member. It is sent (true) even when
/// no bit changes, with a changed mask of 0: `FUN_140601d20` has no such check
/// (`spec/protocol/0x0408-GroupSetMemberFlags.md`). `bOn` is anything but nil and false. For `bReady` (0x800) the
/// new flags also get `bHasSetReady` (0x4000), as `SetReady` sends them.
///
/// PROVISIONAL: the 0x4000 rule is in `FUN_140601d20` by the reading this was built from; no `GroupLib` native
/// passes 0x800 (only `/psetready`).
fn set_member_flag(lua: &Lua, idx: &Value, on: &Value, mask: u32) -> bool {
    let Some(u) = units(lua) else { return false };
    let Some((group_id, m)) = target_member(&u, index_arg(idx)) else { return false };
    let mut flags = if truthy(on) { m.flags | mask } else { m.flags & !mask };
    if mask == FLAG_READY {
        flags |= FLAG_HAS_SET_READY;
    }
    let changed = flags ^ m.flags;
    let target = wire_identity(m.identity);
    u.push_request(ClientRequest::GroupSetMemberFlags(GroupSetMemberFlags { group_id, target, flags, changed }));
    true
}

/// Member flag 0x800 `bReady` and 0x4000 `bHasSetReady`.
const FLAG_READY: u32 = 0x800;
const FLAG_HAS_SET_READY: u32 = 0x4000;

/// A Lua boolean argument as the wrappers read it: anything but nil and false.
fn truthy(v: &Value) -> bool {
    !matches!(v, Value::Nil | Value::Boolean(false))
}

/// `world + 0x7258` set with a non-zero `+0x14`: the current world's `World.tbl` row (`FUN_1403e70d0` stores it,
/// as `Unit:IsRallied` reads it) has a non-zero `type`, i.e. the player is in an instance. No row counts as not.
fn in_typed_world(lua: &Lua, u: &Units) -> bool {
    let world = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
    u.map_zones().world_type(world).is_some_and(|t| t != 0)
}

/// The primary group's id and the player's identity (`mgr + 0x50`) when the group has members (`group + 0x60`).
fn primary_with_members(u: &Units) -> Option<(u64, Option<Identity>)> {
    let groups = u.groups();
    let g = groups.primary.as_ref().filter(|g| !g.members.is_empty())?;
    Some((g.id, groups.me))
}

/// The mentoring requests' common checks (`FUN_1406050e0` / `FUN_140605210`): a primary group with members; in a
/// world with a non-zero `World.tbl` type ([`in_typed_world`]) `Group_Operation_Result(strName, 23)`
/// (MentoringNotAllowed) for the player instead (`FUN_140604e20(mgr, mgr + 0x50, 0x17)`); else the player's own
/// member in the group (`FUN_14079ee60(group, mgr + 0x50, &idx)`). Gives the group id and the player.
fn mentoring_group(lua: &Lua, u: &Units) -> Option<(u64, Identity)> {
    let (group_id, me) = primary_with_members(u)?;
    if in_typed_world(lua, u) {
        if let Some(me) = me {
            u.group_operation_result(me, ACTION_MENTORING_NOT_ALLOWED);
        }
        return None;
    }
    let me = me?;
    u.groups().primary.as_ref()?.member(me)?;
    Some((group_id, me))
}

/// A string argument as `FUN_140056bb0` (`lua_tolstring`) reads it: a string or a number as text; "" for anything
/// else or a missing argument.
fn text_arg(lua: &Lua, v: Value) -> String {
    match v {
        Value::String(_) | Value::Integer(_) | Value::Number(_) => {
            lua.coerce_string(v).ok().flatten().map(|s| s.to_string_lossy()).unwrap_or_default()
        }
        _ => String::new(),
    }
}

/// The table of row `n` (0-based) of the invite, as `FUN_140606150` lists them: the leader's row (`mgr + 0x08`)
/// first, then the others in order (the member order rule with the leader in place of the player's row).
fn invite_row(lua: &Lua, u: &Units, inv: &Invite, n: usize) -> mlua::Result<Option<Table>> {
    let leader = inv.leader_index as usize;
    let slot = match n {
        0 => leader,
        n if n <= leader => n - 1,
        n => n,
    };
    // PROVISIONAL: a leader index past the rows maps a position past them; the client would read past its array.
    let Some(r) = inv.members.get(slot) else { return Ok(None) };
    let t = lua.create_table()?;
    t.set("strCharacterName", r.name.as_str())?;
    t.set("nFactionId", r.faction)?;
    t.set("eRaceId", r.race)?;
    t.set("eClassId", r.class_id)?;
    t.set("ePathType", r.path)?;
    t.set("nLevel", r.level)?;
    t.set("bIsLeader", slot == leader)?;
    // `Class.tbl` `localizedTextIdNameFemale` (row + 0x14) for variant 1, else `localizedTextId` (+0x10); text
    // 0x3cd01 without the row. PROVISIONAL: a missing text gives "".
    t.set("strClassName", u.class_name(r.class_id, i64::from(r.name_variant)).unwrap_or_default())?;
    Ok(Some(t))
}

/// `FUN_1406019a0` (accept, with the role mask) / `FUN_140601a50` (decline): false without an invite (group id 0);
/// else 0x041A, `HideInstanceGameModeDialog` and `Group_AcceptInvite`, or `Group_DeclineInvite`, and the invite is
/// forgotten (`FUN_1406070a0`).
fn answer_invite(u: &Units, accept: bool, roles: u32) -> bool {
    let Some(group_id) = u.groups().invite.as_ref().map(|i| i.group_id).filter(|&id| id != 0) else { return false };
    u.push_request(ClientRequest::GroupInviteResponse(GroupInviteResponse { group_id, accept, roles }));
    if accept {
        u.fire("HideInstanceGameModeDialog", Vec::new());
        u.fire("Group_AcceptInvite", Vec::new());
    } else {
        u.fire("Group_DeclineInvite", Vec::new());
    }
    u.groups.borrow_mut().invite = None;
    true
}

/// `AcceptRequest` / `DenyRequest` (`FUN_140742e10` / `FUN_140742ea0`): with a request (group id not 0), sends it
/// as 0x0453 with `accept` and forgets it; whether there was one.
fn answer_request(u: &Units, accept: bool) -> bool {
    let request = u.groups().request.clone().filter(|r| r.group_id != 0);
    let Some(r) = request else { return false };
    let name = WString::from(r.name.as_str());
    let m = GroupRequestResponse { group_id: r.group_id, accept, name, is_join_request: r.is_join_request };
    u.push_request(ClientRequest::GroupRequestResponse(m));
    u.groups.borrow_mut().request = None;
    true
}

/// `FUN_140601c10` / `FUN_140601c90`: the group flags with an invitation method (`GroupLib.InvitationMethod`) set in
/// the pair of bits `open` / `closed`: 0 Open sets `open`, 1 Neutral clears both, 2 Closed sets `closed`; `None`
/// for any other value.
fn with_method(flags: u32, method: i64, open: u32, closed: u32) -> Option<u32> {
    match method {
        0 => Some((flags & !closed) | open),
        1 => Some(flags & !(open | closed)),
        2 => Some((flags & !open) | closed),
        _ => None,
    }
}

/// `GetJoinRequestMethod` / `GetReferralMethod` (`0x140743df0` / `0x140743e80`): 3 without a primary group, else 0
/// with `open` set, 2 with `closed`, 1 with neither.
fn method_of(lua: &Lua, open: u32, closed: u32) -> u32 {
    with_primary(lua, |g, _| match g {
        None => 3,
        Some(g) if g.flags & open != 0 => 0,
        Some(g) => 1 + u32::from(g.flags & closed != 0),
    })
}

/// Sets an invitation method on the primary group, sending 0x0406 only when the flags change.
fn set_method(lua: &Lua, method: &Value, open: u32, closed: u32) {
    let Some(u) = units(lua) else { return };
    let Some((group_id, flags)) = u.groups().primary.as_ref().map(|g| (g.id, g.flags)) else { return };
    if let Some(new) = with_method(flags, index_arg(method), open, closed).filter(|&f| f != flags) {
        u.push_request(ClientRequest::GroupSetFlags(GroupSetFlags { group_id, flags: new }));
    }
}

/// `FUN_140601fb0` (`CanGotoGroupInstance`): a primary group with members whose player's own row (`group + 0x68`)
/// is not in the group instance (`+0xE8`), and whose world (`+0xD4`) has a `World.tbl` row with a `type` (`+0x14`)
/// above 8 or not one of 2, 5, 7, 8 (mask 0x1a4).
fn can_goto_group_instance(u: &Units) -> Option<u64> {
    let groups = u.groups();
    let g = groups.primary.as_ref()?;
    let (_, own, _) = member_at(g, groups.me, 0)?;
    if own.in_group_instance {
        return None;
    }
    let kind = u.map_zones().world_type(own.location[1])?;
    (kind > 8 || (0x1a4 >> kind) & 1 == 0).then_some(g.id)
}

/// `FUN_14079ef50(group, worldId)`: the lowest, over the members, of each one's highest prime level for the world
/// (at least 1). With no members the client falls back to the world's highest prime level (`FUN_140645690`'s
/// sum: `DAT_140c7e6a4[veteranTierScalingType] - primeLevelOffset`, capped at `primeLevelMax`) and returns it when
/// below 1, else 1.
///
/// PROVISIONAL: the no-member tail is taken from a reading of `FUN_14079ef50` (`uVar3 = 1; if ((int)uVar4 < 1)
/// uVar3 = uVar4;`) that was not re-checked; a primary group always has the player's row, so it is not reached in
/// play.
fn prime_level_achieved(u: &Units, g: &Group, world: u32) -> i64 {
    match g.members.iter().map(|m| m.prime_level(world)).min() {
        Some(level) => i64::from(level),
        None => {
            let top = u.max_prime_level(world) as i32;
            i64::from(if top < 1 { top } else { 1 })
        }
    }
}

/// `GetMemberVisibility`'s table for member `m` (`0x140744860`): `bCanISee` = its occupied phases (`+0xEC`) meet the
/// player's visible mask (`world + 0x6750`), `bCanSeeMe` = its visible phases (`+0xF0`) meet the player's occupied
/// mask (`world + 0x674c`).
fn visibility_table(lua: &Lua, u: &Units, m: &Member) -> mlua::Result<Table> {
    let (occupied, visible) = u.phase_masks.get();
    let t = lua.create_table()?;
    t.set("bCanISee", m.phases.0 & visible != 0)?;
    t.set("bCanSeeMe", m.phases.1 & occupied != 0)?;
    Ok(t)
}

/// `FUN_1406069b0` (`GetMentoringList`): with a primary group with members and the player's own member, a row
/// `{unitMentee, tMemberInfo}` per member the player could mentor: not the player, at most the player's level
/// (`+0x78`), mentoring no one (`+0x110` / `+0x118` zero), with a non-zero identity and a unit the client knows
/// (the world's character map `world + 0x6f60`, then `FUN_1403d90d0`); `None` when no row qualifies.
///
/// PROVISIONAL: `tMemberInfo` is `GetGroupMember`'s table for the member's position in the client's member order
/// (`FUN_1406054d0`); which index the client passes there was not re-read.
fn mentoring_list(lua: &Lua, u: &Units) -> mlua::Result<Option<Table>> {
    let groups = u.groups();
    let Some(g) = groups.primary.as_ref().filter(|g| !g.members.is_empty()) else { return Ok(None) };
    let Some(me) = groups.me else { return Ok(None) };
    let Ok(own) = g.find(me) else { return Ok(None) };
    let own_level = g.members[own].level;
    let list = lua.create_table()?;
    let mut count = 0;
    for (slot, m) in g.members.iter().enumerate() {
        if slot == own || m.identity == me || m.level > own_level || m.mentee.is_some() || m.identity == (0, 0) {
            continue;
        }
        let Some(unit) = u.unit_of_character(m.identity) else { continue };
        // The member's position in the client's order: the player's row is 0, the rows before it move down one.
        let n = if slot < own { slot as i64 + 1 } else { slot as i64 };
        let row = lua.create_table()?;
        row.set("unitMentee", push_unit(lua, u, unit)?)?;
        row.set("tMemberInfo", member_table(lua, g, m, n)?)?;
        count += 1;
        list.set(count, row)?;
    }
    Ok((count > 0).then_some(list))
}

/// Two members found by the member order rule: `InInstanceWithMember`'s comparison (`0x140744720`) of their
/// location blocks (`+0xD0`, `+0xD4`, `+0xD8`, `+0xE0`).
fn same_instance(a: &Member, b: &Member) -> bool {
    a.location == b.location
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
        // player or the member the player already mentors (own member `+0x110`). **PROVISIONAL**: the mentee is the
        // one 0x0427 / 0x0405 gave (`mentor`); 0x0441's changes are not applied. A non-unit or unknown unit, or a
        // unit with no character identity, sends nothing.
        t.set(
            "AcceptMentoring",
            lua.create_function(|lua, unit: Value| {
                let Some(u) = units(lua) else { return Ok(()) };
                let id = match &unit {
                    Value::UserData(ud) => ud.borrow::<LuaUnit>().ok().map(|x| x.0),
                    _ => None,
                };
                let Some(who) = id.and_then(|id| u.get(id).and_then(|s| s.character)) else { return Ok(()) };
                let Some((group_id, me)) = mentoring_group(lua, &u) else { return Ok(()) };
                let mentee = u.groups().primary.as_ref().and_then(|g| g.member(me)).and_then(|m| m.mentee);
                if who != me && Some(who) != mentee {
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
                if let Some((group_id, _)) = mentoring_group(lua, &u) {
                    u.push_request(ClientRequest::GroupCancelMentoring(GroupCancelMentoring { group_id }));
                }
                Ok(())
            })?,
        )?;
        // 0x140742fc0: with a primary group with members, outside a typed world (`in_typed_world`),
        // `FUN_140604e20(mgr, mgr + 0x50, 0x1d)`: `Group_Operation_Result(strName, 29)` (MentoringNoAction) for the
        // player.
        t.set(
            "CloseMentoringDialog",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(()) };
                if let Some((_, Some(me))) = primary_with_members(&u).filter(|_| !in_typed_world(lua, &u)) {
                    u.group_operation_result(me, ACTION_MENTORING_NO_ACTION);
                }
                Ok(())
            })?,
        )?;
        // 0x140743010 -> FUN_1406052d0: the same checks, then 0x0439 with the group id and the player's identity
        // (`mgr + 0x50` / `+0x58`, from 0x0427).
        t.set(
            "CloseMentoringAOIDialog",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(()) };
                if let Some((group_id, Some(me))) = primary_with_members(&u).filter(|_| !in_typed_world(lua, &u)) {
                    let self_identity = ItemCharacterIdentity { realm_id: me.0, character_id: me.1 };
                    let m = GroupMentorAreaDialogClosed { group_id, self_identity };
                    u.push_request(ClientRequest::GroupMentorAreaDialogClosed(m));
                }
                Ok(())
            })?,
        )?;
        // 0x140743030 -> FUN_1406069b0: the members the player could mentor, nil when none.
        t.set(
            "GetMentoringList",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(Value::Nil) };
                Ok(mentoring_list(lua, &u)?.map_or(Value::Nil, Value::Table))
            })?,
        )?;
        // 0x140742770 -> FUN_140606150: nil without an invite (group id 0); else the invite's rows, the leader's first.
        t.set(
            "GetInvite",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(Value::Nil) };
                let Some(inv) = u.groups().invite.clone().filter(|i| i.group_id != 0) else { return Ok(Value::Nil) };
                let list = lua.create_table()?;
                let mut count = 0;
                for n in 0..inv.members.len() {
                    if let Some(row) = invite_row(lua, &u, &inv, n)? {
                        count += 1;
                        list.set(count, row)?;
                    }
                }
                Ok(Value::Table(list))
            })?,
        )?;
        // 0x140742c60 -> FUN_1406019a0: `([tRoles])`, the role mask from the table's numbers below 3 (`1 << role`).
        // Returns nothing.
        t.set(
            "AcceptInvite",
            lua.create_function(|lua, roles: Value| {
                let Some(u) = units(lua) else { return Ok(()) };
                let mut mask = 0u32;
                if let Value::Table(t) = roles {
                    for pair in t.pairs::<Value, Value>() {
                        let role = match pair?.1 {
                            Value::Integer(i) => u32::try_from(i).ok(),
                            Value::Number(n) if n >= 0.0 => Some(n as u32),
                            _ => None,
                        };
                        if let Some(r) = role.filter(|&r| r < 3) {
                            mask |= 1 << r;
                        }
                    }
                }
                answer_invite(&u, true, mask);
                Ok(())
            })?,
        )?;
        // 0x140742df0 -> FUN_140601a50. Returns nothing.
        t.set(
            "DeclineInvite",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    answer_invite(&u, false, 0);
                }
                Ok(())
            })?,
        )?;
        // 0x140742e10 / 0x140742ea0: whether a request was answered.
        for (name, accept) in [("AcceptRequest", true), ("DenyRequest", false)] {
            t.set(
                name,
                lua.create_function(move |lua, ()| Ok(units(lua).is_some_and(|u| answer_request(&u, accept))))?,
            )?;
        }
        // 0x140742af0: 0x042B `{group_id, disband = 1}` for the primary group.
        t.set(
            "DisbandGroup",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(()) };
                let Some(group_id) = u.groups().primary.as_ref().map(|g| g.id) else { return Ok(()) };
                u.push_request(ClientRequest::GroupLeave(GroupLeave { group_id, disband: true }));
                Ok(())
            })?,
        )?;
        // 0x1407427b0: `(strName[, strRealm])` -> 0x0422, unless the name is empty. No group is needed.
        t.set(
            "Join",
            lua.create_function(|lua, (name, realm): (Value, Value)| {
                let (name, realm) = (text_arg(lua, name), text_arg(lua, realm));
                if let (false, Some(u)) = (name.is_empty(), units(lua)) {
                    let (name, realm) = (WString::from(name.as_str()), WString::from(realm.as_str()));
                    u.push_request(ClientRequest::GroupJoinRequest(GroupJoinRequest { name, realm }));
                }
                Ok(())
            })?,
        )?;
        // `(nMemberIdx, bOn)` -> FUN_140601d20 with the masks the wrappers pass; whether 0x0408 was sent.
        for (name, mask) in [
            ("SetKickPermission", 0x4u32), // 0x1407430c0
            ("SetInvitePermission", 0x2),  // 0x1407431c0
            ("SetRaidAssistant", 0x400),   // 0x140743720
            ("SetMainTank", 0x100),        // 0x140743820
            ("SetMainAssist", 0x200),      // 0x140743920
            ("SetRoleLocked", 0x1000),     // 0x140743a20
            ("SetCanMark", 0x2000),        // 0x140743b20
        ] {
            t.set(
                name,
                lua.create_function(move |lua, (idx, on): (Value, Value)| Ok(set_member_flag(lua, &idx, &on, mask)))?,
            )?;
        }
        // 0x1407432c0: `(bReady)` on the player's own row (`group + 0x68`) of a primary group with members: 0x0408
        // with `bReady` set or cleared and `bHasSetReady` always set, `changed` = old ^ new. Sent even when nothing
        // changes; true when sent.
        t.set(
            "SetReady",
            lua.create_function(|lua, on: Value| {
                let Some(u) = units(lua) else { return Ok(false) };
                let target = {
                    let groups = u.groups();
                    groups.primary.as_ref().and_then(|g| member_at(g, groups.me, 0).map(|(g, m, _)| (g.id, m.clone())))
                };
                let Some((group_id, m)) = target else { return Ok(false) };
                let flags = if truthy(&on) { m.flags | FLAG_READY } else { m.flags & !FLAG_READY } | FLAG_HAS_SET_READY;
                let target = wire_identity(m.identity);
                let changed = flags ^ m.flags;
                let m = GroupSetMemberFlags { group_id, target, flags, changed };
                u.push_request(ClientRequest::GroupSetMemberFlags(m));
                Ok(true)
            })?,
        )?;
        // 0x140743c20 -> FUN_140602020: `(strMessage)` -> 0x044A with a primary group, a message that passes the
        // text check for type 11 (`FUN_1403e1170`), and no ready-check timer running (`mgr + 0x70`); whether sent.
        t.set(
            "ReadyCheck",
            lua.create_function(|lua, message: Value| {
                let Some(u) = units(lua) else { return Ok(false) };
                let message = text_arg(lua, message);
                let group_id = {
                    let groups = u.groups();
                    groups.primary.as_ref().map(|g| g.id).filter(|_| groups.ready_check.is_none())
                };
                let Some(group_id) = group_id.filter(|_| crate::user_text::is_valid_text(lua, &message, 11)) else {
                    return Ok(false);
                };
                let message = WString::from(message.as_str());
                u.push_request(ClientRequest::GroupReadyCheckStart(GroupReadyCheckStart { group_id, message }));
                Ok(true)
            })?,
        )?;
        // 0x140743d70: 0x0406 with the primary group's flags | 0x2.
        t.set(
            "ConvertToRaid",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(()) };
                let primary = u.groups().primary.as_ref().map(|g| (g.id, g.flags));
                let Some((group_id, flags)) = primary else { return Ok(()) };
                u.push_request(ClientRequest::GroupSetFlags(GroupSetFlags { group_id, flags: flags | FLAG_RAID }));
                Ok(())
            })?,
        )?;
        // 0x140743dc0 -> FUN_140601c10 / 0x140743e50 -> FUN_140601c90, and their getters 0x140743df0 / 0x140743e80:
        // the join request method in flags 0x10 / 0x20, the referral method in 0x40 / 0x80.
        for (set, get, open, closed) in [
            ("SetJoinRequestMethod", "GetJoinRequestMethod", 0x10u32, 0x20u32),
            ("SetReferralMethod", "GetReferralMethod", 0x40, 0x80),
        ] {
            t.set(
                set,
                lua.create_function(move |lua, method: Value| {
                    set_method(lua, &method, open, closed);
                    Ok(())
                })?,
            )?;
            t.set(get, lua.create_function(move |lua, ()| Ok(method_of(lua, open, closed)))?)?;
        }
        // 0x140743f30: `(eDifficulty)`, a number or a numeric string (else 0) -> 0x0412 for the primary group. The
        // field is 2 bits wide; its low bits are kept.
        t.set(
            "SetInstanceDifficulty",
            lua.create_function(|lua, n: Value| {
                let Some(u) = units(lua) else { return Ok(()) };
                let Some(group_id) = u.groups().primary.as_ref().map(|g| g.id) else { return Ok(()) };
                let difficulty = (rule_arg(&n) & 0x3) as u8;
                let m = GroupSetInstanceDifficulty { group_id, difficulty };
                u.push_request(ClientRequest::GroupSetInstanceDifficulty(m));
                Ok(())
            })?,
        )?;
        // 0x1407444e0 -> FUN_140601df0: `(nMemberIdxA, nMemberIdxB)` -> 0x0463 when both members exist and differ;
        // whether sent.
        t.set(
            "SwapOrder",
            lua.create_function(|lua, (a, b): (Value, Value)| {
                let Some(u) = units(lua) else { return Ok(false) };
                let (a, b) = (target_member(&u, index_arg(&a)), target_member(&u, index_arg(&b)));
                let (Some((group_id, a)), Some((_, b))) = (a, b) else { return Ok(false) };
                if a.identity == b.identity {
                    return Ok(false);
                }
                let id = |m: &Member| ItemCharacterIdentity { realm_id: m.identity.0, character_id: m.identity.1 };
                let m = GroupSwapMemberOrder { group_id, first: id(&a), second: id(&b) };
                u.push_request(ClientRequest::GroupSwapMemberOrder(m));
                Ok(true)
            })?,
        )?;
        // 0x140744550 -> FUN_140601f00: `(nMemberIdx, nOrder)` -> 0x045C with the order as given; whether sent.
        t.set(
            "SetOrder",
            lua.create_function(|lua, (idx, order): (Value, Value)| {
                let Some(u) = units(lua) else { return Ok(false) };
                let Some((group_id, m)) = target_member(&u, index_arg(&idx)) else { return Ok(false) };
                let target = ItemCharacterIdentity { realm_id: m.identity.0, character_id: m.identity.1 };
                let order = index_arg(&order) as u32;
                u.push_request(ClientRequest::GroupSetMemberOrder(GroupSetMemberOrder { group_id, target, order }));
                Ok(true)
            })?,
        )?;
        // 0x1407445c0 / 0x140744610: `can_goto_group_instance`, and 0x0411 when it holds.
        t.set(
            "CanGotoGroupInstance",
            lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| can_goto_group_instance(&u).is_some())))?,
        )?;
        t.set(
            "GotoGroupInstance",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(()) };
                if let Some(group_id) = can_goto_group_instance(&u) {
                    u.push_request(ClientRequest::GroupGotoInstance(GroupGotoInstance { group_id }));
                }
                Ok(())
            })?,
        )?;
        // 0x140744680: `(nMemberIdx)` -> the member's `+0xE8`; false without the member.
        t.set(
            "IsMemberInGroupInstance",
            lua.create_function(|lua, idx: Value| {
                let n = index_arg(&idx) - 1;
                Ok(with_primary(lua, |g, me| {
                    g.and_then(|g| member_at(g, me, n)).is_some_and(|(_, m, _)| m.in_group_instance)
                }))
            })?,
        )?;
        // 0x140744720: `(nMemberIdxA, nMemberIdxB)` -> 1 when both members' location blocks match, else 0; false
        // (a boolean) when either is missing.
        t.set(
            "InInstanceWithMember",
            lua.create_function(|lua, (a, b): (Value, Value)| {
                let (a, b) = (index_arg(&a) - 1, index_arg(&b) - 1);
                Ok(with_primary(lua, |g, me| {
                    let find = |n| g.and_then(|g| member_at(g, me, n)).map(|(_, m, _)| m);
                    match (find(a), find(b)) {
                        (Some(a), Some(b)) => Value::Integer(i64::from(same_instance(a, b))),
                        _ => Value::Boolean(false),
                    }
                }))
            })?,
        )?;
        // 0x140744860: `(nMemberIdx)` -> `{bCanISee, bCanSeeMe}`; nil without the member.
        t.set(
            "GetMemberVisibility",
            lua.create_function(|lua, idx: Value| {
                let Some(u) = units(lua) else { return Ok(Value::Nil) };
                let n = index_arg(&idx) - 1;
                let groups = u.groups();
                match groups.primary.as_ref().and_then(|g| member_at(g, groups.me, n)) {
                    Some((_, m, _)) => Ok(Value::Table(visibility_table(lua, &u, m)?)),
                    None => Ok(Value::Nil),
                }
            })?,
        )?;
        // 0x140744d00: `(idWorld)` -> 0 without a primary group, else `prime_level_achieved`.
        t.set(
            "GetPrimeLevelAchieved",
            lua.create_function(|lua, world: Value| {
                let Some(u) = units(lua) else { return Ok(0) };
                let world = index_arg(&world) as u32;
                let groups = u.groups();
                Ok(groups.primary.as_ref().map_or(0, |g| prime_level_achieved(&u, g, world)))
            })?,
        )?;
        t.set(
            "PrepareInfractionReportInvite",
            lua.create_function(|lua, _: mlua::MultiValue| Ok(crate::incident_report::prepare_for_group_invite(lua)))?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "GroupLib")?;
        Ok(t)
    }
}
