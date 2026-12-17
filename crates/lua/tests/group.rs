//! The groups (0x0427, 0x042D, 0x0405, 0x0450, 0x0447, 0x0410, 0x0462, 0x0414, 0x042F, 0x044C), the invite and join
//! requests (0x041F, 0x041D, 0x0424, 0x0456), the members' locations, prime levels and phases (0x0467, 0x0468, 0x0466,
//! 0x0171), the `GroupLib` getters and its requests.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, CharacterIdentity, GroupFlagsChanged, GroupInfo, GroupInstanceDifficultyChanged, GroupJoined,
    GroupLeaderChanged, GroupLeft, GroupLootRulesChanged, GroupMaxSizeChanged, GroupMember, GroupMemberAdded,
    GroupMark, GroupMemberInfo, GroupMemberRemoved, GroupReadyCheckStarted, GroupTargetMarkerSet, RegisterWorldUnit,
    WString,
};
use openstar_lua::{GroupLib, LuaRuntime, LuaUnit, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GroupLib).unwrap();
    rt.eval(
        "t",
        "require 'GroupLib' Log = {} Obj = {} \
         for _, e in ipairs({'Group_Join', 'Group_Left', 'Group_Add', 'Group_Remove', 'Group_MemberPromoted', \
         'Group_FlagsChanged', 'Group_LootRulesChanged', 'Group_ReadyCheck', 'Group_ReadyCheckCooldownExpired', 'Group_SetMark'}) do \
           Obj['On' .. e] = function(self, ...) local a = {e} for i = 1, select('#', ...) do a[#a + 1] = tostring(select(i, ...)) end \
             Log[#Log + 1] = table.concat(a, ':') end \
           Apollo.RegisterEventHandler(e, 'On' .. e, Obj) end",
    )
    .unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

fn log(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    eval(rt, "local s = table.concat(Log, ' ') Log = {} return s")
}

fn who(id: u64) -> CharacterIdentity {
    CharacterIdentity { realm_id: 1, character_id: id }
}

fn member(id: u64, name: &str, faction: u16) -> GroupMember {
    GroupMember {
        identity: who(id),
        info: GroupMemberInfo { name: WString::from(name), faction_id: faction, ..Default::default() },
        ..Default::default()
    }
}

/// Joins group `id` as character 1 ("Me"), with "Bob" (2) as leader.
fn join(units: &Units, id: u64, flags: u32) {
    let group = GroupInfo {
        group_id: id,
        flags,
        max_size: 5,
        members: vec![member(2, "Bob", 166), member(1, "Me", 166)],
        leader: who(2),
        ..Default::default()
    };
    assert!(units.apply(&AnyMessage::GroupJoined(GroupJoined { self_identity: who(1), group })));
}

const STATE: &str = "require 'GroupLib' return GroupLib.InGroup(), GroupLib.InRaid(), GroupLib.InInstance(), \
     GroupLib.AmILeader(), GroupLib.GetMemberCount(), GroupLib.GetGroupMaxSize(), GroupLib.GetInstanceDifficulty()";

#[test]
fn no_group_reads_empty() {
    let (rt, _units) = runtime();
    assert_eq!(eval(&rt, STATE), "Boolean(false) Boolean(false) Boolean(false) Boolean(false) Integer(0) Integer(0) Integer(0)");
}

#[test]
fn join_makes_the_primary_and_sorts_members() {
    let (rt, units) = runtime();
    join(&units, 7, 0x1);
    assert_eq!(log(&rt), r#"String("Group_Join")"#);
    assert_eq!(eval(&rt, STATE), "Boolean(true) Boolean(false) Boolean(false) Boolean(false) Integer(2) Integer(5) Integer(0)");
    let groups = units.groups();
    let names: Vec<_> = groups.primary.as_ref().unwrap().members.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["Me", "Bob"]);
}

#[test]
fn instance_group_stows_the_open_world_group() {
    let (rt, units) = runtime();
    join(&units, 7, 0x1);
    log(&rt);
    // An instance group (flag 0x1 clear) takes the primary slot; the open-world group waits in the secondary.
    join(&units, 9, 0x2);
    assert_eq!(log(&rt), r#"String("Group_Join")"#);
    assert_eq!(eval(&rt, "return GroupLib.InRaid(), GroupLib.InInstance()"), "Boolean(true) Boolean(true)");
    assert_eq!(units.groups().secondary.as_ref().unwrap().id, 7);
    // Leaving the instance group brings the open-world group back.
    units.apply(&AnyMessage::GroupLeft(GroupLeft { group_id: 9, reason: 3 }));
    assert_eq!(log(&rt), r#"String("Group_Left:3")"#);
    assert_eq!(units.groups().primary.as_ref().unwrap().id, 7);
    assert!(units.groups().secondary.is_none());
}

#[test]
fn open_world_group_while_in_one_goes_to_the_secondary() {
    let (rt, units) = runtime();
    join(&units, 7, 0x1);
    log(&rt);
    join(&units, 8, 0x1);
    assert_eq!(log(&rt), r#"String("")"#);
    assert_eq!(units.groups().primary.as_ref().unwrap().id, 7);
    // The secondary leaves silently.
    units.apply(&AnyMessage::GroupLeft(GroupLeft { group_id: 8, reason: 3 }));
    assert_eq!(log(&rt), r#"String("")"#);
    assert!(units.groups().secondary.is_none());
    assert_eq!(eval(&rt, "return GroupLib.InGroup()"), "Boolean(true)");
}

#[test]
fn members_come_and_go() {
    let (rt, units) = runtime();
    join(&units, 7, 0x1);
    log(&rt);
    let add = |id, name, faction| {
        units.apply(&AnyMessage::GroupMemberAdded(GroupMemberAdded {
            group_id: 7,
            member: member(id, name, faction),
            ..Default::default()
        }));
    };
    add(3, "Cat", 167);
    assert_eq!(log(&rt), r#"String("Group_Add:Cat")"#);
    assert_eq!(units.groups().primary.as_ref().unwrap().flags, 0x1 | 0x100, "cross-faction");
    // A duplicate is not added but still announced.
    add(3, "Cat", 167);
    assert_eq!(log(&rt), r#"String("Group_Add:Cat")"#);
    assert_eq!(eval(&rt, "return GroupLib.GetMemberCount()"), "Integer(3)");
    units.apply(&AnyMessage::GroupMemberRemoved(GroupMemberRemoved {
        group_id: 7,
        member: who(3),
        reason: 1,
        ..Default::default()
    }));
    assert_eq!(log(&rt), r#"String("Group_Remove:Cat:1")"#);
    assert_eq!(eval(&rt, "return GroupLib.GetMemberCount()"), "Integer(2)");
    // Messages for another group are ignored.
    units.apply(&AnyMessage::GroupMemberRemoved(GroupMemberRemoved { group_id: 99, member: who(2), ..Default::default() }));
    assert_eq!(log(&rt), r#"String("")"#);
}

#[test]
fn full_group_takes_no_more() {
    let (rt, units) = runtime();
    join(&units, 7, 0x1);
    units.apply(&AnyMessage::GroupMaxSizeChanged(GroupMaxSizeChanged { group_id: 7, max_size: 2, ..Default::default() }));
    units.apply(&AnyMessage::GroupMemberAdded(GroupMemberAdded { group_id: 7, member: member(3, "Cat", 166), ..Default::default() }));
    assert_eq!(eval(&rt, "return GroupLib.GetMemberCount(), GroupLib.GetGroupMaxSize()"), "Integer(2) Integer(2)");
}

#[test]
fn leader_flags_and_difficulty() {
    let (rt, units) = runtime();
    join(&units, 7, 0x1);
    log(&rt);
    units.apply(&AnyMessage::GroupLeaderChanged(GroupLeaderChanged { group_id: 7, leader: who(1), ..Default::default() }));
    assert_eq!(log(&rt), r#"String("Group_MemberPromoted:Me:true")"#);
    assert_eq!(eval(&rt, "return GroupLib.AmILeader()"), "Boolean(true)");
    units.apply(&AnyMessage::GroupFlagsChanged(GroupFlagsChanged { group_id: 7, flags: 0x3, ..Default::default() }));
    assert_eq!(log(&rt), r#"String("Group_FlagsChanged")"#);
    assert_eq!(eval(&rt, "return GroupLib.InRaid()"), "Boolean(true)");
    units.apply(&AnyMessage::GroupInstanceDifficultyChanged(GroupInstanceDifficultyChanged {
        group_id: 7,
        difficulty: 1,
        ..Default::default()
    }));
    assert_eq!(eval(&rt, "return GroupLib.GetInstanceDifficulty()"), "Integer(1)");
}

const LOOT: &str = "local r = GroupLib.GetLootRules() \
     return r.eNormalRule, r.eThresholdRule, r.eThresholdQuality, r.eHarvestRule";

#[test]
fn loot_rules_default_then_follow_the_primary() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, LOOT), "Integer(1) Integer(2) Integer(3) Integer(0)");
    join(&units, 7, 0x1);
    log(&rt);
    let change = |id| {
        AnyMessage::GroupLootRulesChanged(GroupLootRulesChanged {
            group_id: id,
            loot_rule: 4,
            threshold_rule: 5,
            threshold_quality: 6,
            harvest_rule: 2,
            ..Default::default()
        })
    };
    assert!(units.apply(&change(7)));
    assert_eq!(log(&rt), r#"String("Group_LootRulesChanged")"#);
    assert_eq!(eval(&rt, LOOT), "Integer(4) Integer(5) Integer(6) Integer(2)");
    // Another group's id changes nothing and fires nothing.
    assert!(units.apply(&change(8)));
    assert_eq!(log(&rt), r#"String("")"#);
}

#[test]
fn ready_check_runs_its_cooldown() {
    let (rt, units) = runtime();
    let start = |id| {
        AnyMessage::GroupReadyCheckStarted(GroupReadyCheckStarted {
            group_id: id,
            initiator: who(2),
            message: WString::from("ready?"),
        })
    };
    // Without a primary group nothing starts.
    assert!(units.apply(&start(7)));
    assert_eq!(eval(&rt, "return GroupLib.IsReadyCheckOnCooldown()"), "Boolean(false)");
    join(&units, 7, 0x1);
    log(&rt);
    units.set_clock(1000);
    assert!(units.apply(&start(7)));
    // Bob (character 2) sorts after Me (1): index 2.
    assert_eq!(log(&rt), r#"String("Group_ReadyCheck:2:ready?")"#);
    assert_eq!(eval(&rt, "return GroupLib.IsReadyCheckOnCooldown()"), "Boolean(true)");
    // No GameFormula row 1128: the 60 s fallback.
    units.set_clock(60_999);
    assert_eq!(eval(&rt, "return GroupLib.IsReadyCheckOnCooldown()"), "Boolean(true)");
    units.set_clock(61_000);
    assert_eq!(eval(&rt, "return GroupLib.IsReadyCheckOnCooldown()"), "Boolean(false)");
    assert_eq!(log(&rt), r#"String("Group_ReadyCheckCooldownExpired")"#);
}

#[test]
fn group_member_puts_the_player_first() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return GroupLib.GetGroupMember(1)"), "Nil");
    join(&units, 7, 0x1);
    // 0x0427's self identity (Me) is index 1 (`group + 0x68`); Bob, the leader, is 2.
    let row = "local m = GroupLib.GetGroupMember(%d) return m.strCharacterName, m.nMemberIdx, m.bIsLeader, m.bIsOnline, m.bDisconnected";
    assert_eq!(eval(&rt, &row.replace("%d", "1")), r#"String("Me") Integer(1) Boolean(false) Boolean(true) Boolean(false)"#);
    assert_eq!(eval(&rt, &row.replace("%d", "2")), r#"String("Bob") Integer(2) Boolean(true) Boolean(true) Boolean(false)"#);
    assert_eq!(eval(&rt, "return GroupLib.GetGroupMember(3), GroupLib.GetGroupMember(0)"), "Nil Nil");
}

fn marker(rt: &LuaRuntime, unit: u32) -> String {
    rt.lua().globals().set("U", LuaUnit(unit)).unwrap();
    eval(rt, "return U:GetTargetMarker()")
}

// FUN_1406014b0 / FUN_140607310 and Unit:GetTargetMarker (FUN_1406616c0).
#[test]
fn target_marks() {
    let (rt, units) = runtime();
    for id in [0x10, 0x11] {
        units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: id, ..Default::default() }));
    }
    assert_eq!(marker(&rt, 0x10), "Nil");
    // 0x0427's marks go on the primary.
    let group = GroupInfo {
        group_id: 7,
        max_size: 5,
        members: vec![member(1, "Me", 166)],
        leader: who(1),
        marks: vec![GroupMark { marker_id: 3, unit_id: 0x10 }],
        ..Default::default()
    };
    units.apply(&AnyMessage::GroupJoined(GroupJoined { self_identity: who(1), group }));
    assert_eq!(log(&rt), r#"String("Group_SetMark:3:16 Group_Join")"#);
    assert_eq!(marker(&rt, 0x10), "Integer(3)");
    // Marker 3 moves to 0x11; marker 9 has no TargetMarker row; another group's mark is ignored.
    let set = |group_id, marker_id, unit_id| {
        units.apply(&AnyMessage::GroupTargetMarkerSet(GroupTargetMarkerSet { group_id, marker_id, unit_id }));
    };
    set(7, 3, 0x11);
    set(7, 9, 0x10);
    set(8, 1, 0x10);
    assert_eq!(log(&rt), r#"String("Group_SetMark:3:17")"#);
    assert_eq!(marker(&rt, 0x10), "Nil");
    assert_eq!(marker(&rt, 0x11), "Integer(3)");
    // Clearing fires with unit 0; an unknown unit is marked without the event.
    set(7, 3, 0);
    set(7, 1, 0x99);
    assert_eq!(log(&rt), r#"String("Group_SetMark:3:0")"#);
    assert_eq!(marker(&rt, 0x11), "Nil");
}

#[test]
fn unit_for_group_member_finds_the_members_unit() {
    use openstar_lua::openstar_wire::{RegisterUnitKind20, RegisterUnitKindBody};
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return GroupLib.GetUnitForGroupMember(1)"), "Nil");
    join(&units, 7, 0x1);
    // Bob (character 2) has a unit; Me (1) does not.
    let name = WString::from("Bob");
    let body = RegisterUnitKind20 { unknown_10: 1, character_key_08: 2, name_18: name, ..Default::default() };
    let kind_body_08 = RegisterUnitKindBody::PlayerCandidate(body);
    let m = RegisterWorldUnit { unit_id: 0x20, kind_body_08, ..Default::default() };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
    // Me is index 1 and has no unit; Bob is 2.
    assert_eq!(eval(&rt, "return GroupLib.GetUnitForGroupMember(2):GetName()"), r#"String("Bob")"#);
    assert_eq!(eval(&rt, "return GroupLib.GetUnitForGroupMember(1), GroupLib.GetUnitForGroupMember(3)"), "Nil Nil");
    assert_eq!(eval(&rt, "return GroupLib.GetUnitForGroupMember(0)"), "Nil");
}

#[test]
fn set_loot_rules_asks_for_the_primary_group() {
    use openstar_lua::openstar_wire::GroupSetLootRules;
    use openstar_lua::ClientRequest;
    let (rt, units) = runtime();
    eval(&rt, "GroupLib.SetLootRules(1, 2, 3, 0)");
    assert!(units.drain_requests().is_empty());
    join(&units, 7, 0x1);
    // Numbers, numeric strings, then anything else as 0; each kept to its field's bits.
    eval(&rt, "GroupLib.SetLootRules(2.9, '3', 12, {})");
    let rules = |loot_rule, threshold_rule, threshold_quality, harvest_rule| {
        let m = GroupSetLootRules { group_id: 7, loot_rule, threshold_rule, threshold_quality, harvest_rule };
        ClientRequest::GroupSetLootRules(m)
    };
    assert_eq!(units.drain_requests(), [rules(2, 3, 12, 0)]);
    eval(&rt, "GroupLib.SetLootRules(9, 1, 17, 5)");
    assert_eq!(units.drain_requests(), [rules(1, 1, 1, 1)]);
}

#[test]
fn invite_sends_the_name_and_realm() {
    use openstar_lua::openstar_wire::GroupInvite;
    use openstar_lua::ClientRequest;
    let (rt, units) = runtime();
    // No group needed; an empty or missing name sends nothing.
    eval(&rt, "GroupLib.Invite('') GroupLib.Invite() GroupLib.Invite(nil, 'Realm')");
    assert!(units.drain_requests().is_empty());
    eval(&rt, "GroupLib.Invite('Bob') GroupLib.Invite('Ann', 'Elsewhere')");
    let invite = |name: &str, realm: &str| {
        ClientRequest::GroupInvite(GroupInvite { name: WString::from(name), realm: WString::from(realm) })
    };
    assert_eq!(units.drain_requests(), [invite("Bob", ""), invite("Ann", "Elsewhere")]);
}

// GroupLib.Kick (FUN_140742b40 -> FUN_140601ad0) and Promote (FUN_140742bd0 -> FUN_140601b80), by GetGroupMember's
// order: Me (the player) is 1, Bob 2.
#[test]
fn kick_and_promote_name_the_member_at_the_index() {
    use openstar_lua::openstar_wire::{GroupKick, GroupPromote};
    use openstar_lua::ClientRequest;
    let (rt, units) = runtime();
    eval(&rt, "GroupLib.Kick(1) GroupLib.Promote(1)");
    assert!(units.drain_requests().is_empty());
    join(&units, 7, 0x1);
    // Index 0, past the end, and kicking the player send nothing.
    eval(&rt, "GroupLib.Kick(0) GroupLib.Kick(3) GroupLib.Kick(1) GroupLib.Promote(0) GroupLib.Promote(3)");
    assert!(units.drain_requests().is_empty());
    eval(&rt, "GroupLib.Kick('2') GroupLib.Promote(1) GroupLib.Promote(2.5)");
    assert_eq!(
        units.drain_requests(),
        [
            ClientRequest::GroupKick(GroupKick { group_id: 7, target: who(2) }),
            ClientRequest::GroupPromote(GroupPromote { group_id: 7, target: who(1) }),
            ClientRequest::GroupPromote(GroupPromote { group_id: 7, target: who(2) }),
        ]
    );
}

// GroupLib.LeaveGroup (FUN_140743070).
#[test]
fn leave_group_leaves_the_primary() {
    use openstar_lua::openstar_wire::GroupLeave;
    use openstar_lua::ClientRequest;
    let (rt, units) = runtime();
    eval(&rt, "GroupLib.LeaveGroup()");
    assert!(units.drain_requests().is_empty());
    join(&units, 7, 0x1);
    eval(&rt, "GroupLib.LeaveGroup()");
    assert_eq!(units.drain_requests(), [ClientRequest::GroupLeave(GroupLeave { group_id: 7, disband: false })]);
}

// GroupLib.SetRoleDPS / SetRoleHealer / SetRoleTank (FUN_140601d20 with 0x80 / 0x40 / 0x20).
#[test]
fn set_role_sends_the_new_flags_and_the_changed_bits() {
    use openstar_lua::openstar_wire::GroupSetMemberFlags;
    use openstar_lua::ClientRequest;
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return GroupLib.SetRoleTank(1, true)"), "Boolean(false)");
    // Me (1) is a DPS that can invite (0x80 | 0x2); Bob (2) leads with no flags.
    let mut me = member(1, "Me", 166);
    me.flags = 0x82;
    let members = vec![member(2, "Bob", 166), me];
    let group = GroupInfo { group_id: 7, max_size: 5, members, leader: who(2), ..Default::default() };
    units.apply(&AnyMessage::GroupJoined(GroupJoined { self_identity: who(1), group }));
    let flags = |target, flags, changed| {
        ClientRequest::GroupSetMemberFlags(GroupSetMemberFlags { group_id: 7, target: who(target), flags, changed })
    };
    // Index 0 and past the end fail.
    let none = "return GroupLib.SetRoleTank(0, true), GroupLib.SetRoleTank(3, true)";
    assert_eq!(eval(&rt, none), "Boolean(false) Boolean(false)");
    assert!(units.drain_requests().is_empty());
    // A bit already as asked is still sent, with no changed bits.
    let same = "return GroupLib.SetRoleDPS(1, true), GroupLib.SetRoleHealer(2, false), GroupLib.SetRoleHealer(2)";
    assert_eq!(eval(&rt, same), "Boolean(true) Boolean(true) Boolean(true)");
    assert_eq!(units.drain_requests(), [flags(1, 0x82, 0), flags(2, 0, 0), flags(2, 0, 0)]);
    // Anything but nil and false turns the bit on.
    let sent = "return GroupLib.SetRoleTank(2, 0), GroupLib.SetRoleDPS(1, false), GroupLib.SetRoleHealer(1, 'yes')";
    assert_eq!(eval(&rt, sent), "Boolean(true) Boolean(true) Boolean(true)");
    assert_eq!(units.drain_requests(), [flags(2, 0x20, 0x20), flags(1, 0x02, 0x80), flags(1, 0xc2, 0x40)]);
}

// GroupLib.AcceptMentoring (FUN_140742f20 -> FUN_1406050e0) and CancelMentoring (FUN_140742fa0 -> FUN_140605210).
#[test]
fn mentoring_requests_need_the_players_group() {
    use openstar_lua::openstar_wire::{
        GroupAcceptMentoring, GroupCancelMentoring, ItemCharacterIdentity, RegisterUnitKind20, RegisterUnitKindBody,
    };
    use openstar_lua::ClientRequest;
    let (rt, units) = runtime();
    // Units for Bob (character 2, 0x20) and Me (1, 0x21), and a creature (0x22).
    for (unit_id, character) in [(0x20, 2), (0x21, 1)] {
        let body = RegisterUnitKind20 { unknown_10: 1, character_key_08: character, ..Default::default() };
        let kind_body_08 = RegisterUnitKindBody::PlayerCandidate(body);
        units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id, kind_body_08, ..Default::default() }));
    }
    units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: 0x22, ..Default::default() }));
    let accept = |unit: u32| {
        rt.lua().globals().set("U", LuaUnit(unit)).unwrap();
        eval(&rt, "GroupLib.AcceptMentoring(U)");
    };
    accept(0x20);
    eval(&rt, "GroupLib.CancelMentoring()");
    assert!(units.drain_requests().is_empty());
    join(&units, 7, 0x1);
    // The player, a unit with no character, an unknown unit and a non-unit send nothing.
    accept(0x21);
    accept(0x22);
    accept(0x99);
    eval(&rt, "GroupLib.AcceptMentoring(nil) GroupLib.AcceptMentoring(2)");
    assert!(units.drain_requests().is_empty());
    accept(0x20);
    eval(&rt, "GroupLib.CancelMentoring()");
    let target = ItemCharacterIdentity { realm_id: 1, character_id: 2 };
    assert_eq!(
        units.drain_requests(),
        [
            ClientRequest::GroupAcceptMentoring(GroupAcceptMentoring { group_id: 7, target }),
            ClientRequest::GroupCancelMentoring(GroupCancelMentoring { group_id: 7 }),
        ]
    );
}

// ---- The invite, join requests and the remaining GroupLib natives.

use std::collections::HashMap;

use openstar_lua::map_zone::MapZones;
use openstar_lua::openstar_wire::{
    GroupGotoInstance, GroupInviteResponse, GroupInviteResult, GroupInvited, GroupJoinRequest, GroupJoinRequested,
    GroupLeave, GroupMemberLocation, GroupMemberPlace, GroupMemberPrimeLevels, GroupMemberStats,
    GroupMentorAreaDialogClosed, GroupPrimeLevel, GroupReadyCheckStart, GroupRequestResponse, GroupRequestResult,
    GroupSetFlags, GroupSetInstanceDifficulty, GroupSetMemberFlags, GroupSetMemberOrder, GroupSwapMemberOrder,
    ItemCharacterIdentity, PlayerPhaseMasks,
};
use openstar_lua::player_info::ClassNames;
use openstar_lua::{ClientRequest, GameInfo, GameLib};

const EVENTS: &str = "'Group_Invited', 'Group_Invite_Result', 'Group_AcceptInvite', 'Group_DeclineInvite', \
     'HideInstanceGameModeDialog', 'Group_JoinRequest', 'Group_Referral', 'Group_Request_Result', 'Group_Operation_Result'";

/// A runtime whose world 870 is open world (`World.tbl` type 0), 1000 a dungeon (type 2, which the group instance
/// check refuses) and 2000 a type-3 instance; class 1 has the texts 10 / 11.
fn full_runtime() -> (LuaRuntime, Rc<Units>, Rc<GameInfo>) {
    let zones = MapZones::new(vec![], HashMap::new(), HashMap::from([(870, 0), (1000, 2), (2000, 3)]));
    let texts = HashMap::from([(10, "Warrior".to_string()), (11, "Warrioress".to_string())]);
    let units = Units::new(Formulas::from_rows([]))
        .with_map_zones(zones)
        .with_ui_texts(texts)
        .with_class_names(HashMap::from([(1, ClassNames { name: 10, female: 11 })]));
    let units = Rc::new(units);
    let info = Rc::new(GameInfo::default());
    info.world_id.set(870);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::clone(&info))).unwrap();
    rt.register(GroupLib).unwrap();
    let code = format!(
        "require 'GroupLib' Log = {{}} Obj = {{}} \
         for _, e in ipairs({{{EVENTS}}}) do \
           Obj['On' .. e] = function(self, ...) local a = {{e}} for i = 1, select('#', ...) do \
             a[#a + 1] = tostring(select(i, ...)) end Log[#Log + 1] = table.concat(a, ':') end \
           Apollo.RegisterEventHandler(e, 'On' .. e, Obj) end"
    );
    rt.eval("t", &code).unwrap();
    (rt, units, info)
}

fn info(name: &str, class_id: u16, name_variant: u8, level: u8) -> GroupMemberInfo {
    let name = WString::from(name);
    GroupMemberInfo { name, faction_id: 166, race_id: 3, class_id, name_variant, level, path: 2, ..Default::default() }
}

fn invited(group_id: u64) -> AnyMessage {
    AnyMessage::GroupInvited(GroupInvited {
        group_id,
        leader_index: 1,
        inviter_index: 2,
        members: vec![info("Ann", 1, 0, 10), info("Bea", 1, 1, 12), info("Cid", 9, 0, 14)],
    })
}

const INVITE: &str = "local t = GroupLib.GetInvite() if not t then return nil end local s = {} \
     for i, r in ipairs(t) do s[i] = table.concat({r.strCharacterName, r.nLevel, tostring(r.bIsLeader), \
     r.strClassName, r.nFactionId, r.eRaceId, r.eClassId, r.ePathType}, ',') end return table.concat(s, ' ')";

// 0x041F (FUN_1406021e0), GetInvite (FUN_140606150), AcceptInvite / DeclineInvite (FUN_1406019a0 / FUN_140601a50).
#[test]
fn invite_is_listed_leader_first_and_answered_once() {
    let (rt, units, _) = full_runtime();
    assert_eq!(eval(&rt, "return GroupLib.GetInvite()"), "Nil");
    eval(&rt, "GroupLib.AcceptInvite() GroupLib.DeclineInvite()");
    assert!(units.drain_requests().is_empty());
    assert!(units.apply(&invited(5)));
    assert_eq!(log(&rt), r#"String("Group_Invited:Cid")"#);
    // The leader's row (1) first, with the female class text for variant 1; class 9 has no Class.tbl row.
    assert_eq!(
        eval(&rt, INVITE),
        r#"String("Bea,12,true,Warrioress,166,3,1,2 Ann,10,false,Warrior,166,3,1,2 Cid,14,false,,166,3,9,2")"#
    );
    // Numbers below 3 set role bits; the others are skipped. Nothing is returned.
    assert_eq!(eval(&rt, "return GroupLib.AcceptInvite({0, 2, 5, 'x', -1})"), "");
    assert_eq!(log(&rt), r#"String("HideInstanceGameModeDialog Group_AcceptInvite")"#);
    let response = |accept, roles| ClientRequest::GroupInviteResponse(GroupInviteResponse { group_id: 5, accept, roles });
    assert_eq!(units.drain_requests(), [response(true, 0b101)]);
    // The invite is forgotten.
    assert_eq!(eval(&rt, "GroupLib.AcceptInvite() return GroupLib.GetInvite()"), "Nil");
    assert!(units.drain_requests().is_empty());
    units.apply(&invited(5));
    log(&rt);
    eval(&rt, "GroupLib.DeclineInvite()");
    assert_eq!(log(&rt), r#"String("Group_DeclineInvite")"#);
    assert_eq!(units.drain_requests(), [response(false, 0)]);
    // A group id of 0 is no invite.
    units.apply(&invited(0));
    assert_eq!(eval(&rt, "return GroupLib.GetInvite()"), "Nil");
}

// 0x041D (FUN_140602180) and 0x0427 drop the invite.
#[test]
fn expired_invite_and_joining_drop_the_invite() {
    let (rt, units, _) = full_runtime();
    units.apply(&invited(5));
    let result = |result| {
        AnyMessage::GroupInviteResult(GroupInviteResult { group_id: 5, name: WString::from("Cid"), result })
    };
    units.apply(&result(1));
    assert_ne!(eval(&rt, "return GroupLib.GetInvite()"), "Nil");
    units.apply(&result(10));
    assert_eq!(eval(&rt, "return GroupLib.GetInvite()"), "Nil");
    assert_eq!(log(&rt), r#"String("Group_Invited:Cid Group_Invite_Result:Cid:1 Group_Invite_Result:Cid:10")"#);
    units.apply(&invited(5));
    join(&units, 7, 0x1);
    assert_eq!(eval(&rt, "return GroupLib.GetInvite()"), "Nil");
}

// 0x0424 (inline 0x1403f051e), 0x0456 (FUN_140602240), AcceptRequest / DenyRequest (0x140742e10 / 0x140742ea0).
#[test]
fn join_requests_are_answered_once() {
    let (rt, units, _) = full_runtime();
    assert_eq!(eval(&rt, "return GroupLib.AcceptRequest(), GroupLib.DenyRequest()"), "Boolean(false) Boolean(false)");
    let requested = AnyMessage::GroupJoinRequested(GroupJoinRequested {
        group_id: 7,
        requester: GroupMember { identity: who(4), info: info("Dan", 1, 0, 9), ..Default::default() },
    });
    units.apply(&requested);
    assert_eq!(log(&rt), r#"String("Group_JoinRequest:Dan")"#);
    assert_eq!(eval(&rt, "return GroupLib.AcceptRequest(), GroupLib.AcceptRequest()"), "Boolean(true) Boolean(false)");
    units.apply(&requested);
    assert_eq!(eval(&rt, "return GroupLib.DenyRequest()"), "Boolean(true)");
    let answer = |accept| {
        let m = GroupRequestResponse { group_id: 7, accept, name: WString::from("Dan"), is_join_request: true };
        ClientRequest::GroupRequestResponse(m)
    };
    assert_eq!(units.drain_requests(), [answer(true), answer(false)]);
    // Result 10 drops the request.
    units.apply(&requested);
    let result = GroupRequestResult { group_id: 7, name: WString::from("Dan"), result: 10, is_join: true };
    units.apply(&AnyMessage::GroupRequestResult(result));
    assert_eq!(log(&rt), r#"String("Group_JoinRequest:Dan Group_JoinRequest:Dan Group_Request_Result:Dan:10:true")"#);
    assert_eq!(eval(&rt, "return GroupLib.DenyRequest()"), "Boolean(false)");
}

// 0x044F (FUN_1406022c0): the referral is stored like a join request with is_join_request false, and the event
// names the referrer by FUN_140605420's 0-based index (the player first), -1 when not in the primary group.
#[test]
fn referrals_name_the_referrer_and_are_answered_as_referrals() {
    use openstar_lua::openstar_wire::GroupReferral;
    let (rt, units, _) = full_runtime();
    let referral = |id| {
        let referrer = ItemCharacterIdentity { realm_id: 1, character_id: id };
        AnyMessage::GroupReferral(GroupReferral { group_id: 7, referrer, name: WString::from("Eve") })
    };
    units.apply(&referral(2));
    let group = GroupInfo {
        group_id: 7,
        max_size: 5,
        members: vec![member(2, "Bob", 166), member(3, "Cat", 166), member(4, "Dan", 166)],
        leader: who(2),
        ..Default::default()
    };
    units.apply(&AnyMessage::GroupJoined(GroupJoined { self_identity: who(3), group }));
    units.apply(&referral(2));
    units.apply(&referral(3));
    units.apply(&referral(4));
    assert_eq!(
        log(&rt),
        r#"String("Group_Referral:-1:Eve Group_Referral:1:Eve Group_Referral:0:Eve Group_Referral:2:Eve")"#
    );
    assert_eq!(eval(&rt, "return GroupLib.AcceptRequest(), GroupLib.AcceptRequest()"), "Boolean(true) Boolean(false)");
    let m = GroupRequestResponse { group_id: 7, accept: true, name: WString::from("Eve"), is_join_request: false };
    assert_eq!(units.drain_requests(), [ClientRequest::GroupRequestResponse(m)]);
}

// DisbandGroup (0x140742af0) and Join (0x1407427b0).
#[test]
fn disband_and_join() {
    let (rt, units, _) = full_runtime();
    eval(&rt, "GroupLib.DisbandGroup() GroupLib.Join('') GroupLib.Join()");
    assert!(units.drain_requests().is_empty());
    join(&units, 7, 0x1);
    eval(&rt, "GroupLib.DisbandGroup() GroupLib.Join('Bob') GroupLib.Join('Ann', 'Elsewhere') GroupLib.Join(12, {})");
    let join = |name: &str, realm: &str| {
        ClientRequest::GroupJoinRequest(GroupJoinRequest { name: WString::from(name), realm: WString::from(realm) })
    };
    assert_eq!(
        units.drain_requests(),
        [
            ClientRequest::GroupLeave(GroupLeave { group_id: 7, disband: true }),
            join("Bob", ""),
            join("Ann", "Elsewhere"),
            join("12", ""),
        ]
    );
}

// The FUN_140601d20 wrappers (0x1407430c0 .. 0x140743b20) and SetReady (0x1407432c0).
#[test]
fn member_flag_setters_and_ready() {
    let (rt, units, _) = full_runtime();
    let none = "return GroupLib.SetReady(true), GroupLib.SetKickPermission(1, true)";
    assert_eq!(eval(&rt, none), "Boolean(false) Boolean(false)");
    let mut me = member(1, "Me", 166);
    me.flags = 0x2;
    let members = vec![member(2, "Bob", 166), me];
    let group = GroupInfo { group_id: 7, max_size: 5, members, leader: who(2), ..Default::default() };
    units.apply(&AnyMessage::GroupJoined(GroupJoined { self_identity: who(1), group }));
    let calls = "return GroupLib.SetKickPermission(2, true), GroupLib.SetInvitePermission(1, false), \
                 GroupLib.SetRaidAssistant(2, 1), GroupLib.SetMainTank(2, true), GroupLib.SetMainAssist(2, true), \
                 GroupLib.SetRoleLocked(2, true), GroupLib.SetCanMark(2, true), GroupLib.SetInvitePermission(1, true)";
    // The last asks for a bit the player already has: still sent, with no changed bits.
    assert_eq!(eval(&rt, calls), ["Boolean(true)"; 8].join(" "));
    let flags = |target, flags, changed| {
        ClientRequest::GroupSetMemberFlags(GroupSetMemberFlags { group_id: 7, target: who(target), flags, changed })
    };
    let expected: Vec<_> = [0x4, 0x400, 0x100, 0x200, 0x1000, 0x2000].iter().map(|&m| flags(2, m, m)).collect();
    let sent = units.drain_requests();
    assert_eq!(sent[0], expected[0]);
    assert_eq!(sent[1], flags(1, 0x0, 0x2));
    assert_eq!(sent[2..7], expected[1..]);
    assert_eq!(sent[7..], [flags(1, 0x2, 0)]);
    // SetReady always sends for the player's own row, with bHasSetReady.
    assert_eq!(eval(&rt, "return GroupLib.SetReady(true), GroupLib.SetReady(false)"), "Boolean(true) Boolean(true)");
    assert_eq!(units.drain_requests(), [flags(1, 0x4802, 0x4800), flags(1, 0x4002, 0x4000)]);
}

// ReadyCheck (0x140743c20 -> FUN_140602020).
#[test]
fn ready_check_needs_a_group_valid_text_and_no_cooldown() {
    let (rt, units, _) = full_runtime();
    assert_eq!(eval(&rt, "return GroupLib.ReadyCheck('go')"), "Boolean(false)");
    join(&units, 7, 0x1);
    assert_eq!(eval(&rt, "return GroupLib.ReadyCheck(' go'), GroupLib.ReadyCheck('go')"), "Boolean(false) Boolean(true)");
    let start = GroupReadyCheckStart { group_id: 7, message: WString::from("go") };
    assert_eq!(units.drain_requests(), [ClientRequest::GroupReadyCheckStart(start)]);
    let started = GroupReadyCheckStarted { group_id: 7, initiator: who(1), message: WString::from("go") };
    units.apply(&AnyMessage::GroupReadyCheckStarted(started));
    assert_eq!(eval(&rt, "return GroupLib.ReadyCheck('go')"), "Boolean(false)");
}

// ConvertToRaid (0x140743d70), the methods (FUN_140601c10 / FUN_140601c90, 0x140743df0 / 0x140743e80) and
// SetInstanceDifficulty (0x140743f30).
#[test]
fn group_flags_and_difficulty_requests() {
    let (rt, units, _) = full_runtime();
    assert_eq!(eval(&rt, "return GroupLib.GetJoinRequestMethod(), GroupLib.GetReferralMethod()"), "Integer(3) Integer(3)");
    eval(&rt, "GroupLib.ConvertToRaid() GroupLib.SetJoinRequestMethod(0) GroupLib.SetInstanceDifficulty(1)");
    assert!(units.drain_requests().is_empty());
    join(&units, 7, 0x1);
    assert_eq!(eval(&rt, "return GroupLib.GetJoinRequestMethod(), GroupLib.GetReferralMethod()"), "Integer(1) Integer(1)");
    // Neutral on a neutral group and an unknown method send nothing.
    eval(&rt, "GroupLib.ConvertToRaid() GroupLib.SetJoinRequestMethod(0) GroupLib.SetJoinRequestMethod(1) \
               GroupLib.SetJoinRequestMethod(5) GroupLib.SetReferralMethod(2)");
    let set = |flags| ClientRequest::GroupSetFlags(GroupSetFlags { group_id: 7, flags });
    assert_eq!(units.drain_requests(), [set(0x3), set(0x11), set(0x81)]);
    units.apply(&AnyMessage::GroupFlagsChanged(GroupFlagsChanged { group_id: 7, flags: 0x61, ..Default::default() }));
    assert_eq!(eval(&rt, "return GroupLib.GetJoinRequestMethod(), GroupLib.GetReferralMethod()"), "Integer(2) Integer(0)");
    eval(&rt, "GroupLib.SetJoinRequestMethod(0) GroupLib.SetReferralMethod(1)");
    assert_eq!(units.drain_requests(), [set(0x51), set(0x21)]);
    eval(&rt, "GroupLib.SetInstanceDifficulty('1') GroupLib.SetInstanceDifficulty(6) GroupLib.SetInstanceDifficulty({})");
    let difficulty =
        |difficulty| ClientRequest::GroupSetInstanceDifficulty(GroupSetInstanceDifficulty { group_id: 7, difficulty });
    assert_eq!(units.drain_requests(), [difficulty(1), difficulty(2), difficulty(0)]);
}

fn item_who(id: u64) -> ItemCharacterIdentity {
    ItemCharacterIdentity { realm_id: 1, character_id: id }
}

// SwapOrder (FUN_140601df0) and SetOrder (FUN_140601f00).
#[test]
fn order_requests_name_the_members() {
    let (rt, units, _) = full_runtime();
    assert_eq!(eval(&rt, "return GroupLib.SwapOrder(1, 2), GroupLib.SetOrder(1, 1)"), "Boolean(false) Boolean(false)");
    join(&units, 7, 0x1);
    let calls = "return GroupLib.SwapOrder(1, 2), GroupLib.SwapOrder(2, 2), GroupLib.SwapOrder(0, 2), \
                 GroupLib.SetOrder(2, 4), GroupLib.SetOrder(3, 1)";
    assert_eq!(eval(&rt, calls), "Boolean(true) Boolean(false) Boolean(false) Boolean(true) Boolean(false)");
    assert_eq!(
        units.drain_requests(),
        [
            ClientRequest::GroupSwapMemberOrder(GroupSwapMemberOrder {
                group_id: 7,
                first: item_who(1),
                second: item_who(2),
            }),
            ClientRequest::GroupSetMemberOrder(GroupSetMemberOrder { group_id: 7, target: item_who(2), order: 4 }),
        ]
    );
}

fn located(id: u64, name: &str, world_id: u16, instance: u32, in_group_instance: bool) -> GroupMember {
    let mut m = member(id, name, 166);
    m.info.location = GroupMemberLocation { realm_id: 1, world_id, unknown_80: 0, unknown_88: instance };
    m.info.in_group_instance = in_group_instance;
    m
}

/// Joins group 7 as Me (1) with Bob (2) and Cat (3).
fn join_located(units: &Units, members: Vec<GroupMember>) {
    let group = GroupInfo { group_id: 7, max_size: 5, members, leader: who(1), ..Default::default() };
    units.apply(&AnyMessage::GroupJoined(GroupJoined { self_identity: who(1), group }));
}

// CanGotoGroupInstance / GotoGroupInstance (FUN_140601fb0, 0x140744610), IsMemberInGroupInstance (0x140744680),
// InInstanceWithMember (0x140744720) and 0x0467.
#[test]
fn group_instance_checks_follow_the_locations() {
    let (rt, units, _) = full_runtime();
    let go = "return GroupLib.CanGotoGroupInstance(), GroupLib.IsMemberInGroupInstance(1)";
    assert_eq!(eval(&rt, go), "Boolean(false) Boolean(false)");
    let members = vec![located(1, "Me", 2000, 0, false), located(2, "Bob", 2000, 0, true), located(3, "Cat", 1000, 9, true)];
    join_located(&units, members);
    let ask = "return GroupLib.CanGotoGroupInstance(), GroupLib.IsMemberInGroupInstance(1), \
               GroupLib.IsMemberInGroupInstance(2), GroupLib.IsMemberInGroupInstance(4), \
               GroupLib.InInstanceWithMember(1, 2), GroupLib.InInstanceWithMember(1, 3), \
               GroupLib.InInstanceWithMember(1, 4)";
    let all = "Boolean(true) Boolean(false) Boolean(true) Boolean(false) Integer(1) Integer(0) Boolean(false)";
    assert_eq!(eval(&rt, ask), all);
    eval(&rt, "GroupLib.GotoGroupInstance()");
    assert_eq!(units.drain_requests(), [ClientRequest::GroupGotoInstance(GroupGotoInstance { group_id: 7 })]);
    // The player moves into Cat's dungeon (type 2): no going to the group instance.
    let place = GroupMemberPlace {
        group_id: 7,
        member: who(1),
        location: GroupMemberLocation { realm_id: 1, world_id: 1000, unknown_80: 0, unknown_88: 9 },
        in_group_instance: false,
    };
    units.apply(&AnyMessage::GroupMemberPlace(place.clone()));
    let with_cat = "return GroupLib.CanGotoGroupInstance(), GroupLib.InInstanceWithMember(1, 3)";
    assert_eq!(eval(&rt, with_cat), "Boolean(false) Integer(1)");
    // In the group instance, or in a world without a row: no.
    units.apply(&AnyMessage::GroupMemberPlace(GroupMemberPlace { in_group_instance: true, ..place.clone() }));
    assert_eq!(eval(&rt, go), "Boolean(false) Boolean(true)");
    let unknown = GroupMemberLocation { world_id: 77, ..place.location.clone() };
    units.apply(&AnyMessage::GroupMemberPlace(GroupMemberPlace { location: unknown, ..place }));
    eval(&rt, "GroupLib.GotoGroupInstance()");
    assert!(units.drain_requests().is_empty());
}

// GetMemberVisibility (0x140744860) from 0x0466's phase masks and 0x0171's.
#[test]
fn member_visibility_compares_phase_masks() {
    let (rt, units, _) = full_runtime();
    let ask = "local v = GroupLib.GetMemberVisibility(2) if not v then return nil end return v.bCanISee, v.bCanSeeMe";
    assert_eq!(eval(&rt, ask), "Nil");
    join(&units, 7, 0x1);
    // The add path leaves the member's masks 0.
    assert_eq!(eval(&rt, ask), "Boolean(false) Boolean(false)");
    let stats =
        GroupMemberStats { group_id: 7, member: who(2), phases_occupied: 0x3, phases_visible: 0x4, ..Default::default() };
    units.apply(&AnyMessage::GroupMemberStats(stats));
    assert_eq!(eval(&rt, ask), "Boolean(true) Boolean(false)");
    units.apply(&AnyMessage::PlayerPhaseMasks(PlayerPhaseMasks { player_phase_mask: 0x4, visible_phase_mask: 0x8 }));
    assert_eq!(eval(&rt, ask), "Boolean(false) Boolean(true)");
    assert_eq!(eval(&rt, "return GroupLib.GetMemberVisibility(3), GroupLib.GetMemberVisibility(0)"), "Nil Nil");
}

// GetPrimeLevelAchieved (0x140744d00 -> FUN_14079ef50) and 0x0468.
#[test]
fn prime_level_achieved_is_the_lowest_members_best() {
    let (rt, units, _) = full_runtime();
    assert_eq!(eval(&rt, "return GroupLib.GetPrimeLevelAchieved(5)"), "Integer(0)");
    let mut me = member(1, "Me", 166);
    me.info.prime_levels = vec![GroupPrimeLevel { world_id: 5, level: 3 }];
    join_located(&units, vec![me, member(2, "Bob", 166)]);
    // Bob has no record for world 5: 1.
    let primes = "return GroupLib.GetPrimeLevelAchieved(5), GroupLib.GetPrimeLevelAchieved(6)";
    assert_eq!(eval(&rt, primes), "Integer(1) Integer(1)");
    let entries = vec![
        GroupPrimeLevel { world_id: 5, level: 4 },
        GroupPrimeLevel { world_id: 5, level: 2 },
        GroupPrimeLevel { world_id: 6, level: 9 },
    ];
    let m = GroupMemberPrimeLevels { group_id: 7, member: item_who(2), entries };
    units.apply(&AnyMessage::GroupMemberPrimeLevels(m));
    assert_eq!(eval(&rt, primes), "Integer(3) Integer(1)");
}

fn leveled(id: u64, name: &str, level: u8, mentee: u64) -> GroupMember {
    let mut m = member(id, name, 166);
    m.info.level = level;
    if mentee != 0 {
        m.info.mentor = who(mentee);
    }
    m
}

fn player_unit(units: &Units, unit_id: u32, character: u64, name: &str) {
    use openstar_lua::openstar_wire::{RegisterUnitKind20, RegisterUnitKindBody};
    let name_18 = WString::from(name);
    let body = RegisterUnitKind20 { unknown_10: 1, character_key_08: character, name_18, ..Default::default() };
    let kind_body_08 = RegisterUnitKindBody::PlayerCandidate(body);
    units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id, kind_body_08, ..Default::default() }));
}

// GetMentoringList (FUN_1406069b0), CloseMentoringDialog (0x140742fc0), CloseMentoringAOIDialog (FUN_1406052d0) and
// the instance check of AcceptMentoring (FUN_1406050e0).
#[test]
fn mentoring_list_and_dialogs() {
    let (rt, units, info) = full_runtime();
    assert_eq!(eval(&rt, "return GroupLib.GetMentoringList()"), "Nil");
    eval(&rt, "GroupLib.CloseMentoringDialog() GroupLib.CloseMentoringAOIDialog()");
    assert!(units.drain_requests().is_empty());
    assert_eq!(log(&rt), r#"String("")"#);
    // Me (20); Bob (10) has a unit; Cat (30) is above the player; Dan (5) mentors Eve; Eve (5) has no unit.
    let members = vec![leveled(1, "Me", 20, 0), leveled(2, "Bob", 10, 0), leveled(3, "Cat", 30, 0)];
    join_located(&units, [members, vec![leveled(4, "Dan", 5, 5), leveled(5, "Eve", 5, 0)]].concat());
    for (unit, character, name) in [(0x21, 1, "Me"), (0x22, 2, "Bob"), (0x23, 3, "Cat"), (0x24, 4, "Dan")] {
        player_unit(&units, unit, character, name);
    }
    let list = "local l = GroupLib.GetMentoringList() if not l then return nil end local s = {} \
                for i, e in ipairs(l) do s[i] = e.unitMentee:GetName() .. '=' .. e.tMemberInfo.strCharacterName .. '/' .. \
                e.tMemberInfo.nMemberIdx end return table.concat(s, ' ')";
    assert_eq!(eval(&rt, list), r#"String("Bob=Bob/2")"#);
    eval(&rt, "GroupLib.CloseMentoringDialog() GroupLib.CloseMentoringAOIDialog()");
    assert_eq!(log(&rt), r#"String("Group_Operation_Result:Me:29")"#);
    let closed = GroupMentorAreaDialogClosed { group_id: 7, self_identity: item_who(1) };
    assert_eq!(units.drain_requests(), [ClientRequest::GroupMentorAreaDialogClosed(closed)]);
    // In an instance (World.tbl type 3) the dialogs do nothing and mentoring is refused with result 23.
    info.world_id.set(2000);
    eval(&rt, "GroupLib.CloseMentoringDialog() GroupLib.CloseMentoringAOIDialog() GroupLib.CancelMentoring()");
    rt.lua().globals().set("U", LuaUnit(0x22)).unwrap();
    eval(&rt, "GroupLib.AcceptMentoring(U)");
    assert!(units.drain_requests().is_empty());
    assert_eq!(log(&rt), r#"String("Group_Operation_Result:Me:23 Group_Operation_Result:Me:23")"#);
    // With no one left to mentor, nil.
    let removed = GroupMemberRemoved { group_id: 7, member: who(2), ..Default::default() };
    units.apply(&AnyMessage::GroupMemberRemoved(removed));
    assert_eq!(eval(&rt, list), "Nil");
}
