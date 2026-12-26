//! The camera behind the player in the world, as the client's does it (`spec/rules/camera.md`): the mouse and keys
//! turn it (`FUN_14062c2d0`, `FUN_1405cffa0`), the wheel zooms it (`FUN_1404da040`, `FUN_1404da150`), moving brings
//! it back behind the figure (`FUN_1403a25c0`), and it eases, and keeps out of the world, each frame
//! (`FUN_1405d0300`).
//!
//! It looks along a base direction, which the figure faces, plus an offset from it. Turning (MouseTurn, the turn
//! keys) moves the base; free look (MouseLook) moves the offset and leaves the figure alone.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Vec2, Vec3};

use crate::backdrop::CameraPose;
use crate::collision::{sweep_sphere, TriangleSource};

/// Mouse look, radians a pixel at `player.turningSpeedMouse` 1 (`FUN_14062c2d0`); the pitch turns at half of it.
const MOUSE_RATE: f32 = 1.0 / 256.0;
const MOUSE_PITCH: f32 = 0.5;
/// The turn keys, radians a second at `player.turningSpeedKeyboard` 1 (`FUN_14062c2d0`), and the half-life of their
/// ease in and out (`FUN_1405cffa0`).
const KEY_RATE: f32 = PI / 2.2;
const KEY_HALF_LIFE: f32 = 1.0 / 20.0;
/// The half-life the offset and the field of view follow their targets with (`+0x30`).
const SMOOTH_HALF_LIFE: f32 = 0.1;
/// The half-life the offset goes with while moving (`camera.reorient`, `FUN_1403a25c0`).
const REORIENT_HALF_LIFE: f32 = 1.0 / 6.0;
/// A wheel notch in and out. Closer than the nearest distance the camera goes to the eyes, distance 0.
const ZOOM_IN: f32 = 0.85;
const ZOOM_OUT: f32 = 1.2;
const DISTANCE_NEAREST: f32 = 1.0;
/// The distance's half-lives per metre of the wanted one: coming back out after an obstacle, and zooming.
const RECOVER_HALF_LIFE: f32 = 1.5 / 32.0;
const ZOOM_HALF_LIFE: f32 = 0.1 / 32.0;
/// The point looked at, above the feet, for a model that names none (`+0x294`, `0x1405cfed0`). A model names one, for
/// near and for far, with the tracks at its header's `0x170` and `0x150`; no player model has them.
const FOCUS_HEIGHT: f32 = 2.1;
/// The distance is for this field of view; a wider one brings the camera nearer.
const FOV_REFERENCE_DEG: f32 = 50.0;
/// How far the eye stays above the ground, from 4 m away.
const GROUND_CLEARANCE: f32 = 0.8;
/// How long the camera keeps measuring from the focus after something stood in its way, and how long the figure is
/// out of sight before it does so (seconds).
const BLOCKED_TIME: f32 = 1.0;
const OCCLUDED_TIME: f32 = 0.25;

/// The console variables the camera reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraSettings {
    /// `camera.fovY`, degrees.
    pub fov_y_deg: f32,
    /// `camera.distanceMax`.
    pub distance_max: f32,
    /// `camera.invertMouse`.
    pub invert_mouse: bool,
    /// `camera.reorient`: moving brings the camera back behind the figure.
    pub reorient: bool,
    /// `player.turningSpeedKeyboard` and `player.turningSpeedMouse`.
    pub turn_keyboard: f32,
    pub turn_mouse: f32,
}

impl Default for CameraSettings {
    /// The client's defaults.
    fn default() -> Self {
        CameraSettings {
            fov_y_deg: 50.0,
            distance_max: 32.0,
            invert_mouse: false,
            reorient: true,
            turn_keyboard: 1.0,
            turn_mouse: 1.0,
        }
    }
}

/// What the player does to the camera this frame.
#[derive(Debug, Clone, Copy, Default)]
pub struct Steer {
    /// MouseTurn is down: the mouse turns the figure and the camera.
    pub turning: bool,
    /// MouseLook is down: the mouse looks around the figure.
    pub looking: bool,
    /// The turn keys: 1 left, -1 right.
    pub keys: f32,
    /// The figure is told to move.
    pub moving: bool,
}

/// What is around the figure.
pub struct Surroundings<'a, W: TriangleSource> {
    /// The figure's feet and height.
    pub feet: Vec3,
    pub height: f32,
    pub world: &'a W,
    /// The height of the nearest ground at a point or up to so far below it: the terrain or what a mover stands on,
    /// not what lies above the point.
    pub ground: &'a dyn Fn(Vec3, f32) -> Option<f32>,
    /// The height of the water's surface at a point, and how much it faces up (its normal's y).
    pub water: &'a dyn Fn(Vec3) -> Option<(f32, f32)>,
    /// How far from the eye anything solid must stay: the distance to the near plane's corners.
    pub radius: f32,
}

/// Angles are `x` pitch (up positive) and `y` yaw (0 looks along −z, left positive).
#[derive(Debug, Clone)]
pub struct WorldCamera {
    /// The direction the figure faces (`+0x38`, `+0x34`).
    base: Vec2,
    /// What free look adds (`+0x220`), and that eased (`+0x230`).
    offset: Vec2,
    eased_offset: Vec2,
    /// The turn keys' speed now, on the base (`+0x214`) and the offset (`+0x244`).
    key_speed: f32,
    key_offset_speed: f32,
    /// Mouse movement not applied yet, pixels.
    mouse: Vec2,
    was_moving: bool,
    /// The distance asked for (`+0x29c`), the one shown (`+0x2a0`) and the one obstacles left (`+0x2f0`).
    wanted: f32,
    distance: f32,
    clear: f32,
    fov_y_deg: f32,
    /// Last frame's eye (`+0x280`); `None` to start over.
    last_eye: Option<Vec3>,
    /// Something shortened the view last frame (`+0x2d4`); time left measuring from the focus (`+0x2e4`); how long
    /// the figure has been out of sight (`+0x2dc`).
    shortened: bool,
    blocked_left: f32,
    occluded: f32,
    eye: Vec3,
}

/// What is left of a gap after `dt` at `half_life` (`2^(-dt / half_life)`, 0 for none).
fn left_after(dt: f32, half_life: f32) -> f32 {
    if half_life > 1e-5 { (-dt / half_life).exp2() } else { 0.0 }
}

fn wrap(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

impl WorldCamera {
    /// Behind a figure facing `yaw`, the view turned from there by `offset` (yaw) and looking up by `pitch`.
    pub fn new(yaw: f32, offset: f32, pitch: f32, distance: f32) -> WorldCamera {
        let offset = Vec2::new(0.0, wrap(offset));
        WorldCamera {
            base: Vec2::new(pitch.clamp(-FRAC_PI_2, FRAC_PI_2), wrap(yaw)),
            offset,
            eased_offset: offset,
            key_speed: 0.0,
            key_offset_speed: 0.0,
            mouse: Vec2::ZERO,
            was_moving: false,
            wanted: distance,
            distance,
            clear: distance,
            fov_y_deg: CameraSettings::default().fov_y_deg,
            last_eye: None,
            shortened: false,
            blocked_left: 0.0,
            occluded: 0.0,
            eye: Vec3::ZERO,
        }
    }

    /// The figure's facing: moves go along it.
    pub fn facing(&self) -> f32 {
        self.base.y
    }

    /// How far up the figure looks, as the camera does behind it: a swimmer's moves go along it.
    pub fn pitch(&self) -> f32 {
        self.base.x
    }

    /// Whether the camera is at the figure's eyes, too close to show it. **PROVISIONAL**: how the client leaves the
    /// figure out is not traced; this takes the nearest zoom step.
    pub fn first_person(&self) -> bool {
        self.distance < DISTANCE_NEAREST
    }

    /// The mouse moved by `(dx, dy)` pixels (down positive) while it holds the camera.
    pub fn drag(&mut self, dx: f32, dy: f32) {
        self.mouse += Vec2::new(dx, dy);
    }

    /// One wheel notch in (`FUN_1404da040`).
    pub fn zoom_in(&mut self) {
        let to = self.wanted * ZOOM_IN;
        self.zoom_to(if to < DISTANCE_NEAREST { 0.0 } else { to });
    }

    /// One wheel notch out (`FUN_1404da150`).
    pub fn zoom_out(&mut self, max: f32) {
        self.zoom_to((self.wanted * ZOOM_OUT).max(DISTANCE_NEAREST).min(max));
    }

    fn zoom_to(&mut self, to: f32) {
        self.clear += to - self.wanted;
        self.wanted = to;
    }

    /// Look along `yaw`, up by `pitch` (`FUN_14062d0f0`): the figure is turned with it.
    pub fn look_along(&mut self, yaw: f32, pitch: f32) {
        self.base = Vec2::new(pitch.clamp(-FRAC_PI_2, FRAC_PI_2), wrap(yaw));
        (self.offset, self.eased_offset) = (Vec2::ZERO, Vec2::ZERO);
        self.cut();
    }

    /// The view is elsewhere at once (a teleport, a new world): do not sweep there from the last eye.
    pub fn cut(&mut self) {
        self.last_eye = None;
    }

    /// Turn the camera for a frame, before the figure moves. Returns whether the figure is to face
    /// [`WorldCamera::facing`].
    pub fn steer(&mut self, dt: f32, s: Steer, set: &CameraSettings) -> bool {
        let mouse = std::mem::take(&mut self.mouse) * MOUSE_RATE * set.turn_mouse;
        let up = if set.invert_mouse { mouse.y } else { -mouse.y };
        let look = Vec2::new(up * MOUSE_PITCH, -mouse.x);
        let looking = s.looking && !s.turning;
        let keys = if s.turning { 0.0 } else { s.keys * KEY_RATE * set.turn_keyboard };
        if s.turning {
            self.fold();
            self.base += look;
        } else if looking {
            if look != Vec2::ZERO {
                self.offset = self.eased_offset + look;
                self.eased_offset = self.offset;
            }
        } else if keys != 0.0 {
            self.fold();
        }
        // The turn keys turn the figure; under free look the view stays where it is.
        let ease = 1.0 - left_after(dt, KEY_HALF_LIFE);
        self.key_speed += (keys - self.key_speed) * ease;
        self.key_offset_speed += (if looking { -keys } else { 0.0 } - self.key_offset_speed) * ease;
        if keys == 0.0 && self.key_speed.abs() < 1e-3 {
            (self.key_speed, self.key_offset_speed) = (0.0, 0.0);
        }
        // Setting off, the figure turns to where the camera looks.
        if s.moving && !self.was_moving && !looking {
            self.fold();
        }
        self.was_moving = s.moving;
        self.base.y = wrap(self.base.y + self.key_speed * dt);
        self.base.x = self.base.x.clamp(-FRAC_PI_2, FRAC_PI_2);
        let (lowest, highest) = (-FRAC_PI_2 - self.base.x, FRAC_PI_2 - self.base.x);
        for offset in [&mut self.offset, &mut self.eased_offset] {
            offset.y = wrap(offset.y + self.key_offset_speed * dt);
            offset.x = offset.x.clamp(lowest, highest);
        }
        let turned = s.moving || s.turning || self.key_speed != 0.0;
        if set.reorient && (s.moving || s.turning) && !looking {
            self.offset *= left_after(dt, REORIENT_HALF_LIFE);
        }
        turned
    }

    /// The figure faces `yaw` on a walk of its own, while the view stays where it is (`FUN_1403a25c0`, with
    /// `world + 0x70b4` not -1): the offset takes up the turn, and goes as it does on any move.
    pub fn face(&mut self, yaw: f32) {
        let turn = wrap(yaw - self.base.y);
        self.base.y = wrap(yaw);
        self.offset.y = wrap(self.offset.y - turn);
        self.eased_offset.y = wrap(self.eased_offset.y - turn);
    }

    /// Make the direction looked in the base one.
    fn fold(&mut self) {
        self.base += self.eased_offset;
        self.base.y = wrap(self.base.y);
        (self.offset, self.eased_offset) = (Vec2::ZERO, Vec2::ZERO);
    }

    /// Place the eye for a frame, once the figure has moved (`FUN_1405d0300`).
    ///
    /// **PROVISIONAL**: a sphere is swept where the client sweeps a box; `camera.lean` and `camera.shake` are not built.
    pub fn follow<W: TriangleSource>(&mut self, dt: f32, set: &CameraSettings, at: &Surroundings<W>) {
        let smooth = 1.0 - left_after(dt, SMOOTH_HALF_LIFE);
        self.eased_offset += (self.offset - self.eased_offset) * smooth;
        self.fov_y_deg += (set.fov_y_deg - self.fov_y_deg) * smooth;
        self.wanted = self.wanted.min(set.distance_max);
        self.clear = self.clear.clamp(0.0, set.distance_max);
        let hidden = self.last_eye.is_some_and(|eye| occluded(eye, at));
        self.occluded = if hidden { self.occluded + dt } else { 0.0 };
        self.ease_distance(dt);
        self.distance = self.distance.min(set.distance_max);

        // Up from the figure's middle, so a low ceiling keeps the focus under it.
        let middle = at.feet + Vec3::Y * at.height * 0.5;
        let above = at.feet + Vec3::Y * FOCUS_HEIGHT;
        let focus = middle.lerp(above, sweep_sphere(at.world, at.radius, middle, above).unwrap_or(1.0));

        let back = -self.forward();
        let nearer = FOV_REFERENCE_DEG / self.fov_y_deg.max(1.0);
        let mut eye = focus + back * self.distance * nearer;
        let max = set.distance_max;
        self.blocked_left = (self.blocked_left - dt).max(0.0);
        let measure = match self.last_eye {
            Some(last) if !self.shortened && self.blocked_left == 0.0 && self.occluded < OCCLUDED_TIME => {
                last.distance_squared(eye) > 2.0 * max * max || sweep_sphere(at.world, at.radius, last, eye).is_some()
            }
            _ => true,
        };
        self.shortened = false;
        if measure {
            if self.blocked_left == 0.0 {
                self.blocked_left = BLOCKED_TIME;
            }
            if let Some(t) = reach(at.world, at.radius, focus, focus + back * max * nearer) {
                if t * max < self.distance {
                    (self.distance, self.clear) = (t * max, t * max);
                    self.shortened = true;
                    eye = focus + back * self.distance * nearer;
                }
            }
        }
        // Off the ground, less so close in; the rise stops at what is overhead. The ground is what lies under the eye
        // (`FUN_140386280`, `0x1403866ca`): the terrain over a room does not lift it.
        if let Some(ground) = (at.ground)(eye, GROUND_CLEARANCE.max(at.radius)) {
            let rise = ground + ground_clearance(self.distance, at.radius) - eye.y;
            if rise > 0.0 {
                let raised = eye + Vec3::Y * rise;
                eye.y += rise * sweep_sphere(at.world, at.radius, eye, raised).unwrap_or(1.0);
            }
        }
        // Off the water's surface by its own size, on the side it is on, or the other where something is in the way
        // (`0x1405d1df0` on).
        if let Some((surface, up)) = (at.water)(eye) {
            let off = off_the_water(eye.y - surface, up * at.radius);
            if off != 0.0 {
                let free = sweep_sphere(at.world, at.radius, eye, eye + Vec3::Y * off).is_none();
                let side = if eye.y > surface { 1.0 } else { -1.0 };
                eye.y += if free { off } else { surface - eye.y - side * up * at.radius };
            }
        }
        self.last_eye = Some(eye);
        self.eye = eye;
    }

    /// The distance shown goes to the wanted one: quickly when zoomed, slowly when an obstacle had shortened it.
    fn ease_distance(&mut self, dt: f32) {
        let out = 1.0 - left_after(dt, self.wanted * RECOVER_HALF_LIFE);
        let zoom = 1.0 - left_after(dt, self.wanted * ZOOM_HALF_LIFE);
        let (d, clear, wanted) = (self.distance, self.clear, self.wanted);
        if (clear <= d && d <= wanted) || (wanted <= d && d <= clear) {
            self.distance = d + (wanted - d) * out;
            self.clear = self.distance;
        } else {
            let mut to = d + (clear - d) * zoom;
            if (to - d).abs() <= 0.001 {
                to = if (d - clear).abs() <= 0.001 { clear } else { d + 0.001 * (clear - d).signum() };
            }
            self.distance = to + (wanted - clear) * out;
        }
    }

    fn forward(&self) -> Vec3 {
        let pitch = (self.base.x + self.eased_offset.x).clamp(-FRAC_PI_2, FRAC_PI_2);
        let ((sp, cp), (sy, cy)) = (pitch.sin_cos(), (self.base.y + self.eased_offset.y).sin_cos());
        Vec3::new(-sy * cp, sp, -cy * cp)
    }

    pub fn pose(&self) -> CameraPose {
        // Up from the angles, so looking straight up or down keeps its heading.
        let pitch = (self.base.x + self.eased_offset.x).clamp(-FRAC_PI_2, FRAC_PI_2);
        let ((sp, cp), (sy, cy)) = (pitch.sin_cos(), (self.base.y + self.eased_offset.y).sin_cos());
        CameraPose {
            eye: self.eye,
            forward: self.forward(),
            up: Vec3::new(sy * sp, cp, cy * sp),
            fov_y: self.fov_y_deg.to_radians(),
        }
    }
}

/// How far to move an eye that is `above` the water's surface (negative: under it) to be `clear` of it.
fn off_the_water(above: f32, clear: f32) -> f32 {
    match above {
        a if a > 0.0 && a < clear => clear - a,
        a if a <= 0.0 && a > -clear => -clear - a,
        _ => 0.0,
    }
}

/// How far the eye stays above the ground at `distance`: from the camera's own `radius` within a metre, easing up to
/// the full clearance at 4 m.
fn ground_clearance(distance: f32, radius: f32) -> f32 {
    let share = match distance {
        d if d < 1.0 => return radius,
        d if d < 2.0 => ((d - 1.0) * FRAC_PI_2 - FRAC_PI_2).sin() + 1.0,
        d if d <= 4.0 => ((d - 2.0) * FRAC_PI_2 * 0.5).sin() + 1.0,
        _ => return GROUND_CLEARANCE,
    };
    share * (GROUND_CLEARANCE - radius) * 0.5 + radius
}

/// How far (0..1) the camera's shape gets from `from` to `to`. A sweep passes what its shape touches at the start, and
/// the shape at the focus is wider than a figure's gap to a wall it stands by, so that wall would never stop it: a
/// thin sweep along the same line finds it, and the shape is held its own size short of that.
///
/// **PROVISIONAL**: ours. The client sweeps a box (`FUN_1405d0300`); what it does with one that starts in a wall
/// was not read.
fn reach<W: TriangleSource>(world: &W, radius: f32, from: Vec3, to: Vec3) -> Option<f32> {
    const THIN: f32 = 0.02;
    let length = from.distance(to).max(1e-6);
    let wide = sweep_sphere(world, radius, from, to);
    let thin = sweep_sphere(world, THIN, from, to).map(|t| ((t * length - radius).max(0.0)) / length);
    match (wide, thin) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// Whether the world hides the figure's feet, middle and top from `eye`.
fn occluded<W: TriangleSource>(eye: Vec3, at: &Surroundings<W>) -> bool {
    [0.5, 1.0, 0.0].iter().all(|&h| sweep_sphere(at.world, 0.01, eye, at.feet + Vec3::Y * at.height * h).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::Triangle;

    struct Tris(Vec<Triangle>);
    impl TriangleSource for Tris {
        fn triangles_in_box(&self, _: Vec3, _: Vec3, out: &mut Vec<Triangle>) {
            out.extend(&self.0);
        }
    }

    const DT: f32 = 1.0 / 60.0;

    /// A wall across z = `z`, `half` wide to each side.
    fn wall(z: f32, half: f32) -> Tris {
        let c = |x: f32, y: f32| Vec3::new(x, y, z);
        let (a, b, d, e) = (c(-half, -5.0), c(half, -5.0), c(half, 40.0), c(-half, 40.0));
        Tris(vec![[a, b, d], [a, d, e]])
    }

    /// Level ground at `y`, wide.
    fn floor(y: f32) -> Tris {
        let c = |x: f32, z: f32| Vec3::new(x, y, z);
        let (a, b, d, e) = (c(-90.0, -90.0), c(-90.0, 90.0), c(90.0, 90.0), c(90.0, -90.0));
        Tris(vec![[a, b, d], [a, d, e]])
    }

    fn follow(cam: &mut WorldCamera, seconds: f32, world: &Tris) {
        let ground = |_: Vec3, _: f32| None;
        let at = Surroundings { feet: Vec3::ZERO, height: 1.8, world, ground: &ground, water: &|_| None, radius: 0.3 };
        for _ in 0..(seconds / DT).round() as u32 {
            cam.follow(DT, &CameraSettings::default(), &at);
        }
    }

    fn focus() -> Vec3 {
        Vec3::Y * FOCUS_HEIGHT
    }

    #[test]
    fn zoom_steps_and_first_person() {
        let mut cam = WorldCamera::new(0.0, 0.0, 0.0, 10.0);
        cam.zoom_in();
        assert!((cam.wanted - 8.5).abs() < 1e-5);
        for _ in 0..14 {
            cam.zoom_in();
        }
        assert_eq!(cam.wanted, 0.0);
        cam.zoom_out(32.0);
        assert_eq!(cam.wanted, 1.0);
        for _ in 0..40 {
            cam.zoom_out(32.0);
        }
        assert_eq!(cam.wanted, 32.0);
    }

    #[test]
    fn turning_moves_the_figure_and_looking_does_not() {
        let set = CameraSettings::default();
        let mut cam = WorldCamera::new(0.0, 0.0, 0.0, 10.0);
        cam.drag(-256.0, -256.0);
        assert!(cam.steer(DT, Steer { turning: true, ..Default::default() }, &set));
        assert!((cam.facing() - 1.0).abs() < 1e-5);
        assert!((cam.base.x - 0.5).abs() < 1e-5, "the pitch turns at half the rate");

        cam.drag(-128.0, 0.0);
        assert!(!cam.steer(DT, Steer { looking: true, ..Default::default() }, &set));
        assert!((cam.facing() - 1.0).abs() < 1e-5);
        assert!((cam.eased_offset.y - 0.5).abs() < 1e-5);
        // Setting off faces the figure where the camera looks.
        assert!(cam.steer(DT, Steer { moving: true, ..Default::default() }, &set));
        assert!((cam.facing() - 1.5).abs() < 1e-4);
    }

    #[test]
    fn moving_brings_the_camera_back_behind_the_figure() {
        let world = Tris(Vec::new());
        for (reorient, back) in [(true, true), (false, false)] {
            let set = CameraSettings { reorient, ..Default::default() };
            let mut cam = WorldCamera::new(0.0, 0.0, 0.0, 10.0);
            let look = Steer { looking: true, moving: true, ..Default::default() };
            cam.drag(-256.0, 0.0);
            cam.steer(DT, look, &set);
            assert!((cam.offset.y - 1.0).abs() < 1e-5);
            // Letting go while already moving.
            for _ in 0..120 {
                cam.steer(DT, Steer { moving: true, ..Default::default() }, &set);
                follow(&mut cam, DT, &world);
            }
            assert!(cam.facing().abs() < 1e-5);
            assert_eq!(cam.eased_offset.y.abs() < 0.01, back);
        }
    }

    #[test]
    fn turn_keys_under_free_look_leave_the_view() {
        let set = CameraSettings::default();
        let mut cam = WorldCamera::new(0.0, 0.0, 0.0, 10.0);
        for _ in 0..30 {
            cam.steer(DT, Steer { looking: true, keys: 1.0, ..Default::default() }, &set);
        }
        assert!(cam.facing() > 0.3);
        assert!((cam.base.y + cam.eased_offset.y).abs() < 1e-4);
    }

    #[test]
    fn zooming_is_quick_and_recovering_is_slow() {
        let open = Tris(Vec::new());
        let mut cam = WorldCamera::new(0.0, 0.0, 0.0, 10.0);
        follow(&mut cam, 0.1, &open);
        cam.zoom_out(32.0);
        follow(&mut cam, 0.3, &open);
        assert!(cam.distance > 11.9, "{}", cam.distance);

        let mut cam = WorldCamera::new(0.0, 0.0, 0.0, 10.0);
        follow(&mut cam, 0.1, &wall(4.0, 40.0));
        assert!((cam.distance - 3.7).abs() < 0.05, "{}", cam.distance);
        // Half the way back takes 10 * 1.5 / 32 s.
        follow(&mut cam, 10.0 * RECOVER_HALF_LIFE, &open);
        assert!((cam.distance - 6.85).abs() < 0.2, "{}", cam.distance);
    }

    #[test]
    fn stays_out_of_walls_and_off_the_ground() {
        // The wall is behind the figure, which faces -z.
        let mut cam = WorldCamera::new(0.0, 0.0, 0.0, 10.0);
        follow(&mut cam, 2.0, &wall(4.0, 40.0));
        assert!((cam.pose().eye - focus()).z < 3.75);

        // A wall the figure stands right in front of, nearer than the camera's shape is wide: the shape touches it
        // from the start, and the eye must still stay on the figure's side.
        let mut cam = WorldCamera::new(0.0, 0.0, 0.0, 10.0);
        follow(&mut cam, 2.0, &wall(0.2, 40.0));
        assert!(cam.pose().eye.z < 0.2, "{}", cam.pose().eye.z);

        let ground = |p: Vec3, depth: f32| (0.0..=depth).contains(&p.y).then_some(0.0);
        let world = floor(0.0);
        let at = Surroundings { feet: Vec3::ZERO, height: 1.8, world: &world, ground: &ground, water: &|_| None, radius: 0.3 };
        let mut cam = WorldCamera::new(0.0, 0.0, 0.5, 10.0);
        cam.follow(DT, &CameraSettings::default(), &at);
        let clearance = ground_clearance(cam.distance, 0.3);
        assert!(clearance > 0.7 && (cam.pose().eye.y - clearance).abs() < 1e-3, "{}", cam.pose().eye.y);
    }

    #[test]
    fn the_eye_stays_off_the_waters_surface() {
        assert_eq!([0.1, 0.0, -0.1, 0.4, -0.4].map(|a| (off_the_water(a, 0.3) * 10.0).round() / 10.0), [0.2, -0.3, -0.2, 0.0, 0.0]);
        let (world, ground) = (Tris(Vec::new()), |_: Vec3, _: f32| None);
        // 0.1 m over the surface without it.
        let water = |_: Vec3| Some((FOCUS_HEIGHT - 0.1, 1.0));
        let at = Surroundings { feet: Vec3::ZERO, height: 1.8, world: &world, ground: &ground, water: &water, radius: 0.3 };
        let mut cam = WorldCamera::new(0.0, 0.0, 0.0, 10.0);
        cam.follow(DT, &CameraSettings::default(), &at);
        assert!((cam.pose().eye.y - (FOCUS_HEIGHT + 0.2)).abs() < 1e-4, "{}", cam.pose().eye.y);
    }

    #[test]
    fn the_land_over_a_room_does_not_lift_it() {
        // A ceiling 8 m up, and the land's surface far above it: the ground asked for is only what is under the eye.
        let ground = |p: Vec3, depth: f32| [0.0, 180.0].into_iter().rfind(|h| (0.0..=depth).contains(&(p.y - h)));
        let world = Tris([floor(0.0).0, floor(8.0).0, floor(180.0).0].concat());
        let at = Surroundings { feet: Vec3::ZERO, height: 1.8, world: &world, ground: &ground, water: &|_| None, radius: 0.3 };
        let mut cam = WorldCamera::new(0.0, 0.0, 0.0, 10.0);
        for _ in 0..120 {
            cam.follow(DT, &CameraSettings::default(), &at);
        }
        assert!(cam.pose().eye.distance(focus() + Vec3::Z * 10.0) < 1e-3, "{}", cam.pose().eye);
    }

    #[test]
    fn a_wider_view_comes_nearer() {
        let set = CameraSettings { fov_y_deg: 100.0, ..Default::default() };
        let world = Tris(Vec::new());
        let ground = |_: Vec3, _: f32| None;
        let at = Surroundings { feet: Vec3::ZERO, height: 1.8, world: &world, ground: &ground, water: &|_| None, radius: 0.3 };
        let mut cam = WorldCamera::new(0.0, 0.0, 0.0, 10.0);
        for _ in 0..240 {
            cam.follow(DT, &set, &at);
        }
        assert!((cam.pose().eye.distance(focus()) - 5.0).abs() < 0.01);
    }

    #[test]
    fn clearance_eases_with_the_distance() {
        assert_eq!(ground_clearance(0.0, 0.2), 0.2);
        assert!((ground_clearance(2.0, 0.2) - 0.5).abs() < 1e-5);
        assert!((ground_clearance(4.0, 0.2) - 0.8).abs() < 1e-5);
        assert_eq!(ground_clearance(10.0, 0.2), 0.8);
    }
}
