//! The action bar keys (`openstar_lua::action_bar`): a slot's key presses its action set shortcut, which sends
//! 0x04DB AbilityButton (or 0x009A CastAbilitySlot) for the slot's ability.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::action_bar::{slot_of_action, ActionBarSettings};
use openstar_lua::auto_walk::{WalkInput, WalkSettings};
use openstar_lua::escape::{escape, Escape};
use openstar_lua::ground_reticle::{Aimed, BarCaster, GroundPlace};
use openstar_lua::innate::ClassInnate;
use openstar_lua::openstar_rules::{FormulaRow, Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{
    ActionBarPetCommand, ActionBarShortcutDynamic, ActionBarUnitPetCommand, ActionSet, ActionSetEntry, AnyMessage, CharacterInitialize, CharacterInitializeItem, ItemLocation, ItemRecord,
    RegisterWorldUnit, PetSpawned, SpellCastResult, SpellCooldown, SpellCooldownsCleared, SpellFailed, SpellGo,
    SpellStart, SpellStartOwn, SpellThresholdClear, SpellThresholdStart, StanceChanged,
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
/// A press-and-hold spell (cast method 2) on the global cooldown.
const SOOTHE: u32 = 9001;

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
        (SOOTHE, SpellCast { cast_method: 2, threshold_time_ms: 2000, ..class(900, 0, [0; 5]) }),
        (RETICLE, SpellCast { max_range: 20.0, ..class(RETICLE_BASE, 4, [0; 5]) }),
        (TAGGED, class(TAGGED_BASE, 0, [10, 0, 0, 0, 0])),
        (AIMED, SpellCast { max_range: 10.0, ..class(AIMED_BASE, 1, [0; 5]) }),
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
            ClientRequest::CastAbilitySlotAtPosition(m) => Some(("009B", m.slot, true)),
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
fn tagged_spells_cast_with_0x009a() {
    let units = store(None);
    // A spell tagged 3, 4, 5 or 10 casts on the release.
    units.action_bar_key(2, true, HOLD, 1000);
    assert!(sent(&units).is_empty());
    units.action_bar_key(2, false, HOLD, 1100);
    assert_eq!(sent(&units), [("009A", 5, true)]);
}

/// The place under the mouse, `x` metres off.
fn aim(units: &Units, x: f32) {
    units.set_ground_place(Some(GroundPlace { at: [x, 0.0, 1.0], in_sight: true }));
}

/// `store` with the ground reticle armed by a tap at 0 ms, and its debounce over.
fn armed() -> Rc<Units> {
    let units = store(None);
    units.action_bar_key(1, true, HOLD, 0);
    units.action_bar_key(1, false, HOLD, 50);
    units.action_bar_tick(HOLD, 1000);
    units
}

#[test]
fn a_ground_spell_waits_for_its_place() {
    let units = armed();
    assert!(sent(&units).is_empty());
    assert_eq!(units.ground_reticle().map(|r| (r.of, r.spell4_id)), Some((Aimed::Ability(4), RETICLE)));
    // The second press casts under the mouse.
    aim(&units, 12.0);
    assert!(units.ground_place_valid());
    units.action_bar_key(1, true, HOLD, 1000);
    let at = |r| match r {
        ClientRequest::CastAbilitySlotAtPosition(m) => Some((m.slot, m.position.x, m.position.z)),
        _ => None,
    };
    assert_eq!(units.drain_requests().into_iter().filter_map(at).collect::<Vec<_>>(), [(4, 12.0, 1.0)]);
    assert_eq!(units.ground_reticle(), None);
}

#[test]
fn a_click_casts_a_ground_spell() {
    let units = armed();
    aim(&units, 12.0);
    assert!(units.reticle_clicked());
    assert_eq!(sent(&units), [("009B", 4, true)]);
    // The next click is the world's.
    assert!(!units.reticle_clicked());
    // Without hold-to-continue it is the release that arms it.
    let off = ActionBarSettings { hold_to_continue: false, ..HOLD };
    let units = store(None);
    units.action_bar_key(1, true, off, 0);
    assert_eq!(units.ground_reticle(), None);
    units.action_bar_key(1, false, off, 50);
    assert!(units.reticle_clicked());
    assert_eq!(sent(&units), [("009B", 4, true)]);
}

#[test]
fn a_place_too_far_or_out_of_sight_is_refused() {
    let units = armed();
    aim(&units, 30.0);
    assert!(!units.ground_place_valid());
    // A press is refused and leaves the reticle, which goes with the key: a refused press starts no debounce.
    units.action_bar_key(1, true, HOLD, 1000);
    assert_eq!((refused(&units), units.ground_reticle().is_some()), (vec![105], true));
    units.action_bar_key(1, false, HOLD, 1050);
    assert_eq!(units.ground_reticle(), None);
    // So does a refused click.
    let units = armed();
    units.set_ground_place(Some(GroundPlace { at: [5.0, 0.0, 0.0], in_sight: false }));
    assert!(!units.ground_place_valid());
    assert!(units.reticle_clicked());
    assert_eq!((refused(&units), units.ground_reticle()), (vec![166], None));
    assert!(sent(&units).iter().all(|m| m.0 != "009B"));
}

#[test]
fn what_cancels_the_reticle() {
    // Escape, before it closes a window or drops the target.
    let units = armed();
    units.update(PLAYER, |u| u.target = 99);
    let mut tree = openstar_ui::WindowTree::new(&["Default"]);
    assert_eq!(escape(&units, &mut tree, true), Escape::CancelledReticle);
    assert_eq!((units.ground_reticle(), units.player_target()), (None, 99));
    // Letting go of its key after the debounce.
    let units = store(None);
    units.action_bar_key(1, true, HOLD, 0);
    units.action_bar_tick(HOLD, 400);
    assert!(units.ground_reticle().is_some());
    units.action_bar_key(1, false, HOLD, 400);
    assert_eq!((sent(&units), units.ground_reticle()), (vec![("04DB", 4, false)], None));
    // Another cast, which goes out as ever.
    let units = armed();
    units.action_bar_key(2, true, HOLD, 1000);
    units.action_bar_key(2, false, HOLD, 1050);
    assert_eq!((sent(&units), units.ground_reticle()), (vec![("009A", 5, true)], None));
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
    tap(&units, 2, 500, 0);
    assert_eq!(sent(&units), [("04DB", 3, true), ("04DB", 3, false), ("009A", 5, true)]);
    // The cooldown running out, or being cleared, sends nothing by itself.
    units.set_clock(400);
    units.action_bar_tick(HOLD, 400);
    units.apply(&AnyMessage::SpellCooldownsCleared(SpellCooldownsCleared::default()));
    units.action_bar_tick(HOLD, 800);
    assert!(sent(&units).is_empty());
    // A server that says it queued the cast raises no error.
    units.drain_ui_events();
    let queued = SpellCastResult { client_cast_id: 1, spell4_id: TAGGED, reason: 317 };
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
    units.action_bar_tick(HOLD, 1000);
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
    tap(&units, 2, 500, 0);
    assert_eq!(sent(&units), [("009A", 5, true)]);
    assert_eq!(global_left(&units), Some(GLOBAL_MS));
    // A 0x04DB press goes out all the same. A 0x009A cast with no more than the queue left is sent, and queued, so it
    // starts nothing.
    units.set_clock(749);
    tap(&units, 0, 500, 1000);
    assert!(refused(&units).is_empty());
    assert!(sent(&units).contains(&("04DB", 3, true)));
    units.set_clock(750);
    tap(&units, 2, 500, 2000);
    assert_eq!(sent(&units), [("009A", 5, true)]);
    assert_eq!(global_left(&units), Some(500));
}

#[test]
fn a_queued_cast_starts_the_global_cooldown_when_the_server_starts_it() {
    let units = store_with(None, GLOBAL_ROW);
    units.set_clock(0);
    units.apply(&cooldown(0, 0, 400));
    tap(&units, 2, 500, 0);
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

/// The held set is the spell-threshold map (`world + 0x1588`): 0x0816 makes the entry, 0x0814 takes it away, and a
/// cast in progress alone does not count (`spec/rules/ability-queue.md` §2.2).
#[test]
fn a_held_spell_is_one_with_a_threshold_entry() {
    let units = store_with(None, GLOBAL_ROW);
    units.set_clock(0);
    units.apply(&start(SOOTHE, PLAYER));
    units.set_clock(250);
    assert!(units.shown_cooldown(SOOTHE).global, "a cast without a threshold entry is not held");
    let threshold = SpellThresholdStart { spell4_id: SOOTHE, ..Default::default() };
    units.apply(&AnyMessage::SpellThresholdStart(threshold));
    assert_eq!(units.shown_cooldown(SOOTHE), Default::default());
    assert!(units.shown_cooldown(STRIKE).global, "the others are still held back");
    // A threshold entry of a spell of another cast method holds nothing.
    units.apply(&AnyMessage::SpellThresholdStart(SpellThresholdStart { spell4_id: STRIKE, ..Default::default() }));
    assert!(units.shown_cooldown(STRIKE).global);
    units.apply(&AnyMessage::SpellThresholdClear(SpellThresholdClear { spell4_id: SOOTHE, ..Default::default() }));
    assert!(units.shown_cooldown(SOOTHE).global);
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

const PET: u32 = 40;

/// 0x016B: `slots` of `(shortcut type, object)` in `bar`, for the pet.
fn fill_bar(units: &Units, bar_index: u8, slots: &[(u32, u32)]) {
    units.apply(&AnyMessage::ActionBarShortcutDynamic(ActionBarShortcutDynamic {
        bar_index,
        unit_id: PET,
        object_ids: slots.iter().map(|s| s.1).collect(),
        shortcut_types: slots.iter().map(|s| s.0).collect(),
    }));
}

/// `store` with the player's pet 5 m off.
fn with_pet() -> Rc<Units> {
    let units = store(None);
    units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: PET, ..Default::default() }));
    units.update(PET, |u| u.kind = 24);
    units.apply(&AnyMessage::PetSpawned(PetSpawned { pet_unit_id: PET, ..Default::default() }));
    units.set_unit_positions([(PET, [5.0, 0.0, 0.0])].into_iter());
    units.drain_requests();
    units
}

/// Taps the key of input action `action`.
fn tap_bar(units: &Units, action: u32) {
    units.shortcut_bar_key(action, true, HOLD, 0);
    units.shortcut_bar_key(action, false, HOLD, 0);
}

/// The 0x0096 requests queued: slot, bar, target and where.
fn bar_casts(units: &Units) -> Vec<(u8, u8, u32, f32)> {
    let cast = |r| match r {
        ClientRequest::CastIndexedAction(m) => Some((m.slot_index, m.bar_group, m.target_unit_id, m.position.x)),
        _ => None,
    };
    units.drain_requests().into_iter().filter_map(cast).collect()
}

#[test]
fn the_pet_bars_keys_cast_and_command() {
    let units = with_pet();
    fill_bar(&units, 1, &[(6, STRIKE), (10, STRIKE), (11, 1), (12, 2)]);
    // Nothing goes out before the key comes up.
    units.shortcut_bar_key(190, true, HOLD, 0);
    assert!(units.drain_requests().is_empty());
    units.shortcut_bar_key(190, false, HOLD, 0);
    assert_eq!(bar_casts(&units), [(0, 1, PLAYER, 0.0)]);
    // The pet's own spell is cast by it, where it is.
    tap_bar(&units, 191);
    assert_eq!(bar_casts(&units), [(1, 1, PET, 5.0)]);
    tap_bar(&units, 192);
    tap_bar(&units, 193);
    assert_eq!(units.drain_requests(), [
        ClientRequest::ActionBarUnitPetCommand(ActionBarUnitPetCommand { bar_index: 1, slot_index: 2 }),
        ClientRequest::ActionBarPetCommand(ActionBarPetCommand { bar_index: 1, slot_index: 3 }),
    ]);
    // An empty slot, and the keys of another bar.
    tap_bar(&units, 194);
    tap_bar(&units, 134);
    assert!(units.drain_requests().is_empty());
}

#[test]
fn the_floating_bars_keys_follow_the_bar_shown_last() {
    let units = with_pet();
    fill_bar(&units, 7, &[(6, STRIKE)]);
    fill_bar(&units, 8, &[(6, STRIKE)]);
    tap_bar(&units, 134);
    assert_eq!(bar_casts(&units).iter().map(|c| c.1).collect::<Vec<_>>(), [8]);
    // Either going away leaves the keys without a bar.
    fill_bar(&units, 7, &[]);
    tap_bar(&units, 134);
    assert!(bar_casts(&units).is_empty());
}

#[test]
fn the_vehicle_bar_takes_the_slots_keys() {
    let units = with_pet();
    fill_bar(&units, 0, &[(6, STRIKE)]);
    units.action_bar_key(0, true, HOLD, 0);
    units.action_bar_key(0, false, HOLD, 0);
    assert_eq!(bar_casts(&units), [(0, 0, PLAYER, 0.0)]);
    units.action_bar_key(12, true, HOLD, 0);
    units.action_bar_key(2, true, HOLD, 0);
    units.action_bar_key(2, false, HOLD, 0);
    assert!(units.drain_requests().is_empty());
    fill_bar(&units, 0, &[]);
    units.action_bar_key(0, true, HOLD, 0);
    assert_eq!(sent(&units), [("04DB", 3, true)]);
}

#[test]
fn a_bars_ground_spell_waits_for_its_place() {
    let units = with_pet();
    fill_bar(&units, 1, &[(6, RETICLE), (10, RETICLE), (6, STRIKE)]);
    tap_bar(&units, 190);
    assert!(units.drain_requests().is_empty());
    let armed = |units: &Units| units.ground_reticle().map(|r| r.of);
    assert_eq!(armed(&units), Some(Aimed::Bar { caster: BarCaster::Player, bar: 1, slot: 0 }));
    // Another spell of the bar leaves it armed.
    tap_bar(&units, 192);
    assert_eq!((bar_casts(&units).len(), armed(&units).is_some()), (1, true));
    aim(&units, 12.0);
    assert!(units.reticle_clicked());
    assert_eq!((bar_casts(&units), armed(&units)), (vec![(0, 1, 0, 12.0)], None));
    // So does the key again, and too far off it is refused: quietly by the key, loudly by a click.
    units.action_bar_tick(HOLD, 5000);
    tap_bar(&units, 190);
    aim(&units, 40.0);
    tap_bar(&units, 190);
    assert_eq!((bar_casts(&units), refused(&units), armed(&units)), (vec![], vec![], None));
    tap_bar(&units, 190);
    aim(&units, 40.0);
    assert!(units.reticle_clicked());
    assert_eq!((bar_casts(&units), refused(&units), armed(&units)), (vec![], vec![105], None));
    // The pet's is not checked.
    tap_bar(&units, 191);
    assert_eq!(armed(&units), Some(Aimed::Bar { caster: BarCaster::Pet(PET), bar: 1, slot: 1 }));
    aim(&units, 40.0);
    assert!(units.reticle_clicked());
    assert_eq!(bar_casts(&units), [(1, 1, 0, 40.0)]);
}

#[test]
fn a_bar_spell_on_cooldown_does_not_arm() {
    let units = with_pet();
    fill_bar(&units, 1, &[(6, RETICLE)]);
    units.apply(&cooldown(1, RETICLE, 9000));
    tap_bar(&units, 190);
    assert_eq!((refused(&units).len(), units.ground_reticle()), (1, None));
}

#[test]
fn only_an_emptied_bar_that_had_the_spell_takes_the_reticle() {
    let units = with_pet();
    fill_bar(&units, 1, &[(6, RETICLE)]);
    fill_bar(&units, 2, &[(6, STRIKE)]);
    tap_bar(&units, 190);
    fill_bar(&units, 2, &[(6, TAGGED)]);
    fill_bar(&units, 2, &[]);
    assert!(units.ground_reticle().is_some());
    fill_bar(&units, 1, &[]);
    assert_eq!(units.ground_reticle(), None);
}

const FOE: u32 = 50;

/// `with_pet` with the player's target `x` metres off.
fn with_foe(x: f32) -> Rc<Units> {
    let units = with_pet();
    units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: FOE, ..Default::default() }));
    units.update(PLAYER, |u| u.target = FOE);
    foe_at(&units, x);
    units
}

fn foe_at(units: &Units, x: f32) {
    units.set_unit_positions([(PET, [5.0, 0.0, 0.0]), (FOE, [x, 0.0, 0.0])].into_iter());
}

/// The walk's ticks from arriving to the cast.
fn arrive(units: &Units) {
    foe_at(units, 4.0);
    for _ in 0..4 {
        units.walk_step(WalkInput::default());
    }
}

/// `player.moveToTargetOnSelfAOE`, off unless the player turns it on.
const WALKS: WalkSettings = WalkSettings { to_activate: true, on_self_aoe: true };

#[test]
fn a_cast_out_of_range_is_refused_or_walks_there() {
    let off = ActionBarSettings { hold_to_continue: false, ..HOLD };
    let cast = |units: &Units| {
        units.action_bar_key(3, true, off, 0);
        units.action_bar_key(3, false, off, 0);
    };
    // The press asks and tells without walking, hold-to-continue or not (`FUN_1405c9900`, `FUN_14039a040` with 1); the release
    // refuses again, or walks.
    let units = with_foe(30.0);
    cast(&units);
    assert_eq!((sent(&units), refused(&units), units.walking_to()), (vec![], vec![105, 105], None));
    let units = with_foe(30.0);
    units.set_walk_settings(WALKS);
    cast(&units);
    assert_eq!((sent(&units), refused(&units), units.walking_to()), (vec![], vec![105], Some(FOE)));
    // In range, but not within 0.85 of it, where the walk ends.
    foe_at(&units, 9.0);
    assert!(units.walk_step(WalkInput::default()).is_some());
    units.action_bar_tick(off, 5000);
    arrive(&units);
    assert_eq!((sent(&units), units.walking_to()), (vec![("009A", 6, true)], None));
    // The press of a held key asks another check, and never walks.
    let units = with_foe(30.0);
    units.set_walk_settings(WALKS);
    units.action_bar_key(3, true, HOLD, 0);
    assert_eq!((sent(&units), refused(&units), units.walking_to()), (vec![], vec![105], None));
}

#[test]
fn a_bars_spell_walks_into_its_range_too() {
    let units = with_foe(30.0);
    fill_bar(&units, 0, &[(6, AIMED)]);
    units.action_bar_key(0, false, HOLD, 0);
    assert_eq!((bar_casts(&units), units.walking_to()), (vec![], None));
    units.set_walk_settings(WALKS);
    units.action_bar_key(0, false, HOLD, 0);
    assert_eq!((bar_casts(&units), units.walking_to()), (vec![], Some(FOE)));
    arrive(&units);
    assert_eq!(bar_casts(&units), [(0, 0, FOE, 4.0)]);
}

#[test]
fn a_bars_spell_is_checked_for_the_unit_that_casts_it() {
    let units = with_foe(30.0);
    fill_bar(&units, 1, &[(10, AIMED)]);
    // Nothing is asked of a pet.
    tap_bar(&units, 190);
    assert_eq!(bar_casts(&units), [(0, 1, FOE, 30.0)]);
    // Of another unit the range from where it is, not from the player.
    units.update(PET, |u| u.kind = 0);
    tap_bar(&units, 190);
    assert_eq!((bar_casts(&units), refused(&units)), (vec![], vec![]));
    foe_at(&units, 14.0);
    tap_bar(&units, 190);
    assert_eq!(bar_casts(&units), [(0, 1, FOE, 14.0)]);
    // And its own states.
    units.update(PET, |u| u.target = 0);
    units.update(PLAYER, |u| u.target = 0);
    tap_bar(&units, 190);
    assert_eq!(bar_casts(&units), [], "no target");
}
