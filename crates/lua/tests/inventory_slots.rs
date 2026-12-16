//! `GameLib.GetTotalInventorySlots` (`FUN_1406d69a0`): the inventory's active slots, 16 plus its bags' slots; and
//! `GameLib.DoAnyItemsBeginQuest` (`FUN_1406d6f10`): whether an item in it begins a quest the player does not have.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, ItemAdd, ItemLocation, ItemRecord, QuestState};
use openstar_lua::quest_log::{QuestData, QuestRow};
use openstar_lua::{GameInfo, GameLib, Item2Row, ItemData, ItemKindRow, LuaRuntime, Units};

const BAG: u32 = 4754;
const POTION: u32 = 2002;
const LETTER: u32 = 3003;
const QUEST: u32 = 500;

fn runtime() -> (LuaRuntime, Rc<Units>) {
    // A 6-slot bag (family 5, flags 0x100: `maxStackCount` is its slots) and a stackable potion.
    let rows = [
        Item2Row { id: BAG, family: 5, item_type: 134, max_stack: 6, ..Item2Row::default() },
        Item2Row { id: POTION, family: 16, item_type: 200, max_stack: 20, quest_activation: QUEST, ..Item2Row::default() },
        // A quest-starting letter (type flag 0x200).
        Item2Row { id: LETTER, item_type: 300, quest_activation: QUEST, ..Item2Row::default() },
    ];
    let types = HashMap::from([
        (200, ItemKindRow { flags: 4, ..Default::default() }),
        (300, ItemKindRow { flags: 0x200, ..Default::default() }),
    ]);
    let families = HashMap::from([(5, ItemKindRow { flags: 0x100, ..Default::default() })]);
    let data = ItemData::from_rows(&rows, types, HashMap::new(), families, HashMap::new());
    let mut quests = QuestData::default();
    quests.quests.insert(QUEST, QuestRow::default());
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_quest_data(quests));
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

fn begins(rt: &LuaRuntime) -> String {
    format!("{:?}", rt.eval("t", "return GameLib.DoAnyItemsBeginQuest()").unwrap())
}

#[test]
fn an_item_in_the_inventory_begins_a_quest_not_taken() {
    let (rt, units) = runtime();
    // The potion names the quest but its kinds lack flag 0x200.
    add(&units, 1, POTION, 1, 0);
    assert_eq!(begins(&rt), "MultiValue([Boolean(false)])");
    // The letter outside the inventory does not count.
    add(&units, 2, LETTER, 2, 0);
    assert_eq!(begins(&rt), "MultiValue([Boolean(false)])");
    add(&units, 3, LETTER, 1, 1);
    assert_eq!(begins(&rt), "MultiValue([Boolean(true)])");
    // Once the quest is active it no longer does; completed, it does again (only the active quests are checked).
    units.apply(&AnyMessage::QuestState(QuestState { quest_id: QUEST as u16, state: 1, dynamic_objective_id: 0 }));
    assert_eq!(begins(&rt), "MultiValue([Boolean(false)])");
    units.apply(&AnyMessage::QuestState(QuestState { quest_id: QUEST as u16, state: 3, dynamic_objective_id: 0 }));
    assert_eq!(begins(&rt), "MultiValue([Boolean(true)])");
}

#[test]
fn the_empty_slots_are_the_active_slots_without_an_item() {
    let (rt, units) = runtime();
    let empty = |rt: &LuaRuntime| format!("{:?}", rt.eval("t", "return GameLib.GetEmptyInventorySlots()").unwrap());
    assert_eq!(empty(&rt), "MultiValue([Integer(16)])");
    // Two items in the inventory; one in the bank does not count.
    add(&units, 1, POTION, 1, 0);
    add(&units, 2, POTION, 1, 15);
    add(&units, 3, POTION, 2, 3);
    assert_eq!(empty(&rt), "MultiValue([Integer(14)])");
    // A bag adds its six slots.
    add(&units, 4, BAG, 0, 17);
    assert_eq!(empty(&rt), "MultiValue([Integer(20)])");
}
