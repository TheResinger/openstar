//! `MatchMakingLib.Queue` / `QueueAsGroup` (`FUN_14076c830`): the four queue requests (0x05F8 / 0x05F9 for random
//! entries, 0x05EF / 0x05F3 for maps and game types), their option masking by the per-`MatchType` capability table
//! (`DAT_140b51560`), the role requirement and its generic error 0x57, the group-leader and already-queued results and
//! the prime-level clamp.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::content_finder::{
    ContentFinderData, MatchWorldRow, MatchingGameMapRow, MatchingGameTypeRow, VeteranTierRow,
};
use openstar_lua::matching::{behavior_flags, option_mask, QUEUE_ROLE_ERROR};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, CharacterIdentity, GroupInfo, GroupJoined, GroupMember, GroupMemberInfo, MatchJoined, QueueForMatch,
    QueueJoined, QueuePartyForMatch, QueueRandomMatch, QueueRandomPartyMatch, QueueState,
};
use openstar_lua::{ClientRequest, LuaRuntime, MatchMakingLib, MatchingGameLib, UnitState, Units};

const PLAYER: u32 = 0x10;

fn game_type(id: u32, match_type: u32, team_size: u32) -> MatchingGameTypeRow {
    MatchingGameTypeRow {
        id,
        name: format!("Type{id}"),
        description: String::new(),
        match_type,
        flags: 1,
        team_size,
        min_level: 1,
        max_level: 50,
    }
}

fn map(id: u32, game_type_id: u32, world_id: u32) -> MatchingGameMapRow {
    MatchingGameMapRow { id, flags: 1, name: format!("Map{id}"), game_type_id, world_id, ..Default::default() }
}

/// Dungeons 70 / 71 (`MatchType` 1), Shiphands 80 / 81 (8), an Arena game type 3 (3), prime-level dungeons 90 / 91
/// (10) in worlds whose highest prime levels are 8 and 3, and a WorldStory 95 (9).
fn data() -> ContentFinderData {
    let types = [game_type(1, 1, 5), game_type(2, 8, 5), game_type(3, 3, 3), game_type(4, 10, 5), game_type(5, 9, 5)];
    let world = |max| MatchWorldRow { veteran_tier_scaling_type: 1, prime_level_max: max, ..Default::default() };
    ContentFinderData {
        maps: vec![
            map(70, 1, 1),
            map(71, 1, 1),
            map(80, 2, 1),
            map(81, 2, 1),
            map(90, 4, 2000),
            map(91, 4, 2001),
            map(95, 5, 1),
        ],
        types: types.into_iter().map(|t| (t.id, t)).collect(),
        worlds: [(2000, world(10)), (2001, world(3))].into_iter().collect(),
        veteran_tiers: (1..=8).map(|p| VeteranTierRow { prime_level: p, scaling_type: 1, menace: 0 }).collect(),
        ..Default::default()
    }
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let texts: HashMap<u32, String> = [(QUEUE_ROLE_ERROR.1, "Pick a role.".to_string())].into_iter().collect();
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_ui_texts(texts).with_content_finder(data()));
    units.insert(PLAYER, UnitState { level: 20, class_id: 1, character: Some((1, 1)), ..UnitState::default() });
    units.set_player(Some(PLAYER));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(MatchingGameLib).unwrap();
    rt.register(MatchMakingLib).unwrap();
    rt.eval(
        "t",
        "require 'MatchingGameLib' require 'MatchMakingLib' Log = {} \
         Obj = { Err = function(_, e, s) Log[#Log + 1] = e .. ':' .. s end } \
         Apollo.RegisterEventHandler('GenericError', 'Err', Obj) \
         function Entries(t, vet) return MatchMakingLib.GetMatchMakingEntries(t, vet, true) end",
    )
    .unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

fn log(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    eval(rt, "local s = table.concat(Log, ',') Log = {} return s")
}

fn who(id: u64) -> CharacterIdentity {
    CharacterIdentity { realm_id: 1, character_id: id }
}

/// A group of the player (1) and members 2..=`count` at level 20, led by `leader`. It is not an open-world group
/// (flag 0x1), so each one replaces the primary group (0x0427, spec/rules/group-finder.md §1.2).
fn join(units: &Units, count: u64, leader: u64) {
    let member = |id| GroupMember {
        identity: who(id),
        info: GroupMemberInfo { level: 20, ..Default::default() },
        ..Default::default()
    };
    let group = GroupInfo {
        group_id: 9,
        flags: 0,
        max_size: 5,
        members: (1..=count).map(member).collect(),
        leader: who(leader),
        ..Default::default()
    };
    units.apply(&AnyMessage::GroupJoined(GroupJoined { self_identity: who(1), group }));
}

#[test]
fn capability_table_is_the_binarys() {
    // `DAT_140b51560` (file offset 0xb50560): `option_mask` and `behavior_flags` per `MatchType`.
    let option: Vec<u32> = (0..16).map(option_mask).collect();
    let behavior: Vec<u32> = (0..16).map(behavior_flags).collect();
    assert_eq!(
        option,
        [0x005, 0x115, 0x115, 0x004, 0x066, 0x005, 0x004, 0x005, 0x185, 0x185, 0x184, 0x184, 0x184, 0x115, 0x115, 0x185]
    );
    assert_eq!(
        behavior,
        [0x030, 0x50b, 0x00b, 0x00c, 0x074, 0x030, 0x028, 0x030, 0x101, 0x001, 0x209, 0x001, 0x209, 0x00b, 0x10b, 0x101]
    );
    // The row before the table (`DAT_140b51550`) for 16 and past it.
    assert_eq!((option_mask(16), behavior_flags(16), behavior_flags(99)), (0, 0, 0));
}

#[test]
fn corrected_table_changes_transfer_and_replacements() {
    let (rt, units) = runtime();
    let current = |game_map_id: u32, match_type: u8| {
        let m =
            QueueState { update_code: 2, current_match_type: match_type, role_check_type: 16, ..Default::default() };
        units.apply(&AnyMessage::QueueState(m));
        units.apply(&AnyMessage::MatchJoined(MatchJoined { game_map_id: game_map_id.try_into().unwrap() }));
    };
    // A Shiphand (0x101) may transfer into its match but not look for replacements; a Dungeon (0x50b) may do both.
    let group = GroupInfo {
        group_id: 9,
        flags: 8,
        max_size: 5,
        members: (1..=3).map(|id| GroupMember { identity: who(id), ..Default::default() }).collect(),
        leader: who(1),
        ..Default::default()
    };
    units.apply(&AnyMessage::GroupJoined(GroupJoined { self_identity: who(1), group }));
    current(80, 8);
    assert_eq!(eval(&rt, "return MatchingGameLib.CanLookForReplacements()"), "Boolean(false)");
    eval(&rt, "MatchingGameLib.TransferIntoMatch()");
    assert_eq!(units.drain_requests().len(), 1);
    current(70, 1);
    assert_eq!(eval(&rt, "return MatchingGameLib.CanLookForReplacements()"), "Boolean(true)");
}

#[test]
fn no_entries_or_no_options_is_invalid_game() {
    let (rt, units) = runtime();
    for call in [
        "MatchMakingLib.Queue({}, {})",
        "MatchMakingLib.Queue(nil, {})",
        "MatchMakingLib.Queue({1, 'x'}, {})",
        "MatchMakingLib.Queue(Entries(1, false), nil)",
        "MatchMakingLib.QueueAsGroup(Entries(1, false), 3)",
    ] {
        assert_eq!(eval(&rt, &format!("return {call}")), "Integer(9)", "{call}");
    }
    assert!(units.drain_requests().is_empty());
}

#[test]
fn dungeon_needs_a_role_and_raises_generic_error_0x57() {
    let (rt, units) = runtime();
    // The random Dungeon entry, alone.
    assert_eq!(eval(&rt, "return MatchMakingLib.Queue({Entries(1, false)[1]}, {})"), "Integer(6)");
    assert_eq!(log(&rt), r#"String("87:Pick a role.")"#);
    assert!(units.drain_requests().is_empty());
    // A Shiphand needs none.
    assert_eq!(eval(&rt, "return MatchMakingLib.Queue({Entries(8, false)[1]}, {})"), "Integer(0)");
    assert_eq!(log(&rt), r#"String("")"#);
    assert_eq!(units.drain_requests().len(), 1);
}

#[test]
fn random_requests_mask_the_options_by_type() {
    let (rt, units) = runtime();
    // Dungeon: mercenary (0x20) and not finding others (0x80) are both outside 0x115.
    let opts = "{bAsMercenary = true, bFindOthers = false, arRoles = {0, 2, 3, 'x'}}";
    assert_eq!(eval(&rt, &format!("return MatchMakingLib.Queue({{Entries(1, false)[1]}}, {opts})")), "Integer(0)");
    // Shiphand: 0x40 (not a mercenary) is masked off by 0x185, 0x80 kept; `bVeteran` is replaced by the entry's.
    let opts = "{bFindOthers = false, bVeteran = true, arRoles = {1}}";
    assert_eq!(eval(&rt, &format!("return MatchMakingLib.Queue({{Entries(8, false)[1]}}, {opts})")), "Integer(0)");
    assert_eq!(
        units.drain_requests(),
        [
            ClientRequest::QueueRandomMatch(QueueRandomMatch { match_type: 1, options: 0, roles: 5 }),
            ClientRequest::QueueRandomMatch(QueueRandomMatch { match_type: 8, options: 0x80, roles: 2 }),
        ]
    );
    // As a group led by the player: 0x05F9.
    join(&units, 3, 1);
    let opts = "{bFindOthers = false}";
    let call = format!("return MatchMakingLib.QueueAsGroup({{Entries(8, false)[1]}}, {opts})");
    assert_eq!(eval(&rt, &call), "Integer(0)");
    assert_eq!(
        units.drain_requests(),
        [ClientRequest::QueueRandomPartyMatch(QueueRandomPartyMatch { match_type: 8, options: 0x80, roles: 0 })]
    );
}

#[test]
fn map_requests_collect_the_maps_and_mask_the_options() {
    let (rt, units) = runtime();
    // Dungeon maps 70 and 71 (the random entry left out), veteran kept by 0x115, 0x40 masked off.
    let call = "local e = Entries(1, false) \
                return MatchMakingLib.Queue({e[2], e[3], e[2]}, {bVeteran = true, arRoles = {0}})";
    assert_eq!(eval(&rt, call), "Integer(0)");
    assert_eq!(
        units.drain_requests(),
        [ClientRequest::QueueForMatch(QueueForMatch {
            match_type: 1,
            game_map_ids: vec![70, 71],
            unknown_14: 0,
            options: 0x100,
            roles: 1,
            unknown_last: 0,
        })]
    );
    // Two types in one call: one request per run, in `MatchType` order (WorldStory 9 after Dungeon 1).
    let call = "local d, w = Entries(1, false), Entries(9, false) \
                return MatchMakingLib.Queue({w[1], d[2]}, {arRoles = {2}, bFindOthers = false})";
    assert_eq!(eval(&rt, call), "Integer(0)");
    let sent: Vec<(u8, Vec<u32>, u32)> = units
        .drain_requests()
        .into_iter()
        .map(|r| match r {
            ClientRequest::QueueForMatch(m) => (m.match_type, m.game_map_ids, m.options),
            other => panic!("unexpected request {other:?}"),
        })
        .collect();
    assert_eq!(sent, [(1, vec![70], 0), (9, vec![95], 0x80)]);
}

#[test]
fn group_queue_needs_the_leader() {
    let (rt, units) = runtime();
    const CALL: &str = "return MatchMakingLib.QueueAsGroup({Entries(1, false)[2]}, {arRoles = {0}})";
    assert_eq!(eval(&rt, CALL), "Integer(7)");
    join(&units, 3, 2);
    assert_eq!(eval(&rt, CALL), "Integer(7)");
    join(&units, 3, 1);
    assert_eq!(eval(&rt, CALL), "Integer(0)");
    let sent = units.drain_requests();
    assert!(matches!(&sent[..], [ClientRequest::QueuePartyForMatch(m)] if m.game_map_ids == [70]), "{sent:?}");
}

#[test]
fn already_queued_or_in_a_match() {
    let (rt, units) = runtime();
    units.apply(&AnyMessage::QueueJoined(QueueJoined { match_type: 1, ..Default::default() }));
    let opts = "{arRoles = {0}}";
    assert_eq!(eval(&rt, &format!("return MatchMakingLib.Queue({{Entries(1, false)[1]}}, {opts})")), "Integer(14)");
    assert_eq!(eval(&rt, &format!("return MatchMakingLib.Queue({{Entries(1, false)[2]}}, {opts})")), "Integer(14)");
    // The Shiphand is not queued; a failure earlier in the call stays the result.
    let call = format!(
        "local d, s = Entries(1, false), Entries(8, false) return MatchMakingLib.Queue({{d[1], s[1]}}, {opts})"
    );
    assert_eq!(eval(&rt, &call), "Integer(14)");
    assert_eq!(units.drain_requests().len(), 1);
    // In a match that has not finished: `InGame`.
    let m = QueueState { update_code: 2, current_match_type: 8, role_check_type: 16, ..Default::default() };
    units.apply(&AnyMessage::QueueState(m));
    assert_eq!(eval(&rt, &format!("return MatchMakingLib.Queue({{Entries(9, false)[1]}}, {opts})")), "Integer(1)");
    assert!(units.drain_requests().is_empty());
}

#[test]
fn prime_level_dungeons() {
    let (rt, units) = runtime();
    // Solo, behaviour 0x200 without `mgr + 0x1b0`: `NotInGroup`.
    const SOLO: &str = "return MatchMakingLib.Queue(Entries(10, false), {nPrimeLevel = 5})";
    assert_eq!(eval(&rt, SOLO), "Integer(7)");
    // A group short of `teamSize` (5): `RequiresFullGroup`.
    join(&units, 3, 1);
    const GROUP: &str = "return MatchMakingLib.QueueAsGroup(Entries(10, false), {nPrimeLevel = %})";
    assert_eq!(eval(&rt, &GROUP.replace('%', "5")), "Integer(51)");
    // A full group: the prime level is clamped to the lowest highest prime level of the maps (8 and 3).
    join(&units, 5, 1);
    for (asked, sent) in [(5, 3), (2, 2)] {
        assert_eq!(eval(&rt, &GROUP.replace('%', &asked.to_string())), "Integer(0)");
        assert_eq!(
            units.drain_requests(),
            [ClientRequest::QueuePartyForMatch(QueuePartyForMatch {
                match_type: 10,
                game_map_ids: vec![90, 91],
                unknown_14: 0,
                options: 0,
                roles: 0,
                unknown_last: sent,
            })]
        );
    }
}

#[test]
fn arena_game_types() {
    let (rt, units) = runtime();
    // Solo an Arena is `NotInGroup`; a group of its `teamSize` needs the arena team, which is not kept.
    const CALL: &str = "return MatchMakingLib.%(Entries(3, false), {})";
    assert_eq!(eval(&rt, &CALL.replace('%', "Queue")), "Integer(7)");
    join(&units, 2, 1);
    assert_eq!(eval(&rt, &CALL.replace('%', "QueueAsGroup")), "Integer(3)");
    join(&units, 3, 1);
    assert_eq!(eval(&rt, &CALL.replace('%', "QueueAsGroup")), "Integer(10)");
    assert!(units.drain_requests().is_empty());
}
