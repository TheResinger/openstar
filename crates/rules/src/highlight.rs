//! `spec/rules/unit-highlight.md` §4: the colours the client adds to a unit's model each frame
//! (`vtable + 0xd8(model, rgba)`, in the unit's frame update at `0x1404599xx`): a flash when the unit is hit and a
//! pulse on a unit that can be used. The outline (§1 to §3) is not here.
//!
//! Every colour here has alpha 1; only its red, green and blue are returned.

use crate::formula::Formulas;

/// `GameFormula` row whose float times 2 is how long, in seconds, a full flash takes to fade.
const FLASH_FORMULA: u32 = 0x3BC;
/// The fallback for [`FLASH_FORMULA`] (the table of build 16042 holds 0.09).
const FLASH_HALF_SECONDS: f32 = 0.15;
/// `GameFormula` row with the three percentages of [`hit_strength`].
const HIT_FORMULA: u32 = 0x3BA;
/// The fallbacks for [`HIT_FORMULA`]: the share of maximum health that is a full hit, the factor on a smaller one
/// and the least one gives, in percent (the table of build 16042 holds 6, 100 and 40).
const HIT_PERCENTS: [f32; 3] = [10.0, 67.0, 33.0];

/// The flash's colour on the player's own unit (`0x140c47a80`) and on any other (`0x140c47b40`).
pub const FLASH_SELF: [f32; 3] = [0.5, 0.5, 0.5];
pub const FLASH_OTHER: [f32; 3] = [1.0, 0.0, 0.0];
/// The usable pulse's colour at its peak (`0x140c479c0`).
pub const PULSE_COLOUR: [f32; 3] = [0.45, 0.35, 0.04];
/// The pulse's phase, in radians a second (`0x140c47960`).
const PULSE_RATE: f32 = 4.0;

/// The strength of a hit of `amount` on a unit with `max_health`: the amount as a share of GameFormula 0x3BA's first
/// percentage of the maximum health; below 1, that times the second percentage and at least the third; capped at 1.
/// No hit for an amount or a maximum health of 0.
///
/// This is `FUN_14045e9e0`'s strength, which it keeps in `unit + 0x35cc` with effect 0xFC. **PROVISIONAL**: it is
/// used as the flash's strength (`unit + 0x35c8`), whose writer was not read.
pub fn hit_strength(formulas: &Formulas, amount: u32, max_health: u32) -> f32 {
    if amount == 0 || max_health == 0 {
        return 0.0;
    }
    let [full, factor, floor] = [0, 1, 2].map(|i| formulas.float(HIT_FORMULA, i, HIT_PERCENTS[i]) / 100.0);
    let share = amount as f32 / (max_health as f32 * full);
    let strength = if share < 1.0 { (share * factor).max(floor) } else { share };
    strength.min(1.0)
}

/// What a unit's model has added to it: the state the client keeps at `unit + 0x35c0..0x35cc`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Highlight {
    /// The flash's strength (`unit + 0x35c8`), 0 to 1.
    pub flash: f32,
    /// The unit's activation row has its flag at `+0x08` (`unit + 0x35c0`).
    pub usable: bool,
    /// The pulse's phase (`unit + 0x35c4`), which grows only while `usable`.
    pub phase: f32,
}

impl Highlight {
    /// Flash at `strength`. **PROVISIONAL**: a weaker hit during a stronger flash leaves it as it is.
    pub fn hit(&mut self, strength: f32) {
        self.flash = self.flash.max(strength.clamp(0.0, 1.0));
    }

    /// `dt` seconds on: the flash falls by `dt / (2 · GameFormula 0x3BC)` and a usable unit's phase grows.
    pub fn advance(&mut self, formulas: &Formulas, dt: f32) {
        let fade = 2.0 * formulas.float(FLASH_FORMULA, 0, FLASH_HALF_SECONDS);
        self.flash = if fade > 0.0 { (self.flash - dt / fade).max(0.0) } else { 0.0 };
        if self.usable {
            self.phase = (self.phase + dt * PULSE_RATE) % std::f32::consts::TAU;
        }
    }

    /// The red, green and blue to add to the unit's model; `own` for the player's own unit. **PROVISIONAL**: the
    /// flash and the pulse are summed (whether the second call replaces the first's colour was not read).
    pub fn added(&self, own: bool) -> [f32; 3] {
        let flash = if own { FLASH_SELF } else { FLASH_OTHER };
        let pulse = if self.usable { (self.phase.sin() + 1.0) / 2.0 } else { 0.0 };
        [0, 1, 2].map(|i| flash[i] * self.flash + PULSE_COLOUR[i] * pulse)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formula::FormulaRow;

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    fn rows(hit: [f32; 3], fade: f32) -> Formulas {
        let row = |floats| FormulaRow { floats, ..Default::default() };
        Formulas::from_rows([
            (HIT_FORMULA, row([hit[0], hit[1], hit[2], 0.0, 0.0])),
            (FLASH_FORMULA, row([fade, 0.0, 0.0, 0.0, 0.0])),
        ])
    }

    #[test]
    fn a_hit_is_its_share_of_maximum_health() {
        let none = Formulas::default();
        // A tenth of the maximum health, or more, is a full hit.
        assert_eq!(hit_strength(&none, 100, 1000), 1.0);
        assert_eq!(hit_strength(&none, 900, 1000), 1.0);
        // Below it, the share times 0.67, and no less than 0.33.
        assert!(near(hit_strength(&none, 80, 1000), 0.8 * 0.67));
        assert!(near(hit_strength(&none, 1, 1000), 0.33));
        assert_eq!(hit_strength(&none, 0, 1000), 0.0);
        assert_eq!(hit_strength(&none, 5, 0), 0.0);
        // The table's row stands before the fallbacks: 6, 100 and 40 percent.
        let table = rows([6.0, 100.0, 40.0], 0.09);
        assert_eq!(hit_strength(&table, 60, 1000), 1.0);
        assert!(near(hit_strength(&table, 30, 1000), 0.5));
        assert!(near(hit_strength(&table, 6, 1000), 0.4));
    }

    #[test]
    fn the_flash_falls_over_twice_the_rows_time() {
        let none = Formulas::default();
        let mut h = Highlight::default();
        h.hit(1.0);
        h.advance(&none, 0.15);
        assert!(near(h.flash, 0.5), "{}", h.flash);
        h.advance(&none, 0.2);
        assert_eq!(h.flash, 0.0);
        h.hit(1.0);
        h.advance(&rows(HIT_PERCENTS, 0.09), 0.09);
        assert!(near(h.flash, 0.5), "{}", h.flash);
        // A weaker hit does not dim it; a stronger one raises it.
        h.hit(0.2);
        assert!(near(h.flash, 0.5));
        h.hit(0.8);
        assert!(near(h.flash, 0.8));
    }

    #[test]
    fn the_flash_is_white_on_the_player_and_red_on_others() {
        let h = Highlight { flash: 0.5, ..Default::default() };
        assert_eq!(h.added(true), [0.25, 0.25, 0.25]);
        assert_eq!(h.added(false), [0.5, 0.0, 0.0]);
        assert_eq!(Highlight::default().added(false), [0.0; 3]);
    }

    #[test]
    fn a_usable_unit_pulses() {
        let none = Formulas::default();
        let mut h = Highlight { usable: true, ..Default::default() };
        // Phase 0 is half way up.
        assert!(near(h.added(false)[0], 0.225));
        h.advance(&none, std::f32::consts::FRAC_PI_2 / PULSE_RATE);
        let peak = h.added(false);
        assert!(near(peak[0], 0.45) && near(peak[1], 0.35) && near(peak[2], 0.04), "{peak:?}");
        // Not usable: no pulse, and the phase stands.
        h.usable = false;
        let phase = h.phase;
        h.advance(&none, 1.0);
        assert_eq!((h.added(false), h.phase), ([0.0; 3], phase));
        // Both at once add up.
        let both = Highlight { flash: 1.0, usable: true, phase: std::f32::consts::FRAC_PI_2 };
        let sum = both.added(false);
        assert!(near(sum[0], 1.45) && near(sum[1], 0.35));
    }
}
