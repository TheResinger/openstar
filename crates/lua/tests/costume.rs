//! `CostumesLib.GetCostumeIndex`, `GetCostumeCount` and `GetCostumeMaxCount`, and the static per-tier reward
//! properties `GetCostumeMaxCount` reads (`FUN_140436310`).

use std::rc::Rc;

use openstar_lua::account_inventory::{AccountItemTables, EntitlementRow};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, CharacterInitialize, RewardProperties, RewardPropertyEntry};
use openstar_lua::reward_property::{PremiumModifierRow, StaticRewardTables};
use openstar_lua::{CostumesLib, LuaRuntime, Units};

/// The West build's `CostumeSlots` rows (`RewardPropertyPremiumModifier.tbl` 21..23): a base of 4 and
/// `Entitlement.tbl` 3's `maxCount` (8), both carried to tier 1, and a `VIP` row of another system.
fn tables() -> (StaticRewardTables, AccountItemTables) {
    let row = |system, value_int, entitlement| PremiumModifierRow {
        system,
        tier: 0,
        property: 11,
        object: 0,
        value_int,
        value_float: if entitlement != 0 { 1.0 } else { 0.0 },
        entitlement,
        flags: 1,
    };
    let statics = StaticRewardTables {
        modifiers: vec![row(1, 4, 0), row(1, 0, 3), row(2, 12, 0)],
        value_types: [(11, 1)].into_iter().collect(),
    };
    let mut accounts = AccountItemTables::default();
    accounts.entitlements.insert(3, EntitlementRow { max_count: 8, ..Default::default() });
    (statics, accounts)
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let (statics, accounts) = tables();
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_account_item_tables(accounts)
            .with_static_reward_tables(statics),
    );
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(CostumesLib).unwrap();
    rt.eval("t", "CostumesLib = require 'CostumesLib'").unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    let v = rt.eval("t", code).unwrap();
    v.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

#[test]
fn the_costume_index_is_character_initialize_plus_one() {
    let (rt, units) = runtime();
    // Before 0x025E: none.
    assert_eq!(eval(&rt, "return CostumesLib.GetCostumeIndex()"), "Integer(0)");
    let mut init = CharacterInitialize::default();
    init.unknown_d8_to_e0[0] = 2;
    units.apply(&AnyMessage::CharacterInitialize(init.clone()));
    assert_eq!(eval(&rt, "return CostumesLib.GetCostumeIndex()"), "Integer(3)");
    init.unknown_d8_to_e0[0] = u32::MAX;
    units.apply(&AnyMessage::CharacterInitialize(init));
    assert_eq!(eval(&rt, "return CostumesLib.GetCostumeIndex()"), "Integer(0)");
}

#[test]
fn the_costume_count_is_the_costume_slots_property() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return CostumesLib.GetCostumeCount()"), "Integer(0)");
    let entry = |value_type, value| RewardPropertyEntry { property_id: 11, object_id: 0, value_type, value, ..Default::default() };
    units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![entry(1, 6)] }));
    assert_eq!(eval(&rt, "return CostumesLib.GetCostumeCount()"), "Integer(6)");
    // Not an integer: 0.
    units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![entry(0, 6)] }));
    assert_eq!(eval(&rt, "return CostumesLib.GetCostumeCount()"), "Integer(0)");
}

#[test]
fn the_max_count_counts_the_entitlement_at_every_tier() {
    let (rt, units) = runtime();
    // Tier 1 (the highest, and the default) has the carried rows: 4 + 8.
    assert_eq!(eval(&rt, "return CostumesLib.GetCostumeMaxCount()"), "Integer(12)");
    assert_eq!(eval(&rt, "return CostumesLib.GetCostumeMaxCount(0)"), "Integer(12)");
    assert_eq!(eval(&rt, "return CostumesLib.GetCostumeMaxCount(7)"), "Integer(12)");
    // Without entitlements the tree has the base alone; another property is absent.
    assert_eq!(units.static_reward_property(1, 11, 0, false), Some((1, 4)));
    assert_eq!(units.static_reward_property(1, 29, 0, true), None);
}

#[test]
fn float_properties_combine_by_their_value_type() {
    let row = |tier, value_float, flags| PremiumModifierRow {
        system: 1,
        tier,
        property: 5,
        object: 0,
        value_float,
        flags,
        ..Default::default()
    };
    for (kind, expect) in [(0, 1.0 + 0.5 + 0.25), (2, 0.5 * 0.25)] {
        let statics = StaticRewardTables {
            // The tier-0 row is not carried (no flag 1); a neutral modifier (0 or 1) is dropped.
            modifiers: vec![row(0, 3.0, 0), row(1, 0.5, 0), row(1, 0.25, 0), row(1, if kind == 0 { 0.0 } else { 1.0 }, 0)],
            value_types: [(5, kind)].into_iter().collect(),
        };
        let units = Units::new(Formulas::from_rows([])).with_static_reward_tables(statics);
        let (k, v) = units.static_reward_property(1, 5, 0, true).unwrap();
        assert_eq!((k, f32::from_bits(v)), (kind, expect));
    }
}
