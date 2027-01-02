//! A controller in the world (`docs/CONTROLLER.md`): which units its cone holds, and the ground circle its stick moves.
//!
//! **DELIBERATE DEVIATION**: the real client has no controllers.

use glam::{Vec2, Vec3};
use openstar_lua::targeting::{ConeUnit, TAB_RANGE};
use openstar_lua::Units;

use super::{ray_meets, sees_place, WorldSession, WorldTriangles};
use crate::controller::Sticks;
use crate::telegraph::HIT_RADIUS;

/// How far ahead of the player (m) the ground circle begins with no target in reach.
const AIM_AHEAD: f32 = 10.0;
/// How high over where it was (m) the ground is looked for under the circle, so that it climbs what it is moved onto.
const AIM_CLIMB: f32 = 4.0;

/// The nearest of the eight ways the move keys have, as `(ahead, side)`, for a stick's way (`x` right, `y` forward).
pub(super) fn eight_ways(go: Vec2) -> (i32, i32) {
    if go == Vec2::ZERO {
        return (0, 0);
    }
    // cos 67.5°: an eighth of the circle to each way.
    let of = |v: f32| if v.abs() > 0.382_683_43 { v.signum() as i32 } else { 0 };
    let way = go.normalize();
    (of(way.y), of(way.x))
}

impl WorldSession {
    /// The controller's sticks for this frame.
    pub fn set_pad(&mut self, sticks: Sticks) {
        self.pad = sticks;
    }

    /// The way the camera looks along the ground, and the right of it.
    fn view_ways(&self) -> (Vec3, Vec3) {
        let look = self.camera().forward * Vec3::new(1.0, 0.0, 1.0);
        let yaw = self.camera.facing();
        // Straight down there is no such way: then the figure's.
        let forward = look.try_normalize().unwrap_or(Vec3::new(-yaw.sin(), 0.0, -yaw.cos()));
        (forward, Vec3::new(-forward.z, 0.0, forward.x))
    }

    /// The drawn units `keep` accepts that the player sees, each by its angle from the way the camera looks.
    pub fn cone_units(&self, keep: &dyn Fn(u32) -> bool) -> Vec<ConeUnit> {
        let (forward, right) = self.view_ways();
        let world = WorldTriangles { areas: &self.areas, props: &self.collision };
        let near = self.entities.placements().into_iter().filter_map(|p| {
            let at = p.world.w_axis.truncate();
            let to = at - self.position;
            (to.length() <= TAB_RANGE && keep(p.unit)).then(|| {
                (at, ConeUnit { id: p.unit, angle: to.dot(right).atan2(to.dot(forward)), distance: to.length() })
            })
        });
        near.filter(|(at, _)| sees_place(&world, self.position, HIT_RADIUS, *at)).map(|(_, u)| u).collect()
    }

    /// The armed ground circle under a controller: it begins at the target, or ahead of the player, goes as the right
    /// stick is tilted, and stays in the spell's range.
    pub(super) fn aim_with_pad(&mut self, units: Option<&Units>, dt: f32) {
        let Some((units, range)) = units.filter(|_| self.pad.active).and_then(|u| Some((u, u.reticle_range()?))) else {
            self.pad_aim = None;
            return;
        };
        let (forward, right) = self.view_ways();
        let reach = (range + HIT_RADIUS - 0.5).max(1.0);
        let at = self.pad_aim.unwrap_or_else(|| {
            let target = units.player_target();
            let placed = self.entities.placements().into_iter().find(|p| target != 0 && p.unit == target);
            let there = placed.map(|p| p.world.w_axis.truncate()).filter(|at| at.distance(self.position) <= reach);
            there.unwrap_or(self.position + forward * AIM_AHEAD.min(reach))
        });
        let at = at + (forward * self.pad.aim.y + right * self.pad.aim.x) * self.pad.aim_speed * dt;
        let off = ((at - self.position) * Vec3::new(1.0, 0.0, 1.0)).clamp_length_max(reach);
        let over = Vec3::new(self.position.x + off.x, at.y + AIM_CLIMB, self.position.z + off.z);
        let world = WorldTriangles { areas: &self.areas, props: &self.collision };
        let ground = ray_meets(&world, (over, over - Vec3::Y));
        self.pad_aim = Some(ground.map_or(over - Vec3::Y * AIM_CLIMB, Vec3::from_array));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stick_has_the_nearest_of_eight_ways() {
        let at = |degrees: f32| eight_ways(Vec2::from_angle(degrees.to_radians()));
        assert_eq!([0.0, 22.0, 23.0, 67.0, 68.0, 90.0].map(at), [(0, 1), (0, 1), (1, 1), (1, 1), (1, 0), (1, 0)]);
        assert_eq!([180.0, 225.0, 270.0, 315.0].map(at), [(0, -1), (-1, -1), (-1, 0), (-1, 1)]);
        assert_eq!(eight_ways(Vec2::ZERO), (0, 0));
    }
}
