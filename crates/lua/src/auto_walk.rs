//! The walk the client makes for the player to a unit out of reach (`world + 0x70b0`, `spec/rules/interaction.md`
//! §3.4): [`Units::act_on`] starts it (`FUN_1405592f0`), and the host asks [`Units::walk_step`] every frame which way to
//! go (`FUN_140559920`) and walks the figure there as if MoveForward were held. Once the unit is in reach the figure
//! stops, and three ticks later it does what it came for ([`OnArrival`]): the ActivateTarget game command acts on the
//! target, or the item or spell that was refused for its range ([`Units::start_cast_walk`]) is used again.
//!
//! The click-to-move walks (kinds 0 and 1) are not built, and of the game commands of kind 2 only ActivateTarget.

use crate::item_use::ItemUse;
use crate::unit::Units;

/// `GameFormula.tbl` 434, `datafloat0`: the part of an ability's range it is walked into, 0.85 without the row
/// (`FUN_140559500`).
const ABILITY_RANGE_FORMULA: u32 = 0x1b2;

/// What is done once the figure is in reach (`+0x04`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum OnArrival {
    /// Kind 2: the ActivateTarget game command.
    Interact,
    /// Kind 3 (`FUN_1405593e0`): an item used again.
    Item(ItemUse),
    /// Kind 4 (`FUN_140559500`): the ability at this index.
    Ability(u16),
    /// Kinds 5 and 6 (`FUN_140559650`): the spell in this slot of a shortcut bar.
    Bar { slot: u8, spell4_id: u32 },
    /// Kind 7 (`FUN_1405597b0`): a context shortcut's spell.
    Context(u32),
}

/// `world + 0x70b0` after `FUN_1405592f0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct AutoWalk {
    /// `+0x04`.
    then: OnArrival,
    /// `+0x0c`.
    unit: u32,
    /// `+0x3c`: how near is near enough, between the edges of the two units.
    range: f32,
    /// `+0x40` and `+0x44`: in reach, with this many ticks to go before `then` is done.
    due: Option<u8>,
    /// `+0x60`, `+0x70`, once `+0x80` is set: when to see whether the figure got anywhere, and where it was.
    check: Option<(u32, [f32; 3])>,
}

/// The console variables that allow the walks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalkSettings {
    /// `player.moveToActivate` (`0x140c4d250`, on by default): to what is interacted with, and for an item.
    pub to_activate: bool,
    /// `player.moveToTargetOnSelfAOE` (`0x140c4d290`, off by default), asked instead for the row `Resurrect` and for
    /// every spell that is not an item's.
    pub on_self_aoe: bool,
}

impl Default for WalkSettings {
    fn default() -> Self {
        WalkSettings { to_activate: true, on_self_aoe: false }
    }
}

impl WalkSettings {
    pub const NAMES: [&'static str; 2] = ["player.moveToActivate", "player.moveToTargetOnSelfAOE"];

    pub fn read(cvars: &crate::ConsoleVariables) -> WalkSettings {
        let d = WalkSettings::default();
        let on = |name, default| match cvars.borrow().value(name) {
            Some(crate::CVar::Bool(b)) => *b,
            _ => default,
        };
        WalkSettings { to_activate: on(Self::NAMES[0], d.to_activate), on_self_aoe: on(Self::NAMES[1], d.on_self_aoe) }
    }
}

/// What the figure is doing, for [`Units::walk_step`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WalkInput {
    /// The player moves or turns with the keys or the mouse buttons, which ends the walk. A jump does not.
    pub steered: bool,
    /// The figure may neither move nor turn, or is dead, which ends it too.
    pub held: bool,
    /// In the air (state bit 0x4): the walk waits.
    pub airborne: bool,
}

/// How often the walk looks whether the figure moved (ms), and the squared distance that is moving.
const CHECK_MS: u32 = 500;
const MOVED_SQ: f32 = 0.1;
/// The ticks between arriving and the command (`+0x44`).
const ARRIVED_TICKS: u8 = 2;

impl Units {
    /// The host's console variables.
    pub fn set_walk_settings(&self, settings: WalkSettings) {
        self.walk_settings.set(settings);
    }

    /// Sets how far the units reach around where they stand (`Creature2DisplayInfo.hitRadius`, or `Race.tbl`'s for a
    /// unit with no display, at their size). A unit left out reaches 0.
    pub fn set_hit_radii(&self, radii: impl Iterator<Item = (u32, f32)>) {
        let mut all = self.hit_radii.borrow_mut();
        all.clear();
        all.extend(radii);
    }

    /// `FUN_1403ad690`: the metres between the edges of the player and `unit`, when the host knows where both are.
    /// **PROVISIONAL**: a hovering unit's height off the ground (`+0x1324`) is not taken off.
    pub fn edge_distance(&self, unit: u32) -> Option<f32> {
        Some(self.edges_between(self.player()?, unit)?.0)
    }

    /// The metres between the edges of two units, and those up or down less how far both reach (`FUN_1403b2240`), on the
    /// same terms.
    pub(crate) fn edges_between(&self, a: u32, b: u32) -> Option<(f32, f32)> {
        let radii = self.hit_radii.borrow();
        let reach: f32 = [a, b].iter().filter_map(|id| radii.get(id)).sum();
        let (from, to) = (self.unit_position(a)?, self.unit_position(b)?);
        let between = (0..3).map(|i| (from[i] - to[i]).powi(2)).sum::<f32>().sqrt();
        Some(((between - reach).max(0.0), ((from[1] - to[1]).abs() - reach).max(0.0)))
    }

    /// `FUN_1405592f0(world + 0x70b0, unit, 3, _, range, _, resurrect)`: starts walking to `unit`, unless the console
    /// variable is off.
    pub(crate) fn start_walk(&self, unit: u32, range: f32, resurrect: bool) -> bool {
        let settings = self.walk_settings.get();
        if !(if resurrect { settings.on_self_aoe } else { settings.to_activate }) {
            return false;
        }
        self.walk_to(OnArrival::Interact, unit, range);
        true
    }

    /// Starts walking into the range of `spell4_id` to `unit`, for the cast or use `then` that it was refused for
    /// (result 105), unless the console variable is off or the unit is not known.
    pub(crate) fn start_cast_walk(&self, then: OnArrival, unit: u32, spell4_id: u32) -> bool {
        let settings = self.walk_settings.get();
        let allowed = if matches!(then, OnArrival::Item(_)) { settings.to_activate } else { settings.on_self_aoe };
        let Some(spell) = self.spells.get(spell4_id).filter(|_| allowed && self.get(unit).is_some()) else { return false };
        let part = match then {
            OnArrival::Ability(_) => self.formulas().float(ABILITY_RANGE_FORMULA, 0, 0.85),
            _ => 1.0,
        };
        self.walk_to(then, unit, part * spell.max_range);
        true
    }

    fn walk_to(&self, then: OnArrival, unit: u32, range: f32) {
        log::debug!(target: "interaction", "walking to unit {unit}, to within {range} m ({then:?})");
        self.auto_walk.set(Some(AutoWalk { then, unit, range, due: None, check: None }));
        self.walk_step(WalkInput::default());
    }

    /// Does what the walk `w` was for (`0x140559a60` on). The client leaves the walk until after, so one this starts
    /// ends with it.
    fn arrived(&self, w: AutoWalk) {
        let known = self.get(w.unit).is_some();
        match w.then {
            OnArrival::Interact => self.run_game_command(crate::targeting::GAME_COMMAND_ACTIVATE_TARGET),
            OnArrival::Item(item) if known => self.use_item_again(item),
            OnArrival::Ability(index) if known => self.ability_again(index, false),
            OnArrival::Item(_) | OnArrival::Ability(_) => {}
            OnArrival::Bar { slot, spell4_id } => {
                // The client keeps no bar, and takes it to be the first or, for a slot past it, number 7. A refusal is not
                // told of.
                let bar = if slot >= crate::pet::SLOTS as u8 { 7 } else { 0 };
                let settings = self.action_bar.borrow().settings;
                _ = self.cast_bar_spell(self.player().unwrap_or(0), (bar, slot), spell4_id, settings);
            }
            OnArrival::Context(spell4_id) => _ = self.cast_context_spell(spell4_id),
        }
    }

    /// `FUN_1405598d0`: ends the walk.
    pub fn end_walk(&self) {
        if let Some(w) = self.auto_walk.take() {
            log::debug!(target: "interaction", "the walk to unit {} ends", w.unit);
        }
    }

    /// The unit being walked to, `None` when the player's character goes nowhere by itself.
    pub fn walking_to(&self) -> Option<u32> {
        self.auto_walk.get().map(|w| w.unit)
    }

    /// `FUN_140559920`, once a frame before the figure moves: the way to walk now, as the yaw to face (0 looks along
    /// -z, left positive), or `None` to leave the figure to the player.
    pub fn walk_step(&self, input: WalkInput) -> Option<f32> {
        let mut w = self.auto_walk.get()?;
        if input.steered || input.held || self.trade.borrow().is_some() {
            self.end_walk();
            return None;
        }
        if input.airborne {
            return None;
        }
        if let Some(ticks) = w.due {
            if ticks > 0 {
                w.due = Some(ticks - 1);
                self.auto_walk.set(Some(w));
            } else {
                self.arrived(w);
                self.end_walk();
            }
            return None;
        }
        let place = |id: Option<u32>| id.and_then(|id| self.unit_position(id));
        let (Some(at), Some(to)) = (place(self.player()), place(self.get(w.unit).map(|_| w.unit))) else {
            self.end_walk();
            return None;
        };
        let now = self.clock();
        let stuck = match w.check {
            Some((when, _)) if now.wrapping_sub(when) as i32 <= 0 => false,
            Some((_, was)) => {
                w.check = Some((now.wrapping_add(CHECK_MS), at));
                (0..3).map(|i| (at[i] - was[i]).powi(2)).sum::<f32>() < MOVED_SQ
            }
            None => {
                w.check = Some((now.wrapping_add(CHECK_MS), at));
                false
            }
        };
        if self.edge_distance(w.unit).is_some_and(|d| d <= w.range) {
            w.due = Some(ARRIVED_TICKS);
            self.auto_walk.set(Some(w));
            return None;
        }
        // On the ground only the way along it counts. A unit well above or below is given up. The client does compare
        // the squared distance with the range itself.
        let (dx, dy, dz) = (to[0] - at[0], to[1] - at[1], to[2] - at[2]);
        let flat = dx * dx + dz * dz;
        let above = flat <= w.range && dy * dy > (flat * 10.0).max(4.0);
        if stuck || above {
            self.end_walk();
            return None;
        }
        self.auto_walk.set(Some(w));
        Some((-dx).atan2(-dz))
    }
}
