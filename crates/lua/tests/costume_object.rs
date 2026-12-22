//! The costume records 0x00D9 CostumeList / 0x00D8 CostumeUpdate keep, `CostumesLib.GetCostume` (`FUN_1407633f0`)
//! and the `Game.Costume` object (`FUN_14073f5c0` and the methods at `0x140c5f200`), 0x0257 CostumeSaveResult, and
//! `Costume.is`.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::costume::{CostumeTables, DyeRampRow};
use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{
    AnyMessage, CostumeList, CostumeRecord, CostumeSaveRequest, CostumeSaveResult, CostumeSlotEntry, CostumeUpdate,
    CostumeUnlockedItemsSnapshot, ItemAdd, ItemLocation, ItemRecord, RegisterUnitKind20, RegisterUnitKindBody,
    RegisterWorldUnit, RewardProperties, RewardPropertyEntry,
};
use openstar_lua::{ClientRequest, CostumeLib, CostumesLib, Item2Row, ItemData, ItemKindRow, LuaRuntime, Units};

const PLAYER: u32 = 0x10;
const CHEST: u32 = 10;
const LEGS: u32 = 11;
const HAT: u32 = 12;
const GUN: u32 = 20;
const DYED: u32 = 0x8000_0000;

/// A chest (`ItemSlot` 1), legs (2), a hat (3) and a gun (20), each with its own `ItemDisplay` row.
fn items() -> ItemData {
    let row = |id, item_type, item_display| Item2Row {
        id,
        item_type,
        item_display,
        max_stack: 1,
        icon: format!("Icon_{id}"),
        power_level: 10,
        ..Item2Row::default()
    };
    let rows = [row(CHEST, 1, 500), row(LEGS, 2, 501), row(HAT, 3, 503), row(GUN, 20, 502)];
    let types = [1, 2, 3, 20]
        .into_iter()
        .map(|slot| (slot, ItemKindRow { flags: 0x400, item_slot: slot, ..Default::default() }))
        .collect();
    let slots = HashMap::from([(1, 1), (2, 2), (3, 4), (20, 0x10000)]);
    ItemData::from_rows(&rows, types, HashMap::new(), HashMap::new(), slots)
}

/// Ramp rows: 2 (index 1, "Red", 0.5), 3 (index 2, "Blue", 1.0), 4 (index 3, "Green", 0.333), and 50, also index 1
/// but of another component map (left out of the hash). The chest dyes channels 0 and 1, the others all three.
fn tables() -> CostumeTables {
    let ramp = |name: &str, ramp_index, cost_multiplier, component_map| DyeRampRow {
        name: name.into(),
        ramp_index,
        cost_multiplier,
        component_map,
        ..DyeRampRow::default()
    };
    let ramps = HashMap::from([
        (2, ramp("Red", 1, 0.5, 1)),
        (3, ramp("Blue", 2, 1.0, 1)),
        (4, ramp("Green", 3, 0.333, 1)),
        (50, ramp("Hair", 1, 1.0, 2)),
    ]);
    CostumeTables::new(ramps, HashMap::from([(500, 0b011), (501, 0b111), (502, 0b111), (503, 0b111)]))
}

fn formulas() -> Formulas {
    // 0x25a: the channels' base costs and the curve 2^((level - 10) / 10); 0x52e: the slot multipliers; 0x498: the
    // Service Token price.
    let mut cost = FormulaRow::default();
    cost.ints[..3].copy_from_slice(&[100, 200, 300]);
    cost.floats[..3].copy_from_slice(&[2.0, -10.0, 10.0]);
    let mut slot = FormulaRow::default();
    slot.floats[..3].copy_from_slice(&[1.0, 0.8, 0.7]);
    let mut tokens = FormulaRow::default();
    tokens.ints[0] = 10;
    Formulas::from_rows([(0x25a, cost), (0x52e, slot), (0x498, tokens)])
}

fn item(guid: u64, item_id: u32, location: u16, slot: u32, dyes: u32) -> AnyMessage {
    let item = ItemRecord { item_guid: guid, item_id, location: ItemLocation { location, slot }, unknown_44: dyes, ..Default::default() };
    AnyMessage::ItemAdd(ItemAdd { item, reason: 0 })
}

fn record(index: i32, scope: u8, items: [u32; 7], dyes: [u32; 7], mask: u32) -> CostumeRecord {
    CostumeRecord { costume_index: index, slot_visibility_mask: mask, costume_scope: scope, slot_item_ids: items, slot_dyes_packed: dyes }
}

/// The runtime with a level-20 player wearing the chest (dyes Red) and the legs (dyes Green), and three costume
/// slots unlocked when `slots`.
fn runtime(slots: bool) -> (LuaRuntime, Rc<Units>) {
    let data = items();
    let units = Rc::new(Units::new(formulas()).with_costume_tables(tables()));
    units.set_costume_items(&data);
    let m = RegisterWorldUnit {
        unit_id: PLAYER,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        ..Default::default()
    };
    units.apply(&AnyMessage::RegisterWorldUnit(m));
    units.set_player(Some(PLAYER));
    units.update(PLAYER, |u| u.level = 20);
    units.apply(&item(1, CHEST, 0, 0, DYED | 1));
    units.apply(&item(2, LEGS, 0, 1, DYED | 3));
    if slots {
        let entry = RewardPropertyEntry { property_id: 11, object_id: 0, value_type: 1, value: 3, ..Default::default() };
        units.apply(&AnyMessage::RewardProperties(RewardProperties { entries: vec![entry] }));
    }
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(data));
    rt.register(CostumesLib).unwrap();
    rt.register(CostumeLib).unwrap();
    rt.eval(
        "t",
        "CostumesLib = require 'CostumesLib' Costume = require 'Costume' \
         function dyes(c, slot) local s = '' for _, d in ipairs(c:GetSlotDyes(slot)) do \
           s = s .. d.nId .. ':' .. tostring(d.nRampIndex) .. ':' .. tostring(d.strName) .. ' ' end return s end \
         function cost(c, tokens) local m = c:GetCostOfChanges(tokens) \
           return m:GetAmount() .. '/' .. m:GetMoneyType() .. '/' .. m:GetAccountCurrencyType() end",
    )
    .unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    let v = rt.eval("t", code).unwrap();
    v.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

/// Costume 0: the chest (dyes Red and Blue) and the gun, the legs hidden; a mannequin; two records dropped.
fn send_records(units: &Units) {
    let chest_dyes = DYED | 1 | 2 << 10;
    let costumes = vec![
        record(0, 0, [CHEST, 0, 0, 0, 0, 0, GUN], [chest_dyes, 0, 0, 0, 0, 0, 0], 0x7f & !(1 << 1)),
        record(1, 1, [0, LEGS, 0, 0, 0, 0, 0], [0; 7], 0x7f),
        record(12, 0, [HAT, 0, 0, 0, 0, 0, 0], [0; 7], 0),
        record(0, 2, [HAT, 0, 0, 0, 0, 0, 0], [0; 7], 0),
    ];
    assert!(units.apply(&AnyMessage::CostumeList(CostumeList { costumes })));
}

#[test]
fn an_items_dye_channels_are_its_displays_flag_bits() {
    let (mut rt, _units) = runtime(false);
    rt.register(openstar_lua::ItemLib).unwrap();
    let channels = |id: u32| {
        let code = format!(
            "local d = require('Item').GetDataFromId({id}):GetAvailableDyeChannel() \
             return d and d.bDyeChannel1, d and d.bDyeChannel2, d and d.bDyeChannel3"
        );
        eval(&rt, &code)
    };
    assert_eq!(channels(CHEST), "Boolean(true) Boolean(true) Boolean(false)");
    assert_eq!(channels(LEGS), "Boolean(true) Boolean(true) Boolean(true)");
    // An equipped item, the item ID as a number, and nothing without an item.
    let by_instance = "local Item = require('Item') local e = require('Item').GetItemFromInventoryLoc(0) \
                       return e:GetAvailableDyeChannel().bDyeChannel3, Item.GetAvailableDyeChannel(11).bDyeChannel3, \
                         Item.GetAvailableDyeChannel(999), Item.GetAvailableDyeChannel(nil)";
    assert_eq!(eval(&rt, by_instance), "Boolean(false) Boolean(true) Nil Nil");
}

#[test]
fn an_items_unlock_info_is_the_wardrobes_view_of_it() {
    let (mut rt, units) = runtime(false);
    rt.register(openstar_lua::ItemLib).unwrap();
    units.apply(&AnyMessage::CostumeUnlockedItemsSnapshot(CostumeUnlockedItemsSnapshot { item_ids: vec![CHEST] }));
    let info = |item: &str| {
        let code = format!(
            "local Item = require('Item') local i = {item}:GetCostumeUnlockInfo() \
             return i.bCanUnlock, i.bUnlocked, i.bCanUseInCostume, i.strCanUseFailReason, \
               i.monUnlockCost and i.monUnlockCost:GetAmount()"
        );
        eval(&rt, &code)
    };
    // Only an instance has a price: its level times `GameFormula` 1204, 75 without the row.
    assert_eq!(info("Item.GetItemFromInventoryLoc(0)"), "Boolean(true) Boolean(true) Boolean(true) Nil Integer(750)");
    assert_eq!(
        info(&format!("Item.GetDataFromId({LEGS})")),
        "Boolean(true) Boolean(false) Boolean(true) Nil Nil"
    );
    assert_eq!(eval(&rt, "return require('Item').GetCostumeUnlockInfo(999)"), "Nil");
}

#[test]
fn the_list_and_update_keep_the_records_by_scope() {
    let (_rt, units) = runtime(true);
    send_records(&units);
    let c = units.costume_record(0, 0).unwrap();
    assert_eq!((c.items[0], c.items[6], c.mask), (CHEST, GUN, 0x7d));
    assert_eq!(units.costume_record(1, 1).unwrap().items[1], LEGS);
    // Index 12 and scope 2 were dropped; the mannequins stop at 5.
    assert_eq!(units.costume_record(11, 0).unwrap().items, [0; 7]);
    assert!(units.costume_record(12, 0).is_none() && units.costume_record(5, 1).is_none());
    let update = record(0, 0, [HAT, 0, 0, 0, 0, 0, 0], [0; 7], 1);
    assert!(units.apply(&AnyMessage::CostumeUpdate(CostumeUpdate { costume: update })));
    assert_eq!(units.costume_record(0, 0).unwrap().items[0], HAT);
}

#[test]
fn get_costume_is_bounded_by_the_costume_slots() {
    let (rt, _units) = runtime(false);
    // No `CostumeSlots`: 0 (the equipped items' costume, index -1) is below it, 1 is not.
    assert_eq!(eval(&rt, "return CostumesLib.GetCostume(0):GetId(), CostumesLib.GetCostume(1)"), "Integer(0) Nil");
    let (rt, _units) = runtime(true);
    assert_eq!(
        eval(&rt, "return CostumesLib.GetCostume(1):GetId(), CostumesLib.GetCostume(3):GetId(), CostumesLib.GetCostume(4), \
                   CostumesLib.GetCostume(13), CostumesLib.GetCostume(-1)"),
        "Integer(1) Integer(3) Nil Nil Nil"
    );
    assert_eq!(eval(&rt, "return Costume.is(CostumesLib.GetCostume(1)), Costume.is({}), Costume.is(nil)"),
        "Boolean(true) Boolean(false) Boolean(false)");
}

#[test]
fn a_costume_reads_its_record_over_the_equipped_dyes() {
    let (rt, units) = runtime(true);
    send_records(&units);
    rt.eval("t", "c = CostumesLib.GetCostume(1)").unwrap();
    assert_eq!(
        eval(&rt, "return c:GetSlotItem(1):GetItemId(), c:GetSlotItem(20):GetItemId(), c:GetSlotItem(2), c:GetSlotItem(7), \
                   c:GetSlotItemIcon(1), c:GetSlotItemIcon(2)"),
        r#"Integer(10) Integer(20) Nil Nil String("Icon_10") Nil"#
    );
    assert_eq!(eval(&rt, "return c:IsSlotVisible(1), c:IsSlotVisible(2), c:IsSlotVisible(20), c:IsSlotVisible(7)"),
        "Boolean(true) Boolean(false) Boolean(true) Boolean(false)");
    // The chest's record dyes replace the equipped chest's; the legs (no record item) keep the equipped Green.
    assert_eq!(eval(&rt, "return dyes(c, 1), dyes(c, 2), c:GetSlotDyes(8)"),
        r#"String("2:1:Red 3:2:Blue 0:nil:nil ") String("4:3:Green 0:nil:nil 0:nil:nil ") Nil"#);
    assert_eq!(eval(&rt, "return c:HasChanges(), cost(c, false), cost(c, true)"),
        r#"Boolean(false) String("0/1/0") String("0/15/9")"#);

    // The equipped items' costume: everything visible, no items, the equipped dyes.
    rt.eval("t", "e = CostumesLib.GetCostume(0)").unwrap();
    assert_eq!(eval(&rt, "return e:IsSlotVisible(2), e:GetSlotItem(1), dyes(e, 1)"),
        r#"Boolean(true) Nil String("2:1:Red 0:nil:nil 0:nil:nil ")"#);
    // It takes no items, but its dyes change and discard.
    assert_eq!(eval(&rt, "return e:SetSlotItem(1, -1), e:SetSlotDyes(1, 3, 0, 0), e:HasChanges()"),
        "Boolean(false) Boolean(true) Boolean(true)");
    assert_eq!(eval(&rt, "return e:DiscardChanges(), e:HasChanges(), dyes(e, 1)"),
        r#"Boolean(true) Boolean(false) String("2:1:Red 0:nil:nil 0:nil:nil ")"#);
}

#[test]
fn visibility_and_equality_follow_the_working_copy() {
    let (rt, units) = runtime(true);
    send_records(&units);
    rt.eval("t", "c = CostumesLib.GetCostume(1) d = CostumesLib.GetCostume(1)").unwrap();
    assert_eq!(eval(&rt, "return c == d, c == CostumesLib.GetCostume(2)"), "Boolean(true) Boolean(false)");
    // Showing the legs changes the mask once; hiding them again matches the record.
    assert_eq!(eval(&rt, "return c:SetSlotVisible(2, true), c:HasChanges(), c:SetSlotVisible(2, true)"),
        "Boolean(true) Boolean(true) Boolean(false)");
    assert_eq!(eval(&rt, "return c == d, c:SetSlotVisible(7, true)"), "Boolean(false) Boolean(false)");
    assert_eq!(eval(&rt, "return c:SetSlotVisible(2, false), c:HasChanges(), c == d"),
        "Boolean(true) Boolean(false) Boolean(true)");
}

#[test]
fn set_slot_item_needs_the_slot_and_the_unlock() {
    let (rt, units) = runtime(true);
    send_records(&units);
    let snapshot = CostumeUnlockedItemsSnapshot { item_ids: vec![CHEST, LEGS] };
    units.apply(&AnyMessage::CostumeUnlockedItemsSnapshot(snapshot));
    rt.eval("t", "c = CostumesLib.GetCostume(1)").unwrap();
    // The legs are not a chest; the hat is not unlocked; slot 7 does not exist.
    assert_eq!(eval(&rt, &format!("return c:SetSlotItem(1, {LEGS}), c:SetSlotItem(3, {HAT}), c:SetSlotItem(7, {CHEST})")),
        "Boolean(false) Boolean(false) Boolean(false)");
    assert_eq!(eval(&rt, "return c:HasChanges()"), "Boolean(false)");
    // The same item again keeps its dyes; -1 empties the slot and its dyes.
    assert_eq!(eval(&rt, &format!("return c:SetSlotItem(1, {CHEST}), c:HasChanges(), dyes(c, 1)")),
        r#"Boolean(true) Boolean(false) String("2:1:Red 3:2:Blue 0:nil:nil ")"#);
    assert_eq!(eval(&rt, "return c:SetSlotItem(1, -1), c:GetSlotItem(1), c:HasChanges(), dyes(c, 1)"),
        r#"Boolean(true) Nil Boolean(true) String("0:nil:nil 0:nil:nil 0:nil:nil ")"#);
    // An inventory id (location 1, slot 5) names the hat there, once it is unlocked.
    units.apply(&item(3, HAT, 1, 5, 0));
    units.apply(&AnyMessage::CostumeUnlockedItemsSnapshot(CostumeUnlockedItemsSnapshot { item_ids: vec![HAT] }));
    assert_eq!(eval(&rt, "return c:SetSlotItem(3, 0x105), c:GetSlotItem(3):GetItemId()"), "Boolean(true) Integer(12)");
    assert_eq!(eval(&rt, "return c:DiscardChanges(), c:HasChanges(), c:GetSlotItem(1):GetItemId(), c:GetSlotItem(3)"),
        "Boolean(true) Boolean(false) Integer(10) Nil");
}

#[test]
fn dye_changes_cost_by_channel_slot_and_level() {
    let (rt, units) = runtime(true);
    send_records(&units);
    rt.eval("t", "c = CostumesLib.GetCostume(1)").unwrap();
    // The chest: channel 0 Red -> Blue (100 * 1.0 * 2^1 * 1.0 = 200), channel 1 Blue -> Red (200 * 0.5 * 2 = 200);
    // a negative dye reads 0 on channel 2, which the chest's display does not dye anyway.
    assert_eq!(eval(&rt, "return c:SetSlotDyes(1, 3, 2, -5), c:HasChanges(), dyes(c, 1)"),
        r#"Boolean(true) Boolean(true) String("3:2:Blue 2:1:Red 0:nil:nil ")"#);
    assert_eq!(eval(&rt, "return cost(c, false), cost(c, true), c:SaveChanges()"),
        r#"String("400/1/0") String("10/15/9") Boolean(false)"#);
    assert!(units.drain_requests().is_empty());
    // The legs (the equipped item, no costume item) on channel 2: 300 * 0.333 * 2 = 199.8, rounded up.
    assert_eq!(eval(&rt, "c:DiscardChanges() c:SetSlotDyes(2, 4, 0, 4) return cost(c, false)"), r#"String("200/1/0")"#);
    // A level-10 player pays 300 * 0.333 * 2^0 = 99.9 -> 100.
    units.update(PLAYER, |u| u.level = 10);
    assert_eq!(eval(&rt, "return cost(c, false)"), r#"String("100/1/0")"#);
    // Removing a dye has no ramp row: free, so it saves.
    assert_eq!(eval(&rt, "c:DiscardChanges() c:SetSlotDyes(1, 0, 3, 0) return cost(c, false), cost(c, true), c:SaveChanges()"),
        r#"String("0/1/0") String("0/15/9") Boolean(true)"#);
    let mut slots: [CostumeSlotEntry; 7] = Default::default();
    slots[0] = CostumeSlotEntry { item_id: CHEST, dyes: [0, 3, 0] };
    slots[1].dyes = [4, 0, 0];
    slots[6].item_id = GUN;
    let expect = CostumeSaveRequest {
        costume_index: 0,
        costume_scope: 0,
        costume_guid_or_owner: 0,
        slots,
        slot_visibility_mask: 0x7d,
        use_service_tokens: false,
    };
    assert_eq!(units.drain_requests(), vec![ClientRequest::CostumeSave(expect)]);
    // Without changes nothing saves.
    assert_eq!(eval(&rt, "c:DiscardChanges() return c:SaveChanges()"), "Boolean(false)");
}

#[test]
fn the_save_result_fires_scope_index_result() {
    let (rt, units) = runtime(true);
    rt.eval("t", "seen = '' H = {} function H:R(a, b, c) seen = seen .. a .. ' ' .. b .. ' ' .. c end \
                  Apollo.RegisterEventHandler('CostumeSaveResult', 'R', H)").unwrap();
    let m = CostumeSaveResult { costume_index: 2, costume_scope: 1, result: 5 };
    assert!(units.apply(&AnyMessage::CostumeSaveResult(m)));
    rt.fire_unit_events();
    assert_eq!(eval(&rt, "return seen"), r#"String("1 2 5")"#);
}

/// `GameLib.GetKnownDyes` (`FUN_1406f8f90`) and `GameLib.GetDyeCost` (`FUN_1406f96c0`).
mod gamelib_dyes {
    use super::*;
    use openstar_lua::generic_unlock::{GenericUnlockEntryRow, GenericUnlocks};
    use openstar_lua::openstar_wire::CharacterGenericUnlockList;
    use openstar_lua::{GameInfo, GameLib, LuaUnit};

    /// Ramps 2 (listed), 3 (listed but behind prerequisite 99, which is not in the table), 4 (not listed) and 50
    /// (listed, not unlocked); the unlock entries 10..12 give type 1 objects 2, 3 and 4, and entry 13 object 50.
    fn runtime() -> (LuaRuntime, Rc<Units>) {
        let ramp = |name: &str, ramp_index, cost_multiplier, flags, prerequisite| DyeRampRow {
            name: name.into(),
            ramp_index,
            cost_multiplier,
            component_map: 1,
            flags,
            prerequisite,
        };
        let ramps = HashMap::from([
            (2, ramp("Red", 1, 0.5, 2, 0)),
            (3, ramp("Blue", 2, 1.0, 3, 99)),
            (4, ramp("Green", 3, 0.25, 1, 0)),
            (50, ramp("Hair", 4, 1.0, 2, 0)),
        ]);
        let tables = CostumeTables::new(ramps, HashMap::from([(500, 0b011), (501, 0b111)]));
        let entry = |id, unlock_object| GenericUnlockEntryRow { id, unlock_type: 1, unlock_object, ..Default::default() };
        let unlocks = GenericUnlocks::new(vec![entry(10, 2), entry(11, 3), entry(12, 4), entry(13, 50)], vec![], HashMap::new());
        let data = items();
        let units = Rc::new(Units::new(formulas()).with_costume_tables(tables).with_generic_unlocks(unlocks));
        units.set_costume_items(&data);
        let m = RegisterWorldUnit {
            unit_id: PLAYER,
            kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
            ..Default::default()
        };
        units.apply(&AnyMessage::RegisterWorldUnit(m));
        units.set_player(Some(PLAYER));
        units.update(PLAYER, |u| u.level = 20);
        units.apply(&item(1, CHEST, 0, 0, 0));
        units.apply(&item(2, LEGS, 0, 1, 0));
        units.apply(&AnyMessage::CharacterGenericUnlockList(CharacterGenericUnlockList { entry_ids: vec![10, 11, 12] }));
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::clone(&units));
        rt.attach_items(Rc::new(data));
        rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
        rt.eval("t", "GameLib = require 'GameLib'").unwrap();
        rt.lua().globals().set("me", LuaUnit(PLAYER)).unwrap();
        rt.eval(
            "t",
            "for _, i in ipairs(me:GetEquippedItems()) do if i:GetItemId() == 10 then Chest = i else Legs = i end end",
        )
        .unwrap();
        (rt, units)
    }

    #[test]
    fn known_dyes_are_the_listed_unlocked_ramps() {
        let (rt, _units) = runtime();
        let list = "local s = '' for _, d in ipairs(GameLib.GetKnownDyes()) do \
            s = s .. d.nId .. ':' .. d.strName .. ':' .. d.nRampIndex .. ' ' end return s";
        assert_eq!(eval(&rt, list), r#"String("2:Red:1 ")"#);
    }

    #[test]
    fn the_dye_cost_adds_each_dyed_channel_on_each_item() {
        let (rt, _units) = runtime();
        // Level 20: 2^((20 - 10) / 10) = 2. The chest dyes channels 0 and 1, the legs all three; both are slot 1/2
        // items (multiplier 1.0).
        // Chest: 100 * 0.5 * 2 + 200 * 1.0 * 2 = 500.
        assert_eq!(eval(&rt, "return GameLib.GetDyeCost(Chest, 2, 3, 4):GetAmount()"), "Integer(500)");
        // Both: 500 + legs 100 + 400 + 300 * 0.25 * 2 = 1150.
        assert_eq!(eval(&rt, "return GameLib.GetDyeCost({Chest, Legs}, 2, 3, 4):GetAmount()"), "Integer(1150)");
        assert_eq!(eval(&rt, "return GameLib.GetDyeCost({Legs}, 0, 0, 4):GetAmount()"), "Integer(150)");
        // Errors: no item, an unknown dye, a dye that is not a number.
        assert!(rt.eval("t", "GameLib.GetDyeCost({}, 0, 0, 0)").is_err());
        assert!(rt.eval("t", "GameLib.GetDyeCost(Chest, 7, 0, 0)").is_err());
        assert!(rt.eval("t", "GameLib.GetDyeCost(Chest, 'x', 0, 0)").is_err());
    }
}
