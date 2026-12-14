//! The match state (0x05C6, 0x05BF, 0x05C0, 0x05BE, 0x05DC, 0x05E3) and the `MatchingGameLib` getters.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, MatchEntered, MatchExited, MatchFinished, MatchJoined, MatchLeft, QueueState,
};
use openstar_lua::{LuaRuntime, MatchingGameLib, Units};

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
    // Codes 1 and 6 cancel a role check.
    queue_state(&units, 6, 3);
    assert_eq!(log(&rt), r#"String("MatchingRoleCheckCanceled")"#);
}
