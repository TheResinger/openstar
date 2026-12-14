//! The match state (0x05C6, 0x05BF, 0x05C0, 0x05BE, 0x05DC, 0x05E3, 0x05DF) and the `MatchingGameLib` /
//! `MatchMakingLib` getters.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, MatchEntered, MatchExited, MatchFinished, MatchJoined, MatchLeft, QueueJoined, QueueState,
};
use openstar_lua::{LuaRuntime, MatchMakingLib, MatchingGameLib, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(MatchingGameLib).unwrap();
    rt.eval(
        "t",
        "require 'MatchingGameLib' Log = {} Obj = {} \
         for _, e in ipairs({'MatchJoined', 'MatchEntered', 'MatchExited', 'MatchFinished', 'MatchLeft', \
         'MatchingRoleCheckCanceled'}) do \
           Obj['On' .. e] = function() Log[#Log + 1] = e end \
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

const FLAGS: &str = "return MatchingGameLib.IsInGameInstance(), MatchingGameLib.IsFinished()";

fn queue_state(units: &Units, update_code: u8, current: u8) {
    let m = QueueState { update_code, current_match_type: current, role_check_type: 16, ..Default::default() };
    units.apply(&AnyMessage::QueueState(m));
}

#[test]
fn no_match_gives_nil() {
    let (rt, _units) = runtime();
    assert_eq!(eval(&rt, "return MatchingGameLib.GetQueueEntry(), MatchingGameLib.GetPvpMatchState()"), "Nil Nil");
    assert_eq!(eval(&rt, FLAGS), "Boolean(false) Boolean(false)");
    assert_eq!(eval(&rt, "return MatchingGameLib.IsRoleCheckActive()"), "Boolean(false)");
}

#[test]
fn a_match_runs_its_course() {
    let (rt, units) = runtime();
    units.apply(&AnyMessage::MatchJoined(MatchJoined { game_map_id: 12 }));
    queue_state(&units, 2, 1);
    units.apply(&AnyMessage::MatchEntered(MatchEntered { game_map_id: 12 }));
    assert_eq!(log(&rt), r#"String("MatchJoined MatchEntered")"#);
    assert_eq!(eval(&rt, FLAGS), "Boolean(true) Boolean(false)");
    // The entry object is not built: a current match raises rather than answering nil.
    assert!(rt.eval("t", "return MatchingGameLib.GetQueueEntry()").is_err());
    units.apply(&AnyMessage::MatchFinished(MatchFinished::default()));
    units.apply(&AnyMessage::MatchExited(MatchExited::default()));
    assert_eq!(log(&rt), r#"String("MatchFinished MatchExited")"#);
    assert_eq!(eval(&rt, FLAGS), "Boolean(false) Boolean(true)");
    units.apply(&AnyMessage::MatchLeft(MatchLeft::default()));
    assert_eq!(log(&rt), r#"String("MatchLeft")"#);
    assert_eq!(eval(&rt, FLAGS), "Boolean(false) Boolean(false)");
    assert_eq!(units.matching().match_type, 16);
    assert_eq!(eval(&rt, "return MatchingGameLib.GetQueueEntry()"), "Nil");
}

#[test]
fn queue_state_leaves_the_match_once() {
    let (rt, units) = runtime();
    units.apply(&AnyMessage::MatchJoined(MatchJoined { game_map_id: 12 }));
    queue_state(&units, 2, 1);
    log(&rt);
    // Update code 0 leaves the match; the type change after it finds no match left to leave.
    queue_state(&units, 0, 16);
    assert_eq!(log(&rt), r#"String("MatchLeft")"#);
    assert_eq!(units.matching().game_map_id, 0);
    // A plain change of match type leaves too.
    units.apply(&AnyMessage::MatchJoined(MatchJoined { game_map_id: 12 }));
    queue_state(&units, 2, 1);
    log(&rt);
    queue_state(&units, 2, 3);
    assert_eq!(log(&rt), r#"String("MatchLeft")"#);
    assert_eq!(units.matching().match_type, 3);
    // Codes 1 and 6 cancel a role check, and fire only when one was active.
    queue_state(&units, 6, 3);
    assert_eq!(log(&rt), r#"String("")"#);
}

const QUEUED: &str = "return MatchMakingLib.IsQueuedForMatching(), MatchMakingLib.IsQueuedAsGroupForMatching()";

fn queues(units: &Units, current: u8, queued: &[usize]) {
    let mut m = QueueState { update_code: 2, current_match_type: current, role_check_type: 16, ..Default::default() };
    for &i in queued {
        m.queued[i] = 1;
    }
    units.apply(&AnyMessage::QueueState(m));
}

fn queue_runtime() -> (LuaRuntime, Rc<Units>) {
    let (mut rt, units) = runtime();
    rt.register(MatchMakingLib).unwrap();
    rt.eval(
        "t",
        "require 'MatchMakingLib' \
         function Obj:OnMatchingJoinQueue(e) Log[#Log + 1] = 'Join' .. e end \
         function Obj:OnMatchingLeaveQueue(t) Log[#Log + 1] = 'Leave' .. table.concat(t, ',') end \
         Apollo.RegisterEventHandler('MatchingJoinQueue', 'OnMatchingJoinQueue', Obj) \
         Apollo.RegisterEventHandler('MatchingLeaveQueue', 'OnMatchingLeaveQueue', Obj)",
    )
    .unwrap();
    (rt, units)
}

#[test]
fn the_queued_bits_make_and_remove_queues() {
    let (rt, units) = queue_runtime();
    assert_eq!(eval(&rt, QUEUED), "Boolean(false) Boolean(false)");
    units.set_clock(5000);
    queues(&units, 16, &[1, 3]);
    assert_eq!(eval(&rt, QUEUED), "Boolean(true) Boolean(false)");
    assert_eq!(units.matching().queues[&1].queued_at, 5000);
    assert_eq!(log(&rt), r#"String("")"#);
    // A queue that is the current match's does not count.
    queues(&units, 1, &[1]);
    assert_eq!(log(&rt), r#"String("Leave3")"#);
    assert_eq!(eval(&rt, QUEUED), "Boolean(false) Boolean(false)");
    // Dropping it leaves the queue, then the change of current type leaves the match.
    queues(&units, 16, &[]);
    assert_eq!(log(&rt), r#"String("Leave1 MatchLeft")"#);
    assert!(units.matching().queues.is_empty());
}

#[test]
fn queue_joined_fills_the_entry() {
    let (rt, units) = queue_runtime();
    units.set_clock(10_000);
    let joined = |match_type, as_group| QueueJoined {
        match_type,
        game_map_ids: vec![7, 8],
        options: 1,
        as_group,
        queued_ms_ago: 2500,
        ..Default::default()
    };
    units.apply(&AnyMessage::QueueJoined(joined(4, true)));
    assert_eq!(log(&rt), r#"String("Join4")"#);
    assert_eq!(eval(&rt, QUEUED), "Boolean(true) Boolean(true)");
    let e = units.matching().queues[&4].clone();
    assert_eq!((e.game_map_ids, e.options, e.queued_at), (vec![7, 8], 5, 7500));
    // The current match's entry is refreshed without an event or the group mark.
    queues(&units, 2, &[2, 4]);
    units.apply(&AnyMessage::QueueJoined(joined(2, true)));
    assert_eq!(log(&rt), r#"String("")"#);
    assert_eq!(units.matching().queues[&2].options, 1);
}
