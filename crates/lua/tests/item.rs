//! The `Item` library, the `Game.ItemData` methods and the player's items they read.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, ItemAdd, ItemDurability, ItemLocation, ItemMove, ItemRecord, ItemRemove, ItemStackCount,
    RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit,
};
use openstar_lua::{Item2Row, ItemData, ItemKindRow, ItemLib, LuaRuntime, LuaUnit, MoneyLib, Units};

const SWORD: u32 = 1001;
const POTION: u32 = 2002;

fn data() -> ItemData {
    let rows = [
        // A chest piece: armour (family 1), its type has an item slot and gear flags.
        Item2Row {
            id: SWORD,
            quality: 3,
            family: 1,
            category: 10,
            item_type: 100,
            power_level: 20,
            required_level: 12,
            max_stack: 1,
            bind_flags: 1,
            name_text: 500,
            icon: "Icon_Chest".into(),
            ..Item2Row::default()
        },
        // A stackable potion with no required level.
        Item2Row {
            id: POTION,
            quality: 2,
            family: 16,
            category: 20,
            item_type: 200,
            power_level: 5,
            max_stack: 20,
            name_text: 501,
            ..Item2Row::default()
        },
    ];
    let types = HashMap::from([
        (100, ItemKindRow { text_id: 600, flags: 0x400, item_slot: 7, ..Default::default() }),
        (200, ItemKindRow { text_id: 601, flags: 4, item_slot: 0, ..Default::default() }),
    ]);
    let categories = HashMap::from([(10, ItemKindRow { text_id: 610, ..Default::default() })]);
    let families = HashMap::from([(1, ItemKindRow { text_id: 620, ..Default::default() })]);
    // ItemSlot 7: the chest (bit 0).
    let slots = HashMap::from([(7, 1)]);
    let mut d = ItemData::from_rows(&rows, types, categories, families, slots);
    d.properties.insert(16, 700);
    d.durability_bonus = 80;
    for (id, s) in [
        (500, "Battered Chestplate"),
        (501, "Healing Potion"),
        (600, "Heavy Chest"),
        (601, "Potion"),
        (610, "Heavy Armor"),
        (620, "Armor"),
        (700, "Brutality"),
        (0x3ba5, "Chest"),
    ] {
        d.texts.insert(id, s.into());
    }
    d
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(data()));
    rt.register(ItemLib).unwrap();
    rt.register(MoneyLib).unwrap();
    rt.eval("t", "Item = require 'Item'; Money = require 'Money'").unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

fn record(guid: u64, item_id: u32, location: u16, slot: u32, stack_count: u32) -> ItemRecord {
    ItemRecord {
        item_guid: guid,
        item_id,
        location: ItemLocation { location, slot },
        stack_count,
        durability: 1.0,
        ..ItemRecord::default()
    }
}

fn add(units: &Units, r: ItemRecord) {
    assert!(units.apply(&AnyMessage::ItemAdd(ItemAdd { item: r, reason: 49 })));
}

#[test]
fn data_getters() {
    let (rt, _) = runtime();
    assert_eq!(
        eval(
            &rt,
            "local i = Item.GetDataFromId(1001) \
             return i:GetItemId(), i:GetName(), i:GetIcon(), i:GetItemType(), i:GetItemTypeName(), \
                i:GetItemCategoryName(), i:GetItemFamily(), i:GetItemFamilyName(), i:GetItemQuality(), \
                i:GetRequiredLevel(), i:GetPowerLevel(), i:IsEquippable(), i:IsUnique(), i:GetSlot(), \
                i:GetSlotName(), i:GetMaxDurability()"
        ),
        [
            "Integer(1001)",
            "String(\"Battered Chestplate\")",
            "String(\"Icon_Chest\")",
            "Integer(100)",
            "String(\"Heavy Chest\")",
            "String(\"Heavy Armor\")",
            "Integer(1)",
            "String(\"Armor\")",
            "Integer(3)",
            "Integer(12)",
            "Integer(20)",
            "Boolean(true)",
            "Boolean(true)",
            "Integer(0)",
            "String(\"Chest\")",
            "Integer(100)",
        ]
    );
    // The potion: stacks, needs level 1, is not gear and has no durability; a number works as self.
    assert_eq!(
        eval(
            &rt,
            "local p = Item.GetDataFromId(2002) \
             return p:GetMaxStackCount(), p:GetRequiredLevel(), p:IsEquippable(), p:GetSlot(), \
                p:GetMaxDurability(), Item.GetName(2002), Item.GetItemQuality(2002)"
        ),
        [
            "Integer(20)",
            "Integer(1)",
            "Boolean(false)",
            "Nil",
            "Integer(0)",
            "String(\"Healing Potion\")",
            "Integer(2)",
        ]
    );
    // Unknown ids.
    assert_eq!(
        eval(&rt, "return Item.GetDataFromId(9), Item.GetName(9), Item.GetItemType(9), Item.GetRequiredLevel(9)"),
        ["Nil", "String(\"\")", "Nil", "Integer(0)"]
    );
    assert_eq!(
        eval(&rt, "return Item.GetPropertyName(16), Item.GetPropertyName(-1), Item.CodeEnumItemQuality.Excellent"),
        ["String(\"Brutality\")", "Nil", "Integer(4)"]
    );
}

#[test]
fn inventory_follows_the_server() {
    let (rt, units) = runtime();
    add(&units, record(0x10, SWORD, 0, 0, 0));
    add(&units, record(0x20, POTION, 1, 3, 5));
    // Location 4 is the ability list, not an item.
    add(&units, record(0x30, 23_000, 4, 0, 0));
    assert_eq!(units.items().len(), 2);

    assert_eq!(
        eval(
            &rt,
            "local s = Item.GetItemFromInventoryLoc(0) local p = Item.GetItemFromInventoryLoc(0x103) \
             return Item.isInstance(s), Item.isData(s), s:GetName(), s:GetStackCount(), s:GetDurability(), \
                p:GetStackCount(), p:GetInventoryId(), Item.GetItemFromInventoryLoc(0x104), \
                Item.isInstance(Item.GetDataFromId(1001)), Item.GetDataFromId(1001):GetStackCount()"
        ),
        [
            "Boolean(true)",
            "Boolean(true)",
            "String(\"Battered Chestplate\")",
            "Integer(1)",
            "Integer(100)",
            "Integer(5)",
            "Integer(259)",
            "Nil",
            "Boolean(false)",
            "Integer(0)",
        ]
    );

    units.apply(&AnyMessage::ItemStackCount(ItemStackCount { item_guid: 0x20, stack_count: 3, reason: 49 }));
    units.apply(&AnyMessage::ItemDurability(ItemDurability { item_guid: 0x10, durability: 0.255 }));
    units.apply(&AnyMessage::ItemMove(ItemMove { item_guid: 0x20, inventory_id: 0x107 }));
    assert_eq!(
        eval(
            &rt,
            "local s = Item.GetItemFromInventoryLoc(0) local p = Item.GetItemFromInventoryLoc(0x107) \
             return s:GetDurability(), p:GetStackCount(), p:GetInventoryId(), Item.GetItemFromInventoryLoc(0x103)"
        ),
        ["Integer(26)", "Integer(3)", "Integer(263)", "Nil"]
    );

    // A new item in an occupied place replaces the old one; a removed item's handle answers nothing.
    rt.eval("t", "held = Item.GetItemFromInventoryLoc(0x107)").unwrap();
    add(&units, record(0x40, SWORD, 1, 7, 0));
    assert!(units.item(0x20).is_none());
    units.apply(&AnyMessage::ItemRemove(ItemRemove { item_guid: 0x40, reason: 49 }));
    assert_eq!(
        eval(&rt, "return held:GetStackCount(), held:GetName(), Item.GetItemFromInventoryLoc(0x107)"),
        ["Integer(0)", "String(\"\")", "Nil"]
    );
}

#[test]
fn equality_and_exchange_items() {
    let (rt, units) = runtime();
    add(&units, record(0x10, SWORD, 0, 0, 0));
    assert_eq!(
        eval(
            &rt,
            "local a, b = Item.GetDataFromId(1001), Item.GetDataFromId(1001) \
             local s = Item.GetItemFromInventoryLoc(0) \
             return a == b, a == Item.GetDataFromId(2002), s == Item.GetItemFromInventoryLoc(0), s == a"
        ),
        ["Boolean(true)", "Boolean(false)", "Boolean(true)", "Boolean(false)"]
    );
    assert_eq!(
        eval(
            &rt,
            "local m = Money.new() m:SetExchangeItem(Item.GetDataFromId(2002)) \
             return m:IsExchangeType(), m:GetExchangeItem():GetItemId(), Money.new():GetExchangeItem()"
        ),
        ["Boolean(true)", "Integer(2002)", "Nil"]
    );
}

#[test]
fn player_inventory_items() {
    let (rt, units) = runtime();
    let m = RegisterWorldUnit {
        unit_id: 7,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        ..Default::default()
    };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
    add(&units, record(0x10, SWORD, 0, 0, 0));
    add(&units, record(0x20, POTION, 1, 5, 2));
    add(&units, record(0x30, SWORD, 1, 2, 0));
    rt.lua().globals().set("me", LuaUnit(7)).unwrap();
    rt.lua().globals().set("other", LuaUnit(8)).unwrap();
    // Not the player yet: nothing.
    assert_eq!(eval(&rt, "return #me:GetInventoryItems()"), ["Integer(0)"]);
    units.set_player(Some(7));
    // The inventory (location 1) in slot order, not the equipped item.
    assert_eq!(
        eval(
            &rt,
            "local l = me:GetInventoryItems() \
             return #l, l[1].itemInBag:GetItemId(), l[2].itemInBag:GetItemId(), l[2].itemInBag:GetStackCount(), \
                #other:GetInventoryItems()"
        ),
        ["Integer(2)", "Integer(1001)", "Integer(2002)", "Integer(2)", "Integer(0)"]
    );
    // The equipped items (location 0), the ItemData straight in the list.
    assert_eq!(
        eval(&rt, "local l = me:GetEquippedItems() return #l, l[1]:GetItemId(), #other:GetEquippedItems()"),
        ["Integer(1)", "Integer(1001)", "Integer(0)"]
    );
}

#[test]
fn detailed_info() {
    let (rt, _) = runtime();
    // FUN_14066de30: tPrimary for the item, tCompare for a second one.
    assert_eq!(
        eval(
            &rt,
            "local t = Item.GetDetailedInfo(Item.GetDataFromId(1001), Item.GetDataFromId(2002)) \
             local p, c = t.tPrimary, t.tCompare \
             return p.nId, p.strName, p.eFamily, p.eCategory, p.eType, p.eQuality, c.nId, c.eQuality"
        ),
        [
            "Integer(1001)",
            "String(\"Battered Chestplate\")",
            "Integer(1)",
            "Integer(10)",
            "Integer(100)",
            "Integer(3)",
            "Integer(2002)",
            "Integer(2)",
        ]
    );
    assert_eq!(
        eval(&rt, "local t = Item.GetDataFromId(1001):GetDetailedInfo() return t.tCompare, next(Item.GetDetailedInfo(7))"),
        ["Nil", "Nil"]
    );
}

#[test]
fn can_equip_checks_the_player_against_the_item() {
    let (rt, units) = runtime();
    let m = RegisterWorldUnit {
        unit_id: 7,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        ..Default::default()
    };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
    units.set_player(Some(7));
    let can = |rt: &LuaRuntime| eval(rt, "return Item.GetDataFromId(1001):CanEquip(), Item.GetDataFromId(2002):CanEquip()");
    units.update(7, |u| u.level = 11);
    assert_eq!(can(&rt), ["Boolean(false)", "Boolean(false)"], "below the required level; a potion is not gear");
    units.update(7, |u| u.level = 12);
    assert_eq!(can(&rt), ["Boolean(true)", "Boolean(false)"]);
}
