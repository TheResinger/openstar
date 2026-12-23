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
//!   No timer is started. A built-in's activate is its own ([`Units::activate_builtin`]).
//! - **Activate** (`FUN_1405c9900(shortcut, state)`, the ability shortcut's): finds the ability with the shortcut's
//!   `Spell4Base` id in the ability list and its spell at the current tier, then by `state`:
//!   - 2, the press: [press](Units::press_ability) (`FUN_1403bd3d0`) after the cast check `FUN_14039a040`;
//!   - 0, the release: with `spell.holdToContinueCasting` on, a spell with none of the tags 3, 4, 5, 10
//!     (`FUN_1403d8c10`) and the shortcut last at 2, [release](Units::release_ability) (`FUN_1403bd8b0`); otherwise
//!     a 0x009A CastAbilitySlot (`FUN_1403bd6d0`);
//!   - 1 and 3 (the mouse's up): only remembered, as the shortcut's last state (`+0x110`).
//! - **Press** (`FUN_1403bd3d0`): passes the ability's debounce, then with hold-to-continue on and no such tag: a
//!   ground-reticle spell (`Spell4TargetMechanics.targetType` 4) casts with 0x009A; an ability already held
//!   (`world + 0x6368`) is not sent again; otherwise 0x04DB AbilityButton `pressed = 1` on the target, and the ability
//!   is held.
//! - **Release** (`FUN_1403bd8b0`): passes the debounce, sends 0x04DB `pressed = 0` and lets the ability go.
//! - **Debounce** (`FUN_1403a1630(base_id, release)`, records at `world + 0x6d28`): the first press or release of an
//!   ability passes and starts a timer of `GameFormula` 1138's `dataint0` ms (150 without the row). Until it fires, a
//!   press after a release is held back (state 2) and a release after a press passes once. When it fires
//!   (`FUN_1403a1840`) the record goes, and a held-back press is pressed again with hold-to-continue on.
//!
//! **PROVISIONAL**:
//! - The world's other slot source (`world + 0x1498` zero: the `+0x10e8` shortcuts, slots 0..=11) is not modelled;
//!   every slot comes from the action set.
//! - The cast check `FUN_14039a040` is taken to pass; its failures (`FUN_1403a12a0`'s error) are not raised.
//! - With hold-to-continue off, the press's timer (`DAT_140c65904`) is taken as immediate.
//! - The press-hold and charge-release path (cast methods 2 and 7 with hold-to-continue off or a tagged spell:
//!   `FUN_1403bdb90`, behind `spell.useButtonDownForAbilities`) and the stand-up queue (`controlled + 0x1cc`) are not
//!   built: such a press sends nothing.
//! - The innate key first runs `FUN_1403bdac0(world)`, which empties a list at `world + 0x6358` and may stop a
//!   timer (`+0x1628`). What they hold is not read; neither is modelled.
//! - The target is the controlled unit's target; the client's `FUN_14055bdc0` (which may pick one for the spell) is
//!   not traced.

use std::collections::HashMap;

use mlua::Lua;
use openstar_ui::ShortcutSignal;
use openstar_wire::AbilityButton;

use crate::unit::{ClientRequest, Units};

/// `InputAction.tbl` 49..=96: the action bar slots 0..=47.
pub const FIRST_SLOT_ACTION: u32 = 49;
/// `InputAction.tbl` 33, SprintModifier, and 123, CastInnateAbility ([`Units::innate_key`]).
const SPRINT_ACTION: u32 = 33;
pub const INNATE_ACTION: u32 = 123;
/// `InputAction.tbl` 197, Mount, and 198, UsePotion.
const MOUNT_ACTION: u32 = 197;
const POTION_ACTION: u32 = 198;
/// `InputAction.tbl` 48, CastObjectiveAbility, and 35, PathAction.
const OBJECTIVE_ACTION: u32 = 48;
const PATH_ACTION: u32 = 35;
/// `InputAction.tbl` 134..=139, FloatingActionBar_Slot1..6, and 218, its Slot7.
const FLOATING_BAR_ACTION: u32 = 134;
const FLOATING_BAR_SLOT_7_ACTION: u32 = 218;
/// `InputAction.tbl` 190, PrimaryPetActionBar_Slot1.
const PET_BAR_ACTION: u32 = 190;
/// `Vital.tbl` 15, Focus.
const VITAL_FOCUS: u32 = 15;
/// Slots per action set.
const SLOTS: u32 = 48;
/// `GameFormula.tbl` row whose `dataint0` is the debounce in ms (`FUN_140200220(0x472)`).
const DEBOUNCE_FORMULA: u32 = 1138;
/// The debounce without the row.
const DEBOUNCE_DEFAULT_MS: u32 = 150;
/// `Spell4TargetMechanics.targetType` of a ground-reticle spell.
const TARGET_TYPE_RETICLE: u32 = 4;
/// The spell tags `FUN_1403d8c10` looks for.
const CAST_NOW_TAGS: [u32; 4] = [3, 4, 5, 10];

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
}

/// The settings the action bar reads.
#[derive(Debug, Clone, Copy)]
pub struct ActionBarSettings {
    /// `spell.holdToContinueCasting` (`DAT_140c45e50`).
    pub hold_to_continue: bool,
}

impl Default for ActionBarSettings {
    fn default() -> Self {
        ActionBarSettings { hold_to_continue: true }
    }
}

impl ActionBarSettings {
    pub fn read(cvars: &crate::ConsoleVariables) -> ActionBarSettings {
        let hold = !matches!(cvars.borrow().value("spell.holdToContinueCasting"), Some(crate::CVar::Bool(false)));
        ActionBarSettings { hold_to_continue: hold }
    }
}

/// The action bar slot an input action presses, if it is one.
pub fn slot_of_action(action: u32) -> Option<u8> {
    action.checked_sub(FIRST_SLOT_ACTION).filter(|&s| s < SLOTS).map(|s| s as u8)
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

/// Activates the shortcuts of the ActionBarButtons the mouse pressed or let go since the last call, before the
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
fn button_slot(content_type: &str, content_id: i32) -> Option<u8> {
    let id = content_id as u32;
    let slot = match content_type {
        "LASBar" => id % 12,
        "ABar" => id,
        _ => return None,
    };
    u8::try_from(slot).ok().filter(|&s| u32::from(s) < SLOTS)
}

impl Units {
    /// The time the action bar's mouse signals act at, `now` ms on the clock the keys and
    /// [`Units::action_bar_tick`] are given.
    pub fn set_action_bar_time(&self, now: u64) {
        self.action_bar.borrow_mut().now = now;
    }

    /// `FUN_1406c5860`: a mouse `signal` on an ActionBarButton with `content_type` and `content_id`. Nothing happens
    /// without a shortcut in the button, or with one of a kind not built.
    ///
    /// **PROVISIONAL**: the client also sends 2 on a signal `0x1f` (hold-to-continue off), whose sender is not known;
    /// it is not sent here.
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
            ShortcutSignal::ReleasedInside => 0,
            ShortcutSignal::ReleasedOutside => 3,
        };
        let now = self.action_bar.borrow().now;
        if content_type == "GCBar" {
            self.activate_builtin(content_id, state, settings, now);
        } else if let Some(slot) = button_slot(content_type, content_id) {
            self.activate_slot(slot, state, settings, now);
        }
    }

    /// Built-in `id`'s activate (vtable `+0x40`) with `state`, for those built:
    /// - 2 innate (`0x14077e0b0`), the recalls 18, 19, 28 and 29 and the housing recall 20 (`FUN_1405c9b90`), and
    ///   26 mount (`FUN_14077fc70`, which first binds the mount its refresh also binds) reach the ability shortcut's
    ///   activate for the spell they are bound to;
    /// - 9 loot (`FUN_14077ebf0`) vacuums the loot on state 0 (`FUN_140398400`);
    /// - 17 interact (`FUN_14077f810`) does the Interact key's press on state 0 (`FUN_1404d9450(world, 1)`).
    ///
    /// The others (gadget, sprint, walk, dismount, the potion, the dashes, ...) are not built.
    fn activate_builtin(&self, id: i32, state: u8, settings: ActionBarSettings, now: u64) {
        match id {
            2 => self.activate_innate(state, settings, now),
            18..=20 | 26 | 28 | 29 => self.activate_bound(id as usize, state, settings, now),
            9 if state == 0 => {
                self.vacuum_loot();
            }
            17 if state == 0 => self.interact(true),
            9 | 17 => {}
            _ => log::debug!(target: "action_bar", "built-in {id}: its activate is not built"),
        }
    }

    /// Whether the player cannot cast `spell4_id` now, which turns the button's key red. The client asks its cast
    /// check (`FUN_14039a040`, from the shortcut's refresh `FUN_1405c8ec0`) and the shortcut's vtable `+0x88` turns
    /// the failures into the colour.
    ///
    /// **PROVISIONAL**: neither what the check collects (`FUN_140398800`) nor which failures redden the key is read.
    /// Built are the two the real client's bar shows: the cost ([`Units::cannot_afford`]) and the caster's
    /// prerequisite (`Spell4.prerequisiteIdCasterCast`; an Esper's innate asks for combat). One that needs a condition
    /// not built counts as met. Range, target, cooldowns and crowd control are not looked at.
    pub(crate) fn cannot_cast(&self, spell4_id: u32) -> bool {
        let (Some(spell), Some(player)) = (self.spells.get(spell4_id), self.player()) else { return false };
        let prerequisite = spell.caster_prerequisite;
        self.cannot_afford(spell4_id)
            || (prerequisite != 0 && self.check_prerequisite(player, prerequisite) == Some(false))
    }

    /// Whether the player cannot pay `spell4_id`'s costs (`Spell4.innateCostType0/1`, `innateCost0/1`) from their
    /// Focus and class resources. On the real client an Esper's Mind Burst (one Psi Point) is red with none.
    fn cannot_afford(&self, spell4_id: u32) -> bool {
        let Some(spell) = self.spells.get(spell4_id) else { return false };
        let Some(player) = self.player().and_then(|p| self.get(p)) else { return false };
        spell.innate_costs.iter().filter(|&&(_, cost)| cost != 0).any(|&(vital, cost)| {
            if vital == VITAL_FOCUS {
                let modifier = openstar_rules::combat::focus_cost_modifier(self.formulas(), &*player);
                return player.focus < (cost as f32 * modifier).trunc();
            }
            crate::unit_lib::vital_resource(vital)
                .and_then(|r| player.resources.get(r))
                .is_some_and(|&have| have < cost as f32)
        })
    }

    /// `FUN_1404da740`: action bar slot `slot`'s key went down or up at `now` (ms).
    pub fn action_bar_key(&self, slot: u8, down: bool, settings: ActionBarSettings, now: u64) {
        self.activate_slot(slot, u8::from(down), settings, now);
        if down {
            // FUN_1404da870, at once or from the timer (taken as at once).
            self.activate_slot(slot, 2, settings, now);
        }
    }

    /// `FUN_1404da2e0`: the innate key (input action 123) went down or up at `now` (ms).
    pub fn innate_key(&self, down: bool, settings: ActionBarSettings, now: u64) {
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
            2 => self.press_ability(base_id, settings, now),
            0 => {
                if !tagged && settings.hold_to_continue && last == 2 {
                    self.release_ability(base_id, now);
                } else {
                    self.cast_ability(index);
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
            self.cast_ability(index);
            return;
        }
        if self.action_bar.borrow().held.contains(&base_id) {
            return;
        }
        self.push_request(ClientRequest::AbilityButton(AbilityButton {
            ability_index: index,
            target_unit_id: self.current_target(),
            pressed: true,
        }));
        self.action_bar.borrow_mut().held.push(base_id);
    }

    /// `FUN_1403bd8b0`: the ability with `base_id` released.
    fn release_ability(&self, base_id: u32, now: u64) {
        let Some((index, _)) = self.ability_by_base(base_id) else { return };
        if !self.debounce(base_id, true, now) {
            return;
        }
        self.push_request(ClientRequest::AbilityButton(AbilityButton {
            ability_index: index,
            target_unit_id: self.current_target(),
            pressed: false,
        }));
        self.action_bar.borrow_mut().held.retain(|&id| id != base_id);
    }

    /// `FUN_1403bd6d0`: a 0x009A CastAbilitySlot for the ability at `index`.
    fn cast_ability(&self, index: u16) {
        if let Some(m) = self.request_cast(index, self.current_target()) {
            self.push_request(ClientRequest::CastAbilitySlot(m));
        }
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

    /// The ability list's entry with `base_id`: its index and the spell it casts at its tier.
    pub(crate) fn ability_by_base(&self, base_id: u32) -> Option<(u16, u32)> {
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
    /// **PROVISIONAL**: `FUN_1405a4b80`'s tier argument (1 from the refresh, 0 from `GetContent`) is taken as the
    /// ability's current tier either way; the other content types (`RMSBar`, `SBar`, `QBar`, `BTBar` and the
    /// `TS*Bar`s) and the player's override spells (`world + 0x6d90`, `FUN_1405a5b90`) are not modelled.
    fn button_shortcut_spell(&self, content_type: &str, content_id: i32) -> Option<u32> {
        self.player()?;
        let slot = button_slot(content_type, content_id)?;
        let spec = self.current_spec();
        let base_id = crate::action_set::slot_base_id(self, spec, slot)?;
        match self.action_set_slot(spec, slot)? {
            (4 | 13, _) => self.ability_by_base(base_id).map(|(_, spell4_id)| spell4_id),
            (6, spell4_id) => Some(spell4_id),
            _ => None,
        }
    }

    /// The shortcut an ActionBarButton with `content_type` and `content_id` shows (`FUN_1406c5440`): its spell and
    /// the icon its refresh leaves (display `+0x08`), `None` without one.
    ///
    /// - `LASBar` and `ABar`: [`Units::button_shortcut_spell`] and that spell's `Spell4Base.icon` (`FUN_1405c8600`).
    /// - `GCBar` shows the world's built-in shortcut `content_id` (`DAT_140c89d80[id]`, ids below 36), as its last
    ///   refresh left it ([`Units::gc_bar`]).
    pub(crate) fn button_shortcut(&self, content_type: &str, content_id: i32) -> Option<crate::gc_bar::Builtin> {
        if content_type == "GCBar" {
            return self.gc_bar(content_id);
        }
        let spell4_id = self.button_shortcut_spell(content_type, content_id)?;
        Some(crate::gc_bar::Builtin { spell4_id: Some(spell4_id), icon: self.spells.icon(spell4_id).to_owned() })
    }

    /// The controlled unit's target, 0 for none.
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
        assert_eq!(vacuums(ShortcutSignal::ReleasedOutside), 0);
        assert_eq!(vacuums(ShortcutSignal::ReleasedInside), 1);
    }

    #[test]
    fn slots_follow_the_action_ids() {
        assert_eq!(slot_of_action(48), None);
        assert_eq!(slot_of_action(49), Some(0));
        assert_eq!(slot_of_action(96), Some(47));
        assert_eq!(slot_of_action(97), None);
    }
}
