//! `GameLib.IsNeedRollAllowed` (`FUN_1406ff510` -> `FUN_14070cce0`): a drop in the roll set whose item the player
//! could use, and for armour only the heaviest weight the player wears.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{AnyMessage, CharacterInitialize, LootItem, LootList};
use openstar_lua::{GameInfo, GameLib, Item2Row, ItemData, ItemKindRow, LuaRuntime, UnitState, Units};

const HEAVY: u32 = 1;
const MEDIUM: u32 = 2;
const LIGHT: u32 = 3;
const PISTOL: u32 = 4;
const WARRIOR_ONLY: u32 = 5;
const HIGH_LEVEL: u32 = 6;
const POTION: u32 = 7;

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let gear = |id, category| Item2Row { id, category, item_type: 100, ..Item2Row::default() };
    let rows = [
        gear(HEAVY, 1),
        gear(MEDIUM, 2),
        gear(LIGHT, 3),
        gear(PISTOL, 4),
        Item2Row { class_required: 0b1, ..gear(WARRIOR_ONLY, 3) },
        Item2Row { required_level: 50, ..gear(HIGH_LEVEL, 2) },
        Item2Row { id: POTION, category: 1, ..Item2Row::default() },
    ];
    let types = HashMap::from([(100, ItemKindRow { flags: 0x400, item_slot: 7, ..Default::default() })]);
    // Item2Category.itemProficiencyId: Heavy, Medium, Light Armor and a pistol.
    let category = |proficiency| ItemKindRow { proficiency, ..Default::default() };
    let categories = HashMap::from([(1, category(2)), (2, category(3)), (3, category(4)), (4, category(5))]);
    let mut data = ItemData::from_rows(&rows, types, categories, HashMap::new(), HashMap::from([(7, 1)]));
    // ItemProficiency.bitMask.
    data.proficiencies = HashMap::from([(2, 2), (3, 4), (4, 8), (5, 16)]);
    let weights = FormulaRow { ints: [2, 4, 8, 0, 0], floats: [0.0; 5] };
    let units = Rc::new(Units::new(Formulas::from_rows([(1036, weights)])));
    units.insert(1, UnitState { class_id: 3, level: 10, ..UnitState::default() });
    units.set_player(Some(1));
    // Medium and Light Armor and pistols.
    units.apply(&AnyMessage::CharacterInitialize(CharacterInitialize {
        unknown_90_to_a0: [0, 0, 4 | 8 | 16, 0, 0],
        ..Default::default()
    }));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(data));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "GameLib = require 'GameLib'").unwrap();
    (rt, units)
}

fn allowed(rt: &LuaRuntime, loot_id: u32) -> bool {
    let v = rt.eval("t", &format!("return GameLib.IsNeedRollAllowed({loot_id})")).unwrap();
    match format!("{v:?}").as_str() {
        "MultiValue([Boolean(true)])" => true,
        "MultiValue([Boolean(false)])" => false,
        other => panic!("{other}"),
    }
}

#[test]
fn need_is_allowed_on_usable_items_of_the_heaviest_armour_worn() {
    let (rt, units) = runtime();
    let roll = |loot_id, static_id| LootItem { loot_id, static_id, count: 1, unknown_14: true, ..LootItem::default() };
    let items = vec![
        roll(10, HEAVY),
        roll(11, MEDIUM),
        roll(12, LIGHT),
        roll(13, PISTOL),
        roll(14, WARRIOR_ONLY),
        roll(15, HIGH_LEVEL),
        roll(16, POTION),
        LootItem { unknown_14: false, ..roll(17, MEDIUM) },
        LootItem { r#type: 2, ..roll(18, 1) },
    ];
    units.apply(&AnyMessage::LootList(LootList { owner_unit_id: 50, items, ..LootList::default() }));
    // Heavy armour needs a proficiency the player lacks; Light Armor is lighter than the Medium it wears.
    assert!(!allowed(&rt, 10));
    assert!(allowed(&rt, 11));
    assert!(!allowed(&rt, 12));
    // A weapon is not an armour weight.
    assert!(allowed(&rt, 13));
    // The wrong class fails; a level too low does not.
    assert!(!allowed(&rt, 14));
    assert!(allowed(&rt, 15));
    // Not gear: only usability counts (category 1's Heavy proficiency is lacking).
    assert!(!allowed(&rt, 16));
    // Not in the roll set, not an item, unknown.
    assert!(!allowed(&rt, 17));
    assert!(!allowed(&rt, 18));
    assert!(!allowed(&rt, 99));
}
