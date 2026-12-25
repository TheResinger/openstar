//! How a unit in stealth is drawn (`spec/rules/spell-effects.md` §9): it fades to a part of its opacity over a second and
//! back when it comes out (`FUN_140459330`; `unit + 0x54` and `+ 0x210`).

use crate::Formulas;

/// The `GameFormula` rows `FUN_140459330` reads, and what it takes without them.
const OWN_OPACITY: (u32, f32) = (748, 0.3);
const FRIENDLY_OPACITY: (u32, f32) = (466, 0.6);
const HOSTILE_OPACITY: (u32, f32) = (467, 0.2);
const FADE_MS: (u32, u32) = (468, 1000);
/// How much a hostile unit distorts what is behind it as it fades, and by its speed in stealth: the speed past the
/// threshold times the scale, between the row's two bounds.
const HOSTILE_FADE_DISTORTION: (u32, f32) = (469, 0.3);
const SPEED_SCALE: (u32, f32) = (470, 0.1);
const SPEED_BOUNDS: (u32, [f32; 2]) = (471, [1.0, 0.0]);
const SPEED_THRESHOLD: (u32, f32) = (752, 2.0);
const OWN_DISTORTION: (u32, f32) = (753, 0.5);
const FRIENDLY_DISTORTION: (u32, f32) = (754, 0.2);

/// What the unit is to the player who looks at it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seen {
    /// The player, or what the player controls.
    Own,
    Friendly,
    Hostile,
}

/// `unit + 0x54`, but for 0, a unit neither in stealth nor on its way out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Leaving,
    Entering,
    In,
}

/// A unit's stealth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stealth {
    phase: Phase,
    /// The clock when it last changed (`unit + 0x210`).
    since_ms: u32,
}

/// How its model is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// The model's `+0xc8`.
    pub opacity: f32,
    /// The model's `+0xcc`: how much it distorts what is behind it.
    pub distortion: f32,
}

impl Stealth {
    /// The unit goes into stealth (`FUN_14047dcf0`).
    pub fn enter(now_ms: u32) -> Stealth {
        Stealth { phase: Phase::Entering, since_ms: now_ms }
    }

    pub fn leaving(self) -> bool {
        self.phase == Phase::Leaving
    }

    /// It goes into stealth, or out of it.
    pub fn turn(&mut self, stealthed: bool, now_ms: u32) {
        if self.leaving() == stealthed {
            *self = Stealth { phase: if stealthed { Phase::Entering } else { Phase::Leaving }, since_ms: now_ms };
        }
    }

    /// How it is drawn at `now_ms`, moving at `speed` m/s; `None` once it is out of stealth and seen as any other.
    pub fn look(&mut self, f: &Formulas, seen: Seen, speed: f32, now_ms: u32) -> Option<Look> {
        let float = |(row, fallback)| f.float(row, 0, fallback);
        let (least, fading, there) = match seen {
            Seen::Own => (float(OWN_OPACITY), 0.0, float(OWN_DISTORTION)),
            Seen::Friendly => (float(FRIENDLY_OPACITY), 0.0, float(FRIENDLY_DISTORTION)),
            Seen::Hostile => {
                let (row, [most, least]) = SPEED_BOUNDS;
                let by_speed = (speed - float(SPEED_THRESHOLD)).max(0.0) * float(SPEED_SCALE);
                let by_speed = by_speed.min(f.float(row, 0, most)).max(f.float(row, 1, least));
                (float(HOSTILE_OPACITY), float(HOSTILE_FADE_DISTORTION), by_speed)
            }
        };
        let through = now_ms.wrapping_sub(self.since_ms) as f32 / f.int(FADE_MS.0, 0, FADE_MS.1) as f32;
        let through = through.clamp(0.0, 1.0);
        let depth = match self.phase {
            Phase::In => return Some(Look { opacity: least, distortion: there }),
            Phase::Entering => through,
            Phase::Leaving => 1.0 - through,
        };
        match self.phase {
            Phase::Leaving if depth == 0.0 => return None,
            Phase::Entering if depth == 1.0 => self.phase = Phase::In,
            _ => {}
        }
        Some(Look { opacity: 1.0 - depth * (1.0 - least), distortion: depth * fading })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_fades_in_and_out_over_a_second() {
        let f = Formulas::default();
        let mut s = Stealth::enter(100);
        assert_eq!(s.look(&f, Seen::Own, 0.0, 100), Some(Look { opacity: 1.0, distortion: 0.0 }));
        assert!((s.look(&f, Seen::Own, 0.0, 600).unwrap().opacity - 0.65).abs() < 1e-6);
        assert!((s.look(&f, Seen::Own, 0.0, 1100).unwrap().opacity - 0.3).abs() < 1e-6);
        assert_eq!(s.look(&f, Seen::Own, 0.0, 1200), Some(Look { opacity: 0.3, distortion: 0.5 }));
        s.turn(true, 5000);
        assert_eq!(s.look(&f, Seen::Own, 0.0, 5000).unwrap().opacity, 0.3);
        s.turn(false, 5000);
        assert!((s.look(&f, Seen::Own, 0.0, 5000).unwrap().opacity - 0.3).abs() < 1e-6);
        assert!((s.look(&f, Seen::Own, 0.0, 5500).unwrap().opacity - 0.65).abs() < 1e-6);
        assert_eq!(s.look(&f, Seen::Own, 0.0, 6000), None);
    }

    #[test]
    fn an_enemy_shows_more_the_faster_it_goes() {
        let f = Formulas::default();
        let mut s = Stealth { phase: Phase::In, since_ms: 0 };
        let mut at = |speed| s.look(&f, Seen::Hostile, speed, 0).unwrap().distortion;
        assert_eq!((at(0.0), at(2.0)), (0.0, 0.0));
        assert!((at(7.0) - 0.5).abs() < 1e-6 && at(90.0) == 1.0);
    }
}
