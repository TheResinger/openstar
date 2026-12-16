//! `Unit:GetBasicStats` (0x1406505d0).

use std::rc::Rc;

use openstar_lua::LuaRuntime;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit};
use openstar_lua::{LuaUnit, Units};

#[test]
fn basic_stats_of_a_player() {
    let mut rt = LuaRuntime::new().unwrap();
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    rt.attach_units(Rc::clone(&units));
    let m = RegisterWorldUnit {
        unit_id: 7,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        ..Default::default()
    };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
    units.update(7, |u| {
        u.name = "Kira".into();
        u.level = 12;
        u.scaled_level = 10;
        u.health = 300;
        u.resources[1] = 42.7;
    });
    rt.lua().globals().set("me", LuaUnit(7)).unwrap();
    rt.lua().globals().set("gone", LuaUnit(8)).unwrap();
    let ask = |expr: &str| format!("{:?}", rt.eval("t", &format!("return {expr}")).unwrap());
    assert_eq!(ask("gone:GetBasicStats()"), "MultiValue([Nil])");
    assert_eq!(
        ask("me:GetBasicStats().strName, me:GetBasicStats().nLevel, me:GetBasicStats().nEffectiveLevel"),
        "MultiValue([String(\"Kira\"), Integer(12), Integer(10)])"
    );
    assert_eq!(
        ask("me:GetBasicStats().nHealth, me:GetBasicStats().nResource1, me:GetBasicStats().nResource10min"),
        "MultiValue([Integer(300), Integer(42), Integer(0)])"
    );
    // No death penalty running.
    assert_eq!(
        ask("me:GetBasicStats().bShouldShowDeathPenalty, me:GetBasicStats().nDeathPenaltyMinutes"),
        "MultiValue([Boolean(false), Integer(0)])"
    );
}
