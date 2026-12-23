//! `CraftingLib.GetUniversalSchematicsOwned`: the player's items that a universal schematic consumes; the station
//! checks.

use std::rc::Rc;

use openstar_lua::crafting::CraftingTables;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, ItemAdd, ItemLocation, ItemRecord};
use openstar_lua::tradeskill::{SchematicRow, TradeskillDef, TradeskillTables};
use openstar_lua::{CraftingLib, GameInfo, GameLib, ItemData, LuaRuntime, Units};

const BLUEPRINT: u32 = 50;
const OTHER: u32 = 60;

fn add(units: &Units, guid: u64, item_id: u32, location: u16, slot: u32) {
    let item = ItemRecord {
        item_guid: guid,
        item_id,
        location: ItemLocation { location, slot },
        stack_count: 1,
        durability: 1.0,
        ..ItemRecord::default()
    };
    assert!(units.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 49 })));
}

#[test]
fn lists_the_owned_universal_schematics_in_container_order() {
    let tables = CraftingTables { universal_materials: [BLUEPRINT].into(), ..CraftingTables::default() };
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_crafting_tables(tables));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(ItemData::default()));
    rt.register(CraftingLib).unwrap();
    rt.register(openstar_lua::ItemLib).unwrap();
    let r = rt.eval("t", "return #require('CraftingLib').GetUniversalSchematicsOwned()").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Integer(0)])");

    // The realm bank, the bank and the inventory, an equipped copy and another item.
    add(&units, 1, BLUEPRINT, 10, 0);
    add(&units, 2, BLUEPRINT, 2, 3);
    add(&units, 3, OTHER, 1, 0);
    add(&units, 4, BLUEPRINT, 1, 5);
    add(&units, 5, BLUEPRINT, 0, 1);
    let r = rt
        .eval(
            "t",
            "local l = require('CraftingLib').GetUniversalSchematicsOwned() \
             local s = {} for i, v in ipairs(l) do s[i] = v:GetInventoryId() end return #l, unpack(s)",
        )
        .unwrap();
    // Inventory slot 5, bank slot 3, realm bank slot 0 (`location << 8 | slot`).
    assert_eq!(format!("{r:?}"), "MultiValue([Integer(3), Integer(261), Integer(515), Integer(2560)])");
}

#[test]
fn no_station_is_near_while_no_unit_carries_one() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(CraftingLib).unwrap();
    let r = rt
        .eval("t", "local C = require('CraftingLib') return C.IsAtCraftingStation(), C.IsAtEngravingStation()")
        .unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Boolean(false), Boolean(false)])");
}

#[test]
fn a_recipes_spell_names_its_tradeskill() {
    let mut tradeskill = TradeskillTables::default();
    tradeskill.tradeskills.insert(1, TradeskillDef { name: "Weaponsmith".into(), ..TradeskillDef::default() });
    tradeskill.index_schematics([(70, SchematicRow { tradeskill: 1, tier: 2, ..SchematicRow::default() })]);
    tradeskill.taught.insert(500, 70);
    let tables = CraftingTables { tradeskill, ..CraftingTables::default() };
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::new(Units::new(Formulas::from_rows([])).with_crafting_tables(tables)));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let r = rt
        .eval(
            "t",
            "local G = require('GameLib') local t = G.GetSpell(500):GetTradeskillRequirements() \
             return t.strName, t.eTier, t.bCanLearn, t.bIsKnown, G.GetSpell(501):GetTradeskillRequirements()",
        )
        .unwrap();
    let r: Vec<String> = r.iter().map(|v| v.to_string().unwrap()).collect();
    assert_eq!(r, ["Weaponsmith", "2", "false", "false", "nil"]);
}
