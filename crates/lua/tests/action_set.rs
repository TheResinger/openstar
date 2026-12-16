//! `ActionSetLib.GetCurrentActionSet` over the 0x019D action sets.

use std::rc::Rc;

use openstar_lua::openstar_rules::{Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{ActionSet, ActionSetEntry, AnyMessage, ItemLocation};
use openstar_lua::{ActionSetLib, LuaRuntime, Units};

fn entry(slot: u32, shortcut_type: u8, object_id: u32) -> ActionSetEntry {
    ActionSetEntry { shortcut_type, location: ItemLocation { location: 0, slot }, object_id }
}

#[test]
fn current_action_set() {
    let class = |base_id| SpellCast { base_id, tier: 1, spell_type: 5, ..Default::default() };
    let mut spells = SpellCasts::from_spells([
        (5001, class(500)),
        (6001, class(600)),
        (7001, SpellCast { base_id: 700, tier: 1, spell_type: 30, ..Default::default() }),
    ]);
    for (base, id) in [(500, 5001), (600, 6001), (700, 7001)] {
        spells.add_tier(base, 1, id);
    }
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_spells(spells));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(ActionSetLib).unwrap();
    rt.eval("t", "A = require 'ActionSetLib'").unwrap();
    let ask = |rt: &LuaRuntime| format!("{:?}", rt.eval("t", "return table.concat(A.GetCurrentActionSet(), ',')").unwrap());
    assert_eq!(format!("{:?}", rt.eval("t", "return A.GetCurrentActionSet()").unwrap()), "MultiValue([Nil])");
    units.set_player(Some(1));
    units.apply(&AnyMessage::ActionSet(ActionSet {
        action_set_index: 0,
        set_flags: 1,
        result: 1,
        entries: vec![
            entry(0, 4, 500),
            // A non-class spell is not shown on the class slots, and a class ability not on slots 8..11.
            entry(1, 4, 700),
            entry(8, 4, 700),
            entry(9, 4, 600),
            // An item shortcut has no spell here.
            entry(2, 1, 1234),
        ],
    }));
    assert_eq!(ask(&rt), "MultiValue([String(\"500,0,0,0,0,0,0,0,700,0,0,0\")])");
    // Type 0 empties a slot.
    units.apply(&AnyMessage::ActionSet(ActionSet {
        action_set_index: 0,
        set_flags: 1,
        result: 1,
        entries: vec![entry(0, 0, 0)],
    }));
    assert_eq!(ask(&rt), "MultiValue([String(\"0,0,0,0,0,0,0,0,700,0,0,0\")])");
}
