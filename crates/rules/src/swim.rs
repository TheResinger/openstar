//! How a unit swims (`spec/rules/swimming.md`): when the player's controller goes into the water and comes out of it,
//! what it does with the move there, what bears the unit up, and how the body lies in the water. Read from
//! `FUN_1403a25c0` (the player's controller), `FUN_1407ba940` (its physics) and `FUN_1405b5070` (every unit's body).
//!
//! Vectors are the world's, x, y (up) and z; speeds m/s, angles radians.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use crate::locomotion;

/// `SetMode`'s value for a unit that swims (unit `+0x1088`).
pub const MODE_SWIM: u32 = 1;
/// The state bits of the water (unit `+0x1070`): turned in three dimensions, and with its feet under the surface.
pub const STATE_PITCH: u32 = 0x80;
pub const STATE_IN_WATER: u32 = 0x200;

/// A player's walk and run in the water (`Race.walkWater`, the same for every race, and `DAT_140b21328[1]`).
pub const PLAYER_WATER_SPEEDS: (f32, f32) = (2.25, 6.0);

/// The controller's drag on land and in the water (the console variables at `0x140c44860` and `0x140c448d0`).
const LAND_CONTROL: f32 = 0.25;
const WATER_CONTROL: f32 = 3.0;
/// How much more of it there is a metre under the place the body floats at.
const FLOAT_CONTROL: f32 = 7.0;
/// The most the controller takes of it (`DAT_140c54a08`).
const MOST_CONTROL: f32 = 10.0;
/// How much of gravity bears up a body a metre under the place it floats at.
const FLOAT: f32 = 0.5;
/// How much of the current a swimmer goes with (the console variable at `0x140c44ca0`).
const CURRENT: f32 = 0.75;
/// A climb or a dive slower than this is none.
const LEAST_CLIMB: f32 = 0.25;
/// What the physics add to the pull, times the speed across it, for its first half second (`FUN_1407ba940`).
const PUSH: f32 = 1.33;
/// How far ahead a step looks (`FUN_1407bb5f0`).
const LEAD: f32 = 0.05;
/// Below this a squared speed is none (`DAT_140c44798`).
const STILL_SQ: f32 = 1e-10;

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn len(a: [f32; 3]) -> f32 {
    dot(a, a).sqrt()
}

/// The two heights of a unit the water goes by, at its size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Extent {
    /// Its middle, about which the body turns (`+0x570`).
    pub middle: f32,
    /// How deep it stands in the water when it floats, and the depth it swims from (`+0x574`).
    pub draught: f32,
}

impl Extent {
    /// Of a model's two heights (`.m3` header `0x388` and `0x38C`), a player's `Race.swimWaterDepth` and the unit's size
    /// (`0x140468fc6` to `0x14046904b`).
    pub fn new(middle: f32, draught: f32, race_depth: Option<f32>, size: f32) -> Extent {
        let draught = race_depth.map_or(draught, |d| (d * 1.8).min(draught));
        Extent { middle: middle.max(0.5) * size, draught: draught * size }
    }
}

/// The water over a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Water {
    /// The height of its surface, and which way that faces.
    pub surface: f32,
    pub normal: [f32; 3],
    /// How it flows, across.
    pub current: [f32; 3],
}

impl Water {
    /// Still and level.
    pub fn still(surface: f32) -> Water {
        Water { surface, normal: [0.0, 1.0, 0.0], current: [0.0; 3] }
    }

    /// How much of a fall it is, 0 to 1: a steep sheet that flows (`0x1403a4fa6` to `0x1403a4fe9`).
    fn fall(&self) -> f32 {
        let steep = 1.0 - self.normal[1];
        if steep < 0.1 || dot(self.current, self.current) < 1.0 { 0.0 } else { (steep * 2.0).clamp(0.0, 1.0) }
    }

    /// The current a swimmer goes with.
    pub fn carries(&self) -> [f32; 3] {
        self.current.map(|c| c * CURRENT)
    }
}

/// Whether the unit whose feet are at height `feet`, over ground at `ground`, swims (`0x1403a5999` to `0x1403a5a43`): in
/// water deeper than it floats in, or, with a move held, as soon as it stands in it to its middle.
pub fn swims(feet: f32, ground: f32, surface: f32, extent: &Extent, moves: bool) -> bool {
    surface > feet && surface - ground > extent.draught || moves && surface > feet + extent.middle
}

/// What the water makes of the move a swimmer asks for, `wanted` (m/s), and its climbing speed so far. `leaps`: a jump
/// is asked for and not made yet. `gravity` is the unit's own.
pub fn steer(wanted: [f32; 3], feet: f32, water: &Water, extent: &Extent, leaps: bool, gravity: f32) -> [f32; 3] {
    let mut m = wanted;
    // Near the surface a dive no steeper than 45° goes along it.
    if m[1] < 0.0 && water.surface < feet + 3.0 * extent.middle {
        let speed = len(m);
        let across = (m[0] * m[0] + m[2] * m[2]).sqrt();
        if m[1] > -speed * FRAC_PI_4.cos() {
            let k = speed * 0.995 / across;
            m = [m[0] * k, speed * 0.1, m[2] * k];
        }
    }
    // A climb ends where the body floats, with its speed along the surface instead.
    let top = feet + extent.draught;
    if !leaps && m[1] > 0.0 && water.surface < top + m[1] {
        let across_sq = m[0] * m[0] + m[2] * m[2];
        let climb = (water.surface - top).max(0.0);
        if across_sq > STILL_SQ {
            let k = ((dot(m, m) - climb * climb) / across_sq).max(0.0).sqrt();
            (m[0], m[2]) = (m[0] * k, m[2] * k);
        }
        m[1] = climb;
    }
    // Nobody swims up a fall.
    let fall = water.fall();
    if fall > 0.0 {
        m[1] = m[1].min(gravity / (fall * 10.0));
    }
    if m[1].abs() < LEAST_CLIMB {
        m[1] = 0.0;
    }
    m
}

/// Whether a swimmer that asks for a jump leaps out of the water now: its feet no deeper than twice its middle, and not
/// sinking (`0x1403a4e7e`).
pub fn leaps(feet: f32, climb: f32, surface: f32, extent: &Extent) -> bool {
    surface < feet + 2.0 * extent.middle && climb >= 0.0
}

/// What bears a swimmer up or pulls it down (m/s²), and how fast it takes on the speed of the move and the water
/// (`0x1403a4f7c` to `0x1403a5116`). It floats with the surface at its draught: up to a metre deeper it is borne up, deeper
/// than that nothing moves it, and higher it falls the more it is out of the water.
pub fn bearing(feet: f32, water: &Water, extent: &Extent, gravity: f32) -> (f32, f32) {
    let top = feet + extent.draught;
    let fall = water.fall();
    let (mut pull, mut control) = (-gravity * fall, WATER_CONTROL);
    if water.surface > top && top > water.surface - 1.0 {
        let deep = water.surface - top;
        pull += gravity * FLOAT * deep * (1.0 - fall);
        control += FLOAT_CONTROL * deep;
    }
    if top > water.surface {
        pull -= gravity * (1.0 - fall) * ((top - water.surface) / extent.draught).min(1.0);
    }
    (pull, control)
}

/// One step of a swimmer's velocity (`FUN_1407ba940`), and the velocity it moves by in that step, which is the one it
/// has a moment on (`FUN_1407bb5f0`). `free` is for how long nothing it touches has been in its way.
pub fn swim_step(
    v: [f32; 3], wanted: [f32; 3], current: [f32; 3], (pull, control): (f32, f32), free: f32, dt: f32,
) -> ([f32; 3], [f32; 3]) {
    let control = control.min(MOST_CONTROL);
    let push = if free < 0.5 && pull != 0.0 { PUSH * v[0].hypot(v[2]) * pull.signum() } else { 0.0 };
    let a: [f32; 3] = std::array::from_fn(|i| {
        (wanted[i] + current[i] - v[i]) * control + if i == 1 { pull + push } else { 0.0 }
    });
    (std::array::from_fn(|i| v[i] + a[i] * dt), std::array::from_fn(|i| v[i] + a[i] * LEAD))
}

/// What the water does to a unit that stands, walks or falls in it, by how deep it is in (`0x1403a51fa` to
/// `0x1403a526f`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wading {
    /// The part of gravity left.
    pub weight: f32,
    /// The drag, and the speed that draws the unit toward.
    pub drag: f32,
    pub current: [f32; 3],
}

impl Wading {
    /// Out of the water.
    pub const DRY: Wading = Wading { weight: 1.0, drag: LAND_CONTROL, current: [0.0; 3] };

    pub fn new(feet: f32, ground: f32, water: &Water, extent: &Extent) -> Wading {
        if water.surface <= feet || water.surface <= ground {
            return Wading::DRY;
        }
        let share = ((water.surface - feet) / extent.draught).clamp(0.0, 1.0);
        Wading {
            weight: 1.0 - share,
            drag: LAND_CONTROL + (WATER_CONTROL - LAND_CONTROL) * share,
            current: water.carries().map(|c| c * share),
        }
    }
}

/// How the body of a unit in [`STATE_PITCH`] lies.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lie {
    /// The rise of its head from the level, positive up (`+0x12cc`).
    pub pitch: f32,
    /// How far it is laid down on its front, for a sequence made upright (`+0x130c`): 0, or a quarter turn.
    pub lay: f32,
}

/// Halvings a second of the body's turns in the water (`FUN_1405b5070`): a quarter of those on land.
pub const TURN_RATE: f32 = 8.0;

impl Lie {
    /// Where the body goes for the move `(right, up, ahead)` of its facing's frame, with how far it turns from the facing
    /// and whether it backs along the move. `walk` is the unit's walking speed: slower, it pitches the less. `upright`: its
    /// sequence is made upright, to be laid down (M3 sequence flag 0x10, `+0x1384`).
    pub fn toward((right, up, ahead): (f32, f32, f32), walk: f32, upright: bool) -> (Lie, f32, bool) {
        let across_sq = right * right + ahead * ahead;
        let speed = (across_sq + up * up).sqrt();
        if speed <= 1e-3 {
            return (Lie::default(), 0.0, false);
        }
        let backs = ahead <= -0.5 * speed;
        let (mut pitch, mut turn) = (up.signum() * FRAC_PI_2, 0.0);
        if across_sq > 1e-6 {
            pitch = (up / speed).clamp(-1.0, 1.0).asin();
            turn = (-right).atan2(ahead);
            if backs {
                (pitch, turn) = (-pitch, turn + if turn > 0.0 { -PI } else { PI });
            }
        }
        let lay = if upright && !backs { FRAC_PI_2 } else { 0.0 };
        (Lie { pitch: pitch * (speed / walk.max(1.0)).min(1.0), lay }, turn, backs)
    }

    /// Ease toward `to` over `dt` seconds.
    pub fn ease(&mut self, to: Lie, dt: f32) {
        let left = (-dt * std::f32::consts::LN_2 * TURN_RATE).exp();
        self.pitch = to.pitch + (self.pitch - to.pitch) * left;
        self.lay = to.lay + (self.lay - to.lay) * left;
    }

    /// Whether it is upright and level, as every unit on land.
    pub fn is_none(&self) -> bool {
        self.pitch.abs() < 1e-4 && self.lay.abs() < 1e-4
    }
}

/// How far a swimmer is drawn above where it is: at least a metre off the ground below (`+0x1324`, `0x1405b555d`). It goes
/// up at once and comes down with [`TURN_RATE`].
pub fn lift(shown: f32, feet: f32, ground: Option<f32>, swims: bool, dt: f32) -> f32 {
    let to = ground.filter(|_| swims).map_or(0.0, |g| (1.0 + g - feet).max(0.0));
    if to >= shown { to } else { to + (shown - to) * (-dt * std::f32::consts::LN_2 * TURN_RATE).exp() }
}

/// The gear of a unit moving at `speed` along its body, at the water's `(walk, run)`, backing or not.
pub fn gear((walk, run): (f32, f32), speed: f32, backs: bool) -> u8 {
    locomotion::gear(&locomotion::gear_speeds(walk, run), 0.0, if backs { -speed } else { speed })
}

/// Where a unit's feet are in the water, for the sound of its steps (`0x140472aed` to `0x140472b30`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Footing {
    #[default]
    Dry,
    Shallow,
    Deep,
}

impl Footing {
    /// Over ground at `ground`, for a unit whose middle is at `middle`: deep from half of that.
    pub fn new(feet: f32, ground: f32, surface: Option<f32>, middle: f32) -> Footing {
        match surface {
            Some(y) if y > ground && y > feet => {
                if y - ground < middle * 0.5 { Footing::Shallow } else { Footing::Deep }
            }
            _ => Footing::Dry,
        }
    }

    /// Whether a `ModelEventVisualJoin` row with `flags` sounds there (`FUN_14062f300`).
    pub fn hears(self, flags: u32) -> bool {
        let context: u32 = match self {
            Footing::Dry => 0,
            Footing::Shallow => 3,
            Footing::Deep => 6,
        };
        (!context & 2 | context & 5) & (flags ^ 2) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: f32 = 32.0;

    /// A male human's (`Human_M.m3`).
    fn human() -> Extent {
        Extent::new(1.243, 1.526, Some(1.0), 1.0)
    }

    #[test]
    fn a_race_can_only_make_it_shallower() {
        assert_eq!(human(), Extent { middle: 1.243, draught: 1.526 });
        assert_eq!(Extent::new(0.2, 2.0, Some(1.0), 2.0), Extent { middle: 1.0, draught: 3.6 });
        assert_eq!(Extent::new(1.0, 2.0, None, 1.0).draught, 2.0);
    }

    #[test]
    fn it_swims_out_of_its_depth_and_wades_as_far_as_its_middle() {
        let e = human();
        // Standing on the bottom, 1.6 m and 1.4 m of water.
        assert!(swims(0.0, 0.0, 1.6, &e, false));
        assert!(!swims(0.0, 0.0, 1.4, &e, false) && swims(0.0, 0.0, 1.4, &e, true));
        assert!(!swims(0.0, 0.0, 1.2, &e, true));
        // Over it, or falling toward it.
        assert!(!swims(5.0, 0.0, 4.9, &e, true) && swims(4.8, 0.0, 4.9, &e, false));
    }

    #[test]
    fn near_the_surface_a_shallow_dive_goes_along_it() {
        let (e, water) = (human(), Water::still(0.0));
        let speed = |m: [f32; 3]| len(m);
        // Floating, looking 30° down.
        let down = [0.0, -3.0, -5.196];
        let m = steer(down, -e.draught, &water, &e, false, G);
        assert!(m[1] == 0.0 && (speed(m) - 6.0).abs() < 0.05, "{m:?}");
        // Steeper than 45°, or deep down, it dives as asked.
        let steep = [0.0, -5.196, -3.0];
        assert_eq!(steer(steep, -e.draught, &water, &e, false, G), steep);
        assert_eq!(steer(down, -8.0, &water, &e, false, G), down);
    }

    #[test]
    fn a_climb_ends_at_the_surface_unless_it_leaps() {
        let (e, water) = (human(), Water::still(0.0));
        let up = [3.0, 5.0, 0.0];
        let m = steer(up, -e.draught - 1.0, &water, &e, false, G);
        assert!((m[1] - 1.0).abs() < 1e-5 && (len(m) - len(up)).abs() < 1e-4, "{m:?}");
        assert_eq!(steer(up, -e.draught - 1.0, &water, &e, true, G), up);
        assert_eq!(steer([0.0, 5.0, 0.0], -e.draught, &water, &e, false, G), [0.0; 3]);
        assert!(leaps(-2.0, 0.0, 0.0, &e) && !leaps(-2.0, -0.1, 0.0, &e) && !leaps(-3.0, 1.0, 0.0, &e));
    }

    /// `seconds` of swimming from `feet` and `v`, the surface at 0.
    fn swim(mut feet: f32, mut v: [f32; 3], wanted: [f32; 3], seconds: f32) -> (f32, [f32; 3]) {
        let (e, water, dt) = (human(), Water::still(0.0), 1.0 / 60.0);
        for i in 0..(seconds / dt) as usize {
            let m = steer(wanted, feet, &water, &e, false, G);
            let (next, by) = swim_step(v, m, water.carries(), bearing(feet, &water, &e, G), i as f32 * dt, dt);
            (v, feet) = (next, feet + by[1] * dt);
        }
        (feet, v)
    }

    #[test]
    fn it_floats_with_the_surface_at_its_draught() {
        for from in [-2.4, -1.6, -1.0] {
            let (feet, v) = swim(from, [0.0; 3], [0.0; 3], 6.0);
            assert!((feet + 1.526).abs() < 0.03 && v[1].abs() < 0.02, "from {from}: {feet} {v:?}");
        }
        // More than a metre deeper it stays where it is.
        assert_eq!(swim(-6.0, [0.0; 3], [0.0; 3], 3.0).0, -6.0);
    }

    #[test]
    fn it_takes_on_the_speed_of_its_move_and_a_fall_ends_in_the_water() {
        let (_, v) = swim(-6.0, [0.0; 3], [6.0, 0.0, 0.0], 2.0);
        assert!((v[0] - 6.0).abs() < 0.05, "{v:?}");
        let (feet, v) = swim(-1.6, [0.0, -30.0, 0.0], [0.0; 3], 4.0);
        assert!((-12.5..-8.0).contains(&feet) && v[1].abs() < 0.1, "{feet} {v:?}");
    }

    #[test]
    fn a_river_carries_a_swimmer_and_a_fall_takes_it_down() {
        let river = Water { current: [2.0, 0.0, 0.0], ..Water::still(0.0) };
        let mut v = [0.0; 3];
        for _ in 0..240 {
            v = swim_step(v, [0.0; 3], river.carries(), (0.0, 3.0), 1.0, 1.0 / 60.0).0;
        }
        assert!((v[0] - 1.5).abs() < 0.01);
        let fall = Water { surface: 0.0, normal: [0.98, 0.2, 0.0], current: [0.0, 0.0, 3.0] };
        assert_eq!(bearing(-6.0, &fall, &human(), G).0, -G);
        assert!((steer([0.0, 6.0, 0.0], -9.0, &fall, &human(), false, G)[1] - 3.2).abs() < 1e-5);
    }

    #[test]
    fn wading_takes_the_weight_off() {
        let (e, water) = (human(), Water::still(0.763));
        let w = Wading::new(0.0, 0.0, &water, &e);
        assert!((w.weight - 0.5).abs() < 1e-3 && (w.drag - 1.625).abs() < 1e-3);
        assert_eq!(Wading::new(1.0, 0.0, &water, &e), Wading::DRY);
    }

    #[test]
    fn the_body_lies_along_its_move() {
        let d = f32::to_radians;
        let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
        let (lie, turn, backs) = Lie::toward((0.0, 3.0, 5.196), 2.25, true);
        assert!(near(lie.pitch, d(30.0)) && near(lie.lay, FRAC_PI_2) && turn == 0.0 && !backs);
        // Sideways the whole body turns; straight up it stands on end.
        assert!(near(Lie::toward((6.0, 0.0, 0.0), 2.25, true).1, -FRAC_PI_2));
        assert!(near(Lie::toward((0.0, 6.0, 0.0), 2.25, true).0.pitch, FRAC_PI_2));
        // Backwards it keeps facing ahead, its feet first and not laid down.
        let (lie, turn, backs) = Lie::toward((0.0, 1.5, -2.6), 2.25, true);
        assert!(backs && lie.lay == 0.0 && near(turn.abs() % PI, 0.0) && near(lie.pitch, -d(29.98)));
        // Slower than a walk it pitches the less, and not at all standing.
        assert!(near(Lie::toward((0.0, 1.125, 0.0), 2.25, false).0.pitch, FRAC_PI_4));
        assert_eq!(Lie::toward((0.0, 0.0, 0.0), 2.25, true).0, Lie::default());
        let mut shown = Lie::default();
        shown.ease(Lie { pitch: 1.0, lay: 0.0 }, 0.125);
        assert!(near(shown.pitch, 0.5));
    }

    #[test]
    fn it_is_drawn_a_metre_off_the_bottom() {
        assert!((lift(0.0, -9.8, Some(-10.0), true, 0.01) - 0.8).abs() < 1e-5);
        assert_eq!(lift(0.0, -8.0, Some(-10.0), true, 0.01), 0.0);
        assert!((lift(0.8, -8.0, Some(-10.0), true, 0.125) - 0.4).abs() < 1e-3);
        assert_eq!(lift(0.0, 0.0, Some(0.0), false, 0.01), 0.0);
    }

    #[test]
    fn gears_go_by_the_waters_speeds() {
        let at = |speed: f32, backs| gear(PLAYER_WATER_SPEEDS, speed, backs);
        assert_eq!([at(0.1, false), at(2.25, false), at(6.0, false), at(9.0, false)], [2, 3, 4, 5]);
        assert_eq!([at(2.25, true), at(3.0, true)], [1, 0]);
    }

    #[test]
    fn steps_know_the_depth() {
        let at = |surface| Footing::new(0.0, 0.0, surface, 1.2);
        assert_eq!([at(None), at(Some(-1.0)), at(Some(0.3)), at(Some(0.7))],
            [Footing::Dry, Footing::Dry, Footing::Shallow, Footing::Deep]);
        // Flag 2 is unset for dry ground, 1 set for shallow water, 4 for deep.
        for (flags, heard) in [(0, [true, false, false]), (3, [false, true, false]), (6, [false, false, true]),
            (7, [false, true, true]), (2, [false; 3]), (5, [true, true, true])]
        {
            assert_eq!([Footing::Dry, Footing::Shallow, Footing::Deep].map(|f| f.hears(flags)), heard, "{flags}");
        }
    }
}
