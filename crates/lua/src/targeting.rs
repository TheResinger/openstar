//! The local player's targeting: the world's `SetTarget` (`FUN_14055b0e0`), the unit under the mouse
//! (`world + 0x64c4`), the input context the bindings are looked up with (`FUN_1404d7600`), and the targeting actions
//! of the world's input listener (`FUN_1404d7a10`): Select, MouseInteract, HostileInteract, TargetSelf,
//! TargetParty1..4, the tab targets, Assist and the nearest targets (`spec/rules/key-bindings.md` §6.7, §6.8).
//!
//! The host owns the geometry: it picks the unit under the cursor ([`Units::set_mouse_over`]), and for a tab target
//! it lists the units in range with their camera-space positions and lets [`pick_tab_target`] choose, after
//! [`Units::tab_candidate`] has checked what the store knows about each.
//!
//! What a unit offers (`unit + 0x1908`, which sets `MouseOverInteractive`) is [`crate::activation`]; Interact (action 12)
//! and the game commands MouseInteract and HostileInteract run (1 DefaultAttack, 3 ActivateTarget) are
//! [`crate::interaction`].
//!
//! **PROVISIONAL / not modelled:** the mount redirect (a target of kind 7 becomes its rider's unit, `FUN_14045b6b0`);
//! `unit + 0x24 & 1`; the test `FUN_140466b90`, which a harvest node the player may not work fails
//! (`spec/rules/ability-queue.md`); the placement and spell-target states (`world + 0x6ce8`, `+0x70b0`) the clicks feed
//! first; and the range at which a target drops when `player.stickyTargeting` is off (`world + 0x6404` / `+0x6408`,
//! GameFormula 1009, `FUN_14055bac0`).

use openstar_wire::TargetUnitChanged;

use openstar_rules::cast::method;

use crate::activation::{FLAG_CHAIR, NONE, UI_FLAG_UNTARGETABLE};
use crate::keybinding::*;
use crate::ui_event::EventArg;
use crate::unit::{ClientRequest, Units};

/// `InputAction.tbl` ids of the targeting actions.
pub const ACTION_SELECT: u32 = 10;
pub const ACTION_MOUSE_INTERACT: u32 = 11;
pub const ACTION_INTERACT: u32 = 12;
pub const ACTION_HOSTILE_INTERACT: u32 = 13;
pub const ACTION_TARGET_SELF: u32 = 14;
pub const ACTION_TARGET_PARTY_1: u32 = 15;
pub const ACTION_TARGET_PARTY_4: u32 = 18;
pub const ACTION_TARGET_NEXT_ENEMY: u32 = 19;
pub const ACTION_TARGET_PREV_ENEMY: u32 = 20;
pub const ACTION_TARGET_NEXT_FRIEND: u32 = 21;
pub const ACTION_TARGET_PREV_FRIEND: u32 = 22;
pub const ACTION_ASSIST: u32 = 23;
pub const ACTION_TARGET_NEAREST_ENEMY: u32 = 176;
pub const ACTION_TARGET_NEAREST_FRIEND: u32 = 177;

/// `[0x140b7a0a4]`: how far the tab and nearest targets reach, in metres.
pub const TAB_RANGE: f32 = 50.0;

/// `CodeEnumGameCommandType` 1, `DefaultAttack`.
pub const GAME_COMMAND_DEFAULT_ATTACK: u32 = 1;
/// `CodeEnumGameCommandType` 3, `ActivateTarget`.
pub const GAME_COMMAND_ACTIVATE_TARGET: u32 = 3;

/// `SoundContext.tbl` rows for a target set and one let go (`FUN_140051af0(0, 0x27)` and `(0, 0x5c)`).
const SOUND_SELECT: u32 = 0x27;
const SOUND_DESELECT: u32 = 0x5c;

/// `ChatChannel_System`, and what `/Assist` says there: "Invalid target.", "Could not find player named '", "You can only
/// assist allies.", "You can only assist players or pets." and "You cannot assist a player who has no target.".
const CHANNEL_SYSTEM: u32 = 2;
const TEXT_INVALID_TARGET: u32 = 0x58cb6;
const TEXT_NO_PLAYER_NAMED: u32 = 0x58cb7;
const TEXT_ASSIST_ALLIES: u32 = 0x58db7;
const TEXT_ASSIST_PLAYERS: u32 = 0x58db9;
const TEXT_ASSIST_NO_TARGET: u32 = 0x58cb8;

/// Unit kinds (`unit + 0x80`, `Unit:GetType`).
const KIND_NON_PLAYER: u32 = 0;
const KIND_PLAYER: u32 = 20;
const KIND_24: u32 = 24;
const KIND_GHOST: u32 = 23;

const HOSTILE: u32 = 0;
const NEUTRAL: u32 = 1;
const FRIENDLY: u32 = 2;

/// Which dispositions a tab or nearest target may have (`FUN_14055a5f0`'s second to fourth arguments).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TabFilter {
    pub hostile: bool,
    pub neutral: bool,
    pub friendly: bool,
}

pub const ENEMIES: TabFilter = TabFilter { hostile: true, neutral: true, friendly: false };
pub const FRIENDS: TabFilter = TabFilter { hostile: false, neutral: false, friendly: true };

/// What the world's listener does for a targeting action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetAction {
    /// 10, on every dispatch (`FUN_1404d8db0`).
    Select,
    /// 11, on the release (`FUN_1404d9740`).
    MouseInteract,
    /// 12 (`FUN_1404d9450`), the host's.
    Interact,
    /// 13, on the release (`FUN_1404d9690`).
    HostileInteract,
    /// 14.
    TargetSelf,
    /// 15..18: the party member 1..4.
    Party(usize),
    /// 19..22 (`FUN_1404d9fd0`): the next or previous unit in the tab order.
    Tab { filter: TabFilter, forward: bool },
    /// 23 (`FUN_1404d8a00`).
    Assist,
    /// 176, 177 (`FUN_14055a5f0` with `nearest` set).
    Nearest(TabFilter),
}

/// The targeting action an input action is, if any. The listener acts on MouseInteract and HostileInteract only as
/// they go up, and on the rest on every dispatch.
pub fn target_action(action: u32, down: bool) -> Option<TargetAction> {
    Some(match action {
        ACTION_SELECT => TargetAction::Select,
        ACTION_MOUSE_INTERACT if !down => TargetAction::MouseInteract,
        ACTION_INTERACT => TargetAction::Interact,
        ACTION_HOSTILE_INTERACT if !down => TargetAction::HostileInteract,
        ACTION_TARGET_SELF => TargetAction::TargetSelf,
        ACTION_TARGET_PARTY_1..=ACTION_TARGET_PARTY_4 => TargetAction::Party((action - ACTION_TARGET_PARTY_1 + 1) as usize),
        ACTION_TARGET_NEXT_ENEMY => TargetAction::Tab { filter: ENEMIES, forward: true },
        ACTION_TARGET_PREV_ENEMY => TargetAction::Tab { filter: ENEMIES, forward: false },
        ACTION_TARGET_NEXT_FRIEND => TargetAction::Tab { filter: FRIENDS, forward: true },
        ACTION_TARGET_PREV_FRIEND => TargetAction::Tab { filter: FRIENDS, forward: false },
        ACTION_ASSIST => TargetAction::Assist,
        ACTION_TARGET_NEAREST_ENEMY => TargetAction::Nearest(ENEMIES),
        ACTION_TARGET_NEAREST_FRIEND => TargetAction::Nearest(FRIENDS),
        _ => return None,
    })
}

/// What the player's character is doing, for the context's movement bits.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PlayerMotion {
    /// `unit + 0x1b8` 1.
    pub sitting: bool,
    /// `unit + 0x1b8` 2.
    pub lying_down: bool,
    /// `unit + 0x1070 & 0x40`, set by a double jump too.
    pub jumping: bool,
    /// `unit + 0x1070 & 0x4`: off the ground, by a jump or not.
    pub in_air: bool,
    /// `unit + 0x1320` is not 2, the gear of a unit that stands.
    pub moving: bool,
    /// `unit + 0x1088` 1.
    pub swimming: bool,
    /// How far the water's surface (`unit + 0x17d0`) is over its feet, 0 out of the water.
    pub depth: f32,
    /// `unit + 0x1320` 4.
    pub running: bool,
    /// `unit + 0x1320` 5.
    pub sprinting: bool,
}

/// A unit the tab target may pick: its id, its position in camera space (the camera looking down −z) and its
/// squared distance from the player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TabUnit {
    pub id: u32,
    pub view: [f32; 3],
    pub dist_sq: f32,
}

/// A unit a controller may target: where it is from the player, on the ground.
///
/// **DELIBERATE DEVIATION**: the cone is ours, for the controller alone (`docs/CONTROLLER.md`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConeUnit {
    pub id: u32,
    /// How far to the right of the way the camera looks it stands, in radians (left is negative, behind is pi).
    pub angle: f32,
    /// Metres.
    pub distance: f32,
}

/// Any living creature or player.
pub const ANYONE: TabFilter = TabFilter { hostile: true, neutral: true, friendly: true };

/// The cone a controller targets in, from the player the way the camera looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cone {
    /// Radians to each side.
    pub half_angle: f32,
    /// Metres.
    pub range: f32,
}

/// Within this (m) a unit counts as in the cone up to a right angle from its middle: what stands beside the player is hard
/// to face.
const CONE_NEAR: f32 = 5.0;

impl Cone {
    pub fn holds(&self, u: &ConeUnit) -> bool {
        let half = if u.distance <= CONE_NEAR { self.half_angle.max(std::f32::consts::FRAC_PI_2) } else { self.half_angle };
        u.distance <= self.range && u.angle.abs() <= half
    }

    /// The unit the player most likely means: near, and near the middle. At the cone's edge a unit counts as three times
    /// as far off as in the middle.
    pub fn best(&self, units: &[ConeUnit]) -> Option<u32> {
        let score = |u: &ConeUnit| u.distance.max(1.0) * (1.0 + 2.0 * (u.angle / self.half_angle).powi(2));
        let held = units.iter().filter(|u| self.holds(u));
        held.min_by(|a, b| score(a).total_cmp(&score(b))).map(|u| u.id)
    }

    /// The next unit to the right of `current` (or to the left) in the cone, wrapping round at its sides; the
    /// [`best`](Self::best) one when `current` is not in it.
    pub fn next(&self, units: &[ConeUnit], current: u32, right: bool) -> Option<u32> {
        let mut held: Vec<&ConeUnit> = units.iter().filter(|u| self.holds(u)).collect();
        held.sort_by(|a, b| a.angle.total_cmp(&b.angle).then(a.id.cmp(&b.id)));
        let Some(at) = held.iter().position(|u| u.id == current) else { return self.best(units) };
        let n = held.len();
        Some(held[if right { at + 1 } else { at + n - 1 } % n].id)
    }
}

/// The console variables the clicks read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TargetingSettings {
    /// `player.stickyTargeting`: a click on nothing keeps the target.
    pub sticky_targeting: bool,
    /// `player.clickToMove`: which mouse button turns the camera and which looks (`FUN_140559920` sets
    /// `world + 0x7230` / `+0x7234` from it: 2 / 1 when it is off, as the world starts, 1 / 0 when on).
    pub click_to_move: bool,
}

impl TargetingSettings {
    pub fn read(cvars: &crate::ConsoleVariables) -> TargetingSettings {
        let on = |name| matches!(cvars.borrow().value(name), Some(crate::CVar::Bool(true)));
        TargetingSettings { sticky_targeting: on("player.stickyTargeting"), click_to_move: on("player.clickToMove") }
    }

    /// `world + 0x7230` and `+0x7234`: what holding MouseTurn and MouseLook does.
    fn modes(self) -> (u32, u32) {
        if self.click_to_move { (1, 0) } else { (2, 1) }
    }

    /// `FUN_1404daeb0` without its automatic mouse mode term: a held mouse button in mode 2 (with
    /// click-to-move off, MouseTurn). **PROVISIONAL**: its first test,
    /// `FUN_14039e1a0`, is not modelled.
    pub fn mouse_turning(self, b: &KeyBindings) -> bool {
        let (turn, look) = self.modes();
        (b.is_action_down(ACTION_MOUSE_TURN) && turn == 2) || (b.is_action_down(ACTION_MOUSE_LOOK) && look == 2)
    }

    /// `FUN_1404daf50`: a held mouse button is in mode 1 (MouseLook, or MouseTurn with click-to-move).
    pub fn mouse_looking(self, b: &KeyBindings) -> bool {
        let (turn, look) = self.modes();
        (b.is_action_down(ACTION_MOUSE_LOOK) && look == 1) || (b.is_action_down(ACTION_MOUSE_TURN) && turn == 1)
    }
}

/// `InputAction.tbl` 32, `MouseTurn`, and 47, `MouseLook`.
pub const ACTION_MOUSE_TURN: u32 = 32;
pub const ACTION_MOUSE_LOOK: u32 = 47;

/// What a click asks the host to run after the target is set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClickOutcome {
    /// Nothing more.
    Done,
    /// The game command (`DAT_140c89d80 + id * 8`, activated with 0).
    GameCommand(u32),
    /// The Interact action's routine with "down" set (`FUN_1404d9450(world, 1)`).
    Interact,
}

impl Units {
    /// The world's `SetTarget` (`FUN_14055b0e0`): nothing without a player or when `target` is already the target;
    /// else the threat list is emptied, the target (`unit + 0x108`) set, 0x0185 TargetUnitChanged sent and Apollo's
    /// `TargetUnitChanged` fired with the new target, after what the change does to units in stealth
    /// ([`crate::unit_presence`]), and the select or deselect sound plays. A unit with `uiFlags` 0x4000 is refused.
    /// Returns whether the target changed.
    pub fn target_unit(&self, target: u32) -> bool {
        let Some(player) = self.player() else { return false };
        if self.get(player).is_none_or(|p| p.target == target) {
            return false;
        }
        if self.get(target).is_some_and(|u| u.ui_flags & UI_FLAG_UNTARGETABLE != 0) {
            return false;
        }
        log::debug!(target: "targeting", "target {target}");
        // A walk to another unit ends (`FUN_14055b0e0`, at `0x14055b447`).
        if self.walking_to().is_some_and(|unit| unit != target) {
            self.end_walk();
        }
        let old = self.player_target();
        self.set_player_target(target);
        self.push_request(ClientRequest::Target(TargetUnitChanged { target_unit_id: target }));
        // PROVISIONAL: their order against `TargetUnitChanged` was not read.
        self.target_presence(old, target);
        let arg = self.unit_arg(target);
        self.fire("TargetUnitChanged", vec![arg]);
        self.play_context_sound(if target == 0 { SOUND_DESELECT } else { SOUND_SELECT });
        true
    }

    /// `FUN_14055afc0`, as a unit is marked dead (`FUN_14045ec90`, from 0x088C and from 0x0937 at no health): the player
    /// lets go of it when it is their target, but not of a player of their own faction. A cast of theirs aimed at it is
    /// cancelled first, and the target goes on to the first unit of its cluster still alive (`FUN_140625d30`), else to
    /// none.
    ///
    /// **PROVISIONAL**: a cast of method 2 or 7 (press-hold, charge-release) is released instead of cancelled
    /// (`FUN_1403bef30`), which is not modelled: it is left alone.
    pub(crate) fn target_died(&self, unit: u32) {
        if unit == 0 || self.player_target() != unit {
            return;
        }
        let player = self.player().unwrap_or(0);
        let faction = |id| self.get(id).map(|u| u.faction);
        if self.get(unit).is_some_and(|u| u.kind == KIND_PLAYER) && faction(unit) == faction(player) {
            return;
        }
        let aimed = self.player_bar_cast().filter(|&id| self.cast(id).is_some_and(|c| c.target == unit));
        if let Some(id) = aimed {
            let how = self.cast(id).map_or(0, |c| self.spell(c.spell4_id).cast_method);
            if !matches!(how, method::PRESS_HOLD | method::CHARGE_RELEASE) {
                self.cancel_player_cast(id);
            }
        }
        // The dead unit is still in its cluster, and passed over for being dead.
        let next = self.cluster_units(unit).into_iter().find(|&id| self.get(id).is_some_and(|u| !u.dead));
        self.target_unit(next.unwrap_or(0));
    }

    /// The target a spell's hits give a player who has none (`0x14053ecd7`..`0x14053ee08` in 0x07F4's handler): the
    /// caster of a spell that hits the player and is not a beneficial one, else, for the player's own cast of a target
    /// type 2, 3, 4, 7 or 8, the nearest of the units it hit. Not with `spell.disableAutoTargeting`.
    pub(crate) fn target_from_hits(&self, spell4_id: u32, caster: u32, hit: &[u32]) {
        let Some(player) = self.player() else { return };
        if self.auto_targeting_off.get() || self.player_target() != 0 {
            return;
        }
        let spell = self.spell(spell4_id);
        let pick = if caster != player {
            (hit.contains(&player) && !spell.beneficial).then_some(caster)
        } else if matches!(spell.target_type, 2..=4 | 7 | 8) {
            let from = self.unit_position(player);
            let distance = |id: u32| match (from, self.unit_position(id)) {
                (Some(a), Some(b)) => (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>(),
                _ => f32::MAX,
            };
            hit.iter().copied().filter(|&id| id != player).min_by(|&a, &b| distance(a).total_cmp(&distance(b)))
        } else {
            None
        };
        if let Some(unit) = pick.filter(|&id| id != 0) {
            self.target_unit(unit);
        }
    }

    /// 0x07FB's part of the same (`0x14053f293`): a spell that missed the player gives its caster as the target.
    pub(crate) fn target_from_miss(&self, caster: u32, missed: u32) {
        let free = self.player_target() == 0 && !self.auto_targeting_off.get();
        if free && Some(missed) == self.player() && Some(caster) != self.player() {
            self.target_unit(caster);
        }
    }

    /// The local player's target (`unit + 0x108`), 0 for none.
    pub fn player_target(&self) -> u32 {
        self.player().and_then(|p| self.get(p).map(|u| u.target)).unwrap_or(0)
    }

    /// The unit under the mouse (`world + 0x64c4`), 0 for none.
    pub fn mouse_over(&self) -> u32 {
        self.mouse_over.get()
    }

    /// The host picked the unit under the cursor (`FUN_1403a1b40`); `FUN_1403a2060` fires `MouseOverUnitChanged`
    /// with it (nil for none) when it differs from last frame's (`world + 0x64c8`).
    pub fn set_mouse_over(&self, unit: u32) {
        let unit = if self.get(unit).is_some() { unit } else { 0 };
        self.mouse_over.set(unit);
        // Against what was told, so that a unit that went with its world is told off too and its tooltip goes.
        if self.mouse_over_told.replace(unit) != unit {
            let arg = self.unit_arg(unit);
            self.fire("MouseOverUnitChanged", vec![arg]);
        }
    }

    /// The unit the world marks with an outline (`world + 0x64e0`, `FUN_1403a2060`, `spec/rules/unit-highlight.md`
    /// §1): the one under the mouse, else the nearby candidate for the Interact key ([`crate::interaction`]), else the
    /// player's target; 0 for none, and while the mouse is over a window (`over_window`; **PROVISIONAL**: the client's
    /// test is the UI manager's `+0xb50`, taken to be that).
    ///
    /// The unit's activation row must have its flag at `+0x0a` (§3): most have, the empty one included, but not the rows
    /// that only mark a quest's or an event's units. A chair (`unit + 0x2c & 0x200000`) that offers nothing has no
    /// outline either. The setting that turns the outline off (`0x140c450a0`) has no name and is on by default.
    pub fn marked_unit(&self, over_window: bool) -> u32 {
        if over_window {
            return 0;
        }
        // A controller's crosshair (`docs/CONTROLLER.md`), which there is none of while the mouse plays.
        let candidates = [self.mouse_over(), self.crosshair_over(), self.interact_nearby.get(), self.player_target()];
        let Some(unit) = candidates.into_iter().find(|&id| id != 0 && self.get(id).is_some()) else { return 0 };
        let row = self.primary_activation(unit);
        let idle_chair = row.id == NONE && self.creature_activation(unit).flags & FLAG_CHAIR != 0;
        if row.flag(0x0a) && !idle_chair { unit } else { 0 }
    }

    /// The disposition to the player that picks the sequence the selection model plays for a newly marked `unit`
    /// (`FUN_1403e5c80`, `spec/rules/unit-highlight.md` §2); `None` for one that plays none, being neither a creature
    /// with a `Creature2` row nor a player or ghost.
    pub fn marked_disposition(&self, unit: u32) -> Option<u32> {
        let u = self.get(unit)?;
        let creature = self.creatures.as_ref().is_some_and(|c| c.ui_flags(u.creature_id).is_some());
        if !creature && !matches!(u.kind, KIND_PLAYER | KIND_GHOST) {
            return None;
        }
        // The threat test (`FUN_14045bed0`) is `disposition`'s own.
        Some(self.disposition(self.player()?, unit))
    }

    /// The units whose models are marked for `unit` (`spec/rules/unit-highlight.md` §3): itself, or what it rides
    /// with everyone on it, as the mark goes to the carrier's model and from there to the models attached to it.
    ///
    /// **PROVISIONAL**: that the riders' models are among those is inferred from their being held at the carrier's
    /// seat points (`spec/rules/vehicles.md` §3). The client goes to the carrier when `FUN_14047be40` or
    /// `FUN_14047bf00` holds, which `vehicles.md` §2.3 reads as riding a hoverboard or a glider; a ridden unit's
    /// vehicle type is not known here, so every carrier counts.
    pub fn marked_models(&self, unit: u32) -> Vec<u32> {
        let carrier = self.get(unit).map_or(0, |u| u.riding.0);
        let Some(vehicle) = self.get(carrier).filter(|_| carrier != 0) else { return vec![unit] };
        let mut all = vec![carrier, unit];
        all.extend(vehicle.seats.iter().map(|s| s.2).filter(|&r| r != 0 && r != unit));
        all
    }

    /// What the mouse-over pick's filter (`FUN_1403a2290`) checks of a unit the ray hit, before it may be under the
    /// mouse: known, not the player, and for a creature (a `Creature2` record at `unit + 0x18`) or a player or
    /// ghost, not held back by `FUN_14046c6a0`. That gate holds back a unit whose `uiFlags` (`unit + 0x28`) has
    /// 0x80 unless one of its activation slots 0x02, 0x1C..0x23, 0x59 or 0x5A (the list at `0x140c593f0`) is
    /// active or its quest anim state passed (`unit + 0x1900 == 2`), and a `DestructibleDoor` (kind 30) out of
    /// posture 3: the torches, crates and bushes the server registers as units.
    ///
    /// **PROVISIONAL**: the slots and the quest anim state are as far as [`crate::activation`] has them; the word is
    /// `Creature2.uiFlags`, without 0x0889's updates. The filter's stealth test (`unit + 0x54 >= 2` with
    /// `GameFormula` row 771 0 needs the unit to be visible to the player) is not made.
    pub fn pickable(&self, unit: u32) -> bool {
        let Some(u) = self.get(unit) else { return false };
        if unit == 0 || Some(unit) == self.player() {
            return false;
        }
        let creature = self.creatures.as_ref().filter(|_| u.creature_id != 0);
        let ui_flags = creature.and_then(|c| c.ui_flags(u.creature_id));
        if ui_flags.is_none() && !matches!(u.kind, KIND_PLAYER | KIND_GHOST) {
            return true;
        }
        !self.held_back(unit)
    }

    /// `FUN_1404d7600`: the context bits the bindings are looked up with this frame (`world + 0x75d0`, handed to
    /// the input manager's `vtable + 0x178`); 0 without a player. `automatic_mouse_mode` is `FUN_14055a260`.
    pub fn input_context(&self, motion: PlayerMotion, automatic_mouse_mode: bool) -> u32 {
        let Some(player) = self.player() else { return 0 };
        let target = self.player_target();
        let mut bits = 0;
        if target == 0 {
            bits = CONTEXT_NO_SOFT_TARGET;
        } else if self.get(target).is_some() {
            bits = match self.disposition(player, target) {
                HOSTILE => CONTEXT_SOFT_TARGET_HOSTILE,
                NEUTRAL => CONTEXT_SOFT_TARGET_NEUTRAL,
                FRIENDLY => CONTEXT_SOFT_TARGET_FRIENDLY,
                _ => 0,
            };
        }
        for (on, bit) in [
            (motion.sitting, CONTEXT_SITTING),
            (motion.lying_down && !motion.sitting, CONTEXT_LYING_DOWN),
            (motion.jumping, CONTEXT_JUMPING),
            (motion.swimming, CONTEXT_SWIMMING),
            (motion.running, CONTEXT_RUNNING),
            (motion.sprinting, CONTEXT_SPRINTING),
            (automatic_mouse_mode, CONTEXT_AUTOMATIC_MOUSE_MODE),
        ] {
            if on {
                bits |= bit;
            }
        }
        let over = self.mouse_over();
        if over != 0 {
            // `unit + 0x1908` is not 0x65, None.
            let interactive = self.primary_activation(over).id != crate::activation::NONE;
            if interactive {
                bits |= CONTEXT_MOUSE_OVER_INTERACTIVE;
            }
            match self.disposition(player, over) {
                HOSTILE => bits = (bits & !CONTEXT_MOUSE_OVER_INTERACTIVE) | CONTEXT_MOUSE_OVER_HOSTILE,
                NEUTRAL if !interactive => bits |= CONTEXT_MOUSE_OVER_HOSTILE,
                _ => {}
            }
        }
        bits
    }

    /// Select (`FUN_1404d8db0`). With no unit under the mouse the target is cleared unless `player.stickyTargeting`
    /// is set; over a unit it becomes the target unless a held button turns the camera
    /// ([`TargetingSettings::mouse_turning`]); in automatic mouse mode it always does. The world's listeners (`world +
    /// 0x7520`) are told either way, with `GameClickUnit(unit)`, nil for none. A click on nothing then goes to the world
    /// ([`Units::world_clicked`]).
    pub fn select(&self, sticky_targeting: bool, mouse_turning: bool, automatic_mouse_mode: bool) {
        let over = self.mouse_over();
        if over == 0 {
            if !sticky_targeting {
                self.target_unit(0);
            }
        } else if !mouse_turning || automatic_mouse_mode {
            self.target_unit(over);
        }
        self.fire("GameClickUnit", vec![self.unit_arg(over)]);
    }

    /// Whether a click is the world's: there is no unit under the mouse and no trade open.
    pub fn clicks_world(&self) -> bool {
        self.mouse_over() == 0 && self.trade.borrow().is_none()
    }

    /// A click on nothing met the world at `at`: `GameClickWorld(vPosition)`, or `GameClickSky()` for none.
    /// **PROVISIONAL**: `GameClickProp(idProp)` (`0x140511f2f`), for a prop, is not fired, as props are not picked.
    pub fn world_clicked(&self, at: Option<[f32; 3]>) {
        let Some([x, y, z]) = at else { return self.fire("GameClickSky", Vec::new()) };
        let place = [("x", x), ("y", y), ("z", z)].map(|(k, v)| (k, EventArg::Float(v.into())));
        self.fire("GameClickWorld", vec![EventArg::Table(place.to_vec())]);
    }

    /// Whether the player is there and alive (`unit + 0x250` 0). **PROVISIONAL**: `world + 0x6748`, which the clicks
    /// also test, is not modelled.
    fn player_alive(&self) -> bool {
        self.player().and_then(|p| self.get(p).map(|u| !u.dead)).unwrap_or(false)
    }

    /// MouseInteract going up (`FUN_1404d9740`): without a living player, Interact; over a unit, it becomes the
    /// target and ActivateTarget runs.
    pub fn mouse_interact(&self) -> ClickOutcome {
        if !self.player_alive() {
            return ClickOutcome::Interact;
        }
        let over = self.mouse_over();
        if over == 0 {
            return ClickOutcome::Done;
        }
        self.target_unit(over);
        ClickOutcome::GameCommand(GAME_COMMAND_ACTIVATE_TARGET)
    }

    /// HostileInteract going up (`FUN_1404d9690`): with a living player and no button held in mode 1
    /// ([`TargetingSettings::mouse_looking`]), the unit under the mouse becomes the target; a living one is attacked (DefaultAttack), a
    /// dead one activated (ActivateTarget), and with none under the mouse Interact runs.
    pub fn hostile_interact(&self, mouse_looking: bool) -> ClickOutcome {
        if !self.player_alive() || mouse_looking {
            return ClickOutcome::Done;
        }
        let over = self.mouse_over();
        self.target_unit(over);
        match self.get(over).map(|u| u.dead) {
            Some(false) => ClickOutcome::GameCommand(GAME_COMMAND_DEFAULT_ATTACK),
            Some(true) => ClickOutcome::GameCommand(GAME_COMMAND_ACTIVATE_TARGET),
            None => ClickOutcome::Interact,
        }
    }

    /// TargetSelf: the player's own unit (`world + 0x6490`).
    pub fn target_self(&self) {
        if let Some(p) = self.player() {
            self.target_unit(p);
        }
    }

    /// TargetParty1..4: the primary group's member `n` past the player's own row (`group + 0x58`, the player's slot
    /// `+0x68` skipped), by its unit (`FUN_1403d9500`); nothing without a group, the member or its unit.
    pub fn target_party(&self, n: usize) {
        let who = self.groups().primary_member(n as i64 + 1).map(|m| m.identity);
        let unit = who.filter(|&(realm, id)| realm != 0 && id != 0).and_then(|who| self.unit_of_character(who));
        if let Some(unit) = unit {
            self.target_unit(unit);
        }
    }

    /// The player's alternate target (`world + 0x6400`), 0 for none: `AlternateTargetUnitChanged` when it changes and there
    /// is a player.
    pub(crate) fn set_alternate_target(&self, unit: u32) {
        if self.player().is_some() && self.alternate_target.get() != unit {
            self.alternate_target.set(unit);
            let arg = self.unit_arg(unit);
            self.fire("AlternateTargetUnitChanged", vec![arg]);
        }
    }

    /// Leaves a text for the host to put on the clipboard.
    pub(crate) fn set_clipboard(&self, text: String) {
        *self.clipboard.borrow_mut() = Some(text);
    }

    /// The text a command put on the clipboard since the last call.
    pub fn take_clipboard(&self) -> Option<String> {
        self.clipboard.borrow_mut().take()
    }

    /// `/Assist` (`FUN_14063df50`): the target of the player or pet called `name`, of the player's target without one. A
    /// line says why not: an unknown name, no target, one that is no friend, no player or pet, or has no target.
    pub(crate) fn assist_named(&self, name: Option<&str>) {
        let Some(player) = self.player() else { return };
        let unit = match name {
            Some(name) => {
                let Some(unit) = self.player_named(name) else {
                    let line = format!("{}{name}'.", self.chat_text(TEXT_NO_PLAYER_NAMED));
                    return self.system_line(CHANNEL_SYSTEM, 0, line.encode_utf16().collect(), String::new());
                };
                unit
            }
            None => self.player_target(),
        };
        if self.get(unit).is_none() {
            self.system_text(TEXT_INVALID_TARGET, &[]);
        } else {
            self.assist_friend(player, unit);
        }
    }

    /// Targets what `unit` has as its target (`FUN_14055b8b0`), when it is a friend, and says why not.
    fn assist_friend(&self, player: u32, unit: u32) {
        if self.disposition(player, unit) != FRIENDLY {
            return self.system_text(TEXT_ASSIST_ALLIES, &[]);
        }
        let Some((kind, target)) = self.get(unit).map(|u| (u.kind, u.target)) else { return };
        if !matches!(kind, KIND_PLAYER | KIND_24) {
            self.system_text(TEXT_ASSIST_PLAYERS, &[]);
        } else if self.get(target).is_none() {
            self.system_text(TEXT_ASSIST_NO_TARGET, &[]);
        } else {
            self.target_unit(target);
        }
    }

    /// The Assist key (`FUN_1404d8a00`): what the player's target has as its target. It says what `/Assist` does, but "You can
    /// only assist allies." also without a target.
    pub fn assist(&self) {
        if let Some(player) = self.player() {
            self.assist_friend(player, self.player_target());
        }
    }

    /// What `FUN_14055a5f0` checks of a unit from the store before it may be a tab or nearest target: not the
    /// player, alive, a non-player creature or a player, with a disposition the filter allows. The host checks the
    /// rest: that it is drawn and within [`TAB_RANGE`].
    pub fn tab_candidate(&self, unit: u32, filter: TabFilter) -> bool {
        let Some(player) = self.player() else { return false };
        if unit == player {
            return false;
        }
        let Some((kind, dead)) = self.get(unit).map(|u| (u.kind, u.dead)) else { return false };
        if dead || !matches!(kind, KIND_NON_PLAYER | KIND_PLAYER) {
            return false;
        }
        match self.disposition(player, unit) {
            HOSTILE => filter.hostile,
            NEUTRAL => filter.neutral,
            FRIENDLY => filter.friendly,
            _ => false,
        }
    }
}

/// `FUN_14055a5f0`'s choice among the candidates (already filtered, with `player_view` the player's position in
/// camera space and `current` the target).
///
/// - `nearest`: the closest to the player.
/// - The target among them: the candidates are put in depth bands (by the square root of their depth in front of
///   the camera, a new band at each gap of a metre or more), ordered by band then by angle from the view axis
///   (`atan2(x, −z)`), and the one after the target (or before it) is picked, wrapping round.
/// - Otherwise: each scores its distance from the player times `(0.45 · nz + 0.55)^8`, `nz` the depth part of the
///   direction from the player (so a unit ahead scores far less than one behind), and the lowest scoring one in
///   front of the player is picked, else the highest scoring one.
pub fn pick_tab_target(
    candidates: &[TabUnit],
    player_view: [f32; 3],
    current: u32,
    nearest: bool,
    forward: bool,
) -> Option<u32> {
    if candidates.is_empty() {
        return None;
    }
    if nearest {
        return candidates.iter().min_by(|a, b| a.dist_sq.total_cmp(&b.dist_sq)).map(|c| c.id);
    }
    if current != 0 && candidates.iter().any(|c| c.id == current) {
        // (depth, angle, band)
        let mut list: Vec<(u32, f32, f32, u32)> = candidates
            .iter()
            .map(|c| (c.id, (-c.view[2]).max(0.0), c.view[0].atan2(-c.view[2]), 0))
            .collect();
        list.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut band = 0;
        for i in 0..list.len() {
            if i > 0 && list[i].1.sqrt() - list[i - 1].1.sqrt() >= 1.0 {
                band += 1;
            }
            list[i].3 = band;
        }
        list.sort_by(|a, b| a.3.cmp(&b.3).then(a.2.total_cmp(&b.2)));
        let at = list.iter().position(|e| e.0 == current)?;
        let n = list.len();
        let next = if forward { (at + 1) % n } else { (at + n - 1) % n };
        return Some(list[next].0);
    }
    let mut scored: Vec<(u32, f32, f32)> = candidates
        .iter()
        .map(|c| {
            let d = [c.view[0] - player_view[0], c.view[1] - player_view[1], c.view[2] - player_view[2]];
            let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            let nz = if len > 0.0 { d[2] / len } else { 0.0 };
            (c.id, len * (0.45 * nz + 0.55).powf(8.0), d[2])
        })
        .collect();
    scored.sort_by(|a, b| a.1.total_cmp(&b.1));
    scored.iter().find(|s| -s.2 >= 0.0).or(scored.last()).map(|s| s.0)
}
