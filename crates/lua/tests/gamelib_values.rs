//! Small `GameLib` natives over game formulas, reward properties, currencies and the match state:
//! `GetLevelUpFanfareDuration` (`FUN_140703c60`), `GetNumInventoryBagSlots` (`FUN_1406f8d40`), `GetDyeUnlockLevel` /
//! `CanDye` (`FUN_1406f9b60` / `FUN_1406f9ba0`), `CurrencyCap` (`FUN_1406f7a40`) and `InRatedPvpMatch`
//! (`0x140701340`).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{
    AccountEntitlementUpdate, AnyMessage, QueueState, RewardProperties, RewardPropertyEntry,
};
use openstar_lua::{CurrencyData, CurrencyRow, GameInfo, GameLib, LuaRuntime, UnitState, Units};

fn formula(id: u32, value: u32) -> (u32, FormulaRow) {
    let mut row = FormulaRow::default();
    row.ints[0] = value;
    (id, row)
}

fn runtime(formulas: Formulas) -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(formulas));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    let currencies = HashMap::from([(1, CurrencyRow::default()), (3, CurrencyRow { cap: 250, ..Default::default() })]);
    rt.attach_currencies(Rc::new(CurrencyData { currencies, ..Default::default() }));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "GameLib = require 'GameLib'").unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

#[test]
fn formula_defaults_and_rows() {
    let (rt, _) = runtime(Formulas::from_rows([]));
    assert_eq!(
        eval(&rt, "return GameLib.GetLevelUpFanfareDuration(), GameLib.GetDyeUnlockLevel(), GameLib.CanDye()"),
        ["Integer(5)", "Integer(0)", "Boolean(true)"]
    );
    let (rt, units) = runtime(Formulas::from_rows([formula(990, 45000), formula(1002, 10)]));
    assert_eq!(
        eval(&rt, "return GameLib.GetLevelUpFanfareDuration(), GameLib.GetDyeUnlockLevel(), GameLib.CanDye()"),
        // 45000 * 0.001 in f32.
        ["Number(45.000003814697266)", "Integer(10)", "Boolean(false)"]
    );
    units.insert(1, UnitState { level: 10, ..UnitState::default() });
    units.set_player(Some(1));
    assert_eq!(eval(&rt, "return GameLib.CanDye()"), ["Boolean(true)"]);
}

#[test]
fn inventory_bag_slots_are_reward_property_26() {
    let (rt, units) = runtime(Formulas::from_rows([]));
    assert_eq!(eval(&rt, "return GameLib.GetNumInventoryBagSlots()"), ["Integer(0)"]);
    let entry = RewardPropertyEntry { property_id: 26, object_id: 0, value_type: 1, value: 4, ..Default::default() };
    units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![entry] }));
    assert_eq!(eval(&rt, "return GameLib.GetNumInventoryBagSlots()"), ["Integer(4)"]);
}

#[test]
fn currency_caps() {
    let (rt, units) = runtime(Formulas::from_rows([formula(1115, 700_000)]));
    let caps = "local function c(t) local m = GameLib.CurrencyCap(t) \
                return m:GetAmount() .. '/' .. m:GetMoneyType() end \
                return c(1), c(2), c(3), c('3'), c(9)";
    assert_eq!(
        eval(&rt, caps),
        [
            "String(\"700000/1\")",
            "String(\"5000/2\")",
            "String(\"250/3\")",
            "String(\"250/3\")",
            // i64::MAX as a Lua 5.1 number.
            "String(\"9.2233720368548e+18/9\")"
        ]
    );
    // Entitlement 14 lifts the credit and type-2 caps.
    units.apply(&AnyMessage::AccountEntitlementUpdate(AccountEntitlementUpdate { entitlement_id: 14, count: 1 }));
    let both = "return GameLib.CurrencyCap(1):GetAmount() == GameLib.CurrencyCap(2):GetAmount()";
    assert_eq!(eval(&rt, both), ["Boolean(true)"]);
}

#[test]
fn rated_matches() {
    let (rt, units) = runtime(Formulas::from_rows([]));
    let rated = |rt: &LuaRuntime| eval(rt, "return GameLib.InRatedPvpMatch()");
    assert_eq!(rated(&rt), ["Boolean(false)"]);
    for (match_type, expected) in [(3, true), (5, true), (6, false), (1, false)] {
        let m =
            QueueState { update_code: 2, current_match_type: match_type, role_check_type: 16, ..Default::default() };
        units.apply(&AnyMessage::QueueState(m));
        assert_eq!(rated(&rt), [format!("Boolean({expected})")], "match type {match_type}");
    }
}
