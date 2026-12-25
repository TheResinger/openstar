//! The units in stealth as [`crate::scene`] draws them: see-through ([`openstar_rules::stealth`], driven by 0x08F5).
//!
//! **PROVISIONAL**, not drawn: the distortion of what is behind the unit ([`Look::distortion`], the client's distortion
//! pass, `spec/rules/spell-animation.md` §5.1).
//!
//! `OPENSTAR_WORLD_STEALTH=1` holds the offline player in stealth, to capture it.
//!
//! [`openstar_rules::stealth`]: openstar_lua::openstar_rules::stealth
//! [`Look::distortion`]: openstar_lua::openstar_rules::stealth::Look

use std::collections::HashMap;
use std::time::Instant;

use glam::Vec3;
use openstar_lua::openstar_rules::faction::HOSTILE;
use openstar_lua::openstar_rules::stealth::{Seen, Stealth};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::Units;

struct Hidden {
    stealth: Stealth,
    /// Where it was last frame, and its speed since.
    at: Option<Vec3>,
    speed: f32,
    opacity: f32,
}

/// The units in stealth, or fading out of it.
pub struct Stealths {
    units: HashMap<u32, Hidden>,
    clock: Instant,
    held: bool,
}

impl Stealths {
    pub fn new() -> Stealths {
        Stealths { units: HashMap::new(), clock: Instant::now(), held: std::env::var_os("OPENSTAR_WORLD_STEALTH").is_some() }
    }

    /// `dt` seconds on; `drawn` are the units there are with where each is, `player` the one shown as the
    /// player's.
    pub fn tick(
        &mut self,
        dt: f32,
        units: Option<&Units>,
        player: Option<u32>,
        drawn: impl Iterator<Item = (u32, Vec3)>,
    ) {
        let now_ms = self.clock.elapsed().as_millis() as u32;
        let (own, held) = (units.and_then(Units::controlled_unit), self.held);
        let fallback = Formulas::default();
        let formulas = units.map_or(&fallback, |u| u.formulas());
        let mut there = HashMap::new();
        for (unit, at) in drawn {
            let is_own = Some(unit) == player || Some(unit) == own;
            let stealthed = units.and_then(|u| u.get(unit).map(|u| u.stealthed)).unwrap_or(false) || (held && is_own);
            let mut h = match self.units.remove(&unit) {
                Some(h) => h,
                None if stealthed => Hidden { stealth: Stealth::enter(now_ms), at: None, speed: 0.0, opacity: 1.0 },
                None => continue,
            };
            h.stealth.turn(stealthed, now_ms);
            // **PROVISIONAL**: of its movement drawn, where the client has the unit's velocity (`+0x1120`).
            if let Some(was) = h.at.filter(|_| dt > 0.0) {
                h.speed = (at - was).length() / dt;
            }
            h.at = Some(at);
            let hostile = || units.zip(own.or(player)).is_some_and(|(u, me)| u.disposition(me, unit) == HOSTILE);
            let seen = if is_own { Seen::Own } else if hostile() { Seen::Hostile } else { Seen::Friendly };
            if let Some(look) = h.stealth.look(formulas, seen, h.speed, now_ms) {
                h.opacity = look.opacity;
                there.insert(unit, h);
            }
        }
        self.units = there;
    }

    /// The opacity `unit` is drawn with.
    pub fn opacity(&self, unit: u32) -> f32 {
        self.units.get(&unit).map_or(1.0, |h| h.opacity)
    }

    /// Forget every unit (a world change).
    pub fn clear(&mut self) {
        self.units.clear();
    }
}
