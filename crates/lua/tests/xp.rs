//! The XP globals (`GetXp` ... `GetPeriodicElderPoints`) over 0x01AC ExperienceGained and 0x01A4
//! ElderPointsGained.

use std::rc::Rc;

use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{AnyMessage, CharacterInitialize, ElderPointsGained, ExperienceGained};
use openstar_lua::{LuaRuntime, Units};

fn formula_int(v: u32) -> FormulaRow {
    let mut r = FormulaRow::default();
    r.ints[0] = v;
    r
}

fn formula_float(v: f32) -> FormulaRow {
    let mut r = FormulaRow::default();
    r.floats[0] = v;
    r
}

/// A three-level curve (cap 3) with the sentinel row past the cap, as `XpPerLevel.tbl` has.
fn runtime() -> (LuaRuntime, Rc<Units>) {
    let formulas = Formulas::from_rows([(145, formula_int(3)), (341, formula_float(0.5))]);
    let units = Rc::new(Units::new(formulas).with_xp_levels(vec![(1, 0), (2, 100), (3, 300), (4, i32::MAX as u32)]));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    openstar_lua::ingame::install_ingame_globals(rt.lua()).unwrap();
    (rt, units)
}

fn ask(rt: &LuaRuntime, expr: &str) -> String {
    rt.eval("t", &format!("return {expr}")).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

const ALL: &str = "GetXp(), GetXpToCurrentLevel(), GetXpToNextLevel(), GetXpPercentToNextLevel(), GetRestXp()";

#[test]
fn experience_moves_the_level_progress() {
    let (rt, units) = runtime();
    assert_eq!(ask(&rt, ALL), "Integer(0) Integer(0) Integer(0) Integer(0) Integer(0)");
    let gain = |total, rested| ExperienceGained { total_xp: total, rested_xp: rested, ..Default::default() };
    assert!(units.apply(&AnyMessage::ExperienceGained(gain(150, 0))));
    // Level 2 (100..300): 50 of 200.
    assert_eq!(ask(&rt, ALL), "Integer(150) Integer(100) Integer(200) Integer(25) Integer(0)");
    assert_eq!(
        format!("{:?}", units.drain_ui_events().iter().map(|e| e.name).collect::<Vec<_>>()),
        r#"["UI_XPChanged"]"#
    );
    // At the cap: nothing more to the next level.
    units.apply(&AnyMessage::ExperienceGained(gain(200, 30)));
    assert_eq!(ask(&rt, ALL), "Integer(350) Integer(300) Integer(4294967295) Integer(0) Integer(-30)");
}

#[test]
fn rest_pool_and_elder_points() {
    let (rt, units) = runtime();
    units.apply(&AnyMessage::ElderPointsGained(ElderPointsGained {
        total_ep_gained: 50,
        current_elder_points: 700,
        periodic_elder_points: 900,
        rested_ep_gained: 10,
        bonus_ep_gained: 5,
    }));
    assert_eq!(ask(&rt, "GetElderPoints(), GetPeriodicElderPoints()"), "Integer(700) Integer(900)");
    let events = units.drain_ui_events();
    assert_eq!(events[0].name, "ElderPointsGained");
    assert_eq!(format!("{:?}", events[0].args), "[Int(35), Int(10)]");
    // 0x025E sets XP 120, rest 40 and the Elder Points; GameFormula[341] = 0.5 makes the kill pool three times
    // the rest pool.
    units.apply(&AnyMessage::CharacterInitialize(CharacterInitialize {
        unknown_90_to_a0: [120, 40, 0, 11, 22],
        ..Default::default()
    }));
    assert_eq!(
        ask(&rt, "GetXp(), GetRestXp(), GetRestXpKillCreaturePool(), GetElderPoints(), GetXpPercentToNextLevel()"),
        "Integer(120) Integer(40) Integer(120) Integer(11) Integer(10)"
    );
}
