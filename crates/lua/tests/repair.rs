//! `GameLib.CanRepairAll` / `GetRepairAllCost` (`FUN_1406f8d90` / `FUN_1406f8e80`): the damaged items among the
//! equipped and inventory items (and locations 8 and 9), and `GameFormula` 559 `datafloat03` of each one's base
//! value for the part of its durability lost.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{AnyMessage, ItemAdd, ItemDurability, ItemLocation, ItemRecord};
use openstar_lua::{GameInfo, GameLib, Item2Row, ItemData, ItemKindRow, LuaRuntime, Units};

const CHEST: u32 = 1;
const POTION: u32 = 2;

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let rows = [
        // Armour (family 1), quality 2, level 10: durability 10 + 20.
        Item2Row {
            id: CHEST,
            quality: 2,
            family: 1,
            category: 1,
            item_type: 1,
            power_level: 10,
            ..Item2Row::default()
        },
        Item2Row { id: POTION, quality: 1, family: 16, power_level: 10, ..Item2Row::default() },
    ];
    let kind = |vendor_multiplier| ItemKindRow { vendor_multiplier, ..Default::default() };
    let (types, categories, families) =
        (HashMap::from([(1, kind(1.25))]), HashMap::from([(1, kind(1.0))]), HashMap::from([(1, kind(2.0))]));
    let mut data = ItemData::from_rows(&rows, types, categories, families, HashMap::new());
    data.durability_bonus = 20;
    // 559: the durability bonus and the repair factor; 1078: the price curve, 7.5 * level^2.
    let formulas = Formulas::from_rows([
        (559, FormulaRow { ints: [5000, 20, 0, 0, 0], floats: [0.0, 0.0, 0.0, 0.25, 0.0] }),
        (1078, FormulaRow { ints: [0; 5], floats: [0.0, 0.0, 7.5, 2.0, 0.0] }),
    ]);
    let units = Rc::new(Units::new(formulas));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(data));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "GameLib = require 'GameLib'").unwrap();
    (rt, units)
}

fn add(units: &Units, guid: u64, item_id: u32, location: u16, durability: f32) {
    let location = ItemLocation { location, slot: guid as u32 };
    let item = ItemRecord { item_guid: guid, item_id, location, durability, ..ItemRecord::default() };
    assert!(units.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 49 })));
}

fn ask(rt: &LuaRuntime) -> String {
    format!("{:?}", rt.eval("t", "return GameLib.CanRepairAll(), GameLib.GetRepairAllCost()").unwrap())
}

#[test]
fn damaged_equipped_and_carried_gear_is_repaired() {
    let (rt, units) = runtime();
    assert_eq!(ask(&rt), "MultiValue([Boolean(false), Integer(0)])");
    // Whole gear, a potion (no durability) and damaged gear in the bank need nothing.
    add(&units, 1, CHEST, 0, 1.0);
    add(&units, 2, POTION, 1, 0.5);
    add(&units, 3, CHEST, 2, 0.5);
    assert_eq!(ask(&rt), "MultiValue([Boolean(false), Integer(0)])");
    // Half of 30 left: 15 lost. Base value 7.5 * 10^2 * quality 2 * (1.25 * 1.0 * 2.0) = 3750;
    // 0.25 * 15/30 * 3750 + 0.5 = 469.
    units.apply(&AnyMessage::ItemDurability(ItemDurability { item_guid: 1, durability: 0.5 }));
    assert_eq!(ask(&rt), "MultiValue([Boolean(true), Integer(469)])");
    // A second one in the inventory, all of it lost: 0.25 * 3750 + 0.5 = 938.
    add(&units, 4, CHEST, 1, 0.0);
    assert_eq!(ask(&rt), "MultiValue([Boolean(true), Integer(1407)])");
}
