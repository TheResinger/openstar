//! The match state (0x05C6, 0x05BF, 0x05C0, 0x05BE, 0x05DC, 0x05E3, 0x05DF, 0x05E1, 0x05CA, 0x05C4,
//! 0x05CC, 0x05BC) and the `MatchingGameLib` /
//! `MatchMakingLib` getters.

use std::rc::Rc;

use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{
    AnyMessage, MatchEntered, MatchExited, MatchFinished, MatchJoined, MatchLeft, MatchReady, MatchReadyCancel,
    MatchReadyInProgress, PendingMemberUpdate, PvpDeathmatchPoolUpdate, QueueJoined, QueueResult, QueueState,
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
         'MatchingRoleCheckCanceled', 'PVPDeathmatchPoolUpdated'}) do \
           Obj['On' .. e] = function(_, ...) Log[#Log + 1] = table.concat({e, ...}, ':') end \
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
    // Map 12 has no `MatchingGameMap` row here, so there is no entry; the PvP match state is not built and raises.
    assert_eq!(eval(&rt, "return MatchingGameLib.GetQueueEntry()"), "Nil");
    assert!(rt.eval("t", "return MatchingGameLib.GetPvpMatchState()").is_err());
    let lives = PvpDeathmatchPoolUpdate { team1_lives_remaining: 30, team2_lives_remaining: 28 };
    units.apply(&AnyMessage::PvpDeathmatchPoolUpdate(lives));
    assert_eq!(log(&rt), r#"String("PVPDeathmatchPoolUpdated:30:28")"#);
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

const PENDING: &str = "return MatchingGameLib.IsPendingGame()";

fn pending_runtime() -> (LuaRuntime, Rc<Units>) {
    let (rt, units) = runtime();
    rt.eval(
        "t",
        "for _, e in ipairs({'MatchingGameReady', 'MatchingGamePendingUpdate', 'MatchingCancelPendingGame'}) do \
           Obj['On' .. e] = function(_, b) Log[#Log + 1] = e .. (b == nil and '' or '(' .. tostring(b) .. ')') end \
           Apollo.RegisterEventHandler(e, 'On' .. e, Obj) end",
    )
    .unwrap();
    (rt, units)
}

#[test]
fn a_ready_check_counts_the_acceptances() {
    let (rt, units) = pending_runtime();
    assert_eq!(eval(&rt, PENDING), "Boolean(false)");
    units.set_clock(1000);
    units.apply(&AnyMessage::MatchReady(MatchReady { match_type: 1, allies_pending: 2, enemies_pending: 1 }));
    assert_eq!(log(&rt), r#"String("MatchingGameReady(false)")"#);
    assert_eq!(eval(&rt, PENDING), "Boolean(true)");
    for is_ally in [true, true, false] {
        units.apply(&AnyMessage::PendingMemberUpdate(PendingMemberUpdate { is_ally }));
    }
    assert_eq!(
        log(&rt),
        r#"String("MatchingGamePendingUpdate(false) MatchingGamePendingUpdate(false) MatchingGamePendingUpdate(true)")"#
    );
    let p = units.matching().pending.clone();
    assert_eq!((p.match_type, p.waiting_allies, p.accepted_allies, p.accepted_enemies), (1, 0, 2, 1));
    // Without GameFormula row 618 the ready timer is 0 ms: it still runs until the clock next moves.
    assert_eq!(eval(&rt, PENDING), "Boolean(true)");
    units.set_clock(1001);
    assert_eq!(log(&rt), r#"String("MatchingCancelPendingGame")"#);
    assert_eq!(eval(&rt, PENDING), "Boolean(false)");
    assert_eq!(units.matching().pending.match_type, 16);
}

#[test]
fn a_ready_check_in_progress_times_out() {
    let (rt, units) = pending_runtime();
    units.set_clock(1000);
    let m = MatchReadyInProgress { match_type: 2, allies_pending: 1, allies_accepted: 4 };
    units.apply(&AnyMessage::MatchReadyInProgress(m.clone()));
    assert_eq!(log(&rt), r#"String("MatchingGameReady(true)")"#);
    assert_eq!(units.matching().pending.accepted_allies, 4);
    // 30 s without the formula row.
    units.set_clock(30_999);
    assert_eq!(eval(&rt, PENDING), "Boolean(true)");
    units.set_clock(31_000);
    assert_eq!(log(&rt), r#"String("MatchingCancelPendingGame")"#);
    // In the instance it reports the allies instead.
    units.apply(&AnyMessage::MatchEntered(MatchEntered { game_map_id: 3 }));
    log(&rt);
    units.apply(&AnyMessage::MatchReadyInProgress(MatchReadyInProgress { allies_pending: 0, ..m }));
    assert_eq!(log(&rt), r#"String("MatchingGamePendingUpdate(true)")"#);
}

#[test]
fn a_pending_game_ends_on_cancel_result_or_join() {
    let (rt, units) = pending_runtime();
    let ready = || AnyMessage::MatchReady(MatchReady { match_type: 1, allies_pending: 5, enemies_pending: 0 });
    units.apply(&ready());
    log(&rt);
    units.apply(&AnyMessage::MatchReadyCancel(MatchReadyCancel {}));
    assert_eq!(log(&rt), r#"String("MatchingCancelPendingGame")"#);
    assert_eq!(eval(&rt, PENDING), "Boolean(false)");
    // QueueResult 23 (NotWaitingToAccept), with an update code that resets nothing.
    units.apply(&ready());
    log(&rt);
    units.apply(&AnyMessage::QueueResult(QueueResult { result: 23, update_code: 2 }));
    assert_eq!(log(&rt), r#"String("MatchingCancelPendingGame")"#);
    assert_eq!(eval(&rt, PENDING), "Boolean(false)");
    // Joining the match ends it without the cancel event.
    units.apply(&ready());
    log(&rt);
    units.apply(&AnyMessage::MatchJoined(MatchJoined { game_map_id: 12 }));
    assert_eq!(log(&rt), r#"String("MatchJoined")"#);
    assert_eq!(eval(&rt, PENDING), "Boolean(false)");
    // A plain result 15 (RemovedByServer) fires MatchLeft.
    units.apply(&AnyMessage::QueueResult(QueueResult { result: 15, update_code: 2 }));
    assert_eq!(log(&rt), r#"String("MatchLeft")"#);
}

#[test]
fn the_pvp_season_comes_from_formula_row_0x4ba() {
    let mut row = FormulaRow::default();
    row.ints[..2].copy_from_slice(&[7, 9]);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::new(Units::new(Formulas::from_rows([(0x4ba, row)]))));
    rt.register(MatchMakingLib).unwrap();
    assert_eq!(
        eval(
            &rt,
            "local s = require('MatchMakingLib').GetPvpSeason \
             return s(), s(nil), s(0), s(3), s(4), select('#', s(5)), s(5), s(-1)"
        ),
        "Integer(7) Integer(7) Integer(7) Integer(7) Integer(9) Integer(1) Nil Nil"
    );
    // Without the row every slot is 0.
    let (rt, _) = queue_runtime();
    assert_eq!(eval(&rt, "return MatchMakingLib.GetPvpSeason(4)"), "Integer(0)");
}
