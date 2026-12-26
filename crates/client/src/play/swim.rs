//! The player in the water (`spec/rules/swimming.md`): the depth of it where they are, the swim that takes the walk's
//! place, how the figure lies in it, and what it does to one that only wades. The rules are
//! [`openstar_lua::openstar_rules::swim`]'s.
//!
//! **PROVISIONAL**, not done: a slide down steep ground under water takes no notice of it, and a vehicle that flies is not told
//! from one that does not.

use super::*;
use crate::water::{self, WaterTables};
use openstar_lua::openstar_rules::swim::{self, Extent, Footing, Lie, Wading, Water, STATE_IN_WATER, STATE_PITCH};
use openstar_vfs::area::WaterPoint;

/// How far under a unit its ground is looked for. Past that the water is deep whatever is below.
const GROUND_BELOW: f32 = 200.0;
/// The longest step of a swim: the forces at the surface are stiff.
const LONGEST_STEP: f32 = 1.0 / 60.0;
/// Water where there is none: too far below to be in.
const NO_WATER: f32 = -1e6;

/// The player in the water, from frame to frame.
#[derive(Debug, Clone)]
pub(super) struct Swimming {
    /// `SetMode` 1 (unit `+0x1088`).
    pub on: bool,
    /// The jump key is down (`DAT_140c89a90`), which rises in the water. The jump's own flag is spent by the leap.
    pub rise: bool,
    /// The unit's middle and draught, and whether its legs play what is laid down to swim ([`Scene::unit_afloat`]).
    pub extent: Extent,
    pub lies: bool,
    /// How the figure lies, and how far it is drawn above where it is.
    pub lie: Lie,
    pub lift: f32,
    /// For how long nothing it touches has been in its way (controller `+0xac`).
    free: f32,
    pub tables: Option<Arc<WaterTables>>,
}

impl Default for Swimming {
    fn default() -> Swimming {
        // A human's, until the figure is there.
        let extent = Extent { middle: 1.243, draught: 1.526 };
        Swimming { on: false, rise: false, extent, lies: false, lie: Lie::default(), lift: 0.0, free: 0.0, tables: None }
    }
}

impl Swimming {
    pub fn mode(&self) -> u32 {
        if self.on { swim::MODE_SWIM } else { 0 }
    }

    /// The lean of the figure and the height it leans about, for [`Scene::set_world_player`].
    pub fn lean(&self) -> (f32, f32) {
        (self.lie.pitch - self.lie.lay, self.extent.middle)
    }
}

/// The water and the ground where a unit is.
#[derive(Debug, Clone, Copy)]
pub(super) struct Depth {
    pub water: Water,
    /// Far below for none.
    pub ground: f32,
}

impl WorldSession {
    /// The highest sheet of water at `at`, over it or under it, and none for a point under its cell's ground.
    pub(super) fn sheet_at(&self, at: Vec3) -> Option<WaterPoint> {
        let id = area::tile_at(at.x, at.z)?;
        water::water_at(self.areas.get(&id)?, [area::tile_origin(id.0), area::tile_origin(id.1)], at)
    }

    /// The height of the water at `at`, `None` where there is none.
    pub(super) fn water_at(&self, at: Vec3) -> Option<f32> {
        self.sheet_at(at).map(|w| w.height)
    }

    /// The water and the ground of a unit whose feet are at `feet` and whose middle is `middle` above them, from where the
    /// client asks for them (`0x1403a4be0`, `0x1403a5930`).
    fn depth(&self, feet: Vec3, middle: f32) -> Depth {
        let from = feet + Vec3::Y * middle;
        let world = WorldTriangles { areas: &self.areas, props: &self.collision };
        let ground = floor_under(&world, from, GROUND_BELOW).unwrap_or(from.y - GROUND_BELOW);
        let ms = self.started.elapsed().as_millis() as u32;
        let water = self.sheet_at(from).map_or(Water::still(NO_WATER), |w| {
            let [x, z] = self.swimming.tables.as_ref().map_or([0.0; 2], |t| t.current(&w, ms));
            Water { surface: w.height, normal: w.normal, current: [x, 0.0, z] }
        });
        Depth { water, ground }
    }

    /// What the water where the player stands does to them, dry for what rides over it.
    pub(super) fn wading(&self, drive: &Drive) -> Wading {
        // Without water in reach the ground need not be looked for.
        if drive.skims_water || self.water_at(self.position + Vec3::Y * self.swimming.extent.middle).is_none() {
            return Wading::DRY;
        }
        let depth = self.depth(self.position, self.swimming.extent.middle);
        Wading::new(self.position.y, depth.ground, &depth.water, &self.swimming.extent)
    }

    /// The move of a swimmer (`FUN_1403a25c0`): `ahead` and `side` along the way the camera's base looks, up or down as that
    /// does, `rise` with the jump key or against it. At most 1 long.
    pub(super) fn swim_way(&self, ahead: i32, side: i32, rise: i32) -> Vec3 {
        let (yaw, pitch) = (self.camera.facing(), self.camera.pitch());
        let ((sy, cy), (sp, cp)) = (yaw.sin_cos(), pitch.sin_cos());
        let forward = Vec3::new(-sy * cp, sp, -cy * cp);
        let way = forward * ahead as f32 + Vec3::new(cy, 0.0, -sy) * side as f32;
        (way + Vec3::Y * rise as f32).clamp_length_max(1.0)
    }

    /// Swim for `dt` toward the velocity `wanted`. `launch` is the speed a leap out of the water adds.
    pub(super) fn swim(&mut self, wanted: Vec3, drive: &Drive, launch: f32, dt: f32) {
        let extent = self.swimming.extent;
        let mut left = dt;
        let mut v = Vec3::new(self.velocity.x, self.body.fall_speed, self.velocity.z);
        while left > 1e-6 {
            let h = left.min(LONGEST_STEP);
            left -= h;
            let feet = self.body.position;
            let Depth { water, .. } = self.depth(feet, extent.middle);
            if self.jump && drive.jumps && swim::leaps(feet.y, v.y, water.surface, &extent) {
                v.y += launch;
                (self.swimming.on, self.jump) = (false, false);
                (self.jumping, self.double_jumped, self.jumped_at) = (true, false, Instant::now());
                break;
            }
            let to = swim::steer(wanted.to_array(), feet.y, &water, &extent, self.jump && drive.jumps, drive.gravity);
            self.move_target = Vec3::from_array(to);
            let bearing = swim::bearing(feet.y, &water, &extent, drive.gravity);
            let (next, by) = swim::swim_step(v.to_array(), to, water.carries(), bearing, self.swimming.free, h);
            v = Vec3::from_array(next);
            let world = WorldTriangles { areas: &self.areas, props: &self.collision };
            let touched = self.mover.swim(&mut self.body, &mut v, Vec3::from_array(by) * h, &world);
            self.swimming.free = if touched { 0.0 } else { self.swimming.free + h };
        }
        self.velocity = Vec3::new(v.x, 0.0, v.z);
        self.body.fall_speed = v.y;
        log::trace!(target: "move", "swim at {:.2?} v {v:.2?} toward {:.2?}", self.body.position, self.move_target);
    }

    /// Whether the player swims from here on, once they have moved. `moves`: a move is held.
    pub(super) fn go_in_or_out(&mut self, drive: &Drive, airtime: f32, moves: bool) {
        // One that has just jumped does not go in while it rises.
        let since = self.jumped_at.elapsed().as_secs_f32();
        let rises = self.jumping && since < airtime * 0.5 && self.body.fall_speed >= 0.0;
        let extent = self.swimming.extent;
        let was = self.swimming.on;
        self.swimming.on = !drive.skims_water && !rises && {
            let surface = self.water_at(self.body.position + Vec3::Y * extent.middle);
            surface.is_some_and(|y| y > self.body.position.y) && {
                let Depth { water, ground } = self.depth(self.body.position, extent.middle);
                swim::swims(self.body.position.y, ground, water.surface, &extent, moves)
            }
        };
        if self.swimming.on == was {
            return;
        }
        log::debug!(target: "move", "{} at {:.2?}", if was { "out of the water" } else { "swims" }, self.body.position);
        if self.swimming.on {
            let at = Body { position: self.body.position, fall_speed: self.swim_speed_up(), ..Default::default() };
            (self.body, self.slide, self.falling, self.air_time) = (at, None, None, 0.0);
            (self.jumping, self.double_jumped, self.swimming.free) = (false, false, 0.0);
        } else {
            self.jump = false;
        }
    }

    /// The speed up the player goes into the water with.
    fn swim_speed_up(&self) -> f32 {
        if self.body.grounded { self.rise() } else { self.body.fall_speed }
    }

    /// Turn the figure in the water for a frame and say what its legs do. `faced`: how far the facing has turned.
    pub(super) fn lie_in_water(&mut self, moves: bool, drive: &Drive, faced: f32, dead: bool, dt: f32) -> Motion {
        let (sy, cy) = self.yaw.sin_cos();
        let to = if moves { self.move_target } else { Vec3::ZERO };
        let local = (to.dot(Vec3::new(cy, 0.0, -sy)), to.y, to.dot(Vec3::new(-sy, 0.0, -cy)));
        let (lie, turn, backs) = Lie::toward(local, drive.water.0 * drive.speed, self.swimming.lies);
        let motion = match swim::gear(drive.water, to.length(), backs) {
            0 | 1 => Motion::Backward,
            locomotion::GEAR_IDLE => Motion::Stand,
            3 => Motion::Walk,
            _ => Motion::Run,
        };
        let held = if moves {
            self.body_turn.moves(&self.stance);
            false
        } else {
            self.body_turn.stand(faced, dt, motion == Motion::Stand && !dead, false, &self.stance)
        };
        if !held {
            self.body_turn.offset = ease_angle(self.body_turn.offset, turn, dt, swim::TURN_RATE);
        }
        self.swimming.lie.ease(lie, dt);
        self.turn_pose = TurnPose::of(&self.body_turn, 0.0, if moves { STATE_PITCH | 0x2 } else { STATE_PITCH }, true);
        motion
    }

    /// Ease the figure back to standing up straight on land, and keep it off the bottom in the water.
    pub(super) fn settle_figure(&mut self, dt: f32) {
        if !self.swimming.on {
            self.swimming.lie.ease(Lie::default(), dt);
            if self.swimming.lift == 0.0 {
                return;
            }
        }
        let ground = self.swimming.on.then(|| self.depth(self.position, self.swimming.extent.middle).ground);
        self.swimming.lift = swim::lift(self.swimming.lift, self.position.y, ground, self.swimming.on, dt);
        if self.swimming.lift < 1e-3 {
            self.swimming.lift = 0.0;
        }
    }

    /// The state bits of a swimmer (`FUN_1403a25c0`): it is neither on the ground nor in the air.
    pub(super) fn swim_state(&self) -> u32 {
        const STILL: f32 = 1e-10;
        let velocity = Vec3::new(self.velocity.x, self.body.fall_speed, self.velocity.z);
        let mut state = STATE_PITCH;
        if velocity.length_squared() < STILL && !self.move_input {
            state |= 0x1;
        }
        if self.move_input && self.move_target.length_squared() > STILL {
            state |= 0x2;
        }
        state
    }

    /// Whether the feet of the player are under water, `STATE_IN_WATER`.
    pub(super) fn wet(&self) -> u32 {
        let surface = self.water_at(self.position + Vec3::Y * self.swimming.extent.middle);
        if surface.is_some_and(|y| self.position.y < y) { STATE_IN_WATER } else { 0 }
    }

    /// How deep the unit whose feet are at `at` and whose middle is `middle` above them stands in the water, for its steps.
    pub(super) fn footing(&self, at: Vec3, middle: f32) -> Footing {
        let Some(surface) = self.water_at(at + Vec3::Y * middle) else { return Footing::Dry };
        if surface <= at.y {
            return Footing::Dry;
        }
        Footing::new(at.y, self.depth(at, middle).ground, Some(surface), middle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_laid_figure_floats_on_its_front_round_its_middle() {
        use crate::scene::leaning;
        let lies = Swimming { lie: Lie { pitch: 0.0, lay: std::f32::consts::FRAC_PI_2 }, ..Swimming::default() };
        // Facing north (-z): the head ahead, the feet behind, at the height of the middle.
        let to = leaning(Vec3::ZERO, 0.0, lies.lean());
        let (head, feet) = (to.transform_point3(Vec3::Y * 2.243), to.transform_point3(Vec3::ZERO));
        assert!((head - Vec3::new(0.0, 1.243, -1.0)).length() < 1e-4, "{head}");
        assert!((feet - Vec3::new(0.0, 1.243, 1.243)).length() < 1e-4, "{feet}");
        // Its front faces down.
        assert!((to.transform_vector3(Vec3::NEG_Z) - Vec3::NEG_Y).length() < 1e-4);
    }
}
