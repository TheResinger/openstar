//! The text floaters on the screen: what becomes of the [`TextFloater`] requests `CombatFloater` queues
//! ([`crate::combat_floater`]). [`FloaterLayer`] keeps each one's age, key frames, motion and place, and writes them
//! into the UI's draw list; where a unit's points are, and where they land on the screen, comes from the host through
//! [`FloaterStage`].
//!
//! `eLocation` is the `ModelAttachment.tbl` id of the unit's point: `CodeEnumFloaterLocation`'s values are the rows
//! 1 `NAME` (Top), 4 `BACK`, 9 `BASE` (Bottom), 14 `CHESTCTR_BB` (Chest) and 15 `HEAD`. A unit without the point has
//! the floater where it stands (`spec/rules/nameplate-placement.md` §1).
//!
//! The rest of the client's floater (`FUN_1403c6090`, `FUN_140475370` and what they build) is not read, so what follows
//! is chosen to fit the options the stock FloatText addon passes. **PROVISIONAL**, all of it:
//! - A key a frame leaves out is not a change: scale, alpha, colour and rotation run straight from one frame that sets
//!   them to the next that does, from 1, 1, the option's `nColor` (white without one) and 0 at the start. Rotation is
//!   in degrees, clockwise.
//! - A frame's velocity and acceleration hold from its time until a frame that sets them again, each picked once
//!   within its range.
//! - Offsets, velocities and accelerations are in metres on the plane that faces the camera, and in pixels with
//!   `bUseScreenPos`. Directions are in degrees, 0 up and 90 to the left, which is read:
//!   `FUN_1403c48e0` turns (0, length) by them, to `length * (-sin, cos)`, and the real client's "+1 XP" (`fOffset` 4 at
//!   90) is left of the player. On the screen 0 is down instead: the
//!   addon puts zone names at -280, broadcasts at -180 and errors at -80 from the centre, which read upwards clear the
//!   action bar and read downwards land on it.
//! - The floater follows its unit, and stays where the unit last was once it is gone. Its text is centred on the point
//!   and as big at any distance (`fScale` times the font's size).
//! - It ends with its last frame. Without `arFrames` it lasts the duration and then the end hold, in which it stands
//!   still; it fades in from the start and out to the end. `nDelay` is in milliseconds.
//! - `eCollisionMode`: a new floater is moved clear of its unit's others, once, by whole boxes: `Horizontal` to the
//!   nearer side, `Vertical` down. A box is the text at the scale half way through its life, times
//!   `fExpandCollisionBoxWidth` / `Height`. `IgnoreCollision` neither moves nor is in the way.
//! - Past `SetMaxFloaterCount` or `SetMaxFloaterPerUnitCount` the oldest goes.
//! - `bShowOnTop` draws it over the windows, the others go under them; newer ones over older ones.
//!
//! Not drawn: `fSpinAroundRadius` and `fVibrate` (the stock addon passes 0), `bReposition`, and the digit and backer
//! sprites (`iUseDigitSpriteSet`, `iUseBGSprite`), which it never asks for; such a floater is its text in its font.

use openstar_ui::draw::Transform;
use openstar_ui::font::TextStyle;
use openstar_ui::render::draw_text;
use openstar_ui::tree::TextFlags;
use openstar_ui::{Color, DrawList, Rect, UiResources};

use crate::combat_floater::{FloaterFrame, Floaters, TextFloater};

/// `CodeEnumFloaterCollisionMode`.
const HORIZONTAL: i32 = 0;
const VERTICAL: i32 = 1;

/// The world as the floaters see it.
pub trait FloaterStage {
    /// Point `attachment` (`ModelAttachment` id) of `unit` in the world, or where the unit stands when it lacks the
    /// point. `None` for a unit that is not there.
    fn anchor(&self, unit: u32, attachment: i32) -> Option<[f32; 3]>;
    /// The screen pixel of the point `offset` metres (right, up, facing the camera) from `at`; `None` behind the camera.
    fn project(&self, at: [f32; 3], offset: [f32; 2]) -> Option<(f32, f32)>;
}

/// What a floater looks like at one time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub scale: f32,
    pub alpha: f32,
    /// Degrees.
    pub rotation: f32,
    pub color: Color,
}

/// A floater being shown.
struct Active {
    request: TextFloater,
    frames: Vec<FloaterFrame>,
    life_ms: f32,
    /// Below 0 until its delay is over.
    age_ms: f32,
    /// The first frame whose motion is still to come.
    next_frame: usize,
    /// From the anchor, right and up, in metres or pixels; and how it moves per second.
    position: [f32; 2],
    velocity: [f32; 2],
    acceleration: [f32; 2],
    /// The anchor as last seen.
    world: Option<[f32; 3]>,
    /// The text's size, and how far the collision moved it (in pixels), once it has been placed.
    placed: Option<([f32; 2], [f32; 2])>,
    /// Where its centre is on the screen this frame.
    at: Option<(f32, f32)>,
}

/// The way `degrees` points, right and up.
fn direction(degrees: f32) -> [f32; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [-sin, cos]
}

/// The frames `request` runs through and how long it lasts: its own, with the ones its durations and fades add.
fn timeline(request: &TextFloater) -> (Vec<FloaterFrame>, f32) {
    let mut frames = request.frames.clone();
    let (duration, hold) = (request.duration_ms.max(0), request.end_hold_ms.max(0));
    let (fade_in, fade_out) = (request.fade_in_ms.max(0), request.fade_out_ms.max(0));
    let last = frames.iter().map(|f| f.time_ms).max().unwrap_or(0);
    let life = if duration + hold > 0 { duration + hold } else { last };
    if let (Some(first), true) = (frames.first_mut(), duration + hold > 0) {
        let alpha = first.alpha.unwrap_or(1.0);
        let at = |time_ms, alpha| FloaterFrame { time_ms, alpha: Some(alpha), ..FloaterFrame::default() };
        let mut added = Vec::new();
        if fade_in > 0 {
            first.alpha = Some(0.0);
            added.push(at(fade_in.min(life), alpha));
        }
        if hold > 0 {
            added.push(FloaterFrame { time_ms: duration, motion: true, ..FloaterFrame::default() });
        }
        if fade_out > 0 {
            added.push(at((life - fade_out).max(fade_in.min(life)), alpha));
            added.push(at(life, 0.0));
        }
        frames.extend(added);
        frames.sort_by_key(|f| f.time_ms);
    }
    (frames, life as f32)
}

/// A key's value at `t`: between the frames about `t` that set it, from `start` at 0 before the first.
fn key_at<V: Copy>(
    frames: &[FloaterFrame],
    t: f32,
    start: V,
    get: impl Fn(&FloaterFrame) -> Option<V>,
    mix: impl Fn(V, V, f32) -> V,
) -> V {
    let mut before = (0.0, start);
    for f in frames {
        let (Some(v), time) = (get(f), f.time_ms as f32) else { continue };
        if time > t {
            return mix(before.1, v, ((t - before.0) / (time - before.0)).clamp(0.0, 1.0));
        }
        before = (time, v);
    }
    before.1
}

fn lerp(a: f32, b: f32, f: f32) -> f32 {
    a + (b - a) * f
}

fn mix_color(a: Color, b: Color, f: f32) -> Color {
    Color::rgba(lerp(a.r, b.r, f), lerp(a.g, b.g, f), lerp(a.b, b.b, f), lerp(a.a, b.a, f))
}

/// A value of `range`, the same each time for one floater's frame and key (SplitMix64's mixer).
fn pick(range: [f32; 2], handle: u64, frame: usize, key: u64) -> f32 {
    let mut z = (handle << 16 ^ (frame as u64) << 4 ^ key).wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ z >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ z >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
    lerp(range[0], range[1], ((z ^ z >> 31) >> 40) as f32 / (1u64 << 24) as f32)
}

impl Active {
    fn new(request: TextFloater) -> Active {
        let (frames, life_ms) = timeline(&request);
        let way = direction(request.offset_direction);
        let mut active = Active {
            frames,
            life_ms,
            age_ms: -(request.delay.max(0) as f32),
            next_frame: 0,
            position: [way[0] * request.offset, way[1] * request.offset],
            velocity: [0.0; 2],
            acceleration: [0.0; 2],
            world: None,
            placed: None,
            at: None,
            request,
        };
        active.take_frames();
        active
    }

    /// The motion of the frames reached.
    fn take_frames(&mut self) {
        while let Some(f) = self.frames.get(self.next_frame).filter(|f| f.time_ms as f32 <= self.age_ms) {
            if f.motion {
                let value = |range, key| pick(range, self.request.handle, self.next_frame, key);
                let vector = |way: [f32; 2], magnitude| [way[0] * magnitude, way[1] * magnitude];
                let velocity = vector(direction(value(f.velocity_direction, 0)), value(f.velocity_magnitude, 1));
                let push = vector(direction(value(f.acceleration_direction, 2)), value(f.acceleration_magnitude, 3));
                (self.velocity, self.acceleration) = (velocity, push);
            }
            self.next_frame += 1;
        }
    }

    fn advance(&mut self, dt_ms: f32) {
        let mut left = dt_ms;
        if self.age_ms < 0.0 {
            let wait = left.min(-self.age_ms);
            self.age_ms += wait;
            left -= wait;
            if self.age_ms < 0.0 {
                return;
            }
        }
        self.take_frames();
        while left > 0.0 {
            // To the next frame at most, where the motion may change.
            let next = self.frames.get(self.next_frame).map(|f| f.time_ms as f32 - self.age_ms);
            let (step, reached) = next.filter(|n| *n <= left).map_or((left, false), |n| (n, true));
            let s = step / 1000.0;
            for i in 0..2 {
                self.position[i] += self.velocity[i] * s + self.acceleration[i] * s * s / 2.0;
                self.velocity[i] += self.acceleration[i] * s;
            }
            left -= step;
            self.age_ms = if reached { self.frames[self.next_frame].time_ms as f32 } else { self.age_ms + step };
            self.take_frames();
        }
    }

    fn look_at(&self, t: f32) -> Look {
        let color = if self.request.color == 0 { Color::WHITE } else { Color::from_argb(self.request.color) };
        Look {
            scale: key_at(&self.frames, t, 1.0, |f| f.scale, lerp).max(0.0),
            alpha: key_at(&self.frames, t, 1.0, |f| f.alpha, lerp).clamp(0.0, 1.0),
            rotation: key_at(&self.frames, t, 0.0, |f| f.rotation, lerp),
            color: key_at(&self.frames, t, color, |f| f.color.map(Color::from_argb), mix_color),
        }
    }

    fn showing(&self) -> bool {
        self.age_ms >= 0.0 && self.age_ms < self.life_ms
    }

    /// Where it would be on a `screen` this big, before the collision moves it.
    fn project(&mut self, stage: &dyn FloaterStage, screen: (f32, f32)) -> Option<(f32, f32)> {
        if self.request.use_screen_pos {
            return Some((screen.0 / 2.0 + self.position[0], screen.1 / 2.0 + self.position[1]));
        }
        self.world = stage.anchor(self.request.unit, self.request.location).or(self.world);
        stage.project(self.world?, self.position)
    }

    /// The box the collision keeps clear, with its centre at `at`.
    fn collision_box(&self, at: (f32, f32), size: [f32; 2]) -> Rect {
        let scale = self.look_at(self.life_ms / 2.0).scale;
        let expand = self.request.expand_collision_box;
        let (w, h) = (size[0] * scale * expand[0] / 2.0, size[1] * scale * expand[1] / 2.0);
        Rect::new(at.0 - w, at.1 - h, at.0 + w, at.1 + h)
    }

    fn collides(&self) -> bool {
        matches!(self.request.collision_mode, HORIZONTAL | VERTICAL)
    }
}

/// How far `rect` has to go along `way` (a unit step on one axis) to clear every one of `others`.
fn clearance(rect: Rect, others: &[Rect], way: (f32, f32)) -> f32 {
    let mut gone = 0.0;
    // Each step passes a box for good, so there are no more steps than boxes.
    for _ in 0..=others.len() {
        let moved = rect.translate(way.0 * gone, way.1 * gone);
        let Some(o) = others.iter().find(|o| !moved.intersect(o).is_empty()) else { break };
        gone += match way {
            (x, _) if x > 0.0 => o.right - moved.left,
            (x, _) if x < 0.0 => moved.right - o.left,
            _ => o.bottom - moved.top,
        };
    }
    gone
}

/// The text floaters shown now, oldest first.
#[derive(Default)]
pub struct FloaterLayer {
    active: Vec<Active>,
    /// The floaters that ran out or were pushed out since [`FloaterLayer::take_ended`], by handle.
    ended: Vec<u64>,
}

impl FloaterLayer {
    /// How many are shown or waiting for their delay.
    pub fn len(&self) -> usize {
        self.active.len()
    }

    pub fn is_empty(&self) -> bool {
        self.active.is_empty()
    }

    pub fn clear(&mut self) {
        self.active.clear();
    }

    /// The floaters that ended by themselves since the last call, for `MessageFinished`: the client fires it with
    /// the floater (`0x1403c65c8`, and `0x1403c62db` in the function that makes one, taken to be the one pushed out).
    /// One that `HideTextFloater` took is not among them: the stock MessageManager forgets that one itself.
    pub fn take_ended(&mut self) -> Vec<u64> {
        std::mem::take(&mut self.ended)
    }

    /// Age the floaters by `dt` seconds, then take up what `queue` asks for.
    pub fn tick(&mut self, queue: &Floaters, dt: f64) {
        for f in &mut self.active {
            f.advance((dt * 1000.0) as f32);
        }
        let ended = &mut self.ended;
        self.active.retain(|f| {
            let lives = f.age_ms < f.life_ms;
            if !lives {
                ended.push(f.request.handle);
            }
            lives
        });
        // `HideTextFloater` has already taken what it hides out of the queue.
        let (hidden, gone) = (queue.drain_hides(), queue.drain_hidden());
        self.active.retain(|f| !hidden.contains(&f.request.unit) && !gone.contains(&f.request.handle));
        let limit = |n: i32| usize::try_from(n).unwrap_or(0);
        let (most, per_unit) = (limit(queue.max_count()), limit(queue.max_per_unit()));
        for request in queue.drain_text() {
            let unit = request.unit;
            let floater = Active::new(request);
            if floater.life_ms <= 0.0 {
                continue;
            }
            self.active.push(floater);
            if self.active.iter().filter(|f| f.request.unit == unit).count() > per_unit {
                let oldest = self.active.iter().position(|f| f.request.unit == unit);
                if let Some(i) = oldest {
                    self.ended.push(self.active.remove(i).request.handle);
                }
            }
            if self.active.len() > most {
                self.ended.push(self.active.remove(0).request.handle);
            }
        }
    }

    /// Find every floater's place on a `screen` this big, and keep the new ones clear of the others. `measure` gives a
    /// text's width and height in a font.
    pub fn place(
        &mut self,
        stage: &dyn FloaterStage,
        screen: (f32, f32),
        measure: &mut dyn FnMut(&str, &str) -> (f32, f32),
    ) {
        for i in 0..self.active.len() {
            let f = &mut self.active[i];
            f.at = None;
            if !f.showing() {
                continue;
            }
            let Some(at) = f.project(stage, screen) else { continue };
            if f.placed.is_none() {
                let size = measure(&f.request.text, f.request.font_face.as_deref().unwrap_or_default());
                let size = [size.0, size.1];
                let shift = self.clear_of_others(i, at, size);
                self.active[i].placed = Some((size, shift));
            }
            let f = &mut self.active[i];
            let shift = f.placed.map_or([0.0; 2], |p| p.1);
            f.at = Some((at.0 + shift[0], at.1 + shift[1]));
        }
    }

    /// How far floater `i`, of `size` and centred on `at`, moves to clear its unit's others.
    fn clear_of_others(&self, i: usize, at: (f32, f32), size: [f32; 2]) -> [f32; 2] {
        let f = &self.active[i];
        if !f.collides() {
            return [0.0; 2];
        }
        let others: Vec<Rect> = self
            .active
            .iter()
            .take(i)
            .filter(|o| o.request.unit == f.request.unit && o.collides())
            .filter_map(|o| Some(o.collision_box(o.at?, o.placed?.0)))
            .collect();
        let rect = f.collision_box(at, size);
        if f.request.collision_mode == VERTICAL {
            return [0.0, clearance(rect, &others, (0.0, 1.0))];
        }
        let (right, left) = (clearance(rect, &others, (1.0, 0.0)), clearance(rect, &others, (-1.0, 0.0)));
        [if left < right { -left } else { right }, 0.0]
    }

    /// Draw the ones `bShowOnTop` was set for, or the others, where [`place`](Self::place) put them.
    pub fn draw(&self, on_top: bool, res: &mut UiResources, screen: (f32, f32), out: &mut DrawList) {
        let clip = Rect::new(0.0, 0.0, screen.0, screen.1);
        let flags = TextFlags { center: true, vcenter: true, ..TextFlags::default() };
        for f in self.active.iter().filter(|f| f.request.show_on_top == on_top) {
            let (Some(at), look) = (f.at, f.look_at(f.age_ms)) else { continue };
            if look.scale <= 0.0 || look.alpha <= 0.0 {
                continue;
            }
            let font = res.fonts.table.resolve(f.request.font_face.as_deref().unwrap_or_default());
            let style = TextStyle { font, color: look.color };
            // Whole pixels, as text at its own size is only sharp there.
            let to = (at.0.round(), at.1.round());
            let outer = out.push_transform(Transform::new(look.scale, look.rotation.to_radians(), to));
            draw_text(res, &[(&f.request.text, &style)], Rect::default(), flags, look.alpha, &clip, out);
            out.set_transform(outer);
        }
        out.sort();
    }

    /// Each floater being shown, oldest first: its text, its look and its centre on the screen.
    pub fn shown(&self) -> impl Iterator<Item = (&str, Look, (f32, f32))> {
        self.active.iter().filter_map(|f| Some((f.request.text.as_str(), f.look_at(f.age_ms), f.at?)))
    }
}
