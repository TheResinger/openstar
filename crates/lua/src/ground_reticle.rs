//! The ground reticle (`spec/rules/ground-reticle.md`): the place a spell with `Spell4TargetMechanics.targetType` 4 is
//! aimed at. The first press of such an ability arms it and sends nothing. Its circle then follows the mouse until the
//! ability's second press or a click (Select) casts there with 0x009B CastAbilitySlotAtPosition, or something cancels it
//! ([`Units::cancel_reticle`]).
//!
//! The host asks [`Units::ground_reticle`] each frame and gives the place under the mouse back
//! ([`Units::set_ground_place`]); it draws the circle by [`Units::ground_place_valid`].
//!
//! Abilities, items out of a bag, the spells of the shortcut bars and the context shortcuts' spells are aimed so
//! ([`Aimed`]).

use openstar_rules::cast_rules::{range_failure, NO_LINE_OF_SIGHT, PLACE_NEEDS_NO_SIGHT};

use crate::item_use::ItemUse;
use crate::unit::Units;
use crate::vehicle::KIND_VEHICLE;

/// `Spell4TargetMechanics.targetType` of a ground-reticle spell.
pub(crate) const TARGET_TYPE_RETICLE: u32 = 4;

/// A spell waiting for its place (`world + 0x6ce8`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroundReticle {
    pub of: Aimed,
    pub spell4_id: u32,
}

/// What casts the armed spell (`world + 0x6cf4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aimed {
    /// Mode 0: the ability at this index of the list (`+0x6cfc`).
    Ability(u16),
    /// Mode 1: an item (`world + 0x6cf8`).
    Item(ItemUse),
    /// Modes 2 to 4 and 6: the spell in a slot of a shortcut bar (`+0x6d00`, `+0x6cfc`).
    Bar { caster: BarCaster, bar: u8, slot: u8 },
    /// Mode 5: a context shortcut's.
    Context,
}

/// Who casts a shortcut bar's spell, as the reticle remembers them (`FUN_14039ac90`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarCaster {
    /// Mode 2.
    Player,
    /// Mode 3: one of the player's pets (`+0x6cf0`).
    Pet(u32),
    /// Mode 4: the vehicle the player rides.
    Vehicle,
    /// Mode 6: a click casts nothing.
    Other,
}

/// The place under the mouse (`world + 0x6d10`), and whether the player sees it (`FUN_14047d830`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundPlace {
    pub at: [f32; 3],
    pub in_sight: bool,
}

impl Units {
    /// The armed reticle.
    pub fn ground_reticle(&self) -> Option<GroundReticle> {
        self.ground_reticle.get()
    }

    /// Where the mouse meets the world this frame, `None` where it does not: the place is then the player's own
    /// (`FUN_14053a210`).
    pub fn set_ground_place(&self, place: Option<GroundPlace>) {
        self.ground_place.set(place.filter(|_| self.ground_reticle.get().is_some()));
    }

    /// `world + 0x6d10`.
    pub(crate) fn ground_place(&self) -> GroundPlace {
        self.ground_place.get().unwrap_or(GroundPlace { at: self.player_position.get(), in_sight: true })
    }

    /// Arms the reticle for the spell of `of`.
    pub(crate) fn arm_reticle(&self, of: Aimed, spell4_id: u32) {
        log::debug!(target: "action_bar", "spell {spell4_id}: waits for a place on the ground ({of:?})");
        self.ground_reticle.set(Some(GroundReticle { of, spell4_id }));
    }

    /// The reticle a button's release has just let go of is armed again, for a controller, whose buttons are held longer
    /// than a tap (`docs/CONTROLLER.md`, a deliberate deviation).
    pub fn keep_reticle(&self, reticle: GroundReticle) {
        self.ground_reticle.set(Some(reticle));
    }

    /// The range (m) of the armed reticle's spell.
    pub fn reticle_range(&self) -> Option<f32> {
        Some(self.spells.get(self.ground_reticle.get()?.spell4_id)?.max_range)
    }

    /// Whether `spell4_id` is aimed at a place on the ground.
    pub(crate) fn on_ground(&self, spell4_id: u32) -> bool {
        self.spells.get(spell4_id).is_some_and(|s| s.target_type == TARGET_TYPE_RETICLE)
    }

    /// `FUN_1403a1510`: the reticle goes, and nothing is cast. Escape, letting go of a key held past its debounce, casting
    /// something else, an emptied shortcut bar that had its spell (0x016B, 0x016C) and leaving the world do it. Whether there was one.
    pub(crate) fn cancel_reticle(&self) -> bool {
        self.ground_place.set(None);
        self.ground_reticle.take().is_some()
    }

    /// Select with the reticle armed (`FUN_1404d8db0`): its spell is cast at the place, and nothing is targeted. The
    /// reticle goes even when the cast is refused, except for one that waits for the player to dismount. Whether the click was
    /// the reticle's.
    pub fn reticle_clicked(&self) -> bool {
        let Some(r) = self.ground_reticle.get() else { return false };
        let settings = self.action_bar.borrow().settings;
        let cast = match r.of {
            Aimed::Ability(index) => {
                self.cast_ability(index, r.spell4_id, settings);
                return true;
            }
            Aimed::Item(item) => self.use_item_spell(item),
            Aimed::Context => self.cast_context_spell(r.spell4_id),
            Aimed::Bar { caster, bar, slot } => {
                let caster = match caster {
                    BarCaster::Player => self.player(),
                    BarCaster::Pet(unit) => self.get(unit).map(|_| unit),
                    BarCaster::Vehicle => self.player_ridden(&[KIND_VEHICLE]),
                    BarCaster::Other => None,
                };
                caster.map_or(Ok(()), |caster| self.cast_bar_spell(caster, (bar, slot), r.spell4_id, settings))
            }
        };
        if let Err(reason) = cast {
            self.cast_refused(r.spell4_id, reason);
        }
        self.cancel_reticle();
        true
    }

    /// How far the place is from the middle of `caster`, up or down too, and how far it reaches.
    fn place_distance(&self, at: [f32; 3], caster: u32) -> (f32, f32, f32) {
        let own = self.player_position.get();
        let from = if self.player() == Some(caster) { own } else { self.unit_position(caster).unwrap_or(own) };
        let d = [0, 1, 2].map(|i| at[i] - from[i]);
        let radius = self.hit_radii.borrow().get(&caster).copied().unwrap_or(0.0);
        (d.iter().map(|v| v * v).sum::<f32>().sqrt(), d[1].abs(), radius)
    }

    /// Whether the armed spell can be cast at the place, by which its circle is coloured (`FUN_14053a210`): always from
    /// where the player is, whoever casts it. A spell with an effect of type 105 (a settler's campfire) is not made near
    /// one of three creatures (`FUN_140565d40`), which the cast itself does not ask.
    pub fn ground_place_valid(&self) -> bool {
        let Some(spell) = self.ground_reticle.get().and_then(|r| self.spells.get(r.spell4_id)) else { return false };
        let place = self.ground_place();
        let (distance, _, radius) = self.place_distance(place.at, self.player().unwrap_or(0));
        place.in_sight && (spell.min_range..=spell.max_range).contains(&(distance - radius).abs()) && !self.beside_campfire(place.at)
    }

    /// Whether the armed spell makes a campfire and the place is too near one: a creature of `GameFormula` 0x22a to 0x22c
    /// (`dataint0`) within the `datafloat0` metres of 0x22d.
    fn beside_campfire(&self, at: [f32; 3]) -> bool {
        const CREATURES: std::ops::RangeInclusive<u32> = 0x22a..=0x22c;
        const RANGE: u32 = 0x22d;
        if !self.ground_reticle.get().is_some_and(|r| self.spells.cast_rules.makes_campfire(r.spell4_id)) {
            return false;
        }
        let creatures: Vec<u32> = CREATURES.map(|f| self.formulas().int(f, 0, 0)).filter(|&id| id != 0).collect();
        let near = self.positions_near(at, self.formulas().float(RANGE, 0, 0.0));
        near.iter().any(|&(unit, _)| self.get(unit).is_some_and(|u| creatures.contains(&u.creature_id)))
    }

    /// Why `caster` cannot cast `spell4_id` at the place while a reticle is armed (`FUN_1403b0880`): its ranges, then the line of
    /// sight. Without one the place is where the player stands, and is not asked about.
    pub(crate) fn place_failure(&self, spell4_id: u32, caster: u32) -> Option<u16> {
        self.ground_reticle.get()?;
        let spell = self.spells.get(spell4_id)?;
        let place = self.ground_place();
        if place.at.iter().all(|v| v.abs() < 1e-5) {
            return None;
        }
        let rules = self.spells.cast_rules.get(spell4_id);
        let (distance, height, radius) = self.place_distance(place.at, caster);
        let less = |v: f32| (v - radius).max(0.0);
        range_failure(spell.min_range, spell.max_range, rules.vertical_range, less(distance), less(height)).or_else(|| {
            let blind = !place.in_sight && rules.mechanic_flags & PLACE_NEEDS_NO_SIGHT == 0;
            blind.then_some(NO_LINE_OF_SIGHT)
        })
    }
}

#[cfg(test)]
mod tests {
    use openstar_rules::{FormulaRow, Formulas, SpellCast, SpellCasts};
    use openstar_wire::{AnyMessage, RegisterWorldUnit};

    use super::*;

    /// `FUN_140565d40`.
    #[test]
    fn a_campfire_keeps_its_distance_from_another() {
        const CAMPFIRE: u32 = 32759;
        let row = |id, metres| FormulaRow { ints: [id, 0, 0, 0, 0], floats: [metres, 0.0, 0.0, 0.0, 0.0] };
        let formulas = Formulas::from_rows([(0x22b, row(77, 0.0)), (0x22d, row(0, 10.0))]);
        let spell = SpellCast { target_type: TARGET_TYPE_RETICLE, max_range: 30.0, ..Default::default() };
        let mut spells = SpellCasts::from_spells([(CAMPFIRE, spell.clone()), (2, spell)]);
        spells.cast_rules.add_campfire(CAMPFIRE);
        let units = Units::new(formulas).with_spells(spells);
        for unit_id in [1, 2] {
            units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id, ..Default::default() }));
        }
        units.set_player(Some(1));
        units.update(2, |u| u.creature_id = 77);
        units.set_unit_positions([(2, [15.0, 0.0, 0.0])].into_iter());
        let valid = |spell, x| {
            units.arm_reticle(Aimed::Context, spell);
            units.set_ground_place(Some(GroundPlace { at: [x, 0.0, 0.0], in_sight: true }));
            units.ground_place_valid()
        };
        assert_eq!([valid(CAMPFIRE, 4.0), valid(CAMPFIRE, 6.0), valid(2, 6.0)], [true, false, true]);
        units.update(2, |u| u.creature_id = 78);
        assert!(valid(CAMPFIRE, 6.0));
    }
}
