//! `GameLib.GetTotalInventorySlots` (`FUN_1406d69a0`): the inventory's active slots, 16 plus its bags' slots.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, ItemAdd, ItemLocation, ItemRecord};
use openstar_lua::{GameInfo, GameLib, Item2Row, ItemData, ItemKindRow, LuaRuntime, Units};

const BAG: u32 = 4754;
const POTION: u32 = 2002;

fn runtime() -> (LuaRuntime, Rc<Units>) {
    // A 6-slot bag (family 5, flags 0x100: `maxStackCount` is its slots) and a stackable potion.
    let rows = [
        Item2Row { id: BAG, family: 5, item_type: 134, max_stack: 6, ..Item2Row::default() },
        Item2Row { id: POTION, family: 16, item_type: 200, max_stack: 20, ..Item2Row::default() },
    ];
    let types = HashMap::from([(200, ItemKindRow { flags: 4, ..Default::default() })]);
    let families = HashMap::from([(5, ItemKindRow { flags: 0x100, ..Default::default() })]);
    let data = ItemData::from_rows(&rows, types, HashMap::new(), families, HashMap::new());
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(data));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "GameLib = require 'GameLib'").unwrap();
    (rt, units)
}

fn add(units: &Units, guid: u64, item_id: u32, location: u16, slot: u32) {
    let item = ItemRecord { item_guid: guid, item_id, location: ItemLocation { location, slot }, ..ItemRecord::default() };
    assert!(units.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 49 })));
}

fn slots(rt: &LuaRuntime) -> String {
    format!("{:?}", rt.eval("t", "return GameLib.GetTotalInventorySlots()").unwrap())
}

#[test]
fn the_inventory_has_16_slots_and_its_bags() {
    let (rt, units) = runtime();
    assert_eq!(slots(&rt), "MultiValue([Integer(16)])");
    // Two bags in inventory bag slots 17 and 20; one in a bank bag slot (21) and a potion in slot 18 do not count.
    add(&units, 1, BAG, 0, 17);
    add(&units, 2, BAG, 0, 20);
    add(&units, 3, BAG, 0, 21);
    add(&units, 4, POTION, 0, 18);
    assert_eq!(slots(&rt), "MultiValue([Integer(28)])");
}
