//! The action bar keys (`openstar_lua::action_bar`): a slot's key presses its action set shortcut, which sends
//! 0x04DB AbilityButton (or 0x009A CastAbilitySlot) for the slot's ability.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::action_bar::{slot_of_action, ActionBarSettings};
use openstar_lua::innate::ClassInnate;
use openstar_lua::openstar_rules::{FormulaRow, Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{
    ActionSet, ActionSetEntry, AnyMessage, CharacterInitialize, CharacterInitializeItem, ItemLocation, ItemRecord,
    RegisterWorldUnit, SpellCastResult, SpellCooldown, SpellCooldownsCleared, SpellFailed, SpellGo,
    SpellStart, SpellStartOwn, StanceChanged,
};
use openstar_lua::{ClientRequest, CombatEvent, Units};

const PLAYER: u32 = 1;
const STRIKE_BASE: u32 = 500;
const STRIKE: u32 = 5001;
const RETICLE_BASE: u32 = 600;
const RETICLE: u32 = 6001;
const TAGGED_BASE: u32 = 700;
const TAGGED: u32 = 7001;
/// A class whose innate is the strike, and one whose innate is the tagged spell.
const AIMED_BASE: u32 = 41;
const AIMED: u32 = 4100;
const STRIKER: u32 = 3;
const TAGGER: u32 = 4;
const HOLD: ActionBarSettings = ActionBarSettings { hold_to_continue: true, queue_max_ms: 500 };
/// A cooldown group of the strike's, and a spell with a 2 s cast.
const STRIKE_GROUP: u32 = 77;
const SLOW: u32 = 8001;

/// The `SpellCoolDown` row of the test abilities' global cooldown.
const GLOBAL_ROW: u32 = 127;
const GLOBAL_MS: u32 = 1250;

fn store(debounce_ms: Option<u32>) -> Rc<Units> {
    store_with(debounce_ms, 0)
}

/// `store` whose abilities start the global cooldown of `row`, 0 for none.
fn store_with(debounce_ms: Option<u32>, row: u32) -> Rc<Units> {
    let class = |base_id, target_type, tags| SpellCast {
        base_id,
        tier: 1,
        spell_type: 5,
        target_type,
        tags,
        global_cooldown_id: row,
        ..Default::default()
    };
    let mut spells = SpellCasts::from_spells([
        (STRIKE, SpellCast { cooldown_ids: [0, STRIKE_GROUP, 0], ..class(STRIKE_BASE, 0, [0; 5]) }),
        (SLOW, SpellCast { cast_time_ms: 2000, cast_bar_type: 1, ..Default::default() }),
        (RETICLE, class(RETICLE_BASE, 4, [0; 5])),
        (TAGGED, class(TAGGED_BASE, 0, [10, 0, 0, 0, 0])),
        (AIMED, class(AIMED_BASE, 1, [0; 5])),
    ]);
    spells.add_cooldown_row(GLOBAL_ROW, GLOBAL_MS);
    for (base, id) in [(STRIKE_BASE, STRIKE), (RETICLE_BASE, RETICLE), (TAGGED_BASE, TAGGED), (AIMED_BASE, AIMED)] {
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
        items: vec![record(3, STRIKE_BASE), record(4, RETICLE_BASE), record(5, TAGGED_BASE), record(6, AIMED_BASE)],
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
        entries: vec![entry(0, STRIKE_BASE), entry(1, RETICLE_BASE), entry(2, TAGGED_BASE), entry(3, AIMED_BASE)],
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
fn a_cast_names_the_unit_its_target_type_asks_for() {
    const OTHER: u32 = 99;
    let units = store(None);
    units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: OTHER, ..Default::default() }));
    units.update(PLAYER, |u| u.target = OTHER);
    let named = |slot: u8, now| {
        units.action_bar_key(slot, true, HOLD, now);
        units.action_bar_key(slot, false, HOLD, now + 500);
        let of = |r| match r {
            ClientRequest::AbilityButton(m) => Some(m.target_unit_id),
            ClientRequest::CastAbilitySlot(m) => Some(m.target_unit_id),
            _ => None,
        };
        units.drain_requests().into_iter().filter_map(of).collect::<Vec<_>>()
    };
    // Cast round the caster (0): the caster, press and release, whatever it has targeted.
    assert_eq!(named(0, 0), [PLAYER, PLAYER]);
    // On the ground (4): none.
    assert!(named(1, 2000).iter().all(|&u| u == 0));
    // At a unit (1): the target.
    assert_eq!(named(3, 4000), [OTHER, OTHER]);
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
    let off = ActionBarSettings { hold_to_continue: false, ..HOLD };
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
    let off = ActionBarSettings { hold_to_continue: false, ..HOLD };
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

/// The reasons of the casts refused since the last call.
fn refused(units: &Units) -> Vec<u16> {
    let refusal = |e| match e {
        CombatEvent::CastRefused { reason, .. } => Some(reason),
        _ => None,
    };
    units.drain_events().into_iter().filter_map(refusal).collect()
}

/// Taps slot 0's key at `now`, with the queue `queue_max_ms` long, long enough after the last tap for the debounce.
fn tap(units: &Units, slot: u8, queue_max_ms: u32, now: u64) {
    let settings = ActionBarSettings { queue_max_ms, ..HOLD };
    units.action_bar_tick(settings, now);
    units.action_bar_key(slot, true, settings, now);
    units.action_bar_key(slot, false, settings, now);
}

fn cooldown(r#type: u8, cooldown_id: u32, duration_ms: u32) -> AnyMessage {
    AnyMessage::SpellCooldown(SpellCooldown { r#type, spell4_id: 0, cooldown_id, duration_ms })
}

#[test]
fn a_press_goes_out_whatever_cooldown_runs() {
    // (kind, id): the global cooldown, the spell's own and one of its groups. The 0x04DB press is the server's to
    // refuse or to hold.
    for (kind, id) in [(0, 0), (1, STRIKE), (2, STRIKE_GROUP)] {
        for queue in [0, 250, 500] {
            let units = store(None);
            units.set_clock(0);
            units.apply(&cooldown(kind, id, 1000));
            units.set_clock(1000 - queue - 1);
            tap(&units, 0, queue, 0);
            assert!(refused(&units).is_empty(), "kind {kind}, {} ms left with a queue of {queue}", queue + 1);
            assert!(sent(&units).contains(&("04DB", 3, true)));
            units.set_clock(1000 - queue);
            tap(&units, 0, queue, 1000);
            assert!(refused(&units).is_empty());
            assert!(sent(&units).contains(&("04DB", 3, true)), "kind {kind}, {queue} ms left");
        }
    }
    // Another spell's cooldown and another group are nothing to it.
    let units = store(None);
    units.apply(&cooldown(1, RETICLE, 9000));
    units.apply(&cooldown(2, 78, 9000));
    tap(&units, 0, 500, 0);
    assert_eq!(sent(&units), [("04DB", 3, true), ("04DB", 3, false)]);
}

#[test]
fn a_press_near_the_end_of_a_cast_goes_out() {
    let units = store(None);
    units.set_clock(0);
    let start = SpellStart { casting_id: 9, spell4_id: SLOW, caster_unit_id: PLAYER, ..Default::default() };
    units.apply(&AnyMessage::SpellStart(start));
    units.set_clock(1499);
    tap(&units, 0, 500, 0);
    assert!(refused(&units).is_empty(), "501 ms before its end the press goes out too");
    sent(&units);
    units.set_clock(1500);
    tap(&units, 0, 500, 1000);
    assert!(refused(&units).is_empty());
    assert_eq!(sent(&units), [("04DB", 3, true), ("04DB", 3, false)]);
}

#[test]
fn nothing_is_kept_of_a_queued_press() {
    let units = store(None);
    units.set_clock(0);
    units.apply(&cooldown(0, 0, 400));
    // Another ability pressed while one is queued goes out as well: which of them is cast is the server's choice.
    tap(&units, 0, 500, 0);
    units.action_bar_key(1, true, HOLD, 0);
    assert_eq!(sent(&units), [("04DB", 3, true), ("04DB", 3, false), ("009A", 4, true)]);
    // The cooldown running out, or being cleared, sends nothing by itself.
    units.set_clock(400);
    units.action_bar_tick(HOLD, 400);
    units.apply(&AnyMessage::SpellCooldownsCleared(SpellCooldownsCleared::default()));
    units.action_bar_tick(HOLD, 800);
    assert!(sent(&units).is_empty());
    // A server that says it queued the cast raises no error.
    units.drain_ui_events();
    let queued = SpellCastResult { client_cast_id: 1, spell4_id: RETICLE, reason: 317 };
    units.apply(&AnyMessage::SpellCastResult(queued));
    assert!(units.drain_ui_events().iter().all(|e| e.name != "SpellCastFailed"));
}

#[test]
fn a_cast_on_release_is_checked_too() {
    let units = store(None);
    units.set_clock(0);
    units.apply(&cooldown(1, TAGGED, 1000));
    units.action_bar_key(2, true, HOLD, 0);
    units.action_bar_key(2, false, HOLD, 10);
    assert!(sent(&units).is_empty());
    assert!(refused(&units).iter().all(|&r| r == 15));
    units.set_clock(500);
    units.action_bar_key(2, true, HOLD, 1000);
    units.action_bar_key(2, false, HOLD, 1010);
    assert_eq!(sent(&units), [("009A", 5, true)]);
}

#[test]
fn the_queues_length_is_the_console_variable() {
    let cvars = openstar_lua::new_console_variables();
    assert_eq!(ActionBarSettings::read(&cvars).queue_max_ms, 500);
    for ms in [0, 250] {
        assert!(cvars.borrow_mut().set("player.abilityQueueMax", openstar_lua::CVar::Number(f64::from(ms))));
        assert_eq!(ActionBarSettings::read(&cvars).queue_max_ms, ms);
    }
}

/// What is left of the global cooldown.
fn global_left(units: &Units) -> Option<u32> {
    let clock = units.clock();
    units.cooldowns().into_iter().find(|c| c.kind == 0).map(|c| c.remaining_ms(clock))
}

fn start(spell4_id: u32, caster_unit_id: u32) -> AnyMessage {
    AnyMessage::SpellStart(SpellStart { casting_id: 9, spell4_id, caster_unit_id, ..Default::default() })
}

#[test]
fn a_0x009a_cast_starts_the_global_cooldown_and_holds_the_next_back() {
    let units = store_with(None, GLOBAL_ROW);
    units.set_clock(0);
    units.action_bar_key(1, true, HOLD, 0);
    assert_eq!(sent(&units), [("009A", 4, true)]);
    assert_eq!(global_left(&units), Some(GLOBAL_MS));
    // A 0x04DB press goes out all the same. A 0x009A cast with no more than the queue left is sent, and queued, so it
    // starts nothing.
    units.set_clock(749);
    tap(&units, 0, 500, 1000);
    assert!(refused(&units).is_empty());
    assert!(sent(&units).contains(&("04DB", 3, true)));
    units.set_clock(750);
    units.action_bar_key(1, true, HOLD, 2000);
    assert_eq!(sent(&units), [("009A", 4, true)]);
    assert_eq!(global_left(&units), Some(500));
}

#[test]
fn a_queued_cast_starts_the_global_cooldown_when_the_server_starts_it() {
    let units = store_with(None, GLOBAL_ROW);
    units.set_clock(0);
    units.apply(&cooldown(0, 0, 400));
    units.action_bar_key(1, true, HOLD, 0);
    let id = units
        .drain_requests()
        .into_iter()
        .find_map(|r| match r {
            ClientRequest::CastAbilitySlot(m) => Some(m.client_cast_id),
            _ => None,
        })
        .expect("sent");
    assert_eq!(global_left(&units), Some(400));
    units.set_clock(400);
    assert_eq!(global_left(&units), None);
    units.apply(&AnyMessage::SpellStartOwn(SpellStartOwn { client_cast_id: id, casting_id: 9, ..Default::default() }));
    assert_eq!(global_left(&units), Some(GLOBAL_MS));
}

#[test]
fn a_0x04db_press_leaves_the_global_cooldown_to_the_servers_start() {
    let units = store_with(None, GLOBAL_ROW);
    units.set_clock(0);
    tap(&units, 0, 500, 0);
    assert_eq!(global_left(&units), None);
    units.apply(&start(STRIKE, 99));
    assert_eq!(global_left(&units), None, "someone else's cast");
    units.apply(&start(STRIKE, PLAYER));
    assert_eq!(global_left(&units), Some(GLOBAL_MS));
    // The server can lengthen it or end it, not shorten it.
    units.set_clock(100);
    units.apply(&cooldown(0, 0, 500));
    assert_eq!(global_left(&units), Some(GLOBAL_MS - 100));
    units.apply(&cooldown(0, 0, 1500));
    assert_eq!(global_left(&units), Some(1500));
    units.apply(&cooldown(0, 0, 0));
    assert_eq!(global_left(&units), None);
}

#[test]
fn a_cast_that_starts_drops_the_spells_old_cooldowns() {
    let units = store_with(None, GLOBAL_ROW);
    let kinds = |units: &Units| units.cooldowns().iter().map(|c| (c.kind, c.cooldown_id)).collect::<Vec<_>>();
    units.apply(&cooldown(1, RETICLE, 9000));
    units.apply(&cooldown(2, STRIKE_GROUP, 9000));
    // No entry was made for the strike: its group stays.
    units.apply(&start(STRIKE, PLAYER));
    assert_eq!(kinds(&units), [(1, RETICLE), (2, STRIKE_GROUP), (0, GLOBAL_ROW)]);
    let own = SpellCooldown { r#type: 1, spell4_id: STRIKE, cooldown_id: STRIKE, duration_ms: 9000 };
    units.apply(&AnyMessage::SpellCooldown(own));
    units.apply(&start(STRIKE, PLAYER));
    assert_eq!(kinds(&units), [(1, RETICLE), (0, GLOBAL_ROW)]);
}

#[test]
fn a_button_shows_the_global_cooldown_until_a_longer_one() {
    let units = store_with(None, GLOBAL_ROW);
    units.set_clock(0);
    units.apply(&start(STRIKE, PLAYER));
    units.set_clock(250);
    let shown = units.shown_cooldown(STRIKE);
    assert_eq!((shown.fraction, shown.global, shown.remaining_ms), (1.0 - 1000.0 / 1250.0, true, 1000));
    // As long is not longer.
    units.apply(&cooldown(1, STRIKE, 1000));
    assert!(units.shown_cooldown(STRIKE).global);
    units.apply(&cooldown(2, STRIKE_GROUP, 4000));
    units.set_clock(1250);
    let shown = units.shown_cooldown(STRIKE);
    assert_eq!((shown.fraction, shown.global, shown.remaining_ms), (0.25, false, 3000));
    assert_eq!(units.shown_cooldown(RETICLE), Default::default());
}

#[test]
fn a_refused_cast_drops_the_global_cooldown() {
    let units = store_with(None, GLOBAL_ROW);
    units.set_clock(0);
    let refuse = |reason| {
        units.apply(&cooldown(0, 0, 1000));
        units.apply(&AnyMessage::SpellCastResult(SpellCastResult { client_cast_id: 1, spell4_id: STRIKE, reason }));
        global_left(&units)
    };
    assert_eq!(refuse(16), None);
    // `SpellAlreadyCasting` leaves it while hold-to-continue is on.
    assert_eq!(refuse(13), Some(1000));
    units.action_bar_tick(ActionBarSettings { hold_to_continue: false, ..HOLD }, 0);
    assert_eq!(refuse(13), None);
}

#[test]
fn a_cast_stopped_before_it_executed_drops_the_global_cooldown() {
    let units = store_with(None, GLOBAL_ROW);
    units.set_clock(0);
    let stop = AnyMessage::SpellFailed(SpellFailed { casting_id: 9, reason: 11, ..Default::default() });
    units.apply(&start(STRIKE, PLAYER));
    units.apply(&stop);
    assert_eq!(global_left(&units), None);
    units.apply(&start(STRIKE, PLAYER));
    units.apply(&AnyMessage::SpellGo(SpellGo { casting_id: 9, ..Default::default() }));
    units.apply(&stop);
    assert_eq!(global_left(&units), Some(GLOBAL_MS));
}
