//! `UnitCreated` and `UnitDestroyed`: when the client tells the addons a unit came or went (`"U"`, the unit), and the
//! stealth state (`unit + 0x54`) that hides and shows units in between.
//!
//! | Event | From | When |
//! |---|---|---|
//! | `UnitCreated` | `FUN_140456880` (`0x140457f6e`), the end of 0x0262's set-up | always, but for a stealthed unit the player neither targets nor is friendly to |
//! | `UnitCreated` | `FUN_14047dcf0(unit, 0)`, 0x08F5 | out of stealth, not for the player's own unit |
//! | `UnitCreated` | `FUN_14055b150`, the target change | the new target is in stealth and may be seen |
//! | `UnitDestroyed` | `FUN_1403d9590`, the removal: 0x0355, 0x08A5 and a world change | always |
//! | `UnitDestroyed` | `FUN_1403db050`, 0x08A5 | before that removal, so it fires twice |
//! | `UnitDestroyed` | `FUN_14047dcf0(unit, 1)`, 0x08F5 | a hostile unit goes into stealth, unless it stays the target |
//! | `UnitDestroyed` | `FUN_14055b150` | the old target is in stealth and hostile |
//!
//! A UI built with units already in the world is told of each of them ([`Units::announce_units`]).
//!
//! The client fires `UnitDestroyed` while the unit is still there, so its handlers read it (`GetId`, `GetType`). Ours
//! fires with the frame's events, after the unit is gone, so the event keeps the unit and [`crate::ui_event::fire`]
//! puts it back for as long as the handlers run.
//!
//! **PROVISIONAL / not modelled:** `FUN_14045a950`, which decides whether a unit in stealth may be seen, is
//! [`Units::disposition`], and Hostile is taken for its refusal; 0x0262 has no field known to register a unit in
//! stealth, so none is; the fades (states 1 and 3) are not told apart from shown and hidden; and the second
//! announcement of a pinata a player walks over (`FUN_14045ef50`) is not made.

use openstar_rules::faction::HOSTILE;

use crate::ui_event::{EventArg, UiEvent};
use crate::unit::{UnitState, Units};

/// The `GameFormula.tbl` row whose first integer, when not 0, lets a player see and target hostile units in stealth
/// (0x303).
const SEE_STEALTH_FORMULA: u32 = 771;

/// A unit as the store holds it, or held it: what an event puts back while its handlers run.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Departed {
    id: u32,
    state: Option<UnitState>,
    position: Option<[f32; 3]>,
}

impl Units {
    /// `UnitCreated(unit)`, for a unit that is known.
    pub(crate) fn unit_created(&self, id: u32) {
        if self.get(id).is_some() {
            self.fire("UnitCreated", vec![EventArg::Unit(id)]);
        }
    }

    /// `UnitDestroyed(unit)`, for a unit that is still known.
    pub(crate) fn unit_destroyed(&self, id: u32) {
        let Some(state) = self.get(id).map(|u| u.clone()) else { return };
        let position = self.unit_position(id);
        let mut event = UiEvent::new("UnitDestroyed", vec![EventArg::Unit(id)]);
        event.departed = Some(Box::new(Departed { id, state: Some(state), position }));
        self.queue(event);
    }

    fn unit_ids(&self) -> Vec<u32> {
        let mut ids: Vec<u32> = self.units.borrow().keys().copied().collect();
        ids.sort_unstable();
        ids
    }

    /// A world change (`FUN_1403b6de0` -> `FUN_1403d9590` for each unit).
    pub(crate) fn all_units_destroyed(&self) {
        for id in self.unit_ids() {
            self.unit_destroyed(id);
        }
    }

    /// Fires `UnitCreated` for every unit known, as the in-game UI's start does after its addons have loaded
    /// (`FUN_140538fd0`, `0x14053957f`..`0x1405395e9`, `spec/rules/ui-lifecycle.md` §1.1): for a reload, whose
    /// addons know none of them.
    pub fn announce_units(&self) {
        for id in self.unit_ids() {
            self.unit_created(id);
        }
    }

    /// Puts `unit` in the store under its id and returns what was there.
    pub(crate) fn swap_departed(&self, unit: Departed) -> Departed {
        let Departed { id, state, position } = unit;
        let mut units = self.units.borrow_mut();
        let state = match state {
            Some(s) => units.insert(id, s),
            None => units.remove(&id),
        };
        let mut positions = self.unit_positions.borrow_mut();
        let position = match position {
            Some(p) => positions.insert(id, p),
            None => positions.remove(&id),
        };
        Departed { id, state, position }
    }

    /// Whether hostile units in stealth may be seen and targeted.
    fn sees_stealth(&self) -> bool {
        self.formulas().int(SEE_STEALTH_FORMULA, 0, 0) != 0
    }

    fn hostile_to_player(&self, id: u32) -> bool {
        self.player().is_some_and(|p| self.disposition(p, id) == HOSTILE)
    }

    /// 0x08F5 (`FUN_14047dcf0`): a unit goes into or out of stealth. The player's own is the combat log's
    /// `CombatLogStealth`; another unit is announced as created when it comes out and, when hostile, as destroyed when
    /// it goes in. A hostile target is let go first (`FUN_14055b0e0(world, 0)`), which announces it.
    pub(crate) fn unit_stealth(&self, id: u32, stealthed: bool) {
        if self.get(id).is_none_or(|u| u.stealthed == stealthed) {
            return;
        }
        self.update(id, |u| u.stealthed = stealthed);
        if self.player() == Some(id) {
            self.log_stealth(id, !stealthed);
        } else if !stealthed {
            self.unit_created(id);
        } else if self.hostile_to_player(id) {
            if self.player_target() != id {
                self.unit_destroyed(id);
            } else if !self.sees_stealth() {
                self.target_unit(0);
            }
        }
    }

    /// The target change's part (`FUN_14055b150`): a target in stealth is there for the addons while it is the target.
    pub(crate) fn target_presence(&self, old: u32, new: u32) {
        let stealthed = |id| self.get(id).is_some_and(|u| u.stealthed);
        if stealthed(old) && self.hostile_to_player(old) {
            self.unit_destroyed(old);
        }
        if stealthed(new) && (self.sees_stealth() || !self.hostile_to_player(new)) {
            self.unit_created(new);
        }
    }
}
