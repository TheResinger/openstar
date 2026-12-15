//! 0x092C RewardProperties and `GameLib.GetOmnibitsBonusInfo` (`FUN_1407087c0`).

use std::rc::Rc;

use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{AnyMessage, RewardProperties, RewardPropertyEntry};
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
}
