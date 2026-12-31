//! The ground reticle (`spec/rules/ground-reticle.md`): the place a spell with `Spell4TargetMechanics.targetType` 4 is
//! aimed at. The first press of such an ability arms it and sends nothing. Its circle then follows the mouse until the
//! ability's second press or a click (Select) casts there with 0x009B CastAbilitySlotAtPosition, or something cancels it
//! ([`Units::cancel_reticle`]).
//!
//! The host asks [`Units::ground_reticle`] each frame and gives the place under the mouse back
//! ([`Units::set_ground_place`]); it draws the circle by [`Units::ground_place_valid`].
//!
//! **PROVISIONAL**, not built: the reticles of items, vehicle bars and context spells (`world + 0x6cf4` modes 1 to 5),
//! and the creatures of `GameFormula` 0x22a..0x22c, whose surroundings refuse the spells with an effect of type 105
//! (`FUN_140565d40`).

use openstar_rules::cast_rules::{range_failure, NO_LINE_OF_SIGHT, PLACE_NEEDS_NO_SIGHT};

use crate::unit::Units;

/// `Spell4TargetMechanics.targetType` of a ground-reticle spell.
pub(crate) const TARGET_TYPE_RETICLE: u32 = 4;

/// An ability waiting for its place (`world + 0x6ce8`, `+0x6cfc`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroundReticle {
    /// Its index in the ability list.
    pub index: u16,
    pub spell4_id: u32,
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

    /// Arms the reticle for the ability at `index`.
    pub(crate) fn arm_reticle(&self, index: u16, spell4_id: u32) {
        log::debug!(target: "action_bar", "spell {spell4_id}: waits for a place on the ground");
        self.ground_reticle.set(Some(GroundReticle { index, spell4_id }));
    }

    /// `FUN_1403a1510`: the reticle goes, and nothing is cast. Escape, letting go of a key held past its debounce, casting
    /// something else, new action bars (0x016B, 0x016C) and leaving the world do it. Whether there was one.
    pub(crate) fn cancel_reticle(&self) -> bool {
        self.ground_place.set(None);
        self.ground_reticle.take().is_some()
    }

    /// Select with the reticle armed (`FUN_1404d8db0`): its ability is cast at the place, and nothing is targeted. The
    /// reticle goes even when the cast is refused, except for one that waits for the player to dismount. Whether the click was
    /// the reticle's.
    pub fn reticle_clicked(&self) -> bool {
        let Some(r) = self.ground_reticle.get() else { return false };
        let settings = self.action_bar.borrow().settings;
        self.cast_ability(r.index, r.spell4_id, settings);
        true
    }

    /// How far the place is from the player's middle, up or down too, and how far the player reaches.
    fn place_distance(&self, at: [f32; 3]) -> (f32, f32, f32) {
        let from = self.player_position.get();
        let d = [0, 1, 2].map(|i| at[i] - from[i]);
        let radius = self.player().and_then(|p| self.hit_radii.borrow().get(&p).copied()).unwrap_or(0.0);
        (d.iter().map(|v| v * v).sum::<f32>().sqrt(), d[1].abs(), radius)
    }

    /// Whether the armed ability can be cast at the place, by which its circle is coloured (`FUN_14053a210`).
    pub fn ground_place_valid(&self) -> bool {
        let Some(spell) = self.ground_reticle.get().and_then(|r| self.spells.get(r.spell4_id)) else { return false };
        let place = self.ground_place();
        let (distance, _, radius) = self.place_distance(place.at);
        place.in_sight && (spell.min_range..=spell.max_range).contains(&(distance - radius).abs())
    }

    /// Why `spell4_id` cannot be cast at the place while a reticle is armed (`FUN_1403b0880`): its ranges, then the line of
    /// sight. Without one the place is where the player stands, and is not asked about.
    pub(crate) fn place_failure(&self, spell4_id: u32) -> Option<u16> {
        self.ground_reticle.get()?;
        let spell = self.spells.get(spell4_id)?;
        let place = self.ground_place();
        if place.at.iter().all(|v| v.abs() < 1e-5) {
            return None;
        }
        let rules = self.spells.cast_rules.get(spell4_id);
        let (distance, height, radius) = self.place_distance(place.at);
        let less = |v: f32| (v - radius).max(0.0);
        range_failure(spell.min_range, spell.max_range, rules.vertical_range, less(distance), less(height)).or_else(|| {
            let blind = !place.in_sight && rules.mechanic_flags & PLACE_NEEDS_NO_SIGHT == 0;
            blind.then_some(NO_LINE_OF_SIGHT)
        })
    }
}
