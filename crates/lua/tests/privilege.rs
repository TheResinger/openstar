//! 0x0971 AccountPrivilegeRestrictionUpdate (`FUN_140007180`) and `GameLib.IsPrivilegeRestricted`
//! (`FUN_140708710`).

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AccountPrivilegeRestrictionUpdate, AnyMessage};
use openstar_lua::{GameInfo, GameLib, LuaRuntime, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "GameLib = require 'GameLib'").unwrap();
    (rt, units)
}

fn restricted(rt: &LuaRuntime) -> String {
    let v = rt
        .eval(
            "t",
            "return GameLib.IsPrivilegeRestricted(0), GameLib.IsPrivilegeRestricted(1), \
             GameLib.IsPrivilegeRestricted(), GameLib.IsPrivilegeRestricted(-1)",
        )
        .unwrap();
    v.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

fn update(privilege: u8, days: f32) -> AnyMessage {
    AnyMessage::AccountPrivilegeRestrictionUpdate(AccountPrivilegeRestrictionUpdate { privilege, days })
}

#[test]
fn a_restriction_lasts_its_days_from_arrival() {
    let (rt, units) = runtime();
    assert_eq!(restricted(&rt), "Boolean(false) Boolean(false) Boolean(false) Boolean(false)");
    units.set_clock(1_000);
    assert!(units.apply(&update(1, 2.0)));
    let events: Vec<_> = units.drain_ui_events().into_iter().map(|e| (e.name, format!("{:?}", e.args))).collect();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].0, "AccountPrivilegeRestrictionUpdate");
    assert_eq!(events[0].1, "[Int(1), Float(172800.0), Bool(true)]");
    assert_eq!(restricted(&rt), "Boolean(false) Boolean(true) Boolean(false) Boolean(false)");
    // Two days later it has run out.
    units.set_clock(1_000 + 172_799_999);
    assert_eq!(restricted(&rt), "Boolean(false) Boolean(true) Boolean(false) Boolean(false)");
    units.set_clock(1_000 + 172_800_000);
    assert_eq!(restricted(&rt), "Boolean(false) Boolean(false) Boolean(false) Boolean(false)");
    // Privileges past the fourth are ignored and fire nothing.
    assert!(units.apply(&update(4, 1.0)));
    assert!(units.drain_ui_events().is_empty());
    // A non-number argument is an error.
    assert!(rt.eval("t", "GameLib.IsPrivilegeRestricted('x')").is_err());
}
