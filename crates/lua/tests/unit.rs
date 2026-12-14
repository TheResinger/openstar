//! The Lua `Unit` stat methods over the combat formulas: shapes, slots and values as the client's bindings give them.

use std::rc::Rc;

use openstar_lua::openstar_rules::unit::{kind, prop};
use openstar_lua::openstar_rules::{FormulaRow, Formulas, UnitProperties};
use openstar_lua::{LuaRuntime, UnitState, Units};

fn row(ints: [u32; 2], floats: [f32; 5]) -> FormulaRow {
    FormulaRow { ints: [ints[0], ints[1], 0, 0, 0], floats }
}

/// A level-50 player with a few ratings, as unit 7, bound to the global `u`.
fn runtime() -> (LuaRuntime, Rc<Units>) {
    let formulas = Formulas::from_rows([
        (712, row([0, 0], [70.0, 100.0, 1.0, 1.0, 0.0])),
        (1146, row([0, 0], [0.35, 0.25, 0.1, 0.0, 0.0])),
        (1147, row([0, 0], [0.5, 0.15, 0.0, 0.0, 0.0])),
        (1148, row([0, 0], [1.1, 1.45, 0.75, 1.0, 0.0])),
        (1231, row([0, 100], [50.0, 0.0025, 30.0, 7000.0, 0.0])),
        (1234, row([0, 75], [50.0, 0.008, 0.0, 7250.0, 0.0])),
        (1238, row([0, 100], [1.0, 0.8, 100.0, 500.0, 0.0])),
        (1239, row([0, 100], [1.0, 0.8, 100.0, 500.0, 0.0])),
        (1244, row([100, 600], [50.0, 0.0028, 130.0, 5000.0, 0.05])),
        (1266, row([0, 0], [0.25, 0.25, 0.0, 0.0, 0.0])),
    ]);
    let mut props = UnitProperties::zeroed();
    props.set(prop::CRIT_RATING, 1000.0);
    props.set(prop::BASE_CRIT, 0.05);
    props.set(prop::ARMOR, 600.0);
    props.set(prop::RESIST_MAGIC, 400.0);
    props.set(prop::VIGOR_RATING, 1000.0);
    props.set(prop::ASSAULT_RATING, 4000.0);
    props.set(prop::PVP_OFFENSE_RATING, 1000.0);
    props.set(prop::CC_DURATION_MODIFIER, 1.0);
    let units = Rc::new(Units::new(formulas));
    units.insert(7, UnitState { props, level: 50, kind: kind::PLAYER, ..Default::default() });

    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    let handle = rt.unit(7).unwrap();
    rt.lua().globals().set("u", handle).unwrap();
    (rt, units)
}

fn number(rt: &LuaRuntime, expr: &str) -> f64 {
    let v = rt.eval("test", &format!("return {expr}")).unwrap();
    match v.into_iter().next() {
        Some(mlua::Value::Number(n)) => n,
        Some(mlua::Value::Integer(i)) => i as f64,
        other => panic!("{expr} gave {other:?}"),
    }
}

fn close(a: f64, b: f64, eps: f64) {
    assert!((a - b).abs() <= eps, "{a} != {b} (±{eps})");
}

#[test]
fn amount_methods_return_amount_and_state() {
    let (rt, _units) = runtime();
    // 1000 crit rating at level 50: 2.5% from rating, plus the 5% base.
    close(number(&rt, "u:GetCritChance().nAmount"), 7.5, 1e-4);
    close(number(&rt, "u:GetCritChance().eDRState"), 0.0, 0.0);
    // Mitigation: Armor + Resist, past its zero soft cap at once.
    close(number(&rt, "u:GetMagicMitigation().nAmount"), 7.86, 5e-3);
    close(number(&rt, "u:GetMagicMitigation().eDRState"), 1.0, 0.0);
    // Vigor is the bonus over 100%.
    close(number(&rt, "u:GetVigor().nAmount"), 2.8, 1e-3);
}

#[test]
fn rating_getters_read_their_bindings_slots() {
    let (rt, _units) = runtime();
    // GetCritRating returns the base slot (prop[102]), as 0x14064d060 does.
    close(number(&rt, "u:GetCritRating()"), 0.05, 1e-7);
    close(number(&rt, "u:GetCritRatingPercent()"), 2.5, 1e-4);
    // GetMagicMitigationRating returns the Resist alone.
    close(number(&rt, "u:GetMagicMitigationRating()"), 400.0, 0.0);
    close(number(&rt, "u:GetVigorRatingPercent()"), 102.8, 1e-3);
}

#[test]
fn power_pvp_and_plain_properties() {
    let (rt, _units) = runtime();
    close(number(&rt, "u:GetAssaultPower()"), 1000.0, 0.0);
    close(number(&rt, "u:GetAssaultAndSupportPowerSoftcap()"), 3600.0, 0.0);
    // 16% offense: curve 1 (the `O` methods) 0.95 + 0.5 × 0.16, curve 0 (`I`) 0.75 + 0.35 × 0.16.
    close(number(&rt, "u:GetPvPDamageO()"), 103.0, 1e-3);
    close(number(&rt, "u:GetPvPDamageI()"), 80.6, 1e-3);
    close(number(&rt, "u:GetPvPOffensePercent().nAmount"), 16.0, 1e-4);
    close(number(&rt, "u:GetCCResilience()"), 1.0, 0.0);
    close(number(&rt, "u:GetLevel()"), 50.0, 0.0);
    assert_eq!(rt.eval("test", "return u:IsHeroismUnlocked()").unwrap().into_iter().next(), Some(mlua::Value::Boolean(true)));
}

#[test]
fn methods_on_a_gone_unit_return_nil() {
    let (rt, units) = runtime();
    assert_eq!(rt.eval("test", "return u:IsValid()").unwrap().into_iter().next(), Some(mlua::Value::Boolean(true)));
    units.remove(7);
    assert_eq!(rt.eval("test", "return u:GetCritChance()").unwrap().into_iter().next(), Some(mlua::Value::Nil));
    assert_eq!(rt.eval("test", "return u:IsValid()").unwrap().into_iter().next(), Some(mlua::Value::Boolean(false)));
}

#[test]
fn units_compare_by_id() {
    let (rt, _units) = runtime();
    rt.lua().globals().set("v", rt.unit(7).unwrap()).unwrap();
    rt.lua().globals().set("w", rt.unit(8).unwrap()).unwrap();
    let r = rt.eval("test", "return u == v, u == w").unwrap();
    let r: Vec<_> = r.into_iter().collect();
    assert_eq!(r, vec![mlua::Value::Boolean(true), mlua::Value::Boolean(false)]);
}
