//! Riding the units that carry who stands on them, as lifts and cargo lifters do (`spec/rules/locomotion.md` §1.2).

use glam::Vec3;
use openstar_lua::Units;

use super::WorldSession;
use crate::entities::Frame;

/// How long a fall, or what is left of a jump past its time in the air, keeps the platform (`FUN_1403a25c0`), s.
const KEPT_IN_AIR: f32 = 0.5;

/// The platform the figure is on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Aboard {
    pub unit: u32,
    /// Where the figure is in its space.
    local: Vec3,
    /// How the platform was turned when it last took the figure along.
    yaw: f32,
}

/// What the figure does that says whether it keeps the platform it is on.
#[derive(Debug, Clone, Copy, Default)]
struct Footing {
    swims: bool,
    grounded: bool,
    /// The platform under it, of one that stands.
    under: Option<u32>,
    /// How long ago it jumped, and how long a jump is in the air; `None` with no jump.
    jump: Option<(f32, f32)>,
    /// How long it has been falling.
    falling: f32,
}

/// The platform of a figure that was on `was` (`FUN_1403a25c0`, its end): what it stands on, and in the air the last one
/// until the jump or the fall has gone on for too long.
fn choose(was: Option<u32>, f: Footing) -> Option<u32> {
    match f {
        Footing { swims: true, .. } => None,
        Footing { grounded: true, under, .. } => under,
        Footing { jump: Some((since, airtime)), .. } => was.filter(|_| since <= airtime + KEPT_IN_AIR),
        Footing { falling, .. } => was.filter(|_| falling <= KEPT_IN_AIR),
    }
}

impl WorldSession {
    /// Before the figure moves: take the units it collides with to this frame, and the figure along with the one it is on.
    pub(super) fn ride_platform(&mut self, units: Option<&Units>) {
        // What somebody else moves with the player in it, as a taxi: a frame behind it, the camera would shake.
        let riding = units.zip(self.unit).and_then(|(units, player)| units.get(player).map(|p| p.riding.0));
        self.entities.tick_solids(riding.filter(|&v| v != 0 && self.steered() != Some(v)));
        self.collision.set_units(self.entities.solids());
        let Some(aboard) = self.platform else { return };
        // A spell's move, and a vehicle somebody else steers, go their own way in the world.
        let Some(frame) = self.entities.frame(aboard.unit).filter(|_| self.has_control() && !self.forced.is_under_way()) else {
            self.platform = None;
            return;
        };
        self.position = frame.to_world.transform_point3(aboard.local);
        self.body.position = self.position;
        // PROVISIONAL: that the view turns with the platform, as the facing does, was not read.
        let turned = frame.yaw - aboard.yaw;
        self.yaw += turned;
        self.camera.turn_along(turned);
        self.platform = Some(Aboard { yaw: frame.yaw, ..aboard });
    }

    /// Once the figure has moved: what it is on from here.
    pub(super) fn choose_platform(&mut self, airtime: f32) {
        let was = self.platform.map(|p| p.unit);
        let grounded = self.body.grounded;
        let under = if grounded { self.collision.platform_under(&self.areas, &self.mover, self.body.position) } else { None };
        let footing = Footing {
            swims: self.swimming.on,
            grounded,
            under,
            jump: self.jumping.then(|| (self.jumped_at.elapsed().as_secs_f32(), airtime)),
            falling: self.air_time,
        };
        let now = choose(was, footing).filter(|_| self.has_control() && !self.forced.is_under_way());
        if let Some(left) = was.filter(|_| was != now) {
            // It goes on with the speed the platform gave it.
            if let Some(Frame { velocity, .. }) = self.entities.frame(left) {
                self.velocity += Vec3::new(velocity.x, 0.0, velocity.z);
                if !grounded {
                    self.body.fall_speed += velocity.y;
                }
            }
        }
        if was != now {
            log::debug!(target: "move", "platform {was:?} -> {now:?} at {:.2?}", self.position);
        }
        self.platform = now.and_then(|unit| {
            let frame = self.entities.frame(unit)?;
            Some(Aboard { unit, local: frame.to_world.inverse().transform_point3(self.position), yaw: frame.yaw })
        });
    }

    /// The space the figure's place is told to the server in, with its unit: the platform's, or the world's.
    pub(super) fn told_in(&self) -> Option<(u32, Frame)> {
        let unit = self.platform?.unit;
        Some((unit, self.entities.frame(unit)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_platform_is_kept_through_a_jump_and_a_short_fall() {
        let on = |f| choose(Some(7), f);
        assert_eq!(on(Footing { grounded: true, under: Some(7), ..Default::default() }), Some(7));
        assert_eq!(on(Footing { grounded: true, under: Some(8), ..Default::default() }), Some(8));
        // Down on the ground, or in the water, it is on none.
        assert_eq!(on(Footing { grounded: true, ..Default::default() }), None);
        assert_eq!(on(Footing { swims: true, ..Default::default() }), None);
        assert_eq!(on(Footing { falling: 0.4, ..Default::default() }), Some(7));
        assert_eq!(on(Footing { falling: 0.6, ..Default::default() }), None);
        assert_eq!(on(Footing { jump: Some((1.2, 0.8)), falling: 1.2, ..Default::default() }), Some(7));
        assert_eq!(on(Footing { jump: Some((1.4, 0.8)), ..Default::default() }), None);
        // None is come by in the air.
        assert_eq!(choose(None, Footing::default()), None);
    }
}
