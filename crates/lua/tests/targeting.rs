//! The player's targeting (`spec/rules/key-bindings.md` §6.7, §6.8): SetTarget, the unit under the mouse, the
//! input context and the tab target's order.

use openstar_lua::keybinding::{
    CONTEXT_JUMPING, CONTEXT_MOUSE_OVER_HOSTILE, CONTEXT_NO_SOFT_TARGET, CONTEXT_SOFT_TARGET_NEUTRAL,
};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, RegisterUnitCreature, RegisterUnitKindBody, RegisterWorldUnit, TargetUnitChanged,
};
use openstar_lua::openstar_wire::{RegisterUnitEntries88, RegisterUnitEntries88Body, RegisterUnitEntries88Tag0};
use openstar_lua::targeting::{
    pick_tab_target, target_action, ClickOutcome, PlayerMotion, TabUnit, TargetAction, ENEMIES,
    GAME_COMMAND_DEFAULT_ATTACK,
};
use openstar_lua::openstar_wire::{
    RegisterUnitVariant108, RegisterUnitVariant108Tag1, SpellGo, SpellStart, SpellTargetInfo, UnitDeathState, UnitDisplayFlags,
};
use openstar_lua::{ClientRequest, SoundRequest, UnitState, Units};

const PLAYER: u32 = 1;
const MOB: u32 = 2;

/// A 0x0262 stat list of full health: a unit registered with none is dead.
fn alive() -> Vec<RegisterUnitEntries88> {
    vec![RegisterUnitEntries88 { stat: 0, body: RegisterUnitEntries88Body::Tag0(RegisterUnitEntries88Tag0 { value_0: 100 }) }]
}

fn units() -> Units {
    let units = Units::new(Formulas::from_rows([]));
    for id in [PLAYER, MOB] {
        units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit {
            unit_id: id,
            kind_body_08: RegisterUnitKindBody::NonPlayer(RegisterUnitCreature::default()),
            entries_88: alive(),
            ..Default::default()
        }));
    }
    units.set_player(Some(PLAYER));
    units.drain_ui_events();
    units
}

fn names(units: &Units) -> Vec<&'static str> {
    units.drain_ui_events().into_iter().map(|e| e.name).collect()
}

#[test]
fn set_target_tells_the_server_and_the_ui_once() {
    let u = units();
    assert!(u.target_unit(MOB));
    assert!(!u.target_unit(MOB));
    assert_eq!(u.player_target(), MOB);
    assert_eq!(names(&u), ["TargetUnitChanged"]);
    assert_eq!(u.drain_requests(), [ClientRequest::Target(TargetUnitChanged { target_unit_id: MOB })]);
}

#[test]
fn the_mouse_over_unit_and_the_context() {
    let u = units();
    let still = PlayerMotion::default();
    assert_eq!(u.input_context(still, false), CONTEXT_NO_SOFT_TARGET);
    u.set_mouse_over(MOB);
    u.set_mouse_over(MOB);
    assert_eq!(names(&u), ["MouseOverUnitChanged"]);
    // Without factions every unit is neutral, and a neutral unit with no activation counts as hostile under the
    // mouse.
    assert_eq!(u.input_context(still, false), CONTEXT_NO_SOFT_TARGET | CONTEXT_MOUSE_OVER_HOSTILE);
    u.target_unit(MOB);
    let jumping = PlayerMotion { jumping: true, ..Default::default() };
    assert_eq!(
        u.input_context(jumping, false),
        CONTEXT_SOFT_TARGET_NEUTRAL | CONTEXT_JUMPING | CONTEXT_MOUSE_OVER_HOSTILE
    );
    // A unit the store does not know is no mouse-over unit.
    u.set_mouse_over(99);
    assert_eq!(u.mouse_over(), 0);
}

#[test]
fn a_unit_under_the_mouse_that_goes_with_its_world_is_told_off() {
    let u = units();
    u.set_mouse_over(MOB);
    u.clear();
    assert_eq!(u.mouse_over(), 0);
    names(&u);
    // The next frame finds nothing under the mouse, once.
    u.set_mouse_over(0);
    u.set_mouse_over(0);
    assert_eq!(names(&u), ["MouseOverUnitChanged"]);
}

#[test]
fn clicks_target_what_is_under_the_mouse() {
    let u = units();
    u.set_mouse_over(MOB);
    // Turning the camera with the mouse, Select leaves the target.
    u.select(false, true, false);
    assert_eq!(u.player_target(), 0);
    u.select(false, false, false);
    assert_eq!(u.player_target(), MOB);
    // A click on nothing keeps the target only with sticky targeting.
    u.set_mouse_over(0);
    u.select(true, false, false);
    assert_eq!(u.player_target(), MOB);
    u.select(false, false, false);
    assert_eq!(u.player_target(), 0);
    // A right click on a living unit targets and attacks it.
    u.set_mouse_over(MOB);
    assert_eq!(u.hostile_interact(false), ClickOutcome::GameCommand(GAME_COMMAND_DEFAULT_ATTACK));
    assert_eq!(u.player_target(), MOB);
    u.target_self();
    assert_eq!(u.player_target(), PLAYER);
}

#[test]
fn targeting_actions() {
    assert_eq!(target_action(10, true), Some(TargetAction::Select));
    assert_eq!(target_action(11, true), None);
    assert_eq!(target_action(11, false), Some(TargetAction::MouseInteract));
    assert_eq!(target_action(17, true), Some(TargetAction::Party(3)));
    assert_eq!(target_action(19, true), Some(TargetAction::Tab { filter: ENEMIES, forward: true }));
    assert_eq!(target_action(176, true), Some(TargetAction::Nearest(ENEMIES)));
    let u = units();
    assert!(u.tab_candidate(MOB, ENEMIES));
    assert!(!u.tab_candidate(PLAYER, ENEMIES));
}

fn at(id: u32, x: f32, z: f32) -> TabUnit {
    TabUnit { id, view: [x, 0.0, z], dist_sq: x * x + z * z }
}

#[test]
fn the_tab_order() {
    // Camera at the origin looking down −z, the player 5 m ahead of it.
    let player = [0.0, 0.0, -5.0];
    let units = [at(1, -2.0, -10.0), at(2, 2.0, -10.2), at(3, 0.0, -30.0), at(4, 0.0, 3.0)];
    // No target: the lowest score in front of the player. The (0.45·nz + 0.55)^8 term favours the view axis so
    // strongly that 3, straight ahead 25 m on, beats 1 and 2, 5 m on but 20° off it.
    assert_eq!(pick_tab_target(&units, player, 0, false, true), Some(3));
    assert_eq!(pick_tab_target(&units[..2], player, 0, false, true), Some(2));
    // With a target: 1 and 2 share a depth band (√10 and √10.2 are less than a metre apart), ordered left to
    // right; 4, behind the camera, has depth 0 and a band of its own before them; 3 is in the farthest band.
    assert_eq!(pick_tab_target(&units, player, 1, false, true), Some(2));
    assert_eq!(pick_tab_target(&units, player, 2, false, true), Some(3));
    assert_eq!(pick_tab_target(&units, player, 3, false, true), Some(4));
    assert_eq!(pick_tab_target(&units, player, 4, false, true), Some(1));
    assert_eq!(pick_tab_target(&units, player, 1, false, false), Some(4));
    // Nearest: by distance from the player.
    assert_eq!(pick_tab_target(&units, player, 1, true, true), Some(4));
    assert_eq!(pick_tab_target(&[], player, 0, false, true), None);
}

// FUN_1403a2290: the pick never lands on the player or a unit the store does not know; a creature without a
// Creature2 record skips FUN_14046c6a0's gate.
#[test]
fn the_pick_skips_the_player_and_unknown_units() {
    let u = units();
    assert!(!u.pickable(PLAYER));
    assert!(!u.pickable(0));
    assert!(!u.pickable(99));
    assert!(u.pickable(MOB));
}

// FUN_1403a2060: the unit under the mouse before the target, nothing while the mouse is over a window.
#[test]
fn the_marked_unit_is_the_one_under_the_mouse_else_the_target() {
    let u = units();
    assert_eq!(u.marked_unit(false), 0);
    u.target_unit(PLAYER);
    assert_eq!(u.marked_unit(false), PLAYER);
    u.set_mouse_over(MOB);
    assert_eq!(u.marked_unit(false), MOB);
    assert_eq!(u.marked_unit(true), 0);
    u.set_mouse_over(0);
    u.target_unit(MOB);
    assert_eq!(u.marked_unit(false), MOB);
}

// FUN_1403e5c80: a unit with no Creature2 row that is no player plays no sequence; the rest by disposition.
#[test]
fn a_marked_players_colour_follows_its_disposition() {
    let u = units();
    assert_eq!(u.marked_disposition(MOB), None);
    assert_eq!(u.marked_disposition(99), None);
    u.insert(MOB, UnitState { kind: 20, ..Default::default() });
    assert_eq!(u.marked_disposition(MOB), Some(1));
    let mut angry = UnitState { kind: 20, ..Default::default() };
    angry.aggro.insert(PLAYER, 5);
    u.insert(MOB, angry);
    assert_eq!(u.marked_disposition(MOB), Some(0));
}

#[test]
fn a_riders_carrier_is_marked_with_everyone_on_it() {
    let u = units();
    assert_eq!(u.marked_models(MOB), [MOB]);
    let (mount, other) = (50, 51);
    u.insert(mount, UnitState { kind: 7, seats: vec![(0, 0, MOB), (1, 0, other), (1, 1, 0)], ..Default::default() });
    u.insert(MOB, UnitState { kind: 20, riding: (mount, 0, 0), ..Default::default() });
    assert_eq!(u.marked_models(MOB), [mount, MOB, other]);
    // One that rides a unit the store does not know stands for itself.
    u.insert(MOB, UnitState { kind: 20, riding: (99, 0, 0), ..Default::default() });
    assert_eq!(u.marked_models(MOB), [MOB]);
}

fn dies(u: &Units, id: u32) {
    u.apply(&AnyMessage::UnitDeathState(UnitDeathState { unit_id: id, dead: true, ..Default::default() }));
}

fn targets_sent(u: &Units) -> Vec<u32> {
    let of = |r| if let ClientRequest::Target(t) = r { Some(t.target_unit_id) } else { None };
    u.drain_requests().into_iter().filter_map(of).collect()
}

#[test]
fn a_target_that_dies_is_let_go_with_its_sound() {
    let u = units();
    u.target_unit(MOB);
    assert_eq!(targets_sent(&u), [MOB]);
    assert_eq!(u.drain_context_sounds(), [SoundRequest::Context(0x27)]);
    dies(&u, MOB);
    assert_eq!((u.player_target(), targets_sent(&u)), (0, vec![0]));
    assert_eq!(u.drain_context_sounds(), [SoundRequest::Context(0x5c)]);
    // A corpse may be targeted again, and dying twice does nothing.
    u.target_unit(MOB);
    dies(&u, MOB);
    assert_eq!(u.player_target(), MOB);
}

#[test]
fn a_dead_target_passes_on_to_its_cluster_and_a_friendly_player_stays() {
    let u = units();
    const NEXT: u32 = 3;
    const FRIEND: u32 = 4;
    for id in [MOB, NEXT] {
        u.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit {
            unit_id: id,
            kind_body_08: RegisterUnitKindBody::NonPlayer(RegisterUnitCreature::default()),
            entries_88: alive(),
            variant_108: RegisterUnitVariant108::Tag1(RegisterUnitVariant108Tag1 { value_0: 9, value_1: 0 }),
            ..Default::default()
        }));
    }
    u.target_unit(MOB);
    dies(&u, MOB);
    assert_eq!(u.player_target(), NEXT);
    u.insert(FRIEND, UnitState { kind: 20, ..Default::default() });
    u.target_unit(FRIEND);
    dies(&u, FRIEND);
    assert_eq!(u.player_target(), FRIEND);
    // The player's own return to life lets go of any target.
    u.apply(&AnyMessage::UnitDeathState(UnitDeathState { unit_id: PLAYER, dead: false, ..Default::default() }));
    assert_eq!(u.player_target(), 0);
}

#[test]
fn a_target_that_goes_or_may_not_be_one_is_let_go() {
    let u = units();
    u.target_unit(MOB);
    u.apply(&AnyMessage::UnitDisplayFlags(UnitDisplayFlags { unit_id: MOB, flags_24: 0, flags_28: 0x4000 }));
    assert_eq!(u.player_target(), 0);
    assert!(!u.target_unit(MOB));
    u.apply(&AnyMessage::UnitDisplayFlags(UnitDisplayFlags { unit_id: MOB, flags_24: 0, flags_28: 0 }));
    assert!(u.target_unit(MOB));
    u.drain_requests();
    u.remove(MOB);
    assert_eq!((u.player_target(), targets_sent(&u)), (0, vec![0]));
}

#[test]
fn a_hit_from_another_unit_is_answered_with_a_target() {
    let u = units();
    let hit = |u: &Units, casting_id: u32| {
        u.apply(&AnyMessage::SpellStart(SpellStart { casting_id, caster_unit_id: MOB, ..Default::default() }));
        let targets = vec![SpellTargetInfo { unit_id: PLAYER, ..Default::default() }];
        u.apply(&AnyMessage::SpellGo(SpellGo { casting_id, targets, ..Default::default() }));
    };
    hit(&u, 5);
    assert_eq!(u.player_target(), MOB);
    // One who has a target keeps it.
    u.target_unit(PLAYER);
    hit(&u, 6);
    assert_eq!(u.player_target(), PLAYER);
}
