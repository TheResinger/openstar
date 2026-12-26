//! 0x092C RewardProperties and `GameLib.GetOmnibitsBonusInfo` (`FUN_1407087c0`).

use std::rc::Rc;

use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{AccountWeeklyOmnibits, AnyMessage, RewardProperties, RewardPropertyEntry};
use openstar_lua::{GameInfo, GameLib, LuaRuntime, Units};

fn info(rt: &LuaRuntime) -> String {
    let v = rt.eval("t", "local i = GameLib.GetOmnibitsBonusInfo() return i.nWeeklyBonusMax, i.nWeeklyBonusEarned").unwrap();
    v.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

fn entry(property_id: u8, value_type: u8, value: u32) -> RewardPropertyEntry {
    RewardPropertyEntry { property_id, object_id: 0, value_type, value, ..Default::default() }
}

#[test]
fn the_weekly_cap_is_the_formula_times_the_omnibit_cap_property() {
    let mut cap = FormulaRow::default();
    cap.ints[0] = 1500;
    let units = Rc::new(Units::new(Formulas::from_rows([(0x4e3, cap)])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "GameLib = require 'GameLib'").unwrap();
    // No property: the multiplier is 1.
    assert_eq!(info(&rt), "Integer(1500) Integer(0)");
    let m = RewardProperties { entries: vec![entry(33, 0, 2.0f32.to_bits()), entry(14, 1, 1)] };
    assert!(units.apply(&AnyMessage::RewardProperties(m)));
    assert_eq!(info(&rt), "Integer(3000) Integer(0)");
    assert_eq!(units.reward_property_float(14, 0), 1.0, "an integer property reads as 1.0");
    // A later delta replaces the entry.
    let m = RewardProperties { entries: vec![entry(33, 2, 1.5f32.to_bits())] };
    units.apply(&AnyMessage::RewardProperties(m));
    assert_eq!(info(&rt), "Integer(2250) Integer(0)");
    // 0x096F: what the account has earned of it.
    assert!(units.apply(&AnyMessage::AccountWeeklyOmnibits(AccountWeeklyOmnibits { earned: 300 })));
    assert_eq!(info(&rt), "Integer(2250) Integer(300)");
}

#[test]
fn a_player_reward_property_is_its_stored_value_or_its_rows_default() {
    use openstar_lua::reward_property::StaticRewardTables;
    use openstar_lua::AccountItemLib;
    let statics = StaticRewardTables { value_types: [(14, 1), (33, 0), (40, 1)].into_iter().collect(), ..Default::default() };
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_static_reward_tables(statics));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(AccountItemLib::default()).unwrap();
    let read = |p: &str| {
        let code = format!(
            "local t = require('AccountItemLib').GetPlayerRewardProperty({p}) \
             return t.eValueType, t.nValue, type(t.tModifiers), next(t.tModifiers or {{}})"
        );
        rt.eval("t", &code).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
    };
    // Unstored: the row's value type and its default; the default property is 40.
    assert_eq!(read(""), r#"Integer(1) Integer(0) String("table") Nil"#);
    assert_eq!(read("33"), r#"Integer(0) Integer(1) String("table") Nil"#);
    // No row: an empty table.
    assert_eq!(read("99"), r#"Nil Nil String("nil") Nil"#);
    let m = RewardProperties { entries: vec![entry(33, 2, 1.5f32.to_bits()), entry(14, 1, 3)] };
    units.apply(&AnyMessage::RewardProperties(m));
    assert_eq!(read("33"), r#"Integer(2) Number(1.5) String("table") Nil"#);
    assert_eq!(read("14"), r#"Integer(1) Integer(3) String("table") Nil"#);
}

#[test]
fn the_bank_bag_slots_are_the_integer_bank_slots_property() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let slots =
        |rt: &LuaRuntime| format!("{:?}", rt.eval("t", "return require('GameLib').GetNumBankBagSlots()").unwrap());
    assert_eq!(slots(&rt), "MultiValue([Integer(0)])");
    units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![entry(13, 1, 4)] }));
    assert_eq!(slots(&rt), "MultiValue([Integer(4)])");
    // Not an integer: 0.
    units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![entry(13, 0, 4)] }));
    assert_eq!(slots(&rt), "MultiValue([Integer(0)])");
}

#[test]
fn the_reward_property_lists_values_and_names() {
    use openstar_lua::reward_property::{PremiumModifierRow, StaticRewardTables};
    use openstar_lua::AccountItemLib;
    let statics = StaticRewardTables {
        value_types: [(14, 1), (33, 0), (40, 1)].into_iter().collect(),
        names: [(33, "Omnibit Cap".to_string())].into_iter().collect(),
        modifiers: vec![
            PremiumModifierRow { system: 1, tier: 1, property: 33, value_float: 0.5, ..Default::default() },
            PremiumModifierRow { system: 1, tier: 1, property: 14, object: 2, value_int: 3, ..Default::default() },
            PremiumModifierRow { system: 2, tier: 1, property: 40, value_int: 3, ..Default::default() },
        ],
    };
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_static_reward_tables(statics));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(AccountItemLib::default()).unwrap();
    let eval = |code: &str| {
        let code = format!("local A = require('AccountItemLib') {code}");
        rt.eval("t", &code).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
    };
    assert_eq!(eval("return A.GetRewardPropertyName(33)"), r#"String("Omnibit Cap")"#);
    assert_eq!(eval("return A.GetRewardPropertyName(14)"), r#"String("")"#);
    assert_eq!(eval("return A.GetRewardPropertyName(99)"), "Nil");

    // The character's tree: 0x092C's entries in key order.
    assert_eq!(eval("return #A.GetPlayerRewardProperties()"), "Integer(0)");
    let m = RewardProperties { entries: vec![entry(33, 2, 1.5f32.to_bits()), entry(14, 1, 3)] };
    assert!(units.apply(&AnyMessage::RewardProperties(m)));
    assert_eq!(
        eval("local l = A.GetPlayerRewardProperties() return #l, l[1].eRewardProperty, l[1].nValue, l[2].nObjectId, l[2].nValue"),
        "Integer(2) Integer(14) Integer(3) Integer(0) Number(1.5)"
    );
    assert_eq!(eval("return A.GetPlayerRewardPropertyValue(33)"), "Number(1.5)");
    assert_eq!(eval("return A.GetPlayerRewardPropertyValue(14, 5)"), "Integer(0)");
    assert_eq!(eval("return A.GetPlayerRewardPropertyValue(99)"), "");

    // A tier's static tree: the premium system's modifiers only.
    assert_eq!(
        eval("local l = A.GetStaticRewardPropertiesForTier(1) return #l, l[1].eRewardProperty, l[1].nObjectId, l[1].nValue, l[2].nValue"),
        "Integer(2) Integer(14) Integer(2) Integer(3) Number(1.5)"
    );
    assert_eq!(eval("return #A.GetStaticRewardPropertiesForTier(0)"), "Integer(0)");
}

#[test]
fn the_xp_bonus_is_a_modifier_of_owner_type_3_on_the_xp_multiplier() {
    use openstar_lua::openstar_wire::RewardPropertyModifier;
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "GameLib = require 'GameLib'").unwrap();
    let has = |rt: &LuaRuntime| format!("{:?}", rt.eval("t", "return GameLib.HasXPBonus()").unwrap());
    assert_eq!(has(&rt), "MultiValue([Boolean(false)])");
    let modifier = |owner_type| RewardPropertyModifier { owner_type, value_type: 0, ..Default::default() };
    let with = |modifiers| RewardPropertyEntry { property_id: 1, value_type: 0, value: 1.5f32.to_bits(), modifiers, ..Default::default() };
    units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![with(vec![modifier(2)])] }));
    assert_eq!(has(&rt), "MultiValue([Boolean(false)])");
    units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![with(vec![modifier(2), modifier(3)])] }));
    assert_eq!(has(&rt), "MultiValue([Boolean(true)])");
    // The bonus data table is never filled: `{ [0] = {} }`.
    assert_eq!(
        format!("{:?}", rt.eval("t", "local t = GameLib.GetXpBonusData(2) return type(t[0]), next(t[0]), #t").unwrap()),
        r#"MultiValue([String("table"), Nil, Integer(0)])"#
    );
    assert!(rt.eval("t", "GameLib.GetXpBonusData('x')").is_err());
}
