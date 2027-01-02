//! A controller in the world (`docs/CONTROLLER.md`): which units its cone holds, and the ground circle its stick moves.
//!
//! **DELIBERATE DEVIATION**: the real client has no controllers.

use std::sync::Arc;

use glam::{Mat4, Vec2, Vec3};
use openstar_lua::targeting::{ConeUnit, TAB_RANGE};
use openstar_lua::Units;

use super::{ray_meets, screen_ray, sees_place, unit_on_ray, WorldSession, WorldTriangles};
use crate::controller::Sticks;
use crate::scene::PickShape;
use crate::telegraph::HIT_RADIUS;

/// How far ahead of the player (m) the ground circle begins with no target in reach.
const AIM_AHEAD: f32 = 10.0;
/// How high over where it was (m) the ground is looked for under the circle, so that it climbs what it is moved onto.
const AIM_CLIMB: f32 = 4.0;

/// How far beside a unit (radians) the crosshair may be and still be on it: a stick does not aim at a small or a distant one
/// as a mouse does. 2 degrees are 35 cm at 10 m.
const CROSSHAIR_SLACK: f32 = 0.035;
/// The same for the unit it was on, so that it does not come and go at the edge.
const CROSSHAIR_HOLDS: f32 = 0.05;

/// How far (radians) the ray from `eye` along `way` goes past a unit standing at `world`, whose model fills the box from `min`
/// to `max`; 0 or less when it goes through. The unit is taken as an upright post as thick as the box is at its thinnest.
fn misses_by(world: &Mat4, (min, max): (Vec3, Vec3), eye: Vec3, way: Vec3) -> f32 {
    let thick = world.transform_vector3(Vec3::X).length() * (max.x - min.x).min(max.z - min.z) / 2.0;
    let middle = (min + max) / 2.0;
    let [foot, top] = [min.y, max.y].map(|y| world.transform_point3(Vec3::new(middle.x, y, middle.z)) - eye);
    // Where on the post it comes closest to the ray.
    let (post, way) = (top - foot, way.normalize_or_zero());
    let (along, across) = (post.dot(way), post.length_squared() - post.dot(way).powi(2));
    let share = if across > 1e-6 { ((along * foot.dot(way) - post.dot(foot)) / across).clamp(0.0, 1.0) } else { 0.0 };
    let to = foot + post * share;
    way.angle_between(to) - (thick / to.length().max(0.1)).atan()
}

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

    /// The unit the crosshair is on, 0 for none: `at` is where it is, as shares of a screen of `size` pixels. First the one it
    /// covers, as the cursor picks, then the one it is closest beside ([`CROSSHAIR_SLACK`]); `was` is the one it was on. `keep`
    /// has to accept it, and the player to see it within `range` metres. What is between the camera and the player is passed over.
    pub fn unit_at_crosshair(
        &self,
        at: (f32, f32),
        size: (u32, u32),
        range: f32,
        was: u32,
        shape: &dyn Fn(&str) -> Option<Arc<PickShape>>,
        keep: &dyn Fn(u32) -> bool,
    ) -> u32 {
        if size.0 == 0 || size.1 == 0 {
            return 0;
        }
        let size = (size.0 as f32, size.1 as f32);
        let (near, far) = screen_ray(&self.camera(), (at.0 * size.0, at.1 * size.1), size);
        let (forward, _) = self.view_ways();
        let all = self.units_drawn();
        let in_reach = |(unit, world, _): &&(u32, Mat4, Arc<str>)| {
            let to = world.w_axis.truncate() - self.position;
            to.length() <= range && to.dot(forward) > -1.0 && keep(*unit)
        };
        let units: Vec<_> = all.iter().filter(in_reach).cloned().collect();
        let world = WorldTriangles { areas: &self.areas, props: &self.collision };
        let seen = |id: u32| {
            let unit = units.iter().find(|u| u.0 == id);
            unit.is_some_and(|u| sees_place(&world, self.position, HIT_RADIUS, u.1.w_axis.truncate()))
        };
        let (on, _) = unit_on_ray(&units, (near, far), shape, &|_| true);
        if on != 0 && seen(on) {
            return on;
        }
        let way = far - near;
        let mut beside: Vec<(f32, u32)> = units
            .iter()
            .filter(|u| u.0 != on)
            .map(|(unit, at, key)| {
                let bounds = shape(key).map_or((Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 2.0, 0.5)), |s| (s.min, s.max));
                (misses_by(at, bounds, near, way), *unit)
            })
            .filter(|(by, unit)| *by <= if *unit == was { CROSSHAIR_HOLDS } else { CROSSHAIR_SLACK })
            .collect();
        beside.sort_by(|a, b| a.0.total_cmp(&b.0));
        beside.into_iter().map(|(_, unit)| unit).find(|&unit| seen(unit)).unwrap_or(0)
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
    fn the_crosshair_may_be_a_little_beside_a_unit() {
        let body = (Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 2.0, 0.5));
        let (eye, unit) = (Vec3::new(0.0, 1.0, 0.0), Mat4::from_translation(Vec3::new(0.0, 0.0, -10.0)));
        let by = |x: f32, y: f32| misses_by(&unit, body, eye, Vec3::new(x, y, -10.0) - eye);
        assert!(by(0.0, 1.0) <= 0.0 && by(0.45, 1.9) <= 0.0, "on it");
        assert!((0.0..CROSSHAIR_SLACK).contains(&by(0.8, 1.0)), "30 cm beside it");
        assert!(by(1.0, 1.0) > CROSSHAIR_SLACK && by(0.0, 3.0) > CROSSHAIR_SLACK);
        // The same all the way up it, at any height.
        assert!((1..20).all(|i| (by(0.8, f32::from(i as u8) / 10.0) - by(0.8, 1.0)).abs() < 2e-3));
        // One as large that is twice as far off looks half as wide.
        let far = Mat4::from_translation(Vec3::new(0.0, 0.0, -20.0));
        assert!(misses_by(&far, body, eye, Vec3::new(0.45, 1.0, -10.0) - eye) > 0.0);
    }

    #[test]
    fn a_stick_has_the_nearest_of_eight_ways() {
        let at = |degrees: f32| eight_ways(Vec2::from_angle(degrees.to_radians()));
        assert_eq!([0.0, 22.0, 23.0, 67.0, 68.0, 90.0].map(at), [(0, 1), (0, 1), (1, 1), (1, 1), (1, 0), (1, 0)]);
        assert_eq!([180.0, 225.0, 270.0, 315.0].map(at), [(0, -1), (-1, -1), (-1, 0), (-1, 1)]);
        assert_eq!(eight_ways(Vec2::ZERO), (0, 0));
    }
}
