//! The action bar keys (`openstar_lua::action_bar`): a slot's key presses its action set shortcut, which sends
//! 0x04DB AbilityButton (or 0x009A CastAbilitySlot) for the slot's ability.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::action_bar::{slot_of_action, ActionBarSettings};
use openstar_lua::innate::ClassInnate;
use openstar_lua::openstar_rules::{FormulaRow, Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{
    ActionSet, ActionSetEntry, AnyMessage, CharacterInitialize, CharacterInitializeItem, ItemLocation, ItemRecord,
    RegisterWorldUnit, StanceChanged,
};
use openstar_lua::{ClientRequest, Units};

const PLAYER: u32 = 1;
const STRIKE_BASE: u32 = 500;
const STRIKE: u32 = 5001;
const RETICLE_BASE: u32 = 600;
const RETICLE: u32 = 6001;
const TAGGED_BASE: u32 = 700;
const TAGGED: u32 = 7001;
/// A class whose innate is the strike, and one whose innate is the tagged spell.
const STRIKER: u32 = 3;
const TAGGER: u32 = 4;
const HOLD: ActionBarSettings = ActionBarSettings { hold_to_continue: true };

fn store(debounce_ms: Option<u32>) -> Rc<Units> {
    let class = |base_id, target_type, tags| SpellCast {
        base_id,
        tier: 1,
        spell_type: 5,
        target_type,
        tags,
        ..Default::default()
    };
    let mut spells = SpellCasts::from_spells([
        (STRIKE, class(STRIKE_BASE, 0, [0; 5])),
        (RETICLE, class(RETICLE_BASE, 4, [0; 5])),
        (TAGGED, class(TAGGED_BASE, 0, [10, 0, 0, 0, 0])),
    ]);
    for (base, id) in [(STRIKE_BASE, STRIKE), (RETICLE_BASE, RETICLE), (TAGGED_BASE, TAGGED)] {
        spells.add_tier(base, 1, id);
    }
    let formulas = Formulas::from_rows(
        debounce_ms.map(|ms| (1138, FormulaRow { ints: [ms, 0, 0, 0, 0], ..Default::default() })),
    );
    let innate = |active| ClassInnate::from_row([active, 0, 0], [0; 3], [0; 3]);
    let innates = HashMap::from([(STRIKER, innate(STRIKE)), (TAGGER, innate(TAGGED))]);
    let units = Rc::new(Units::new(formulas).with_spells(spells).with_class_innates(innates));
    units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: PLAYER, ..Default::default() }));
    units.set_player(Some(PLAYER));
    let record = |slot, item_id| CharacterInitializeItem {
        record: ItemRecord { item_id, location: ItemLocation { location: 4, slot }, ..Default::default() },
        reason: 0,
    };
    units.apply(&AnyMessage::CharacterInitialize(CharacterInitialize {
        items: vec![record(3, STRIKE_BASE), record(4, RETICLE_BASE), record(5, TAGGED_BASE)],
        ..Default::default()
    }));
    let entry = |slot, object_id| ActionSetEntry {
        shortcut_type: 4,
        location: ItemLocation { location: 0, slot },
        object_id,
    };
    units.apply(&AnyMessage::ActionSet(ActionSet {
        action_set_index: 0,
        set_flags: 1,
        result: 1,
        entries: vec![entry(0, STRIKE_BASE), entry(1, RETICLE_BASE), entry(2, TAGGED_BASE)],
    }));
    units
}

/// The requests queued, as `(opcode-ish name, ability index, pressed)`.
fn sent(units: &Units) -> Vec<(&'static str, u16, bool)> {
    units
        .drain_requests()
        .into_iter()
        .filter_map(|r| match r {
            ClientRequest::AbilityButton(m) => Some(("04DB", m.ability_index, m.pressed)),
            ClientRequest::CastAbilitySlot(m) => Some(("009A", m.slot, true)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_bar_actions_are_slots_0_to_47() {
    assert_eq!(slot_of_action(49), Some(0));
    assert_eq!(slot_of_action(96), Some(47));
    assert_eq!(slot_of_action(48), None);
}

#[test]
fn a_key_presses_and_releases_the_slots_ability() {
    let units = store(None);
    units.action_bar_key(0, true, HOLD, 0);
    assert_eq!(sent(&units), [("04DB", 3, true)]);
    units.action_bar_key(0, false, HOLD, 400);
    assert_eq!(sent(&units), [("04DB", 3, false)]);
    // An empty slot sends nothing.
    units.action_bar_key(5, true, HOLD, 500);
    units.action_bar_key(5, false, HOLD, 600);
    assert!(sent(&units).is_empty());
}

#[test]
fn a_held_ability_is_not_pressed_twice() {
    let units = store(None);
    units.action_bar_key(0, true, HOLD, 0);
    units.action_bar_tick(HOLD, 1000);
    // A second press with no release in between: the ability is still held.
    units.action_bar_key(0, true, HOLD, 2000);
    assert_eq!(sent(&units), [("04DB", 3, true)]);
}

#[test]
fn a_quick_tap_again_waits_for_the_debounce() {
    let units = store(Some(200));
    units.action_bar_key(0, true, HOLD, 0);
    units.action_bar_key(0, false, HOLD, 50);
    // Pressed again within 200 ms: held back, then pressed when the timer fires.
    units.action_bar_key(0, true, HOLD, 100);
    assert_eq!(sent(&units), [("04DB", 3, true), ("04DB", 3, false)]);
    units.action_bar_tick(HOLD, 199);
    assert!(sent(&units).is_empty());
    units.action_bar_tick(HOLD, 200);
    assert_eq!(sent(&units), [("04DB", 3, true)]);
}

#[test]
fn reticle_and_tagged_spells_cast_with_0x009a() {
    let units = store(None);
    // A ground-reticle spell casts on the press.
    units.action_bar_key(1, true, HOLD, 0);
    assert_eq!(sent(&units), [("009A", 4, true)]);
    // A spell tagged 3, 4, 5 or 10 casts on the release.
    units.action_bar_key(2, true, HOLD, 1000);
    assert!(sent(&units).is_empty());
    units.action_bar_key(2, false, HOLD, 1100);
    assert_eq!(sent(&units), [("009A", 5, true)]);
}

#[test]
fn without_hold_to_continue_the_release_casts() {
    let units = store(None);
    let off = ActionBarSettings { hold_to_continue: false };
    units.action_bar_key(0, true, off, 0);
    assert!(sent(&units).is_empty());
    units.action_bar_key(0, false, off, 100);
    assert_eq!(sent(&units), [("009A", 3, true)]);
}

/// `store` with the player of `class` and its first innate selected (0x019F).
fn innate_store(class: u32) -> Rc<Units> {
    let units = store(None);
    units.update(PLAYER, |u| u.class_id = class);
    units.apply(&AnyMessage::StanceChanged(StanceChanged { stance_index: 0 }));
    units
}

#[test]
fn the_innate_key_presses_and_releases_the_innate_ability() {
    let units = innate_store(STRIKER);
    units.innate_key(true, HOLD, 0);
    assert_eq!(sent(&units), [("04DB", 3, true)]);
    units.innate_key(false, HOLD, 400);
    assert_eq!(sent(&units), [("04DB", 3, false)]);
}

#[test]
fn the_innate_key_casts_as_a_slot_does() {
    // Without hold-to-continue the release casts.
    let units = innate_store(STRIKER);
    let off = ActionBarSettings { hold_to_continue: false };
    units.innate_key(true, off, 0);
    assert!(sent(&units).is_empty());
    units.innate_key(false, off, 100);
    assert_eq!(sent(&units), [("009A", 3, true)]);
    // So does a tagged spell's.
    let units = innate_store(TAGGER);
    units.innate_key(true, HOLD, 0);
    assert!(sent(&units).is_empty());
    units.innate_key(false, HOLD, 100);
    assert_eq!(sent(&units), [("009A", 5, true)]);
}

#[test]
fn the_innate_key_does_nothing_without_an_innate() {
    let units = store(None);
    units.innate_key(true, HOLD, 0);
    units.innate_key(false, HOLD, 100);
    assert!(sent(&units).is_empty());
}
