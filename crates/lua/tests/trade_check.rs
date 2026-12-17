//! `P2PTrading.CanInitiateTrade` (`FUN_14074acc0`): the `P2PTradeError` for a target; `CancelTrade`
//! (`FUN_14074bb60`); the trade 0x0193 opens and 0x0196 closes, and `DeclineInvite` (`FUN_14074aed0`).

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, P2PTradeInvite, P2PTradeResult, RewardProperties, RewardPropertyEntry};
use openstar_lua::{ClientRequest, EventArg, LuaRuntime, LuaUnit, P2PTradingLib, Trade, UnitState, Units};

const PLAYER: u32 = 1;
const OTHER: u32 = 2;
const CREATURE: u32 = 3;
const MOUNT: u32 = 4;

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    for (id, kind) in [(PLAYER, 20), (OTHER, 20), (CREATURE, 0), (MOUNT, 9)] {
        units.insert(id, UnitState { kind, ..Default::default() });
    }
    units.set_player(Some(PLAYER));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(P2PTradingLib).unwrap();
    rt.eval("t", "P2PTrading = require 'P2PTrading'").unwrap();
    for (name, id) in [("me", PLAYER), ("other", OTHER), ("creature", CREATURE)] {
        rt.lua().globals().set(name, LuaUnit(id)).unwrap();
    }
    (rt, units)
}

fn check(rt: &LuaRuntime) -> String {
    let v = rt
        .eval("t", "return P2PTrading.CanInitiateTrade(other), P2PTrading.CanInitiateTrade(me), \
                    P2PTrading.CanInitiateTrade(creature), P2PTrading.CanInitiateTrade(nil)")
        .unwrap();
    v.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

#[test]
fn the_trade_error_for_a_target() {
    let (rt, units) = runtime();
    // No `Trading` right yet: 19 for players, 3 for anything else.
    assert_eq!(check(&rt), "Integer(19) Integer(19) Integer(3) Integer(3)");
    let trading = RewardPropertyEntry { property_id: 14, object_id: 0, value_type: 1, value: 1, ..Default::default() };
    units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![trading] }));
    assert_eq!(check(&rt), "Integer(0) Integer(0) Integer(3) Integer(3)");
    units.update(OTHER, |u| u.in_combat = true);
    assert_eq!(check(&rt), "Integer(10) Integer(0) Integer(3) Integer(3)");
    units.update(OTHER, |u| u.in_combat = false);
    units.update(PLAYER, |u| u.dead = true);
    assert_eq!(check(&rt), "Integer(11) Integer(11) Integer(3) Integer(3)");
    // On a kind-9 mount: 7, before the combat and death checks.
    units.update(PLAYER, |u| u.riding = (MOUNT, 0, 0));
    assert_eq!(check(&rt), "Integer(7) Integer(7) Integer(3) Integer(3)");
}

#[test]
fn cancel_trade_always_sends_0x018f() {
    let (rt, units) = runtime();
    assert_eq!(format!("{:?}", rt.eval("t", "return P2PTrading.CancelTrade()").unwrap()), "MultiValue([Integer(1)])");
    let sent = units.drain_requests();
    assert!(matches!(sent.as_slice(), [ClientRequest::CancelTrade(_)]), "{sent:?}");
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    let v = rt.eval("t", code).unwrap();
    v.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

fn invite(units: &Units, from: u32) {
    assert!(units.apply(&AnyMessage::P2PTradeInvite(P2PTradeInvite { initiator_unit_id: from })));
}

#[test]
fn an_invite_opens_the_trade_and_a_cancelling_result_closes_it() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return P2PTrading.IsTrading()"), "Boolean(false)");
    invite(&units, OTHER);
    assert_eq!(units.trade(), Some(Trade { initiator: OTHER, target: PLAYER, ..Trade::default() }));
    assert_eq!(eval(&rt, "return P2PTrading.IsTrading()"), "Boolean(true)");
    let fired = units.drain_ui_events();
    assert_eq!(fired.iter().map(|e| (e.name, e.args.clone())).collect::<Vec<_>>(), [(
        "P2PTradeInvite",
        vec![EventArg::Unit(OTHER)]
    )]);
    assert!(units.drain_requests().is_empty());

    // A second invite while one is open, or one from an unknown unit, is declined at once.
    invite(&units, OTHER);
    assert!(matches!(units.drain_requests().as_slice(), [ClientRequest::DeclineTrade(_)]));
    assert_eq!(units.trade(), Some(Trade { initiator: OTHER, target: PLAYER, ..Trade::default() }));

    // With a trade open, CanInitiateTrade gives 4.
    let trading = RewardPropertyEntry { property_id: 14, object_id: 0, value_type: 1, value: 1, ..Default::default() };
    units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![trading] }));
    assert_eq!(eval(&rt, "return P2PTrading.CanInitiateTrade(other)"), "Integer(4)");

    // A result without cancel_trade keeps it; with it the trade is gone.
    units.drain_ui_events();
    units.apply(&AnyMessage::P2PTradeResult(P2PTradeResult { result_code: 6, cancel_trade: false }));
    assert!(units.trade().is_some());
    units.apply(&AnyMessage::P2PTradeResult(P2PTradeResult { result_code: 4, cancel_trade: true }));
    assert_eq!(units.trade(), None);
    let fired: Vec<_> = units.drain_ui_events().into_iter().map(|e| (e.name, e.args)).collect();
    assert_eq!(fired, [
        ("P2PTradeResult", vec![EventArg::Int(6)]),
        ("P2PTradeResult", vec![EventArg::Int(4)]),
        ("P2PCancelTrade", vec![EventArg::Int(4)]),
    ]);

    invite(&units, 99);
    assert!(matches!(units.drain_requests().as_slice(), [ClientRequest::DeclineTrade(_)]));
    assert_eq!(units.trade(), None);
}

#[test]
fn decline_invite_needs_someone_elses_trade() {
    let (rt, units) = runtime();
    // No trade: false, nothing sent.
    assert_eq!(eval(&rt, "return P2PTrading.DeclineInvite()"), "Boolean(false)");
    assert!(units.drain_requests().is_empty());

    // The player's own trade (its initiator is the player): false.
    invite(&units, PLAYER);
    assert_eq!(eval(&rt, "return P2PTrading.DeclineInvite()"), "Boolean(false)");
    assert!(units.drain_requests().is_empty());
    units.apply(&AnyMessage::P2PTradeResult(P2PTradeResult { result_code: 2, cancel_trade: true }));

    // Another player's invite: 0x0191 and true; the trade stays until the server's answer.
    invite(&units, OTHER);
    assert_eq!(eval(&rt, "return P2PTrading.DeclineInvite()"), "Boolean(true)");
    assert!(matches!(units.drain_requests().as_slice(), [ClientRequest::DeclineTrade(_)]));
    assert_eq!(units.trade(), Some(Trade { initiator: OTHER, target: PLAYER, ..Trade::default() }));
}
