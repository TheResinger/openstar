//! `CostumesLib.GetCostumeIndex`, `GetCostumeCount`, `GetCostumeMaxCount`, `SetCostumeIndex` and its cooldown, the
//! Holo-Wardrobe's unlocked items (`GetUnlockItemCount`, `GetUnlockedSlotItems`), and the static per-tier reward
//! properties `GetCostumeMaxCount` and `AccountItemLib.GetStaticRewardPropertyForTier` read (`FUN_140436310`).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::account_inventory::{AccountItemTables, EntitlementRow};
use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{
    AnyMessage, CharacterInitialize, CostumeItemUnlockBatchResult, CostumeItemUnlockSingleResult,
    CostumeUnlockedItemsSnapshot, RewardProperties, RewardPropertyEntry, SetActiveCostumeIndex,
};
use openstar_lua::reward_property::{PremiumModifierRow, StaticRewardTables};
use openstar_lua::{AccountItemLib, ClientRequest, CostumesLib, Item2Row, ItemData, ItemKindRow, LuaRuntime, Units};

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
        ..Default::default()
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
            ..Default::default()
        };
        let units = Units::new(Formulas::from_rows([])).with_static_reward_tables(statics);
        let (k, v) = units.static_reward_property(1, 5, 0, true).unwrap();
        assert_eq!((k, f32::from_bits(v)), (kind, expect));
    }
}

#[test]
fn the_static_reward_property_of_a_tier_counts_entitlements_unless_told_not_to() {
    let (mut rt, _units) = runtime();
    rt.register(AccountItemLib::default()).unwrap();
    let read = |args: &str| {
        let code = format!(
            "local t = require('AccountItemLib').GetStaticRewardPropertyForTier({args}) \
             return t.eValueType, t.nValue, type(t.tModifiers)"
        );
        eval(&rt, &code)
    };
    // CostumeSlots at tier 0 and tier 1 (carried), with the entitlement's 8 unless the fourth argument is true.
    assert_eq!(read("0, 11"), r#"Integer(1) Integer(12) String("table")"#);
    assert_eq!(read("1, 11, nil, true"), r#"Integer(1) Integer(4) String("table")"#);
    // Only the boolean true leaves the entitlements out; tiers above the highest are clamped.
    assert_eq!(read("5, 11, 0, 1"), r#"Integer(1) Integer(12) String("table")"#);
    // No modifier and no `RewardProperty.tbl` row (the default property is 40): an empty table.
    assert_eq!(read(""), r#"Nil Nil String("nil")"#);
}

fn set_index(rt: &LuaRuntime, n: i32) -> String {
    eval(rt, &format!("return CostumesLib.SetCostumeIndex({n})"))
}

#[test]
fn setting_the_costume_index_checks_the_slots_and_the_cooldown() {
    let (rt, units) = runtime();
    rt.eval(
        "t",
        "done = 0 H = {} function H:Done() done = done + 1 end \
         Apollo.RegisterEventHandler('CostumeCooldownComplete', 'Done', H)",
    )
    .unwrap();
    // No `CostumeSlots` yet: any slot is past the count (4); none is the active one already (1); 13 is too high (2).
    assert_eq!(set_index(&rt, 1), "Integer(4)");
    assert_eq!(set_index(&rt, 0), "Integer(1)");
    assert_eq!(set_index(&rt, 13), "Integer(2)");
    let entry = RewardPropertyEntry { property_id: 11, object_id: 0, value_type: 1, value: 4, ..Default::default() };
    units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![entry] }));
    units.set_clock(1000);
    assert_eq!(set_index(&rt, 3), "Integer(0)");
    assert_eq!(eval(&rt, "return CostumesLib.GetCostumeIndex()"), "Integer(3)");
    assert_eq!(
        units.drain_requests(),
        vec![ClientRequest::SetCostumeIndex(SetActiveCostumeIndex { costume_index: 2 })]
    );
    // The 15 s cooldown: another change is refused (5) until it ends.
    assert_eq!(set_index(&rt, 4), "Integer(5)");
    assert_eq!(set_index(&rt, 5), "Integer(4)", "the slot count is checked first");
    units.set_clock(7000);
    assert_eq!(eval(&rt, "return CostumesLib.GetCostumeCooldownTimeRemaining()"), "Integer(9)");
    units.set_clock(16000);
    rt.fire_unit_events();
    assert_eq!(eval(&rt, "return done, CostumesLib.GetCostumeCooldownTimeRemaining()"), "Integer(1) Integer(0)");
    assert_eq!(set_index(&rt, 0), "Integer(0)");
    assert_eq!(
        units.drain_requests(),
        vec![ClientRequest::SetCostumeIndex(SetActiveCostumeIndex { costume_index: -1 })]
    );
}

const CHEST: u32 = 10;
const SHIRT: u32 = 11;
const ROBE: u32 = 12;
const GUN: u32 = 20;
const POTION: u32 = 30;

/// Wardrobe items: three chest pieces (`ItemSlot` 1), one needing a proficiency the player lacks and one a race it
/// is not; a weapon (`ItemSlot` 20) needing that proficiency; and a potion with no slot.
fn wardrobe_items() -> ItemData {
    let row = |id, item_type, category, race_required| Item2Row {
        id,
        item_type,
        category,
        race_required,
        max_stack: 1,
        ..Item2Row::default()
    };
    let rows = [row(CHEST, 1, 0, 0), row(SHIRT, 1, 5, 0), row(ROBE, 1, 0, 1), row(GUN, 2, 5, 0), row(POTION, 3, 0, 0)];
    let types = HashMap::from([
        (1, ItemKindRow { flags: 0x400, item_slot: 1, ..Default::default() }),
        (2, ItemKindRow { flags: 0x400, item_slot: 20, ..Default::default() }),
        (3, ItemKindRow { flags: 4, ..Default::default() }),
    ]);
    let categories = HashMap::from([(5, ItemKindRow { proficiency: 7, ..Default::default() })]);
    let slots = HashMap::from([(1, 1), (20, 2)]);
    let mut d = ItemData::from_rows(&rows, types, categories, HashMap::new(), slots);
    d.proficiencies.insert(7, 4);
    d
}

fn wardrobe() -> (LuaRuntime, Rc<Units>) {
    let mut limit = FormulaRow::default();
    limit.ints[0] = 500;
    let units = Rc::new(Units::new(Formulas::from_rows([(0x4b3, limit)])));
    let items = wardrobe_items();
    units.set_costume_items(&items);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(items));
    rt.register(CostumesLib).unwrap();
    rt.eval(
        "t",
        "CostumesLib = require 'CostumesLib' seen = '' H = {} \
         function H:Unlock(item, result) seen = seen .. 'U' .. item:GetItemId() .. ':' .. result .. ' ' end \
         function H:Forget(item, result) seen = seen .. 'F' .. item:GetItemId() .. ':' .. result .. ' ' end \
         Apollo.RegisterEventHandler('CostumeUnlockResult', 'Unlock', H) \
         Apollo.RegisterEventHandler('CostumeForgetResult', 'Forget', H) \
         function ids(slot, all) \
           local s = '' for _, i in ipairs(CostumesLib.GetUnlockedSlotItems(slot, all)) do s = s .. i:GetItemId() .. ' ' end \
           return s end",
    )
    .unwrap();
    (rt, units)
}

#[test]
fn the_unlocked_items_are_kept_by_costume_slot() {
    let (rt, units) = wardrobe();
    let count = |rt: &LuaRuntime| eval(rt, "local t = CostumesLib.GetUnlockItemCount() return t.nCurrent, t.nMax");
    assert_eq!(count(&rt), "Integer(0) Integer(500)");
    // The snapshot keeps the ids with a costume slot (not the potion or an unknown id), once each.
    let snapshot = CostumeUnlockedItemsSnapshot { item_ids: vec![GUN, ROBE, CHEST, POTION, 99, CHEST] };
    assert!(units.apply(&AnyMessage::CostumeUnlockedItemsSnapshot(snapshot)));
    assert_eq!(count(&rt), "Integer(3) Integer(500)");
    // Slot 1: the robe (a race the player is not) is listed all the same; the weapon lacks the proficiency.
    assert_eq!(eval(&rt, "return ids(1), ids(20), ids(20, true), ids(2), ids(7)"),
        r#"String("10 12 ") String("") String("20 ") String("") String("")"#);
    // An unlock adds the item and fires; an error only fires; the potion's success does nothing, its error fires.
    let single = |item_id, result| AnyMessage::CostumeItemUnlockSingleResult(CostumeItemUnlockSingleResult { item_id, result });
    units.apply(&single(SHIRT, 0));
    units.apply(&single(CHEST, 2));
    units.apply(&single(POTION, 0));
    units.apply(&single(POTION, 3));
    units.apply(&single(99, 1));
    // A forget removes it; forget errors fire `CostumeForgetResult`.
    let batch = |result, item_ids| {
        AnyMessage::CostumeItemUnlockBatchResult(CostumeItemUnlockBatchResult { result, item_ids })
    };
    units.apply(&batch(4, vec![CHEST, GUN]));
    units.apply(&batch(8, vec![ROBE]));
    rt.fire_unit_events();
    assert_eq!(eval(&rt, "return seen"), r#"String("U11:0 U10:2 U30:3 F10:4 F20:4 F12:8 ")"#);
    assert_eq!(eval(&rt, "return ids(1, true)"), r#"String("11 12 ")"#);
    assert_eq!(count(&rt), "Integer(2) Integer(500)");
}

#[test]
fn a_static_reward_property_value_for_a_tier() {
    use openstar_lua::reward_property::PremiumModifierRow as Row;
    let (mut statics, accounts) = tables();
    // A float property (type 0) with a tier-0 modifier only, an untouched product property (type 2) and one of an
    // unknown value type.
    statics.modifiers.push(Row { system: 1, property: 12, value_float: 0.5, ..Default::default() });
    statics.value_types.extend([(12, 0), (13, 2), (14, 5)]);
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_account_item_tables(accounts)
            .with_static_reward_tables(statics),
    );
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(AccountItemLib::default()).unwrap();
    let read = |args: &str| {
        let code = format!(
            "local A = require('AccountItemLib') \
             return select('#', A.GetStaticRewardPropertyValueForTier({args})), \
             A.GetStaticRewardPropertyValueForTier({args})"
        );
        eval(&rt, &code)
    };
    // CostumeSlots: the integer, with the entitlement's 8 unless the fourth argument is the boolean true.
    assert_eq!(read("0, 11"), "Integer(1) Integer(12)");
    assert_eq!(read("1, 11, nil, true"), "Integer(1) Integer(4)");
    assert_eq!(read("5, 11, 0, 1"), "Integer(1) Integer(12)");
    // The float property: 1 + 0.5 at tier 0; at tier 1 no modifier (not carried), so 1.0.
    assert_eq!(read("0, 12"), "Integer(1) Number(1.5)");
    assert_eq!(read("1, 12"), "Integer(1) Integer(1)");
    assert_eq!(read("0, 13"), "Integer(1) Integer(1)");
    // No `RewardProperty.tbl` row (the default type is 40), or another value type: nil.
    assert_eq!(read(""), "Integer(1) Nil");
    assert_eq!(read("0, 14"), "Integer(1) Nil");
}

#[test]
fn no_mannequin_costume_without_housing() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(CostumesLib).unwrap();
    let r = rt.eval("t", "return require('CostumesLib').GetActiveMannequinCostume()").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Nil])");
}
