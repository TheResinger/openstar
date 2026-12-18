//! What the stock ToolTips addon reads of items and units: `Item.GetDetailedInfo` and the other item methods
//! (`item_tooltip`), the `Unit` methods (`unit_tooltip`) and money on an `XmlDoc`.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::generic_unlock::{GenericUnlockEntryRow, GenericUnlockSetRow, GenericUnlocks};
use openstar_lua::item::{ItemSpecialRow, QualityRow, RuneInstanceRow};
use openstar_lua::openstar_rules::item::StatProperty;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, ItemAdd, ItemLocation, ItemRecord, LootItem, LootList, RegisterUnitKind20, RegisterUnitKindBody,
    RegisterWorldUnit,
};
use openstar_lua::runecrafting::{RuneProperty, RuneTables};
use openstar_lua::unit_tooltip::{HarvestRequirement, InstancePortalRow, UnitTooltipTables};
use openstar_lua::{Item2Row, ItemData, ItemKindRow, ItemLib, LuaRuntime, LuaUnit, MoneyLib, Units};

const CHEST: u32 = 1;
const OTHER_CHEST: u32 = 2;
const POTION: u32 = 3;
const ME: u32 = 7;

/// The brutality-like and the moxie-like property the chests have.
const BRUTALITY: u32 = 60;
const MOXIE: u32 = 61;

fn data() -> ItemData {
    let chest = |id, stat| Item2Row {
        id,
        quality: 3,
        family: 1,
        category: 10,
        item_type: 100,
        power_level: 20,
        required_level: 12,
        max_stack: 1,
        bind_flags: 0x11,
        name_text: 500,
        tooltip_text: 501,
        class_required: 0b11,
        stat,
        budget: 1,
        rune_instance: 5,
        ..Item2Row::default()
    };
    let rows = [
        chest(CHEST, 1),
        chest(OTHER_CHEST, 2),
        Item2Row { id: POTION, family: 16, item_type: 200, max_stack: 20, special: 9, ..Item2Row::default() },
    ];
    let types = HashMap::from([
        (100, ItemKindRow { flags: 0x480, item_slot: 1, ..Default::default() }),
        (200, ItemKindRow { flags: 4, ..Default::default() }),
    ]);
    let categories = HashMap::from([(10, ItemKindRow::default())]);
    let mut d = ItemData::from_rows(&rows, types, categories, HashMap::new(), HashMap::from([(1, 1)]));
    d.texts = HashMap::from([(500, "Chestplate".into()), (501, "\r\n A fine chest. \r\n".into())]);
    d.stats = HashMap::from([(1, ([1, 2, 0, 0, 0], [BRUTALITY, 0, 0, 0, 0])), (2, ([1, 4, 0, 0, 0], [MOXIE, 0, 0, 0, 0]))]);
    d.budgets = HashMap::from([(1, [0.5, 0.5, 0.0, 0.0, 0.0])]);
    let property = StatProperty { value_per_point: 10.0, flags: 4, slot_flags: 0 };
    d.stat_properties = HashMap::from([(BRUTALITY, property), (MOXIE, property)]);
    d.qualities = HashMap::from([(3, QualityRow { default_runes: 1, max_runes: 4, ..Default::default() })]);
    let sockets = [7, 9, 0, 0, 0, 0, 0, 0];
    let rune_row = RuneInstanceRow { defined_socket_count: 2, socket_count_max: 3, defined_socket_types: sockets };
    d.rune_instances = HashMap::from([(5, rune_row)]);
    d.specials = HashMap::from([(9, ItemSpecialRow { spell_on_activate: 77, ..Default::default() })]);
    d.salvage_exceptions = HashMap::from([(POTION, 4)]);
    d
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let formulas = Formulas::from_rows([]);
    let mut crafting = openstar_lua::crafting::CraftingTables::default();
    let property = |id, name: &str| RuneProperty { id, name: name.into(), ..Default::default() };
    crafting.runes = RuneTables { properties: vec![property(BRUTALITY, "Brutality"), property(MOXIE, "Moxie")], ..Default::default() };
    let unlock = GenericUnlockEntryRow { id: 30, description: "A dye".into(), unlock_type: 1, unlock_object: 4, ..Default::default() };
    let set = GenericUnlockSetRow { id: 40, scope: 0, entries: [30, 0, 0, 0, 0, 0] };
    let tables = UnitTooltipTables {
        portals: HashMap::from([(900, InstancePortalRow { min_level: 10, max_level: 15, completion_time: 45 })]),
        harvests: HashMap::from([(901, HarvestRequirement { tradeskill: "Mining".into(), tier: 2 })]),
    };
    let units = Rc::new(
        Units::new(formulas)
            .with_crafting_tables(crafting)
            .with_generic_unlocks(GenericUnlocks::new(vec![unlock], vec![set], HashMap::from([(POTION, 40)])))
            .with_unit_tooltip_tables(tables),
    );
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(data()));
    rt.register(ItemLib).unwrap();
    rt.register(MoneyLib).unwrap();
    rt.eval("t", "Item = require 'Item'; Money = require 'Money'").unwrap();
    register(&units, ME);
    units.set_player(Some(ME));
    units.update(ME, |u| (u.class_id, u.level) = (2, 11));
    rt.lua().globals().set("me", LuaUnit(ME)).unwrap();
    (rt, units)
}

fn register(units: &Units, id: u32) {
    let kind_body_08 = RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default());
    let m = RegisterWorldUnit { unit_id: id, kind_body_08, ..Default::default() };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
}

fn give(units: &Units, guid: u64, item_id: u32, location: u16) {
    let item = ItemRecord {
        item_guid: guid,
        item_id,
        location: ItemLocation { location, slot: 0 },
        stack_count: 1,
        durability: 1.0,
        flags: 1,
        ..ItemRecord::default()
    };
    assert!(units.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 49 })));
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

#[test]
fn the_plain_fields_of_an_item() {
    let (rt, units) = runtime();
    assert_eq!(
        eval(
            &rt,
            "local p = Item.GetDetailedInfo(1).tPrimary \
             return p.strFlavor, p.nItemLevel, p.tBind.bOnEquip, p.tBind.bOnPickup, p.tBind.bSoulbound, \
                p.tUnique.bUnique, p.tUnique.nCount, p.tStack.nMaxCount, p.tStack.nCount, #p.tCost.arMonBuy, p.tCost.monRepair"
        ),
        [
            "String(\"A fine chest.\")",
            "Integer(20)",
            "Boolean(true)",
            "Nil",
            "Nil",
            "Boolean(true)",
            "Integer(1)",
            "Integer(1)",
            "Nil",
            "Integer(1)",
            "Nil"
        ]
    );
    // One the player wears is bound, has a count and a repair cost; it is what that slot compares with.
    give(&units, 1, CHEST, 0);
    assert_eq!(
        eval(
            &rt,
            "local i = Item.GetDataFromId(2):GetEquippedItemForItemType() local p = i:GetDetailedInfo().tPrimary \
             return p.nId, p.tBind.bSoulbound, p.tBind.bNoTrade, p.tStack.nCount, p.tCost.monRepair ~= nil"
        ),
        ["Integer(1)", "Boolean(true)", "Boolean(false)", "Integer(1)", "Boolean(true)"]
    );
}

#[test]
fn requirements_against_the_player() {
    let (rt, _) = runtime();
    assert_eq!(
        eval(
            &rt,
            "local p = Item.GetDetailedInfo(1).tPrimary local l, c = p.tLevelRequirement, p.tClassRequirement \
             return l.nLevelRequired, l.bRequirementMet, #c.arClasses, c.arClasses[2], c.bRequirementMet, \
                p.tRaceRequirement, p.tFactionRequirement"
        ),
        ["Integer(12)", "Boolean(false)", "Integer(2)", "Integer(2)", "Boolean(true)", "Nil", "Nil"]
    );
}

#[test]
fn undefined_stats_of_an_item_not_yet_made() {
    let (rt, _) = runtime();
    // The second chest takes a power core: its level is the highest core's, and it names no required level.
    assert_eq!(
        eval(
            &rt,
            "local a, b = Item.GetDetailedInfo(1).tPrimary, Item.GetDetailedInfo(2).tPrimary \
             return a.tUndefinedProperties.nRandomProperties, b.tUndefinedProperties.nCraftableProperties, \
                b.nItemLevel, b.nPowerCoreMaximumLevel, b.tLevelRequirement"
        ),
        ["Integer(1)", "Integer(1)", "Nil", "Integer(0)", "Nil"]
    );
}

#[test]
fn a_source_table_with_holes() {
    let (rt, _) = runtime();
    // As the ToolTips addon builds it: { item, modData, glyphs, rune ids, maker, vendor id }, most of them nil.
    assert_eq!(
        eval(
            &rt,
            "local t = Item.GetDetailedInfo({ Item.GetDataFromId(1), nil, nil, nil, 'Crafter', nil }, 2) \
             return t.tPrimary.nId, t.tPrimary.strMakersMark, t.tCompare.nId, t.tCompare.strMakersMark"
        ),
        ["Integer(1)", "String(\"Crafter\")", "Integer(2)", "Nil"]
    );
    assert_eq!(eval(&rt, "return next(Item.GetDetailedInfo({})), (next(Item.GetDetailedInfo(99)))"), ["Nil", "Nil"]);
}

#[test]
fn rune_slots_of_a_data_item() {
    let (rt, _) = runtime();
    assert_eq!(
        eval(
            &rt,
            "local r = Item.GetDataFromId(1):GetRuneSlots() \
             return r.nMinimum, r.nMaximum, #r.arRuneSlots, r.arRuneSlots[2].eElement, Item.GetDataFromId(3):GetRuneSlots()"
        ),
        ["Integer(2)", "Integer(3)", "Integer(2)", "Integer(9)", "Nil"]
    );
}

#[test]
fn spells_unlocks_and_salvage_keys() {
    let (rt, _) = runtime();
    assert_eq!(
        eval(
            &rt,
            "local i = Item.GetDataFromId(3) local p = i:GetDetailedInfo().tPrimary local s = p.arSpells[1] \
             return #p.arSpells, s.bActivate, s.bOnEquip, type(s.splData), p.bGrantsGenericUnlock, p.bAccountUnlock, \
                p.arUnlocks[1].strUnlockName, i:DoesSalvageRequireKey(), Item.DoesSalvageRequireKey(1)"
        ),
        [
            "Integer(1)",
            "Boolean(true)",
            "Boolean(false)",
            "String(\"userdata\")",
            "Boolean(true)",
            "Boolean(true)",
            "String(\"A dye\")",
            "Boolean(true)",
            "Boolean(false)"
        ]
    );
}

#[test]
fn unit_tooltip_methods() {
    let (rt, units) = runtime();
    for (id, kind, creature) in [(20, 14, 900), (21, 5, 901)] {
        register(&units, id);
        units.update(id, |u| (u.kind, u.creature_id) = (kind, creature));
    }
    rt.lua().globals().set("portal", LuaUnit(20)).unwrap();
    rt.lua().globals().set("ore", LuaUnit(21)).unwrap();
    rt.lua().globals().set("gone", LuaUnit(99)).unwrap();
    assert_eq!(
        eval(
            &rt,
            "local r = portal:GetInstancePortalLevelRange() \
             return r.nMinLevel, r.nMaxLevel, portal:GetInstancePortalCompletionTime(), ore:GetInstancePortalLevelRange(), \
                ore:GetHarvestRequiredTradeskillName(), ore:GetHarvestRequiredTradeskillTier(), \
                portal:GetHarvestRequiredTradeskillName()"
        ),
        [
            "Integer(10)",
            "Integer(15)",
            "Integer(45)",
            "Nil",
            "String(\"Mining\")",
            "Integer(2)",
            "Nil"
        ]
    );
    assert_eq!(
        eval(
            &rt,
            "return me:ShouldShowNamePlate(), gone:ShouldShowNamePlate(), me:GetCreatureRisk(), gone:GetCreatureRisk(), \
             me:IsFriend(), me:GetRewardInfo(), #ore:GetRewardInfo(), me:GetPrereqInfo(5)"
        ),
        [
            "Boolean(true)",
            "Boolean(false)",
            "Integer(1)",
            "Nil",
            "Boolean(false)",
            "Nil",
            "Integer(0)",
            "Nil"
        ]
    );
}

#[test]
fn the_loot_a_unit_stands_for() {
    let (rt, units) = runtime();
    let item = |loot_id, r#type, static_id, count| LootItem { loot_id, r#type, static_id, count, can_loot: true, ..Default::default() };
    let items = vec![item(50, 0, POTION, 3), item(51, 2, 1, 250)];
    assert!(units.apply(&AnyMessage::LootList(LootList { owner_unit_id: 9, items, ..Default::default() })));
    for id in [50, 51] {
        register(&units, id);
    }
    rt.lua().globals().set("item", LuaUnit(50)).unwrap();
    rt.lua().globals().set("cash", LuaUnit(51)).unwrap();
    assert_eq!(
        eval(
            &rt,
            "local i, c = item:GetLoot(), cash:GetLoot() \
             return i.eLootItemType, i.nCount, i.itemLoot:GetItemId(), i.bCanLoot, c.eLootItemType, \
                c.monCurrency:GetAmount(), me:GetLoot()"
        ),
        [
            "Integer(0)",
            "Integer(3)",
            "Integer(3)",
            "Boolean(true)",
            "Integer(2)",
            "Integer(250)",
            "Nil"
        ]
    );
}
