//! `CraftingLib`'s runecrafting natives over synthetic rune tables.

use std::rc::Rc;

use openstar_lua::crafting::CraftingTables;
use openstar_lua::item::{ItemDef, ItemKindRow};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, ItemAdd, ItemLocation, ItemRecord};
use openstar_lua::runecrafting::{ItemSetRow, RuneItem, RuneProperty, RuneTables, SetBonusRow};
use openstar_lua::tradeskill::{SchematicRow, TradeskillDef};
use openstar_lua::{CraftingLib, ItemData, LuaRuntime, Units};

const SHARD: u32 = 900;

/// Five rune schematics and one of another tradeskill:
/// - 101: fire (mask 1), level 20, head (slot flags 2), needs 2 shards;
/// - 102: fire, level 30, no slot flags, needs 5 shards;
/// - 103: fusion (0x7f), level 30, chest (slot flags 4);
/// - 104: set 7 (power 2), level 30, for class 2 (bit 1), head;
/// - 105: fire, level 30, a sub-recipe (parent 102);
/// - 106: tradeskill 3, never a rune schematic.
fn runtime() -> (LuaRuntime, Rc<Units>) {
    let mut d = ItemData::default();
    let mut item = |id: u32, name: &str, power_level, quality, slot_flags, class_required| {
        let def = ItemDef {
            id,
            family: 33,
            item_type: 300,
            quality,
            power_level,
            slot_flags,
            class_required,
            name_text: id,
            ..ItemDef::default()
        };
        d.items.insert(id, def);
        d.texts.insert(id, name.to_string());
    };
    item(1, "Fire Rune", 20, 2, 2, 0);
    item(2, "Greater Fire Rune", 30, 3, 0, 0);
    item(3, "Fusion Rune", 30, 2, 4, 0);
    item(4, "Set Rune", 30, 2, 2, 2);
    item(5, "Fire Variant", 30, 2, 0, 0);
    item(6, "Not A Rune", 30, 2, 0, 0);
    d.items.insert(SHARD, ItemDef { id: SHARD, ..ItemDef::default() });
    d.types.insert(300, ItemKindRow { text_id: 3000, ..ItemKindRow::default() });
    d.texts.insert(3000, "Rune".to_string());

    let mut runes = RuneTables::default();
    let mut rune = |id, power_level, set, set_power, element_mask| {
        runes.runes.insert(id, RuneItem { power_level, set, set_power, element_mask });
    };
    rune(1, 20, 0, 0, 1);
    rune(2, 30, 0, 0, 1);
    rune(3, 30, 0, 0, 0x7f);
    rune(4, 30, 7, 2, 0x7f);
    rune(5, 30, 0, 0, 1);
    runes.slots = vec![(1, 2), (2, 4), (3, 0)];
    runes.properties = vec![
        RuneProperty {
            id: 5, flags: 4, group_mask: 1, name: "Brutality".into(), tooltip_order: 9,
            ..Default::default()
        },
        RuneProperty {
            id: 3, flags: 4, group_mask: 2, name: "Finesse".into(), tooltip_order: 8,
            ..Default::default()
        },
        RuneProperty { id: 4, flags: 0, group_mask: 1, ..RuneProperty::default() },
        RuneProperty {
            id: 0xaf, flags: 4, group_mask: 0, name: "Crit".into(), tooltip_order: 2,
            ..Default::default()
        },
    ];
    runes.item_sets.insert(7, ItemSetRow { name: "Fiery".into(), bonuses: [70, 71, 72, 0, 0, 0, 0, 0, 0, 0, 0, 0] });
    runes.set_bonuses.insert(70, SetBonusRow { required_power: 2, property: 0xaf, scalar: 1.0, offset: 0.05, spell: 0 });
    runes.set_bonuses.insert(71, SetBonusRow { required_power: 6, spell: 4000, ..SetBonusRow::default() });
    runes.set_bonuses.insert(72, SetBonusRow { required_power: 9, ..SetBonusRow::default() });
    let row = |tradeskill, output, tier, parent, cost| SchematicRow {
        tradeskill,
        output,
        tier,
        parent,
        materials: [SHARD, 0, 0, 0, 0],
        costs: [cost, 0, 0, 0, 0],
        ..SchematicRow::default()
    };
    let rows = [
        (101, row(22, 1, 1, 0, 2)),
        (102, row(22, 2, 1, 0, 5)),
        (103, row(22, 3, 1, 0, 1)),
        (104, row(22, 4, 1, 0, 1)),
        (105, row(22, 5, 1, 102, 1)),
        (106, row(3, 6, 1, 0, 0)),
    ];
    runes.index_schematics(rows);

    let mut tables = CraftingTables { runes, ..CraftingTables::default() };
    tables.tradeskill.tradeskills.insert(22, TradeskillDef::default());
    tables.tradeskill.index_schematics(rows);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_crafting_tables(tables));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(d));
    rt.register(CraftingLib).unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    let r = rt.eval("t", &format!("local C = require('CraftingLib') {code}")).unwrap();
    format!("{r:?}")
}

fn shards(units: &Units, count: u32) {
    let item = ItemRecord {
        item_guid: 1,
        item_id: SHARD,
        location: ItemLocation { location: 1, slot: 0 },
        stack_count: count,
        durability: 1.0,
        ..ItemRecord::default()
    };
    assert!(units.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 49 })));
}

#[test]
fn levels_are_the_rune_schematics_power_levels() {
    let (rt, _) = runtime();
    assert_eq!(eval(&rt, "return unpack(C.GetRunecraftingLevels())"), "MultiValue([Integer(20), Integer(30)])");
}

#[test]
fn rune_sets_with_their_bonuses() {
    let (rt, _) = runtime();
    let r = eval(
        &rt,
        "local s = C.GetRuneSets() local b = s[1].arBonuses \
         return #s, s[1].nSetId, s[1].strName, s[1].nMaxPower, #b, b[1].nPower, b[1].strName, b[1].bPercentage, \
         b[1].nValue, b[1].nScalar, b[1].eProperty, b[1].nSortOrder, b[2].nPower, b[2].splBonus ~= nil, s[1].nPower",
    );
    assert_eq!(
        r,
        "MultiValue([Integer(1), Integer(7), String(\"Fiery\"), Integer(6), Integer(2), Integer(2), \
         String(\"Crit\"), Boolean(true), Integer(5), Integer(1), Integer(175), Integer(2), \
         Integer(6), Boolean(true), Nil])"
    );
    // The set rune requires class 2: class 1 has no set, class 2 has it.
    assert_eq!(eval(&rt, "return #C.GetRuneSets(1), #C.GetRuneSets(2)"), "MultiValue([Integer(0), Integer(1)])");
}

#[test]
fn schematic_lists_filter_and_sort() {
    let (rt, units) = runtime();
    let ids = "local s = {} for i, e in ipairs(l) do s[i] = e.nSchematicId end return unpack(s)";
    // Fire (type 7): 102 (level 30) before 101 (level 20); 105 is a sub-recipe.
    assert_eq!(
        eval(&rt, &format!("local l = C.GetRunecraftingSchematicList(7, 0, false, 0) {ids}")),
        "MultiValue([Integer(102), Integer(101)])"
    );
    assert_eq!(eval(&rt, &format!("local l = C.GetRunecraftingSchematicList(7, 20) {ids}")), "MultiValue([Integer(101)])");
    // Slot 2 (chest): the fire rune with no slot flags fits, the head one does not.
    assert_eq!(
        eval(&rt, &format!("local l = C.GetRunecraftingSchematicList(7, 0, false, 2) {ids}")),
        "MultiValue([Integer(102)])"
    );
    assert_eq!(eval(&rt, &format!("local l = C.GetRunecraftingSchematicList(13) {ids}")), "MultiValue([Integer(103)])");
    assert_eq!(eval(&rt, &format!("local l = C.GetRuneSetSchematicList(7) {ids}")), "MultiValue([Integer(104)])");
    assert_eq!(eval(&rt, &format!("local l = C.GetRunecraftingSchematicList(8) {ids}")), "MultiValue([])");
    // Craftable only: 2 shards make 101 but not 102.
    assert_eq!(eval(&rt, &format!("local l = C.GetRunecraftingSchematicList(7, 0, true) {ids}")), "MultiValue([])");
    shards(&units, 2);
    assert_eq!(eval(&rt, &format!("local l = C.GetRunecraftingSchematicList(7, 0, true) {ids}")), "MultiValue([Integer(101)])");
    let r = eval(
        &rt,
        "local e = C.GetRunecraftingSchematicList(7)[1] \
         return e.strName, e.eItemType, e.eTier, e.bIsKnown, e.bIsOneUse, e.bIsUniversal, e.strItemTypeName, #e.tSubRecipes",
    );
    assert_eq!(
        r,
        "MultiValue([String(\"Greater Fire Rune\"), Integer(300), Integer(1), Boolean(false), Boolean(false), \
         Boolean(false), String(\"Rune\"), Integer(0)])"
    );
}

#[test]
fn schematic_filters_count_levels_craftability_and_slots() {
    let (rt, units) = runtime();
    shards(&units, 2);
    let r = eval(
        &rt,
        "local f = C.GetRunecraftingSchematicFilters(7) local o = {} \
         for _, l in ipairs(f.arLevels) do o[#o + 1] = l.nLevel o[#o + 1] = l.nCount end \
         for _, c in ipairs(f.arCan) do o[#o + 1] = c.bCanCraft o[#o + 1] = c.nCount end \
         for _, s in ipairs(f.arSlots) do o[#o + 1] = s.eSlotId o[#o + 1] = s.nCount end \
         return unpack(o)",
    );
    // 101 (20, craftable, head), 102 and 105 (30, not craftable / craftable, any slot).
    assert_eq!(
        r,
        "MultiValue([Integer(20), Integer(1), Integer(30), Integer(2), Boolean(false), Integer(1), \
         Boolean(true), Integer(2), Integer(1), Integer(3), Integer(2), Integer(2)])"
    );
    assert_eq!(
        eval(&rt, "local f = C.GetRuneSetSchematicFilters(7) return #f.arLevels, f.arSlots[1].eSlotId, #f.arSlots"),
        "MultiValue([Integer(1), Integer(1), Integer(1)])"
    );
}

#[test]
fn property_ids_split_by_element() {
    let (rt, _) = runtime();
    let r = eval(
        &rt,
        "local t = C.GetRunecraftingPropertyIds(7) local p, s = t.arPrimary, t.arSecondary return #p, p[1], #s, s[1]",
    );
    assert_eq!(r, "MultiValue([Integer(1), Integer(5), Integer(1), Integer(3)])");
}
