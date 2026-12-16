//! The groups (0x0427, 0x042D, 0x0405, 0x0450, 0x0447, 0x0410, 0x0462, 0x0414, 0x042F, 0x044C) and the `GroupLib` getters.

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
fn group_member_puts_the_leader_first() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return GroupLib.GetGroupMember(1)"), "Nil");
    join(&units, 7, 0x1);
    // Members sort as Me (1), Bob (2); Bob leads, so he is index 1 and Me index 2.
    let row = "local m = GroupLib.GetGroupMember(%d) return m.strCharacterName, m.nMemberIdx, m.bIsLeader, m.bIsOnline, m.bDisconnected";
    assert_eq!(eval(&rt, &row.replace("%d", "1")), r#"String("Bob") Integer(1) Boolean(true) Boolean(true) Boolean(false)"#);
    assert_eq!(eval(&rt, &row.replace("%d", "2")), r#"String("Me") Integer(2) Boolean(false) Boolean(true) Boolean(false)"#);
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
    // The leader is index 1.
    assert_eq!(eval(&rt, "return GroupLib.GetUnitForGroupMember(1):GetName()"), r#"String("Bob")"#);
    assert_eq!(eval(&rt, "return GroupLib.GetUnitForGroupMember(2), GroupLib.GetUnitForGroupMember(3)"), "Nil Nil");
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
