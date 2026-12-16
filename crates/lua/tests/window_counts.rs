//! The counts and checks the in-game windows ask for when they open: `AchievementsLib.GetAchievementPoints`
//! (0x00AE / 0x00AF), `QuestLib.GetMaxCount`, `GuildLib.CanCreate` (0x092C) and `AbilityBook.GetNumUnlockedSpecs`
//! (0x019D).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{
    AchievementList, AchievementRecord, AchievementUpdate, ActionSet, AnyMessage, RewardProperties, RewardPropertyEntry,
};
use openstar_lua::{AbilityBookLib, AchievementRow, AchievementsLib, GuildLib, LuaRuntime, QuestLogLib, Units};

fn runtime(units: Units) -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(units);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(AchievementsLib).unwrap();
    rt.register(QuestLogLib).unwrap();
    rt.register(GuildLib).unwrap();
    rt.register(AbilityBookLib).unwrap();
    rt.eval("t", "A = require 'AchievementsLib' Q = require 'QuestLib' G = require 'GuildLib' B = require 'AbilityBook'")
        .unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

fn record(id: u16, completed: u64) -> AchievementRecord {
    AchievementRecord { achievement_id: id, value_a: 0, value_b: 0, value_c: completed }
}

#[test]
fn achievement_points_add_up_from_completed_records() {
    let rows = HashMap::from([
        (1, AchievementRow { flags: 0, point_enum: 1, ..Default::default() }),
        (2, AchievementRow { flags: 0, point_enum: 3, ..Default::default() }),
        // No points.
        (3, AchievementRow { flags: 2, point_enum: 3, ..Default::default() }),
        // A guild achievement.
        (4, AchievementRow { flags: 4, point_enum: 2, ..Default::default() }),
    ]);
    let (rt, units) = runtime(Units::new(Formulas::from_rows([])).with_achievements(rows));
    let points = "return A.GetAchievementPoints()";
    assert_eq!(eval(&rt, points), "Integer(0)");
    // Incomplete records and ids without a row add nothing.
    let list = vec![record(1, 5), record(2, 0), record(3, 5), record(4, 5), record(9, 5)];
    units.apply(&AnyMessage::AchievementList(AchievementList { achievements: list }));
    assert_eq!(eval(&rt, points), "Integer(10)");
    assert_eq!(units.achievement_points(), (10, 25));
    // Completing one adds its points; a revoke takes none away.
    units.apply(&AnyMessage::AchievementUpdate(AchievementUpdate { flag: false, achievements: vec![record(2, 7)] }));
    assert_eq!(eval(&rt, points), "Integer(60)");
    units.apply(&AnyMessage::AchievementUpdate(AchievementUpdate { flag: true, achievements: vec![record(2, 7)] }));
    assert_eq!(eval(&rt, points), "Integer(60)");
}

#[test]
fn the_quest_log_size_comes_from_formula_655() {
    let (rt, _) = runtime(Units::new(Formulas::from_rows([])));
    assert_eq!(eval(&rt, "return Q.GetMaxCount()"), "Integer(40)");
    let mut row = FormulaRow::default();
    row.ints[0] = 30;
    let (rt, _) = runtime(Units::new(Formulas::from_rows([(655, row)])));
    assert_eq!(eval(&rt, "return Q.GetMaxCount()"), "Integer(30)");
}

#[test]
fn a_guild_can_be_created_with_the_guild_create_property() {
    let (rt, units) = runtime(Units::new(Formulas::from_rows([])));
    assert_eq!(eval(&rt, "return G.CanCreate(1)"), "Boolean(false)");
    let entry = |object_id, value| RewardPropertyEntry { property_id: 21, object_id, value_type: 1, value, ..Default::default() };
    units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![entry(2, 1)] }));
    assert_eq!(eval(&rt, "return G.CanCreate(1), G.CanCreate(2)"), "Boolean(false) Boolean(true)");
    units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![entry(0, 1)] }));
    assert_eq!(eval(&rt, "return G.CanCreate(1)"), "Boolean(true)");
}

#[test]
fn unlocked_specs_are_the_action_sets_with_bit_0() {
    let (rt, units) = runtime(Units::new(Formulas::from_rows([])));
    assert_eq!(eval(&rt, "return B.GetNumUnlockedSpecs()"), "Integer(0)");
    for (index, flags) in [(0, 1), (1, 3), (2, 2)] {
        units.apply(&AnyMessage::ActionSet(ActionSet { action_set_index: index, set_flags: flags, result: 1, entries: vec![] }));
    }
    assert_eq!(eval(&rt, "return B.GetNumUnlockedSpecs()"), "Integer(2)");
}
