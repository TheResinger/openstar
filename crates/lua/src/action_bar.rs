//! The action bar keys: an input action 49..=96 presses the shortcut in its slot of the current action set, which
//! asks the server to cast the slot's ability (`spec/rules/key-bindings.md` §6.6,
//! `spec/protocol/0x04DB-AbilityButton.md`).
//!
//! - **Key** (`FUN_1404da740(world, slot, down)`, slot = action − 49, 0..=47): finds the slot's shortcut, the current
//!   spec's action set entry as `FUN_1403c1ea0` filters it ([`crate::action_set`]: slots 0..=7 only class abilities,
//!   8..=11 only others), and calls its activate (vtable `+0x40`) with `down`. On the press it then activates it with 2
//!   (`FUN_1404da870`): at once with `spell.holdToContinueCasting` on, else from a timer (`DAT_140c65904`).
//! - **Innate key** (`FUN_1404da2e0(world, down)`, input action 123): the same calls on the innate built-in
//!   (`DAT_140c89d90`, [`crate::gc_bar::INNATE`]), whose activate reaches the ability shortcut's for the `Spell4Base`
//!   id its refresh bound (`+0x118`).
//! - **Mouse** (`FUN_1406c5860`, `spec/rules/action-bar-button.md` §5): a press on an ActionBarButton activates its
//!   shortcut with 2 (1 with `spell.holdToContinueCasting` off), the release with 0 inside the button and 3 outside.
//!   A press held 0.25 s signals `0x1f`, which activates with 2 when `spell.holdToContinueCasting` is off.
//!   No timer is started. A built-in's activate is its own ([`Units::activate_builtin`]).
//! - **Activate** (`FUN_1405c9900(shortcut, state)`, the ability shortcut's): finds the ability with the shortcut's
//!   `Spell4Base` id in the ability list and its spell at the current tier, then by `state`:
//!   - 2, the press: the [cast check](Units::cast_check) (`FUN_14039a040`), then [press](Units::press_ability)
//!     (`FUN_1403bd3d0`), or `SpellCastFailed` (`FUN_1403a12a0`) with nothing sent when it refuses;
//!   - 0, the release: with `spell.holdToContinueCasting` on, a spell with none of the tags 3, 4, 5, 10
//!     (`FUN_1403d8c10`) and the shortcut last at 2, [release](Units::release_ability) (`FUN_1403bd8b0`); otherwise
//!     a 0x009A CastAbilitySlot (`FUN_1403bd6d0`), after the same check;
//!   - 3, the mouse's button let go of outside: releases an ability that is held (`FUN_1403bd8b0`), whatever the last
//!     state was; one with cast method 2, 6 or 7 as 0 does;
//!   - 1: only remembered, as the shortcut's last state (`+0x110`).
//! - **Shortcut bars** ([`Units::activate_bar_slot`], `FUN_1405c9b90`): what 0x016C and 0x016B put in the bars of pets and
//!   vehicles acts on state 0 alone. While the vehicle bar (0) is shown the slots' keys press it instead of the action set
//!   (`world + 0x1498`, `FUN_1404da740`).
//! - **Press** (`FUN_1403bd3d0`): passes the ability's debounce, then with hold-to-continue on and no such tag: a
//!   ground-reticle spell (`Spell4TargetMechanics.targetType` 4) arms its reticle, or casts at the place of an armed one
//!   with 0x009B ([`crate::ground_reticle`]), and passes the debounce as a release does; an ability already held
//!   (`world + 0x6368`) is not sent again; otherwise 0x04DB AbilityButton `pressed = 1` on the target, and the ability
//!   is held.
//! - **Queue** (`spec/rules/ability-queue.md`): a cooldown with no more than `player.abilityQueueMax` ms left does not
//!   refuse a press, and a cast in progress never does (§2.1). The request goes out at once and the server holds it;
//!   nothing is kept here, so there is nothing to replace or to clear.
//! - **Release** (`FUN_1403bd8b0`): passes the debounce, sends 0x04DB `pressed = 0`, lets the ability go and cancels an
//!   armed ground reticle. The debounce holds back the release of a tap, so a tap leaves the reticle armed, and holding the
//!   key longer does not.
//! - **Debounce** (`FUN_1403a1630(base_id, release)`, records at `world + 0x6d28`): the first press or release of an
//!   ability passes and starts a timer of `GameFormula` 1138's `dataint0` ms (150 without the row). Until it fires, a
//!   press after a release is held back (state 2) and a release after a press passes once. When it fires
//!   (`FUN_1403a1840`) the record goes, and a held-back press is pressed again with hold-to-continue on, without a new
//!   check (`FUN_1403c1fd0`).
//! - **Global cooldown** (`spec/rules/global-cooldown.md`): 0x009A starts it as it is sent, unless the cast is queued;
//!   0x04DB leaves it to the server's start of the cast. A refusal (0x07FC) drops it.
//!
//! **PROVISIONAL**:
//! - What the cast check ([`Units::cast_check`], [`Units::press_failure`]) does not look at goes to the server, which
//!   answers with 0x07FC.
//! - With hold-to-continue off, the press's timer (`DAT_140c65904`) is taken as immediate.
//! - The press-hold and charge-release path (cast methods 2 and 7 with hold-to-continue off or a tagged spell:
//!   `FUN_1403bdb90`, behind `spell.useButtonDownForAbilities`) and the stand-up queue (`controlled + 0x1cc`) are not
//!   built: such a press sends nothing.
//! - The innate key first runs `FUN_1403bdac0(world)`, which empties a list at `world + 0x6358` and may stop a
//!   timer (`+0x1628`). What they hold is not read; neither is modelled.

use std::cell::Ref;
use std::collections::HashMap;

use mlua::Lua;
use openstar_rules::ability_queue::{Timers, DEFAULT_QUEUE_MAX_MS};
use openstar_rules::cast_rules::TARGET_RANGE_MAX;
use openstar_ui::ShortcutSignal;
use openstar_wire::AbilityButton;

use crate::cast::{Cast, CombatEvent};
use crate::ground_reticle::{Aimed, BarCaster, TARGET_TYPE_RETICLE};
use crate::auto_walk::OnArrival;
use crate::cast_check::Shaken;
use crate::item_use::ShortcutUse;
use crate::pet::{Slot, GAME_COMMAND, ITEM, MACRO, PET_COMMAND, PLAYER_SPELL, UNIT_PET_COMMAND, UNIT_SPELL, VEHICLE_SPELL};
use crate::ui_event::EventArg;
use crate::unit::{ClientRequest, Units};

/// `InputAction.tbl` 49..=96: the action bar slots 0..=47.
pub const FIRST_SLOT_ACTION: u32 = 49;
/// `InputAction.tbl` 33, SprintModifier, and 123, CastInnateAbility ([`Units::innate_key`]).
const SPRINT_ACTION: u32 = 33;
pub const INNATE_ACTION: u32 = 123;
/// `InputAction.tbl` 197, Mount, 198, UsePotion, and 57, CastGadgetAbility.
pub const MOUNT_ACTION: u32 = 197;
pub const POTION_ACTION: u32 = 198;
pub const GADGET_ACTION: u32 = 57;
/// `InputAction.tbl` 48, CastObjectiveAbility, and 35, PathAction.
pub const OBJECTIVE_ACTION: u32 = 48;
const PATH_ACTION: u32 = 35;
/// `InputAction.tbl` 134..=139, FloatingActionBar_Slot1..6, and 218, its Slot7.
const FLOATING_BAR_ACTION: u32 = 134;
const FLOATING_BAR_SLOT_7_ACTION: u32 = 218;
/// `InputAction.tbl` 190, PrimaryPetActionBar_Slot1.
const PET_BAR_ACTION: u32 = 190;
/// `Vital.tbl` 15, Focus.
const VITAL_FOCUS: u32 = 15;
/// `FUN_14045a950`'s answer for a friend.
const FRIENDLY: u32 = 2;
/// Slots per action set.
const SLOTS: u32 = 48;
/// `GameFormula.tbl` row whose `dataint0` is the debounce in ms (`FUN_140200220(0x472)`).
const DEBOUNCE_FORMULA: u32 = 1138;
/// The debounce without the row.
const DEBOUNCE_DEFAULT_MS: u32 = 150;
/// The spell tags `FUN_1403d8c10` looks for.
const CAST_NOW_TAGS: [u32; 4] = [3, 4, 5, 10];
/// The unit kind of a vehicle whose cast counts as its rider's (`FUN_14039df50`).
const KIND_VEHICLE: u32 = 3;
/// The unit kind of a pet, whose casts the client does not check (`FUN_14039ac90`).
const KIND_PET: u32 = 24;
/// Shortcut bar 0, the vehicle's, and 1, the primary pet's.
const VEHICLE_BAR: u8 = 0;
const PET_BAR: u8 = 1;
/// The slots of a shortcut bar.
const BAR_SLOTS: u8 = 12;
/// The cast methods held down or charged.
const HELD_METHODS: [u32; 3] = [2, 6, 7];
/// The `Spell4CastResult` reasons of `FUN_14039ac90` and `FUN_14039b340`: no caster, no such spell
/// and too soon after the last.
const NO_CASTER: u16 = 0x1e;
const NO_SPELL: u16 = 0x16;
const TOO_SOON: u16 = 0xd;

/// A shortcut a key activates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Shortcut {
    /// A slot of the current action set.
    Slot(u8),
    /// One of the world's built-in shortcuts ([`crate::gc_bar`]).
    Builtin(usize),
}

/// The action bar's input state.
#[derive(Debug, Default)]
pub(crate) struct ActionBarInput {
    /// Each shortcut's last activate state (`shortcut + 0x110`).
    states: HashMap<Shortcut, u8>,
    /// `world + 0x6368`: the `Spell4Base` ids of the abilities pressed and not yet released.
    held: Vec<u32>,
    /// `world + 0x6d28`: each ability's debounce state and when its timer fires (ms).
    debounce: HashMap<u32, (u8, u64)>,
    /// The time last given ([`Units::set_action_bar_time`], ms), which a mouse signal acts at.
    now: u64,
    /// The input actions of the slots and the innate whose key is down.
    keys: Vec<u32>,
    /// The settings last given ([`Units::action_bar_tick`]).
    pub(crate) settings: ActionBarSettings,
}

/// The settings the action bar reads.
#[derive(Debug, Clone, Copy)]
pub struct ActionBarSettings {
    /// `spell.holdToContinueCasting` (`DAT_140c45e50`).
    pub hold_to_continue: bool,
    /// `player.abilityQueueMax` (`DAT_140c4a9d0`, read by `0x1405653e0`), in ms.
    pub queue_max_ms: u32,
}

impl Default for ActionBarSettings {
    fn default() -> Self {
        ActionBarSettings { hold_to_continue: true, queue_max_ms: DEFAULT_QUEUE_MAX_MS }
    }
}

impl ActionBarSettings {
    pub fn read(cvars: &crate::ConsoleVariables) -> ActionBarSettings {
        let cvars = cvars.borrow();
        let hold = !matches!(cvars.value("spell.holdToContinueCasting"), Some(crate::CVar::Bool(false)));
        let queue_max_ms = match cvars.value("player.abilityQueueMax") {
            Some(&crate::CVar::Number(ms)) => ms as u32,
            _ => DEFAULT_QUEUE_MAX_MS,
        };
        ActionBarSettings { hold_to_continue: hold, queue_max_ms }
    }
}

/// The action bar slot an input action presses, if it is one. That of slot 8 is the gadget's ([`Units::item_key`]).
pub fn slot_of_action(action: u32) -> Option<u8> {
    action.checked_sub(FIRST_SLOT_ACTION).filter(|&s| s < SLOTS && action != GADGET_ACTION).map(|s| s as u8)
}

/// Whether an input action presses a slot of the pet bar or of the floating bar ([`Units::shortcut_bar_key`]).
pub fn is_bar_action(action: u32) -> bool {
    bar_slot_of_action(action).is_some()
}

/// The slot a shortcut bar's key presses, and whether it is the pet bar's (`FUN_1404da610`) or the floating bar's
/// (`FUN_1404da4e0`).
fn bar_slot_of_action(action: u32) -> Option<(bool, u8)> {
    let of = |first: u32| action.checked_sub(first).filter(|&s| s < 6).map(|s| s as u8);
    match action {
        FLOATING_BAR_SLOT_7_ACTION => Some((false, 6)),
        _ => of(PET_BAR_ACTION).map(|s| (true, s)).or_else(|| of(FLOATING_BAR_ACTION).map(|s| (false, s))),
    }
}

/// The owner type (0x0176) of the spell shortcuts a button of a tracked thing shows (`FUN_1403ba420`).
fn owner_type(content_type: &str) -> Option<u8> {
    Some(match content_type {
        "TSMBar" => 0,
        "TSQBar" => 1,
        "TSQOBar" => 2,
        "TSPEOBar" => 3,
        "TSCBar" => 4,
        _ => return None,
    })
}

/// `FUN_1406c69b0`: the input action whose key an ActionBarButton with `content_type` and `content_id` shows, `None`
/// (the client's -1) for none (`spec/rules/action-bar-button.md` §3). An `ABar` id is not checked against the bar's
/// slots.
pub fn button_action(content_type: &str, content_id: i32) -> Option<u32> {
    let id = content_id as u32;
    match (content_type, id) {
        ("SBar", 12..=23) => Some(PET_BAR_ACTION + id % 12),
        ("SBar", 84..=89) => Some(FLOATING_BAR_ACTION + id % 12),
        ("SBar", 90) => Some(FLOATING_BAR_SLOT_7_ACTION),
        ("LASBar" | "RMSBar", _) => Some(FIRST_SLOT_ACTION + id % 12),
        ("ABar", _) => Some(id.wrapping_add(FIRST_SLOT_ACTION)),
        ("TSQBar" | "TSQOBar" | "TSPEOBar" | "TSCBar", _) => Some(OBJECTIVE_ACTION),
        ("TSMBar", _) => Some(PATH_ACTION),
        ("GCBar", 2) => Some(INNATE_ACTION),
        ("GCBar", 5) => Some(SPRINT_ACTION),
        ("GCBar", 26) => Some(MOUNT_ACTION),
        ("GCBar", 27) => Some(POTION_ACTION),
        _ => None,
    }
}

/// Activates the shortcuts of the ActionBarButtons the mouse pressed, held or let go since the last call, before the
/// buttons' own handlers run (`FUN_1406c5860` calls the shortcut's activate, then the Button's handler).
pub(crate) fn run_mouse_signals(lua: &Lua) -> mlua::Result<()> {
    let ui = crate::window::ui(lua)?;
    let signals = ui.tree.borrow_mut().take_shortcut_signals();
    if signals.is_empty() {
        return Ok(());
    }
    let Some(units) = crate::unit::units(lua) else { return Ok(()) };
    let settings = ActionBarSettings::read(&crate::host::host(lua).cvars);
    for (id, signal) in signals {
        let button = ui.tree.borrow().get(id).map(|w| (w.content_type.clone(), w.content_id));
        let Some((content_type, content_id)) = button else { continue };
        units.action_bar_mouse(&content_type, content_id, signal, settings);
    }
    Ok(())
}

/// The action set slot an ActionBarButton with `content_type` and `content_id` shows: `content_id % 12` for `LASBar`,
/// `content_id` for `ABar`, none for the other types or past the set.
pub(crate) fn button_slot(content_type: &str, content_id: i32) -> Option<u8> {
    let id = content_id as u32;
    let slot = match content_type {
        "LASBar" => id % 12,
        "ABar" => id,
        _ => return None,
    };
    u8::try_from(slot).ok().filter(|&s| u32::from(s) < SLOTS)
}

/// What the cast check says of a spell.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct CastCheck {
    /// The `Spell4CastResult` rows of what refuses the cast, in the order the client tests them.
    pub failures: Vec<u16>,
    /// A timer is running that the ability queue covers: without failures the client's answer is 317, `Queued`.
    pub queued: bool,
}

/// The `Spell4CastResult` row for a vital that is not as `casterInnateRequirement` asks (`FUN_1403b1780`).
pub(crate) fn vital_failure(vital: u32) -> u16 {
    match vital {
        1 => 44,
        3 => 176,
        // `CasterVitalCost`.
        _ => cost_failure(vital).unwrap_or(175),
    }
}

/// The `Spell4CastResult` row for a cost the caster cannot pay in `vital` (`FUN_1403b3320`), for the vitals whose
/// amount is known here.
fn cost_failure(vital: u32) -> Option<u16> {
    let reason = match vital {
        5..=11 => 0x32 + vital - 5,
        VITAL_FOCUS => 0xa7,
        16 => 0xb1,
        27..=29 => 0x147 + vital - 27,
        _ => return None,
    };
    Some(reason as u16)
}

impl Units {
    /// The time the action bar's mouse signals act at, `now` ms on the clock the keys and
    /// [`Units::action_bar_tick`] are given.
    pub fn set_action_bar_time(&self, now: u64) {
        self.action_bar.borrow_mut().now = now;
    }

    /// `FUN_1406c5860`: a mouse `signal` on an ActionBarButton with `content_type` and `content_id`. Nothing happens
    /// without a shortcut in the button, or with one of a kind not built.
    pub(crate) fn action_bar_mouse(
        &self,
        content_type: &str,
        content_id: i32,
        signal: ShortcutSignal,
        settings: ActionBarSettings,
    ) {
        let state = match signal {
            ShortcutSignal::Pressed if settings.hold_to_continue => 2,
            ShortcutSignal::Pressed => 1,
            ShortcutSignal::Held if settings.hold_to_continue => return,
            ShortcutSignal::Held => 2,
            ShortcutSignal::ReleasedInside => 0,
            ShortcutSignal::ReleasedOutside => 3,
        };
        let now = self.action_bar.borrow().now;
        if let Some((bar, slot)) = crate::pet::button_bar(content_type, content_id) {
            self.activate_bar_slot(bar as u8, slot as u8, state, settings, now);
        } else if let Some(id) = self.button_builtin(content_type, content_id) {
            self.activate_builtin(id, state, settings, now);
        } else if owner_type(content_type).is_some() {
            // `FUN_1405c97a0`.
            let Some(spell4_id) = self.button_shortcut_spell(content_type, content_id, true).filter(|_| state == 0) else { return };
            if let Err(reason) = self.cast_context_spell(spell4_id) {
                self.shake(Shaken::Context(spell4_id));
                self.cast_refused(spell4_id, reason);
            }
        } else if let Some(slot) = button_slot(content_type, content_id) {
            self.activate_slot(slot, state, settings, now);
        }
    }

    /// `FUN_1405c9b90`: the shortcut in `slot` of shortcut bar `bar` activated with `state`. A spell is cast by the player
    /// (type 6), by the vehicle or taxi they ride, if any (7), or by the shortcut's unit (10); a pet command is sent by its
    /// place. A refused spell is not told of, the button only shakes. An item is used and a macro run by
    /// [`crate::item_use::run_shortcut_uses`].
    fn activate_bar_slot(&self, bar: u8, slot: u8, state: u8, settings: ActionBarSettings, now: u64) {
        let Some(shortcut) = self.bar_slot(bar.into(), slot.into()) else { return };
        let Slot { kind, object, unit } = shortcut;
        if kind == GAME_COMMAND {
            return self.activate_builtin(object as i32, state, settings, now);
        }
        if kind == ITEM {
            return self.queue_shortcut_use(ShortcutUse::Item { item_id: object, state, of: Shaken::Bar(bar, slot) });
        }
        if state != 0 {
            return;
        }
        let (bar_index, slot_index) = (u32::from(bar), u32::from(slot));
        let caster = match kind {
            PLAYER_SPELL => self.player(),
            VEHICLE_SPELL => self.player_ridden(&[KIND_VEHICLE, crate::vehicle::KIND_TAXI]).or(self.player()),
            UNIT_SPELL => self.get(unit).map(|_| unit),
            UNIT_PET_COMMAND if self.get(unit).is_some() => {
                let m = openstar_wire::ActionBarUnitPetCommand { bar_index, slot_index };
                return self.push_request(ClientRequest::ActionBarUnitPetCommand(m));
            }
            PET_COMMAND => {
                let m = openstar_wire::ActionBarPetCommand { bar_index, slot_index };
                return self.push_request(ClientRequest::ActionBarPetCommand(m));
            }
            UNIT_PET_COMMAND => None,
            MACRO => return self.queue_shortcut_use(ShortcutUse::Macro(object)),
            _ => return log::debug!(target: "action_bar", "bar {bar} slot {slot}: shortcut type {kind} is not built"),
        };
        let Some(caster) = caster else { return };
        if let Err(reason) = self.cast_bar_spell(caster, (bar, slot), object, settings) {
            log::debug!(target: "action_bar", "bar {bar} slot {slot}: spell {object} refused here, reason {reason}");
            self.shake(Shaken::Bar(bar, slot));
        }
    }

    /// `FUN_14039ac90`: 0x0096 for `spell4_id` in `place`, a bar and a slot, cast by `caster`, or why it is refused here. A
    /// ground spell arms its reticle first, once the check lets it, and tells of a refusal itself; with one armed it goes to
    /// the place. Another spell leaves an armed reticle be. Refused for its range, the player may walk to the target
    /// ([`Units::start_cast_walk`]), whoever casts it.
    pub(crate) fn cast_bar_spell(
        &self,
        caster: u32,
        place: (u8, u8),
        spell4_id: u32,
        settings: ActionBarSettings,
    ) -> Result<(), u16> {
        let kind = self.get(caster).map(|u| u.kind).ok_or(NO_CASTER)?;
        self.spells.get(spell4_id).ok_or(NO_SPELL)?;
        let own = self.player() == Some(caster);
        let check = || match () {
            _ if own => self.cast_check(spell4_id, settings.queue_max_ms),
            _ if kind == KIND_PET => CastCheck::default(),
            _ => self.others_check(caster, spell4_id, settings.queue_max_ms),
        };
        let (bar, slot) = place;
        let mut at = self.ground_place().at;
        let mut place_failure = None;
        if self.on_ground(spell4_id) {
            if self.ground_reticle().is_none() {
                match check().failures.first() {
                    Some(&reason) => self.cast_refused(spell4_id, reason),
                    None => {
                        let caster = match () {
                            _ if own => BarCaster::Player,
                            _ if self.player_ridden(&[KIND_VEHICLE]) == Some(caster) => BarCaster::Vehicle,
                            _ if self.player_pets().contains(&caster) => BarCaster::Pet(caster),
                            _ => BarCaster::Other,
                        };
                        self.arm_reticle(Aimed::Bar { caster, bar, slot }, spell4_id);
                    }
                }
                return Ok(());
            }
            place_failure = self.place_failure(spell4_id, caster).filter(|_| kind != KIND_PET);
            self.cancel_reticle();
        }
        if own && self.disembark_for(spell4_id, crate::vehicle::Held::Bar { place, spell4_id }) {
            return Ok(());
        }
        let check = check();
        let target_unit_id = self.bar_target(caster, spell4_id);
        let sent = match check.failures.first() {
            _ if own => self.sent_check(spell4_id, &check),
            Some(&reason) => Err((reason, target_unit_id)),
            None => Ok(check.queued),
        };
        match sent {
            Err((TARGET_RANGE_MAX, unit)) if self.start_cast_walk(OnArrival::Bar { slot, spell4_id }, unit, spell4_id) => {
                return Ok(());
            }
            Err((reason, _)) => return Err(reason),
            Ok(_) => {}
        }
        if let Some(reason) = place_failure {
            return Err(reason);
        }
        at = self.unit_position(target_unit_id).unwrap_or(at);
        let client_cast_id = self.next_client_cast();
        self.begin_own_cast(client_cast_id, spell4_id, target_unit_id);
        let [x, y, z] = at;
        self.push_request(ClientRequest::CastIndexedAction(openstar_wire::CastIndexedAction {
            client_cast_id,
            slot_index: slot,
            bar_group: bar,
            target_unit_id,
            position: openstar_wire::Vector3 { x, y, z },
        }));
        if own && !check.queued {
            self.start_global_cooldown(self.spell(spell4_id).starts_global_cooldown_when_sent());
        }
        Ok(())
    }

    /// The cooldowns of `spell4_id` alone.
    pub(crate) fn timers_check(&self, spell4_id: u32, queue_max_ms: u32) -> CastCheck {
        let timers = self.cast_timers(spell4_id).check(queue_max_ms);
        CastCheck { failures: timers.cooldown.into_iter().collect(), queued: timers.queued }
    }

    /// The unit other than the player that casts the shortcut bar's spell a button shows.
    pub(crate) fn cast_by_other(&self, content_type: &str, content_id: i32) -> Option<u32> {
        let shortcut = self.button_bar_slot(content_type, content_id)?;
        match shortcut.kind {
            UNIT_SPELL => Some(shortcut.unit).filter(|&u| Some(u) != self.player()),
            VEHICLE_SPELL => self.player_ridden(&[KIND_VEHICLE, crate::vehicle::KIND_TAXI]),
            _ => None,
        }
    }

    /// The shortcut an ActionBarButton shows, as [`Units::shake`] names those that can.
    pub(crate) fn button_shaken(&self, content_type: &str, content_id: i32) -> Option<Shaken> {
        if let Some(id) = self.button_builtin(content_type, content_id) {
            return Some(Shaken::Builtin(id));
        }
        if let Some((bar, slot)) = crate::pet::button_bar(content_type, content_id) {
            return Some(Shaken::Bar(bar as u8, slot as u8));
        }
        owner_type(content_type)?;
        self.button_shortcut_spell(content_type, content_id, true).map(Shaken::Context)
    }

    /// The unit a bar's spell cast by `caster` names (`FUN_14055bdc0`): [`Units::cast_target`]'s, with another caster itself
    /// where the player would name themselves.
    pub(crate) fn bar_target(&self, caster: u32, spell4_id: u32) -> u32 {
        let target = self.cast_target(spell4_id);
        let itself = self.controlled_unit() == Some(target) && !matches!(self.spell(spell4_id).target_type, 1 | 3 | 5 | 8);
        if itself { caster } else { target }
    }

    /// Input action `action` ([`is_bar_action`]) went down or up at `now` (ms): a key of the pet bar (`FUN_1404da610`), or of
    /// the floating bar, the last of the bars 7 and 8 shown (`FUN_1404da4e0`).
    pub fn shortcut_bar_key(&self, action: u32, down: bool, settings: ActionBarSettings, now: u64) {
        let Some((pet, slot)) = bar_slot_of_action(action) else { return };
        self.key_held(action, down);
        if let Some(bar) = if pet { Some(PET_BAR) } else { self.floating_bar() } {
            self.bar_slot_key(bar, slot, down, settings, now);
        }
    }

    fn bar_slot_key(&self, bar: u8, slot: u8, down: bool, settings: ActionBarSettings, now: u64) {
        self.activate_bar_slot(bar, slot, u8::from(down), settings, now);
        if down {
            self.activate_bar_slot(bar, slot, 2, settings, now);
        }
    }

    /// Built-in `id`'s activate (vtable `+0x40`) with `state`, for those built:
    /// - 2 innate (`0x14077e0b0`), the recalls 18, 19, 28 and 29 and the housing recall 20 (`FUN_1405c9b90`), and
    ///   26 mount (`FUN_14077fc70`, which first binds the mount its refresh also binds) reach the ability shortcut's
    ///   activate for the spell they are bound to;
    /// - 0 the gadget and 27 the potion are shortcuts of an item, the one worn in equipped slot 11 and that of
    ///   `GameLib.SetShortcutPotion` ([`crate::item_use::run_shortcut_uses`]);
    /// - 9 loot (`FUN_14077ebf0`) vacuums the loot on state 0 (`FUN_140398400`);
    /// - 17 interact (`FUN_14077f810`) does the Interact key's press on state 0 (`FUN_1404d9450(world, 1)`);
    /// - 8 disembark (`0x14077eff0`) gets the player off what they ride on state 0 (`FUN_14039e400`);
    /// - 23 the warplot boss tokens (`FUN_14077fba0`) fires `WarPartyBattleOpen(guild)` with the player's War Party, nil
    ///   without one, whatever the state;
    /// - 30 to 35, the housing windows and the edit mode, on state 0 ([`Units::housing_command`]).
    ///
    /// The others (sprint, walk, the dashes, ...) are not built.
    fn activate_builtin(&self, id: i32, state: u8, settings: ActionBarSettings, now: u64) {
        match id {
            0 | 27 => {
                let item_id = if id == 0 { self.worn_gadget() } else { self.shortcut_potion.get() };
                if item_id != 0 {
                    self.queue_shortcut_use(ShortcutUse::Item { item_id, state, of: Shaken::Builtin(id) });
                }
            }
            2 => self.activate_innate(state, settings, now),
            18..=20 | 26 | 28 | 29 => self.activate_bound(id as usize, state, settings, now),
            9 if state == 0 => {
                self.vacuum_loot();
            }
            17 if state == 0 => self.interact(true),
            8 if state == 0 => {
                self.disembark();
            }
            23 => {
                let party = self.guilds().war_party().map(|g| g.id);
                self.fire("WarPartyBattleOpen", vec![party.map_or(EventArg::Nil, EventArg::Guild)]);
            }
            30..=35 if state == 0 => self.housing_command(id),
            8 | 9 | 17 | 30..=35 => {}
            _ => log::debug!(target: "action_bar", "built-in {id}: its activate is not built"),
        }
    }

    /// The client's cast check (`FUN_14039a040`, `FUN_1403afb10`) for the player casting `spell4_id` now, with a
    /// queue of `queue_max_ms`. The press asks it before it sends, and the shortcut's refresh (`FUN_1405c8ec0`) for
    /// the button's display.
    ///
    /// Asked are the depth of water for a mount ([`Units::mount_in_water`]), the charges, what [`Units::caster_failures`]
    /// does and the caster's prerequisite (`Spell4.prerequisiteIdCasterCast`; an Esper's innate asks for combat).
    ///
    /// The target and its range are not asked here, but before a cast is sent ([`Units::sent_check`]) and by the button's
    /// own check ([`Units::shown_failure`]). **PROVISIONAL**: a missing target is left to the server, since the client
    /// picks one (`FUN_14055bdc0`).
    pub(crate) fn cast_check(&self, spell4_id: u32, queue_max_ms: u32) -> CastCheck {
        let (Some(spell), Some(player)) = (self.spells.get(spell4_id), self.player()) else {
            return CastCheck::default();
        };
        if let Some(f) = self.mount_in_water(spell4_id) {
            return CastCheck { failures: vec![f], queued: false };
        }
        if self.out_of_charges(spell) {
            return CastCheck { failures: vec![openstar_rules::cast_rules::NO_CHARGES], queued: false };
        }
        if let Some(f) = self.faction_failure(spell4_id) {
            return CastCheck { failures: vec![f], queued: false };
        }
        let mut check = self.caster_failures(spell4_id, queue_max_ms, 0);
        check.failures.extend(self.caster_prerequisite_failure(player, self.cast_target(spell4_id), spell));
        check
    }

    /// The failures of `FUN_1403afb10` in its order: the caster's states but the conditions
    /// `ignored`, and their crowd control ([`Units::caster_failure`]), the cooldowns (`spec/rules/ability-queue.md`), the
    /// vitals the spell asks for and its costs.
    pub(crate) fn caster_failures(&self, spell4_id: u32, queue_max_ms: u32, ignored: u32) -> CastCheck {
        let (Some(spell), Some(player)) = (self.spells.get(spell4_id), self.player()) else {
            return CastCheck::default();
        };
        let timers = self.cast_timers(spell4_id).check(queue_max_ms);
        let caster = self.caster_failure(player, spell4_id, spell, ignored);
        let (requirement, cost) = (self.requirement_failure(player, spell), self.unpaid_cost(player, spell4_id));
        let weapon = self.weapon_failure(spell4_id);
        let failures = [caster, timers.cooldown, requirement, cost, weapon].into_iter().flatten().collect();
        CastCheck { failures, queued: timers.queued }
    }

    /// Whether the player cannot cast `spell4_id` now, by the [cast check](Units::cast_check). A spell the queue covers
    /// can be.
    pub(crate) fn cannot_cast(&self, spell4_id: u32, queue_max_ms: u32) -> bool {
        !self.cast_check(spell4_id, queue_max_ms).failures.is_empty()
    }

    /// The cast in progress the client goes by: the one the player's cast bar names (`player + 0x1600`), else that of
    /// the vehicle they ride (`FUN_14039df50`).
    pub(crate) fn current_cast(&self) -> Option<Ref<'_, Cast>> {
        let current = |unit: Option<u32>| self.cast(self.get(unit?)?.casting_id);
        current(self.player()).or_else(|| current(self.player_ridden(&[KIND_VEHICLE])))
    }

    /// Whether the player holds `spell4_id` down: a press-hold or charge-release spell (cast methods 2, 6 and 7) with an
    /// entry in the spell-threshold map (`world + 0x1588`, `0x1403bf980`), which 0x0816 makes and 0x0814 takes away.
    /// The global cooldown its own press began does not hold it back (`FUN_1403bfd60`, `FUN_1403bd2f0`;
    /// `spec/rules/ability-queue.md` §2.2): on the real client a held Soothe keeps its white key while the others turn
    /// red (capture of 2026-12-26).
    pub(crate) fn is_held(&self, spell4_id: u32) -> bool {
        HELD_METHODS.contains(&self.spell(spell4_id).cast_method) && self.spell_threshold(spell4_id).is_some()
    }

    /// What holds the player back from `spell4_id`: the cooldowns (`FUN_1403b14c0`). A cast in progress does not: the check
    /// looks at one only with `+0x14` of its parameters set, which no caller does (`spec/rules/ability-queue.md` §2.1).
    fn cast_timers(&self, spell4_id: u32) -> Timers {
        let Some(spell) = self.spells.get(spell4_id) else { return Timers::default() };
        let clock = self.clock();
        let mut timers = Timers::default();
        for c in self.cooldowns() {
            let left = c.remaining_ms(clock);
            match c.kind {
                0 if spell.on_global_cooldown() && !self.is_held(spell4_id) => timers.global = left,
                1 if c.cooldown_id == spell4_id => timers.spell = left,
                2 if c.cooldown_id != 0 && spell.cooldown_ids.contains(&c.cooldown_id) => {
                    timers.group = timers.group.max(left);
                }
                _ => {}
            }
        }
        timers
    }

    /// The failure for the first of `spell4_id`'s costs (`Spell4.innateCostType0/1`, `innateCost0/1`) `caster`
    /// cannot pay from their Focus and class resources (`FUN_1403b3320`, which compares whole numbers). On the real
    /// client an Esper's Mind Burst (one Psi Point) is red with none.
    ///
    /// **PROVISIONAL**: the vitals 20 to 24 (interrupt armor's, the pets') are not looked at.
    pub(crate) fn unpaid_cost(&self, caster: u32, spell4_id: u32) -> Option<u16> {
        let spell = self.spells.get(spell4_id)?;
        let player = self.get(caster)?;
        spell.innate_costs.iter().filter(|&&(_, cost)| cost != 0).find_map(|&(vital, cost)| {
            let (have, cost) = match self.vital(&player, vital) {
                Some((focus, _)) if vital == VITAL_FOCUS => {
                    let modifier = openstar_rules::combat::focus_cost_modifier(self.formulas(), &*player);
                    (focus, (modifier * cost as f32 + 0.5) as i32)
                }
                Some((have, _)) => (have, cost as i32),
                None => return self.class_cost_failure(&player, vital, cost as f32),
            };
            ((have as i32) < cost).then(|| vital_failure(vital))
        })
    }

    /// `FUN_1405e7980`: whether the player cannot pay `cost` of a vital that only their class knows, by `Class.tbl`'s columns
    /// `vitalEnumResource00..07`: a Medic's Core (18) is their resource 1, and 2 to 5. It is enough that one resource of that
    /// vital pays; else the failure is the last one's. A vital the class does not have refuses nothing.
    fn class_cost_failure(&self, player: &crate::unit::UnitState, vital: u32, cost: f32) -> Option<u16> {
        const REASONS: [u16; crate::unit_lib::CLASS_RESOURCES] = [50, 51, 52, 53, 54, 55, 56, 177];
        let columns = self.class_resources.get(&player.class_id)?;
        let mut last = None;
        for (i, _) in columns.iter().enumerate().filter(|(_, &v)| v == vital) {
            if player.resources[i] >= cost {
                return None;
            }
            last = Some(REASONS[i]);
        }
        last
    }

    /// Asks the [cast check](Units::cast_check) whether a request for `spell4_id` goes out, which it does for a free
    /// spell and for a queued one alike: `Some` of whether it is queued. A refusal raises `SpellCastFailed`
    /// (`FUN_1403a12a0`) with the first failure, which is where the client's check stops when it casts.
    ///
    /// The 0x04DB press asks [`Units::press_failure`] instead.
    pub(crate) fn may_cast(&self, spell4_id: u32, settings: ActionBarSettings) -> Option<bool> {
        let check = self.cast_check(spell4_id, settings.queue_max_ms);
        let Some(&reason) = check.failures.first() else {
            if check.queued {
                log::debug!(target: "action_bar", "spell {spell4_id}: asked for early, for the server to queue");
            }
            return Some(check.queued);
        };
        log::debug!(target: "action_bar", "spell {spell4_id}: refused here, reason {reason}");
        self.cast_refused(spell4_id, reason);
        None
    }

    /// The dismount key (input action 37) went down or up: the built-in 8's activate, which acts on the release.
    pub fn dismount_key(&self, down: bool) {
        if !down {
            self.disembark();
        }
    }

    /// The mount key (input action 197, `FUN_14077fc70`), went down or up at `now` (ms).
    pub fn mount_key(&self, down: bool, settings: ActionBarSettings, now: u64) {
        self.activate_builtin(crate::gc_bar::MOUNT as i32, u8::from(down), settings, now);
    }

    /// The gadget's key ([`GADGET_ACTION`], `FUN_1404da3e0`) or the potion's ([`POTION_ACTION`]) went down or up. Their
    /// shortcuts do nothing on the press's own state, 2.
    pub fn item_key(&self, action: u32, down: bool, settings: ActionBarSettings, now: u64) {
        let id = if action == GADGET_ACTION { crate::gc_bar::GADGET } else { crate::gc_bar::POTION };
        self.key_held(action, down);
        self.activate_builtin(id as i32, u8::from(down), settings, now);
    }

    /// 0x04DB or 0x009A for the ability at `index` once the player is off what they rode (`0x14039eaf0`, kinds 4 and 10).
    pub(crate) fn ability_again(&self, index: u16, press: bool) {
        let target_unit_id = self.current_target();
        if press {
            let button = AbilityButton { ability_index: index, target_unit_id, pressed: true };
            self.push_request(ClientRequest::AbilityButton(button));
        } else if let Some(spell4_id) = self.ability(index).and_then(|a| a.spell4_id) {
            let settings = self.action_bar.borrow().settings;
            self.cast_ability(index, spell4_id, settings);
        }
    }

    /// `FUN_1403a12a0` for a cast refused here: `SpellCastFailed`.
    pub(crate) fn cast_refused(&self, spell4_id: u32, reason: u16) {
        let refused = CombatEvent::CastRefused { client_cast_id: 0, spell4_id, reason };
        self.queue_for(std::slice::from_ref(&refused));
        self.events.borrow_mut().push(refused);
    }

    fn key_held(&self, action: u32, down: bool) {
        let keys = &mut self.action_bar.borrow_mut().keys;
        keys.retain(|&k| k != action);
        if down {
            keys.push(action);
        }
    }

    /// Whether the key of an ActionBarButton is held down, for the pressed art (`FUN_1406c7400`, which asks the input
    /// manager). **PROVISIONAL**: only the keys of the action bar's slots, the shortcut bars and the innate are known.
    pub(crate) fn button_key_held(&self, content_type: &str, content_id: i32) -> bool {
        button_action(content_type, content_id).is_some_and(|a| self.action_bar.borrow().keys.contains(&a))
    }

    /// `FUN_1404da740`: action bar slot `slot`'s key went down or up at `now` (ms).
    pub fn action_bar_key(&self, slot: u8, down: bool, settings: ActionBarSettings, now: u64) {
        self.key_held(FIRST_SLOT_ACTION + u32::from(slot), down);
        if self.shortcut_bar_shown(VEHICLE_BAR.into()) {
            if slot < BAR_SLOTS {
                self.bar_slot_key(VEHICLE_BAR, slot, down, settings, now);
            }
            return;
        }
        self.activate_slot(slot, u8::from(down), settings, now);
        if down {
            // FUN_1404da870, at once or from the timer (taken as at once).
            self.activate_slot(slot, 2, settings, now);
        }
    }

    /// How far (m) the ability in action bar slot `slot` reaches, if it is one to take an enemy for: it does not help, the
    /// player has no target, and `spell.disableAutoTargeting` is off. 0 for one without a range.
    ///
    /// **DELIBERATE DEVIATION**: the controller's, which targets before it casts (`docs/CONTROLLER.md`).
    pub fn slot_wants_enemy(&self, slot: u8) -> Option<f32> {
        if self.auto_targeting_off.get() || self.player_target() != 0 || self.shortcut_bar_shown(VEHICLE_BAR.into()) {
            return None;
        }
        let (_, spell4_id) = self.ability_by_base(crate::action_set::slot_base_id(self, self.spec(), slot)?)?;
        let spell = self.spells.get(spell4_id)?;
        let helps = spell.beneficial || self.spells.cast_rules.get(spell4_id).falls_back_to_caster();
        (!helps && spell.target_type != TARGET_TYPE_RETICLE).then_some(spell.max_range)
    }

    /// `FUN_1404da2e0`: the innate key (input action 123) went down or up at `now` (ms).
    pub fn innate_key(&self, down: bool, settings: ActionBarSettings, now: u64) {
        self.key_held(INNATE_ACTION, down);
        self.activate_innate(u8::from(down), settings, now);
        if down {
            // At once or from the timer at `world + 0x14f0` (taken as at once).
            self.activate_innate(2, settings, now);
        }
    }

    /// The debounce timers that fired by `now` (`FUN_1403a1840`): their records go, and a press held back is
    /// pressed again with hold-to-continue on.
    pub fn action_bar_tick(&self, settings: ActionBarSettings, now: u64) {
        self.set_action_bar_time(now);
        self.action_bar.borrow_mut().settings = settings;
        let fired: Vec<(u32, u8)> = {
            let mut a = self.action_bar.borrow_mut();
            let fired: Vec<(u32, u8)> =
                a.debounce.iter().filter(|(_, &(_, at))| at <= now).map(|(&id, &(state, _))| (id, state)).collect();
            for (id, _) in &fired {
                a.debounce.remove(id);
            }
            fired
        };
        for (base_id, state) in fired {
            if state == 2 && settings.hold_to_continue {
                self.press_ability(base_id, settings, now);
            }
        }
    }

    /// `FUN_1405c9900`: the shortcut in `slot` of the current action set activated with `state`.
    fn activate_slot(&self, slot: u8, state: u8, settings: ActionBarSettings, now: u64) {
        if let Some(id) = self.action_set_builtin(self.spec(), slot) {
            if self.builtin_fits(slot, id) {
                self.activate_builtin(id, state, settings, now);
            }
            return;
        }
        let Some(base_id) = crate::action_set::slot_base_id(self, self.spec(), slot) else {
            log::debug!(target: "action_bar", "slot {slot}: no shortcut in action set {} ({:?})", self.spec(),
                self.action_set_slot(self.spec(), slot));
            return;
        };
        self.activate_shortcut(Shortcut::Slot(slot), base_id, state, settings, now);
    }

    /// The innate built-in activated with `state` (vtable `+0x40`, `0x14077e0b0`, which reaches `FUN_1405c9900`).
    fn activate_innate(&self, state: u8, settings: ActionBarSettings, now: u64) {
        // The built-in's refresh binds the spell; the client runs it each frame for the button that shows it.
        self.refresh_innate_shortcut();
        self.activate_bound(crate::gc_bar::INNATE, state, settings, now);
    }

    /// The ability shortcut's activate on built-in `id`, for the `Spell4Base` of the spell bound to it.
    fn activate_bound(&self, id: usize, state: u8, settings: ActionBarSettings, now: u64) {
        let spell4_id = self.gc_bar_spell(id);
        let Some(base_id) = self.spells.get(spell4_id).map(|s| s.base_id).filter(|&id| id != 0) else {
            log::debug!(target: "action_bar", "built-in {id}: no spell bound ({spell4_id})");
            return;
        };
        self.activate_shortcut(Shortcut::Builtin(id), base_id, state, settings, now);
    }

    /// `FUN_1405c9900`: `shortcut`, whose ability is `base_id`, activated with `state`.
    fn activate_shortcut(&self, shortcut: Shortcut, base_id: u32, state: u8, settings: ActionBarSettings, now: u64) {
        let Some((index, spell4_id)) = self.ability_by_base(base_id) else {
            log::debug!(target: "action_bar", "{shortcut:?}: Spell4Base {base_id} is not in the ability list");
            return;
        };
        let Some(spell) = self.spells.get(spell4_id) else { return };
        log::debug!(target: "action_bar", "{shortcut:?} state {state}: Spell4Base {base_id}, ability {index}");
        let tagged = spell.tags.iter().any(|t| CAST_NOW_TAGS.contains(t));
        let last = self.action_bar.borrow().states.get(&shortcut).copied().unwrap_or(0);
        match state {
            // The 0x04DB press goes out while a timer or a cost refuses: the server refuses it or holds it
            // (`spec/rules/ability-queue.md` §3). The key is red meanwhile.
            2 => match self.press_failure(spell4_id) {
                None => self.press_ability(base_id, settings, now),
                Some(reason) => {
                    log::debug!(target: "action_bar", "spell {spell4_id}: press refused here, reason {reason}");
                    self.cast_refused(spell4_id, reason);
                }
            },
            3 if !HELD_METHODS.contains(&spell.cast_method) => {
                if !tagged && settings.hold_to_continue {
                    self.release_ability(base_id, now);
                }
            }
            0 | 3 => {
                if !tagged && settings.hold_to_continue && last == 2 {
                    self.release_ability(base_id, now);
                } else if self.debounce(base_id, true, now) {
                    self.cast_ability(index, spell4_id, settings);
                }
            }
            _ => {}
        }
        self.action_bar.borrow_mut().states.insert(shortcut, state);
    }

    /// `FUN_1403bd3d0`: the ability with `base_id` pressed.
    fn press_ability(&self, base_id: u32, settings: ActionBarSettings, now: u64) {
        let Some((index, spell4_id)) = self.ability_by_base(base_id) else { return };
        let Some(spell) = self.spells.get(spell4_id) else { return };
        if !self.debounce(base_id, false, now) {
            return;
        }
        let tagged = spell.tags.iter().any(|t| CAST_NOW_TAGS.contains(t));
        if !settings.hold_to_continue || tagged {
            // FUN_1403bdb90 for press-hold and charge-release spells: not built (see the module notes).
            return;
        }
        if spell.target_type == TARGET_TYPE_RETICLE {
            // FUN_1403bd6d0, with a debounce of its own.
            if self.debounce(base_id, true, now) {
                self.cast_ability(index, spell4_id, settings);
            }
            return;
        }
        if self.action_bar.borrow().held.contains(&base_id) {
            return;
        }
        if self.disembark_for(spell4_id, crate::vehicle::Held::Press(index)) {
            return;
        }
        self.push_request(ClientRequest::AbilityButton(AbilityButton {
            ability_index: index,
            target_unit_id: self.cast_target(spell4_id),
            pressed: true,
        }));
        self.action_bar.borrow_mut().held.push(base_id);
    }

    /// `FUN_1403bd8b0`: the ability with `base_id` released.
    fn release_ability(&self, base_id: u32, now: u64) {
        let Some((index, spell4_id)) = self.ability_by_base(base_id) else { return };
        if !self.debounce(base_id, true, now) {
            return;
        }
        self.push_request(ClientRequest::AbilityButton(AbilityButton {
            ability_index: index,
            target_unit_id: self.cast_target(spell4_id),
            pressed: false,
        }));
        self.action_bar.borrow_mut().held.retain(|&id| id != base_id);
        self.cancel_reticle();
    }

    /// `FUN_1403bd6d0`: a 0x009A CastAbilitySlot for the ability at `index`, which casts `spell4_id`, when the cast
    /// check lets it out (`FUN_14039a040`). A cast that is not queued starts the global cooldown at once
    /// (`FUN_1403988d0`); a queued one, and a 0x04DB press, when the server starts it ([`Units::own_cast_started`]).
    ///
    /// A ground-reticle spell only arms its reticle when none is armed, whatever its cooldown and costs. With one armed, be
    /// it another ability's, any cast cancels it, and a ground-reticle spell goes to its place with 0x009B.
    pub(crate) fn cast_ability(&self, index: u16, spell4_id: u32, settings: ActionBarSettings) {
        if self.mount_again(index, spell4_id) {
            return;
        }
        let on_ground = self.spells.get(spell4_id).filter(|s| s.target_type == TARGET_TYPE_RETICLE);
        if let (Some(spell), None) = (on_ground, self.ground_reticle()) {
            let failure = self
                .mount_in_water(spell4_id)
                .or_else(|| self.out_of_charges(spell).then_some(openstar_rules::cast_rules::NO_CHARGES));
            return match failure {
                Some(reason) => self.cast_refused(spell4_id, reason),
                None => self.arm_reticle(Aimed::Ability(index), spell4_id),
            };
        }
        let (place, place_failure) = (self.ground_place(), self.place_failure(spell4_id, self.player().unwrap_or(0)));
        self.cancel_reticle();
        if self.disembark_for(spell4_id, crate::vehicle::Held::Cast(index)) {
            // It waits, still following the mouse, until the player is off.
            if on_ground.is_some() {
                self.arm_reticle(Aimed::Ability(index), spell4_id);
                self.set_ground_place(Some(place));
            }
            return;
        }
        let check = self.cast_check(spell4_id, settings.queue_max_ms);
        let queued = match self.sent_check(spell4_id, &check) {
            Ok(queued) => queued,
            // PROVISIONAL: the client does not walk while `FUN_1405a4ce0` gives something for the ability, which is not read.
            Err((TARGET_RANGE_MAX, unit)) if self.start_cast_walk(OnArrival::Ability(index), unit, spell4_id) => return,
            Err((reason, _)) => {
                log::debug!(target: "action_bar", "spell {spell4_id}: refused here, reason {reason}");
                return self.cast_refused(spell4_id, reason);
            }
        };
        if let Some(reason) = place_failure.filter(|_| on_ground.is_some()) {
            return self.cast_refused(spell4_id, reason);
        }
        if let Some(m) = self.request_cast(index, self.cast_target(spell4_id)) {
            self.push_request(if on_ground.is_some() {
                let [x, y, z] = place.at;
                log::debug!(target: "action_bar", "spell {spell4_id}: cast at ({x:.1}, {y:.1}, {z:.1})");
                ClientRequest::CastAbilitySlotAtPosition(openstar_wire::CastAbilitySlotAtPosition {
                    client_cast_id: m.client_cast_id,
                    slot: m.slot,
                    position: openstar_wire::Vector3 { x, y, z },
                })
            } else {
                ClientRequest::CastAbilitySlot(m)
            });
            if !queued {
                self.start_global_cooldown(self.spell(spell4_id).starts_global_cooldown_when_sent());
            }
        }
    }

    /// The Soldier's path action (`FUN_14039b930(world, 1)`): the spells the path missions offer (0x0176 of owner type 0).
    pub(crate) fn cast_mission_spells(&self) {
        self.cast_context_spells(0x01);
    }

    /// The objective ability key (input action 48 CastObjectiveAbility, `T`; `FUN_1404d7a10` case 0x30 calls
    /// `FUN_14039b930(world, 0x1e)`): the spells quests, quest objectives, public event objectives and challenges offer.
    /// The listener calls it as the key comes up, or at once for a binding without a release.
    pub fn objective_key(&self) {
        self.cast_context_spells(0x1e);
    }

    /// `FUN_14039b930(world, mask)`: casts the first it can of the spells the context shortcuts (0x0176) of the owner
    /// types in `mask` offer. Those whose `targetType` is neither 0 nor 4 (`0x14039ba2a`) go first, in the order of the shortcuts, then
    /// the others, with those of a quest in the log that is not tracked last ([`Units::context_owner_untracked`]).
    /// With nothing cast `SpellCastFailed` tells why: when there is one shortcut in all, of whatever owner, the reason it
    /// was refused for (nothing if it is not one of the mask's), else `SpellGlobalCooldown` without a spell, also when
    /// none is offered.
    fn cast_context_spells(&self, mask: u32) {
        /// `SpellGlobalCooldown`, which `FUN_14039b930` tells of whenever there is not just one shortcut.
        const GLOBAL_COOLDOWN: u16 = 0xe;
        if self.player().is_none() {
            return;
        }
        let shortcuts = self.context_spells();
        let offered: Vec<_> = shortcuts
            .iter()
            .filter(|s| mask >> (u32::from(s.owner_type) & 0x1f) & 1 != 0 && self.spells.get(s.spell).is_some())
            .collect();
        let (aimed, plain): (Vec<_>, Vec<_>) = offered.into_iter().partition(|s| self.spell(s.spell).target_type & !4 != 0);
        let (last, first): (Vec<_>, Vec<_>) = plain.into_iter().partition(|s| self.context_owner_untracked(s));
        let mut refused = None;
        for spell4_id in aimed.into_iter().chain(first).chain(last).map(|s| s.spell) {
            match self.cast_context_spell(spell4_id) {
                Ok(()) => return,
                Err(reason) => refused = Some((spell4_id, reason)),
            }
        }
        match (shortcuts.len(), refused) {
            (1, None) => {}
            (1, Some((spell4_id, reason))) => self.cast_refused(spell4_id, reason),
            _ => self.cast_failed(0, GLOBAL_COOLDOWN),
        }
    }

    /// `FUN_14039b340`: 0x009D for the spell of a context shortcut (0x0176), or why it is refused here. The player gets off
    /// what they ride first if the spell asks for that. A ground spell (`targetType` 4) arms its reticle first, and with one
    /// armed goes to the place. Refused for its range, the player may walk into it ([`Units::start_cast_walk`]).
    pub(crate) fn cast_context_spell(&self, spell4_id: u32) -> Result<(), u16> {
        /// `UnableToCreateSpell`.
        const NOT_OFFERED: u16 = 1;
        if !self.context_spells().iter().any(|s| s.spell == spell4_id) {
            return Err(NOT_OFFERED);
        }
        let base_id = self.spells.get(spell4_id).ok_or(NO_SPELL)?.base_id;
        let now = self.action_bar.borrow().now;
        if !self.debounce(base_id, true, now) {
            return Err(TOO_SOON);
        }
        let queue_max_ms = self.action_bar.borrow().settings.queue_max_ms;
        let (place, mut place_failure) = (self.ground_place().at, None);
        if self.on_ground(spell4_id) {
            if self.ground_reticle().is_none() {
                return match self.cast_check(spell4_id, queue_max_ms).failures.first() {
                    Some(&reason) => Err(reason),
                    None => {
                        self.arm_reticle(Aimed::Context, spell4_id);
                        Ok(())
                    }
                };
            }
            place_failure = self.place_failure(spell4_id, self.player().unwrap_or(0));
            self.cancel_reticle();
        }
        if self.disembark_for(spell4_id, crate::vehicle::Held::Spell(spell4_id)) {
            return Ok(());
        }
        let check = self.cast_check(spell4_id, queue_max_ms);
        match self.sent_check(spell4_id, &check) {
            Err((TARGET_RANGE_MAX, unit)) if self.start_cast_walk(OnArrival::Context(spell4_id), unit, spell4_id) => {
                return Ok(());
            }
            Err((reason, _)) => return Err(reason),
            Ok(_) => {}
        }
        if let Some(reason) = place_failure {
            return Err(reason);
        }
        let target_unit_id = self.cast_target(spell4_id);
        let [x, y, z] = self.unit_position(target_unit_id).unwrap_or(place);
        let client_cast_id = self.next_client_cast();
        self.begin_own_cast(client_cast_id, spell4_id, target_unit_id);
        let position = openstar_wire::Vector3 { x, y, z };
        let request = openstar_wire::CastSpell { client_cast_id, spell_id: spell4_id, target_unit_id, position };
        self.push_request(ClientRequest::CastSpell(request));
        if !check.queued {
            self.start_global_cooldown(self.spell(spell4_id).starts_global_cooldown_when_sent());
        }
        Ok(())
    }

    /// `FUN_1403a1630`: whether a press (or a `release`) of the ability with `base_id` goes through now.
    fn debounce(&self, base_id: u32, release: bool, now: u64) -> bool {
        let ms = self.formulas().int(DEBOUNCE_FORMULA, 0, DEBOUNCE_DEFAULT_MS);
        let mut a = self.action_bar.borrow_mut();
        let Some((state, _)) = a.debounce.get_mut(&base_id) else {
            a.debounce.insert(base_id, (u8::from(release), now + u64::from(ms)));
            return true;
        };
        match (release, *state) {
            (false, 1) => {
                *state = 2;
                false
            }
            (false, 0 | 2) => false,
            (true, 0) => {
                *state = 1;
                true
            }
            (true, 2) => {
                *state = 1;
                false
            }
            (true, 1) => false,
            _ => true,
        }
    }

    /// The ability list's entry with `base_id`: its index and the spell it casts now (`FUN_1405a4b80` with 1), its pet's
    /// ability while the pet it summoned lives ([`Units::pet_switched`]).
    pub(crate) fn ability_by_base(&self, base_id: u32) -> Option<(u16, u32)> {
        let (index, spell4_id) = self.ability_at_tier(base_id)?;
        Some((index, self.pet_switched(spell4_id)))
    }

    /// The ability list's entry with `base_id`: its index and its own spell at its tier (`FUN_1405a4b80` with 0).
    pub(crate) fn ability_at_tier(&self, base_id: u32) -> Option<(u16, u32)> {
        let a = self.abilities().into_iter().find(|a| a.spell4_base_id == base_id)?;
        Some((a.index, a.spell4_id?))
    }

    /// `FUN_1406c5440` then the shortcut's spell (vtable `+0x80`, `FUN_1405c8450`): the `Spell4` id of the shortcut
    /// an ActionBarButton with `content_type` and `content_id` shows, if it has one.
    ///
    /// - `LASBar` shows slot `content_id % 12` and `ABar` slot `content_id` of the current spec's action set, as
    ///   `FUN_1403c1ea0` filters it ([`crate::action_set::slot_base_id`]).
    /// - An ability shortcut (types 4 and 13) casts its ability's spell (`FUN_1403c1780` then `FUN_1405a4b80`), and
    ///   has none while the ability list lacks it; a spell shortcut (type 6) casts its `Spell4` id.
    ///
    /// With `switched` it is the pet's ability while the pet the ability summoned lives (`FUN_1405a4b80`'s second argument:
    /// 1 from the refresh, 0 from `GetContent`).
    ///
    /// - `SBar` and `RMSBar` show a spell in slot `content_id % 12` of shortcut bar `content_id / 12`, and the `TS*Bar`s the spell
    ///   the thing `content_id` offers (0x0176, [`owner_type`]).
    ///
    /// **PROVISIONAL**: the other content types (`QBar`, `BTBar`) and the player's override spells (`world + 0x6d90`, `FUN_1405a5b90`) are not modelled.
    pub(crate) fn button_shortcut_spell(&self, content_type: &str, content_id: i32, switched: bool) -> Option<u32> {
        self.player()?;
        if let Some(shortcut) = self.button_bar_slot(content_type, content_id) {
            return shortcut.spell().filter(|&id| self.spells.get(id).is_some());
        }
        if let Some(owner) = owner_type(content_type) {
            return Some(self.context_spell(owner, content_id as u32)).filter(|&id| self.spells.get(id).is_some());
        }
        let slot = button_slot(content_type, content_id)?;
        let spec = self.current_spec();
        let base_id = crate::action_set::slot_base_id(self, spec, slot)?;
        match self.action_set_slot(spec, slot)? {
            (4 | 13, _) if switched => self.ability_by_base(base_id).map(|(_, spell4_id)| spell4_id),
            (4 | 13, _) => self.ability_at_tier(base_id).map(|(_, spell4_id)| spell4_id),
            (6, spell4_id) => Some(spell4_id),
            _ => None,
        }
    }

    /// The shortcut an ActionBarButton with `content_type` and `content_id` shows (`FUN_1406c5440`): its spell and
    /// the icon its refresh leaves (display `+0x08`), `None` without one.
    ///
    /// - `LASBar` and `ABar`: [`Units::button_shortcut_spell`] and that spell's `Spell4Base.icon` (`FUN_1405c8600`).
    /// - `GCBar` shows the world's built-in shortcut `content_id` (`DAT_140c89d80[id]`, ids below 36), as its last
    ///   refresh left it ([`Units::gc_bar`]); so does a button of another type whose shortcut is one of them.
    /// - A pet command in a shortcut bar has an icon of its own and no spell, and so has a macro, its sprite. An item has
    ///   its icon and what it shows ([`crate::gc_bar::refresh_bar_item`]).
    pub(crate) fn button_shortcut(&self, content_type: &str, content_id: i32) -> Option<crate::gc_bar::Builtin> {
        if let Some(id) = self.button_builtin(content_type, content_id) {
            return self.gc_bar(id);
        }
        if let Some(slot) = self.button_bar_slot(content_type, content_id) {
            let plain = |icon: String| Some(crate::gc_bar::Builtin { spell4_id: None, icon, item: None });
            match slot.kind {
                ITEM => return self.bar_items.borrow().get(&slot.object).cloned(),
                MACRO => return self.macro_by_id(slot.object).and_then(|m| plain(m.sprite)),
                _ => {}
            }
            if let Some(icon) = slot.command_icon() {
                return plain(icon.to_owned());
            }
        }
        let spell4_id = self.button_shortcut_spell(content_type, content_id, true)?;
        Some(crate::gc_bar::Builtin { spell4_id: Some(spell4_id), icon: self.spells.icon(spell4_id).to_owned(), item: None })
    }

    /// The controlled unit's target, 0 for none.
    /// The unit a cast of `spell4_id` from the bar names (`FUN_14055bdc0`): by the spell's target type
    /// (`0x14055bed3`) the target for 1, 3, 5 and 8, none for a ground reticle's 4, else the caster itself, whatever
    /// it has targeted. The real client named the player's own unit with every button of an Esper's (149 of them,
    /// recorded 2026-12-24); with another's a server refuses what is cast round the caster. A helpful spell that may go on
    /// its caster does so unless the target is friendly: Bolster is lit without a target (capture of 2026-12-26).
    ///
    /// **PROVISIONAL**, not done: for the first group with no target a 0x009A cast (not a check) takes the enemy nearest
    /// ahead within `GameFormula` 325's 5 m; and a friend outside the spell's target group is not passed over.
    pub(crate) fn cast_target(&self, spell4_id: u32) -> u32 {
        /// `Spell4Base.castMethod` of the casts that name no unit.
        const NAMES_NONE: u32 = 3;
        let spell = self.spell(spell4_id);
        if self.spells.cast_rules.get(spell4_id).falls_back_to_caster() {
            let caster = self.controlled_unit().unwrap_or(0);
            let target = self.current_target();
            let friend = self.get(target).is_some() && self.disposition(caster, target) == FRIENDLY;
            return if friend { target } else { caster };
        }
        match spell.target_type {
            _ if spell.cast_method == NAMES_NONE => 0,
            1 | 3 | 5 | 8 => self.current_target(),
            0 | 2 | 6 | 7 => self.controlled_unit().unwrap_or(0),
            _ => 0,
        }
    }

    pub(crate) fn current_target(&self) -> u32 {
        self.controlled_unit().and_then(|c| self.get(c).map(|u| u.target)).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use openstar_wire::{AnyMessage, RegisterWorldUnit};

    use super::*;

    #[test]
    fn buttons_take_their_slots_action() {
        assert_eq!(button_action("LASBar", 0), Some(49));
        assert_eq!(button_action("LASBar", 13), Some(50), "wraps at 12");
        assert_eq!(button_action("ABar", 12), Some(61), "ActionBar1_Slot1");
        assert_eq!(button_action("RMSBar", 13), Some(50));
        assert_eq!(button_action("GCBar", 0), None, "the gadget's shows none");
        assert_eq!(button_action("GCBar", 2), Some(123), "CastInnateAbility");
        assert_eq!(button_action("GCBar", 5), Some(33), "SprintModifier");
        assert_eq!(button_action("GCBar", 26), Some(197), "Mount");
        assert_eq!(button_action("GCBar", 27), Some(198), "UsePotion");
        assert_eq!(button_action("GCBar", 18), None);
        assert_eq!(button_action("TSQBar", 3), Some(48), "CastObjectiveAbility");
        assert_eq!(button_action("TSMBar", 3), Some(35), "PathAction");
        // SBar: the pet bar at 12, the floating bar at 84, whose seventh slot's action is apart; no other set.
        let sbar = [(0, None), (12, Some(190)), (23, Some(201)), (24, None), (84, Some(134)), (89, Some(139)), (90, Some(218)),
            (91, None)];
        for (id, want) in sbar {
            assert_eq!(button_action("SBar", id), want, "SBar {id}");
        }
        assert_eq!(button_action("", 0), None);
    }

    #[test]
    fn the_loot_prompts_button_vacuums_on_a_release_inside() {
        let units = Units::new(openstar_rules::Formulas::from_rows([]));
        units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: 1, ..Default::default() }));
        units.set_player(Some(1));
        // A unit registered with no health is dead, and the vacuum is a living player's.
        units.update(1, |u| u.dead = false);
        units.can_vacuum.set(true);
        let settings = ActionBarSettings::default();
        let vacuums = |signal| {
            units.action_bar_mouse("GCBar", 9, signal, settings);
            units.drain_requests().iter().filter(|r| matches!(r, ClientRequest::LootVacuum(_))).count()
        };
        assert_eq!(vacuums(ShortcutSignal::Pressed), 0);
        assert_eq!(vacuums(ShortcutSignal::Held), 0);
        assert_eq!(vacuums(ShortcutSignal::ReleasedOutside), 0);
        assert_eq!(vacuums(ShortcutSignal::ReleasedInside), 1);
    }

    #[test]
    fn slots_follow_the_action_ids() {
        assert_eq!(slot_of_action(48), None);
        assert_eq!(slot_of_action(49), Some(0));
        assert_eq!(slot_of_action(96), Some(47));
        assert_eq!(slot_of_action(97), None);
        assert_eq!(slot_of_action(57), None, "the gadget's");
    }
}
