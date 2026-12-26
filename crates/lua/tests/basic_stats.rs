//! `Unit:GetBasicStats` (0x1406505d0).

use std::rc::Rc;

use openstar_lua::LuaRuntime;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit, UnitDisplayFlags,
};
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

#[test]
fn the_unit_flags_hide_vitals_focus_level_and_faction() {
    let mut rt = LuaRuntime::new().unwrap();
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    rt.attach_units(Rc::clone(&units));
    let body = RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default());
    units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: 7, kind_body_08: body, ..Default::default() }));
    units.update(7, |u| u.level = 3);
    rt.lua().globals().set("u", LuaUnit(7)).unwrap();
    // What answers nil with each bit of `unit + 0x28` set.
    let hidden = |flags: u32| {
        units.apply(&AnyMessage::UnitDisplayFlags(UnitDisplayFlags { unit_id: 7, flags_24: 0, flags_28: flags }));
        let names = ["Health", "MaxHealth", "HealthCeiling", "HealthFloor", "ShieldCapacity", "ShieldCapacityMax",
            "AbsorptionValue", "AbsorptionMax", "HealingAbsorptionValue", "Focus", "MaxFocus", "Level", "Faction",
            "BaseFaction"];
        let nil = |n: &&str| rt.eval("t", &format!("return u:Get{n}()")).unwrap().into_iter().next().is_none_or(|v| v.is_nil());
        names.into_iter().filter(nil).collect::<Vec<_>>()
    };
    assert_eq!(hidden(0), [""; 0]);
    assert_eq!(hidden(1)[..], ["Health", "MaxHealth", "HealthCeiling", "HealthFloor", "ShieldCapacity",
        "ShieldCapacityMax", "AbsorptionValue", "AbsorptionMax", "HealingAbsorptionValue"]);
    assert_eq!(hidden(2), ["Focus", "MaxFocus"]);
    assert_eq!(hidden(4), ["Level"]);
    assert_eq!(hidden(8), ["Faction", "BaseFaction"]);
    // `GetBasicStats` leaves the same out.
    let has = |f: &str| format!("{:?}", rt.eval("t", &format!("return u:GetBasicStats().{f} ~= nil")).unwrap());
    for (flags, field) in [(1, "nHealth"), (2, "nResource1"), (4, "nLevel")] {
        hidden(flags);
        assert_eq!(has(field), "MultiValue([Boolean(false)])");
        hidden(0);
        assert_eq!(has(field), "MultiValue([Boolean(true)])");
    }
}
