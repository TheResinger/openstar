//! Item rune slots and the `CraftingLib` natives that read them, over synthetic rows.

use std::rc::Rc;

use openstar_lua::crafting::CraftingTables;
use openstar_lua::item::{ItemLevels, ItemSpecialRow, QualityRow, RuneInstanceRow, RuneLayout};
use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{
    AnyMessage, ItemAdd, ItemInstanceData, ItemLocation, ItemRecord, ItemSlotValues, RuneInstall,
};
use openstar_lua::runecrafting::{rune_fits, RuneItem, RuneTables};
use openstar_lua::unit::ClientRequest;
use openstar_lua::{CraftingLib, ItemData, ItemDef, ItemLib, LuaRuntime, Units};

/// Fire in slot 1, any element in slot 2, the second element in slot 3; one added slot.
const LAYOUT: u32 = 1 << 7 | 7 << 10 | 2 << 13 | 1 << 3;

fn formulas() -> Formulas {
    let row = |ints: [u32; 5], floats: [f32; 5]| FormulaRow { ints, floats };
    Formulas::from_rows([
        (0x400, row([0, 10, 0, 0, 0], [0.0; 5])),
        // The base cost curve is flat (1) and scaled by the quality's multiplier: 7.5 rounds up to 800 copper.
        (0x52f, row([0; 5], [100.0, 0.0, 0.0, 1.0, 0.0])),
        (0x3c2, row([0; 5], [0.5, 50.0, 0.0, 0.0, 0.0])),
        (0x3c3, row([0; 5], [20.0, 0.0, 0.0, 0.0, 0.0])),
        (0x3c4, row([0; 5], [0.25, 10.0, 0.0, 0.0, 0.0])),
        (0x520, row([5, 2, 0, 0, 0], [0.0; 5])),
        (0x521, row([7, 3, 0, 0, 0], [0.0; 5])),
        (0x522, row([1, 1, 2, 0, 0], [0.0; 5])),
    ])
}

/// Gear: 10 (armour, level 20, quality 4: 2 slots, at most 3), 11 (a weapon below the level for slots), 12 (armour
/// with an `ItemRuneInstance` row: 1 slot, at most 4). Runes: 20 fire, 21 second element, 22 fire of set 7, 23 unique
/// fire, 24 fire needing item level 30, 25 fusion, 26 fire with an `ItemSpecial` spell.
fn item_data() -> ItemData {
    let mut d = ItemData::default();
    let gear = |id, family, power_level, rune_instance| ItemDef {
        id,
        family,
        quality: 4,
        power_level,
        slot_flags: 1,
        rune_instance,
        ..ItemDef::default()
    };
    for def in [gear(10, 1, 20, 0), gear(11, 2, 5, 0), gear(12, 1, 20, 50)] {
        d.items.insert(def.id, def);
    }
    let rune = |id| ItemDef { id, family: 33, quality: 3, ..ItemDef::default() };
    for id in [20, 21, 22, 25] {
        d.items.insert(id, rune(id));
    }
    d.items.insert(23, ItemDef { bind_flags: 2, ..rune(23) });
    d.items.insert(24, ItemDef { required_item_level: 30, ..rune(24) });
    d.items.insert(26, ItemDef { special: 5, ..rune(26) });
    d.specials.insert(5, ItemSpecialRow { spell_on_activate: 0, spell_on_equip: 9000, prerequisite: 0 });
    d.qualities.insert(3, QualityRow { rune_cost_multiplier: 1.0, default_runes: 1, max_runes: 2 });
    d.qualities.insert(4, QualityRow { rune_cost_multiplier: 7.5, default_runes: 2, max_runes: 3 });
    d.rune_instances.insert(50, RuneInstanceRow { defined_socket_count: 1, socket_count_max: 4, ..Default::default() });
    d
}

fn rune_tables() -> RuneTables {
    let mut t = RuneTables::default();
    let mut rune = |id, set, set_power, element_mask| {
        t.runes.insert(id, RuneItem { power_level: 20, set, set_power, element_mask });
    };
    rune(20, 0, 0, 1);
    rune(21, 0, 0, 2);
    rune(22, 7, 2, 1);
    rune(23, 0, 0, 1);
    rune(24, 0, 0, 1);
    rune(25, 0, 0, 0x7f);
    rune(26, 0, 0, 1);
    t
}

fn add(units: &Units, guid: u64, item_id: u32, location: u16, slot: u32, layout: u32, runes: &[u32]) {
    let item = ItemRecord {
        item_guid: guid,
        item_id,
        location: ItemLocation { location, slot },
        durability: 1.0,
        unknown_30: layout,
        unknown_88: runes.to_vec(),
        ..ItemRecord::default()
    };
    assert!(units.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 0 })));
}

/// Item 10 equipped (guid 1, fire rune 20 in slot 1), 11 and 12 (a fire slot) in the inventory (guids 2, 3), and
/// one of each rune.
fn runtime() -> (LuaRuntime, Rc<Units>) {
    let tables = CraftingTables { runes: rune_tables(), ..CraftingTables::default() };
    let units = Rc::new(Units::new(formulas()).with_crafting_tables(tables));
    add(&units, 1, 10, 0, 1, LAYOUT, &[20]);
    add(&units, 2, 11, 1, 1, 0, &[]);
    add(&units, 3, 12, 1, 0, 1 << 7, &[]);
    for (i, id) in (20..=26).enumerate() {
        add(&units, 10 + i as u64, id, 1, 2 + i as u32, 0, &[]);
    }
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(item_data()));
    rt.register(CraftingLib).unwrap();
    rt.register(ItemLib).unwrap();
    rt.eval(
        "t",
        "C = require('CraftingLib') Item = require('Item') Log = {} \
         Equipped = Item.GetItemFromInventoryLoc(1) Bag = Item.GetItemFromInventoryLoc(256) \
         function Ids(l) local o = {} for i, e in ipairs(l) do o[i] = e:GetItemId() end return unpack(o) end \
         Obj = { Err = function(_, e, s) Log[#Log + 1] = e end, \
                 Mod = function(_, i) Log[#Log + 1] = 'mod ' .. i:GetItemId() end } \
         Apollo.RegisterEventHandler('GenericError', 'Err', Obj) \
         Apollo.RegisterEventHandler('ItemModified', 'Mod', Obj)",
    )
    .unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    format!("{:?}", rt.eval("t", code).unwrap())
}

fn log(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    eval(rt, "local l = Log Log = {} return unpack(l)")
}

fn installs(units: &Units) -> Vec<(u64, Vec<u32>)> {
    units
        .drain_requests()
        .into_iter()
        .map(|r| match r {
            ClientRequest::RuneInstall(RuneInstall { item_guid, rune_item_ids }) => (item_guid, rune_item_ids),
            other => panic!("unexpected request {other:?}"),
        })
        .collect()
}

#[test]
fn the_layout_word_unpacks_and_sets_the_slot_count() {
    let l = RuneLayout::unpack(LAYOUT | 1 << 6 | 6 << 28 | 2);
    assert_eq!(l.types, [1, 7, 2, 0, 0, 0, 0, 6]);
    assert_eq!((l.added, l.bonus, l.flag), (1, 2, true));
    let d = item_data();
    let f = formulas();
    let slots = |id: u32, w: u32| d.levels(&d.items[&id], &RuneLayout::unpack(w), &f).rune_slots;
    // Quality 4: base 2, maximum 3. One added slot makes 3; bonus slots stay within the maximum.
    assert_eq!((slots(10, 0), slots(10, LAYOUT), slots(10, LAYOUT | 2)), (2, 3, 3));
    // Below GameFormula 0x400's level, and not gear: none.
    assert_eq!((slots(11, LAYOUT), slots(20, LAYOUT)), (0, 0));
    // The ItemRuneInstance row: 1 defined slot, at most 4; added and bonus slots count up to it.
    assert_eq!((slots(12, 0), slots(12, 1 << 3 | 2)), (1, 4));
    // Item2.flags bit 12 is a bonus slot on the base and the quality's maximum.
    let mut bonus = d.items[&10].clone();
    bonus.flags = 1 << 12;
    assert_eq!(d.rune_slot_limits(&bonus, &d.levels(&bonus, &RuneLayout::default(), &f), &f), (3, 4, 4));
}

#[test]
fn the_fit_check_follows_the_flags_level_and_element() {
    let d = item_data();
    let item = &d.items[&10];
    let levels = ItemLevels { level: 20, rune_slots: 3, ..ItemLevels::default() };
    let types = RuneLayout::unpack(LAYOUT).types;
    let rune = &d.items[&20];
    assert!(rune_fits(rune, 1, item, &levels, &types, 0));
    assert!(!rune_fits(rune, 2, item, &levels, &types, 0));
    assert!(rune_fits(rune, 2, item, &levels, &types, 1), "slot type 7 takes any element");
    assert!(!rune_fits(rune, 0, item, &levels, &types, 1), "a rune without an element fits nothing");
    assert!(!rune_fits(rune, 1, item, &levels, &types, 3), "past the slot count");
    assert!(!rune_fits(&d.items[&24], 1, item, &levels, &types, 0), "item level too low");
    assert!(!rune_fits(item, 1, item, &levels, &types, 0), "not a rune");
    let slotted = ItemDef { slot_flags: 2, ..rune.clone() };
    assert!(!rune_fits(&slotted, 1, item, &levels, &types, 0));
    let flagged = ItemDef { flags: 0x8000, ..rune.clone() };
    assert!(!rune_fits(&flagged, 1, item, &levels, &types, 0));
    assert!(rune_fits(&flagged, 1, item, &ItemLevels { flags: 1, ..levels }, &types, 0));
    let unflagged_only = ItemDef { flags: 0x800, ..rune.clone() };
    assert!(!rune_fits(&unflagged_only, 1, item, &ItemLevels { flags: 1, ..levels }, &types, 0));
    let template = ItemDef { flags: 0x4000, ..rune.clone() };
    assert!(!rune_fits(&template, 1, item, &levels, &types, 0));
}

#[test]
fn items_with_rune_slots_lists_equipped_then_inventory() {
    let (rt, _) = runtime();
    assert_eq!(eval(&rt, "return Ids(C.GetItemsWithRuneSlots(true, true))"), "MultiValue([Integer(10), Integer(12)])");
    assert_eq!(eval(&rt, "return Ids(C.GetItemsWithRuneSlots(false, 1))"), "MultiValue([Integer(12)])");
    assert_eq!(eval(&rt, "return Ids(C.GetItemsWithRuneSlots(true))"), "MultiValue([Integer(10)])");
    assert_eq!(eval(&rt, "return #C.GetItemsWithRuneSlots()"), "MultiValue([Integer(0)])");
}

#[test]
fn valid_rune_items_fit_the_slot() {
    let (rt, units) = runtime();
    let valid = |slot: u32| eval(&rt, &format!("return Ids(C.GetValidRuneItems(Equipped, {slot}))"));
    // Fire: every fire rune but the one needing a higher item level, and fusion.
    assert_eq!(valid(1), "MultiValue([Integer(20), Integer(22), Integer(23), Integer(25), Integer(26)])");
    assert_eq!(valid(2), "MultiValue([Integer(20), Integer(21), Integer(22), Integer(23), Integer(25), Integer(26)])");
    assert_eq!(valid(3), "MultiValue([Integer(21), Integer(25)])");
    assert_eq!(valid(4), "MultiValue([])");
    assert_eq!(valid(0), "MultiValue([])");
    assert_eq!(eval(&rt, "return #C.GetValidRuneItems(Equipped)"), "MultiValue([Integer(0)])");
    // Socketing the unique rune, a set rune and a special one: the unique one is no longer offered for the
    // equipped item, nor the set rune's id, nor any other special rune.
    let values = ItemSlotValues { item_guid: 1, unknown_8: LAYOUT, values: vec![20, 23, 22] };
    assert!(units.apply(&AnyMessage::ItemSlotValues(values)));
    assert_eq!(valid(2), "MultiValue([Integer(20), Integer(21), Integer(25), Integer(26)])");
    let values = ItemSlotValues { item_guid: 1, unknown_8: LAYOUT, values: vec![26] };
    assert!(units.apply(&AnyMessage::ItemSlotValues(values)));
    assert_eq!(valid(2), "MultiValue([Integer(20), Integer(21), Integer(22), Integer(23), Integer(25)])");
}

#[test]
fn install_checks_each_slot_then_sends_0x085b() {
    let (rt, units) = runtime();
    eval(&rt, "C.InstallRuneIntoSlot(Equipped, {20, 21})");
    assert_eq!(log(&rt), "MultiValue([])");
    assert_eq!(installs(&units), vec![(1, vec![20, 21])]);
    // Slot 1 holds rune 20; slot 3 takes the second element only; 999 is no item; four runes for three slots.
    for (runes, code) in [("{21}", 0x20), ("{0, 0, 20}", 0x70), ("{0, 999}", 6), ("{0, 0, 0, 0}", 1)] {
        eval(&rt, &format!("C.InstallRuneIntoSlot(Equipped, {runes})"));
        assert_eq!(log(&rt), format!("MultiValue([Integer({code})])"), "{runes}");
    }
    // Not one of the player's items.
    eval(&rt, "C.InstallRuneIntoSlot(Item.GetDataFromId(10), {}) C.InstallRuneIntoSlot(nil, {})");
    assert_eq!(log(&rt), "MultiValue([Integer(1), Integer(1)])");
    assert!(installs(&units).is_empty());
    // A unique rune already in the equipped gear.
    assert!(units.apply(&AnyMessage::ItemSlotValues(ItemSlotValues { item_guid: 1, unknown_8: LAYOUT, values: vec![0, 23] })));
    eval(&rt, "C.InstallRuneIntoSlot(Equipped, {23})");
    assert_eq!(log(&rt), "MultiValue([String(\"mod 10\"), Integer(30)])");
    // Into an item in the bag it may go; no table sends no runes.
    eval(&rt, "C.InstallRuneIntoSlot(Bag, {23}) C.InstallRuneIntoSlot(Bag)");
    assert_eq!(installs(&units), vec![(3, vec![23]), (3, vec![])]);
}

#[test]
fn engraving_info_has_the_clear_reroll_and_add_costs() {
    let (rt, _) = runtime();
    let r = eval(
        &rt,
        "local t = C.GetEngravingInfo(Equipped) local s = t.tClearInfo.arSlot local r = t.tRerollInfo \
         return #s, s[1].bAllowed, s[1].monCost:GetAmount(), s[1].monExtractGoldCost:GetAmount(), \
         s[1].monServiceTokenCost:GetAmount(), s[1].monServiceTokenCost:GetAccountCurrencyType(), s[2].bAllowed, \
         s[2].monCost, r.nSuccessChance, r.monCost:GetAmount(), r.monServiceTokenCost:GetAmount(), \
         r.arAllowed[1], r.arAllowed[2], r.arAllowed[3], t.tAddInfo",
    );
    // Clear: add cost 40000 x 20% = 8000 rounded to silver; tokens (1 + 1) x (set power 0 + 2). Reroll: 800 x 10%
    // in silver, tokens 2 x 2 + 5. Add: none, the item is at its maximum.
    assert_eq!(
        r,
        "MultiValue([Integer(3), Boolean(true), Integer(0), Integer(800000), Integer(4), Integer(9), \
         Boolean(false), Nil, Number(0.25), Integer(8000), Integer(9), Boolean(false), Boolean(true), \
         Boolean(true), Nil])"
    );
    let r = eval(
        &rt,
        "local t = C.GetEngravingInfo(Bag) local a = t.tAddInfo \
         return t.tClearInfo, #t.tRerollInfo.arAllowed, a.nSuccessChance, a.monCost:GetAmount(), \
         a.monServiceTokenCost:GetAmount()",
    );
    assert_eq!(r, "MultiValue([Nil, Integer(1), Number(0.5), Integer(40000), Integer(13)])");
    let r = eval(
        &rt,
        "local t = C.GetEngravingInfo() return t.tClearInfo, t.tRerollInfo.nSuccessChance, \
         t.tRerollInfo.monCost, t.tAddInfo.nSuccessChance",
    );
    assert_eq!(r, "MultiValue([Nil, Number(0.25), Nil, Number(0.5)])");
}

#[test]
fn a_full_item_has_no_reroll_info() {
    let (rt, units) = runtime();
    let values = ItemSlotValues { item_guid: 1, unknown_8: LAYOUT, values: vec![20, 21, 25] };
    assert!(units.apply(&AnyMessage::ItemSlotValues(values)));
    assert_eq!(eval(&rt, "return C.GetEngravingInfo(Equipped).tRerollInfo"), "MultiValue([Nil])");
}

#[test]
fn modified_items_fire_item_modified() {
    let (rt, units) = runtime();
    let data = ItemInstanceData { item_guid: 3, unknown_10: 1 << 3 | 2, ..ItemInstanceData::default() };
    assert!(units.apply(&AnyMessage::ItemInstanceData(data)));
    assert_eq!(log(&rt), "MultiValue([String(\"mod 12\")])");
    assert_eq!(eval(&rt, "return #C.GetEngravingInfo(Bag).tRerollInfo.arAllowed"), "MultiValue([Integer(4)])");
    // An unknown item changes nothing.
    assert!(units.apply(&AnyMessage::ItemSlotValues(ItemSlotValues { item_guid: 99, ..ItemSlotValues::default() })));
    assert_eq!(log(&rt), "MultiValue([])");
}
