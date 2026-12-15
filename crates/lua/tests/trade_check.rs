//! `P2PTrading.CanInitiateTrade` (`FUN_14074acc0`): the `P2PTradeError` for a target; `CancelTrade`
//! (`FUN_14074bb60`).

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, RewardProperties, RewardPropertyEntry};
use openstar_lua::{ClientRequest, LuaRuntime, LuaUnit, P2PTradingLib, UnitState, Units};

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
