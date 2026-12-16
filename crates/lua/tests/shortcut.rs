//! `GameLib.SetShortcutMount` / `GetShortcutMount` (`FUN_1403a9cd0`) and `SetShortcutPotion` / `GetShortcutPotion`
//! (`FUN_140705730`).

use std::rc::Rc;

use openstar_lua::openstar_rules::{Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{AbilityBook, AbilityBookEntry, AnyMessage, ItemAdd, ItemLocation, ItemRecord};
use openstar_lua::{GameInfo, GameLib, LuaRuntime, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let mut spells = SpellCasts::from_spells([
        (1001, SpellCast { base_id: 100, tier: 1, tags: [5, 6, 0, 0, 0], ..Default::default() }),
        (2001, SpellCast { base_id: 200, tier: 1, tags: [5, 6, 0, 0, 0], ..Default::default() }),
        (3001, SpellCast { base_id: 300, tier: 1, tags: [6, 0, 0, 0, 0], ..Default::default() }),
    ]);
    for (base, id) in [(100, 1001), (200, 2001), (300, 3001)] {
        spells.add_tier(base, 1, id);
    }
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_spells(spells));
    units.set_player(Some(1));
    units.apply(&AnyMessage::AbilityBook(AbilityBook {
        entries: vec![
            AbilityBookEntry { spell4_base_id: 100, tier: 1, spec_index: 0 },
            AbilityBookEntry { spell4_base_id: 300, tier: 1, spec_index: 0 },
        ],
    }));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

#[test]
fn a_known_mount_becomes_the_shortcut() {
    let (rt, _) = runtime();
    assert_eq!(eval(&rt, "require 'GameLib' return GameLib.GetShortcutMount()"), ["Integer(0)"]);
    // Unknown mount, a known spell that is not a mount, no spell, no id: refused.
    assert_eq!(
        eval(
            &rt,
            "return GameLib.SetShortcutMount(2001), GameLib.SetShortcutMount(3001), GameLib.SetShortcutMount(9), \
             GameLib.SetShortcutMount()"
        ),
        ["Boolean(false)", "Boolean(false)", "Boolean(false)", "Boolean(false)"]
    );
    assert_eq!(eval(&rt, "return GameLib.GetShortcutMount()"), ["Integer(0)"]);
    assert_eq!(eval(&rt, "return GameLib.SetShortcutMount(1001), GameLib.GetShortcutMount()"), [
        "Boolean(true)",
        "Integer(1001)"
    ]);
    // A refused id leaves the shortcut as it was.
    assert_eq!(eval(&rt, "return GameLib.SetShortcutMount(2001), GameLib.GetShortcutMount()"), [
        "Boolean(false)",
        "Integer(1001)"
    ]);
}

#[test]
fn a_potion_in_the_inventory_becomes_the_shortcut() {
    let (rt, units) = runtime();
    let add = |guid: u64, item_id: u32, location: u16| {
        let location = ItemLocation { location, slot: guid as u32 };
        let item = ItemRecord { item_guid: guid, item_id, location, ..Default::default() };
        assert!(units.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 49 })));
    };
    add(1, 500, 1);
    add(2, 600, 0);
    assert_eq!(eval(&rt, "require 'GameLib' return GameLib.GetShortcutPotion()"), ["Integer(0)"]);
    // Only the inventory counts, not the equipped items.
    assert_eq!(eval(&rt, "return GameLib.SetShortcutPotion(600), GameLib.GetShortcutPotion()"), [
        "Boolean(false)",
        "Integer(0)"
    ]);
    assert_eq!(eval(&rt, "return GameLib.SetShortcutPotion(500), GameLib.GetShortcutPotion()"), [
        "Boolean(true)",
        "Integer(500)"
    ]);
}
