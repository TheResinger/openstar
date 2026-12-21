//! The CPU particle emitter (`spec/rules/particles.md` §5..§8): spawning a model effect's particles and moving them
//! each frame, as `FUN_140314d80` (the emitter object's update) does. Drawing them is §9 and not built yet.
//!
//! An [`EmitterSim`] belongs to one effect record of one model instance. Each frame the host passes the effect's bone
//! in world space, the frame time and the model's animation time ([`Frame`]); the emitter samples its tracks at that
//! time, moves and retires its particles, then spawns new ones. [`EmitterSim::particles`] is laid out as the client's
//! particle array (`0x1C` bytes each), which is also the vertex shader's instance stream.
//!
//! Not simulated yet: emitter kinds 1 and 2 (`FUN_140319e40`, environment particles), the mesh and attachment-path
//! shapes (8..12), force fields (header slot `0x308`), the world's wind, the ground snap, the LOD and particle quality
//! scale on the spawn rate, the base acceleration (object `+0x70`) and the depth sort, which needs the camera.

use std::f32::consts::TAU;

use glam::{Mat3, Mat4, Quat, Vec3};
use openstar_vfs::m3::{Curve, Effect, Emitter, Track};

/// The most particles one emitter keeps (`FUN_140314d80` caps the maximum-particles track at `0x400`).
pub const MAX_PARTICLES: u32 = 1024;
/// The longest frame the emitter steps by, ms (the instance's frame time is clamped to 100).
const MAX_DT_MS: u32 = 100;
/// A particle's size is kept as `min(size, 127) × 255` in an `i16`.
const MAX_SIZE: f32 = 127.0;
const SIZE_SCALE: f32 = 255.0;
/// The longest life a particle can have, ms (its life is an `i16`).
const MAX_LIFE_MS: u32 = 0x7FFF;

/// `+0xEC8` flags read by the simulation.
const FLAG_FLY_TO_TARGET: u32 = 0x1;
const FLAG_TARGET_TRACK: u32 = 0x2;
/// `+0x0A`: spread a burst evenly over the shape.
const SHAPE_FLAG_STEPPED: u16 = 0x1;

/// One particle, laid out as the client's (`0x1C` bytes, the vertex shader's instance stream: `POSITION`, `NORMAL`,
/// `TEXCOORD0`).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Particle {
    /// World position.
    pub position: [f32; 3],
    /// Velocity as three half floats and a zero fourth (`FUN_1401c9800` packs it each frame).
    pub velocity: [u16; 4],
    /// Remaining life, ms.
    pub remaining_ms: i16,
    /// Total life, ms.
    pub total_ms: i16,
    /// `min(size, 127) × 255`.
    pub size: i16,
    /// The emitter's running spawn count; `counter mod 32` picks the particle's variation (§9.1).
    pub counter: u16,
}

const _: () = assert!(std::mem::size_of::<Particle>() == 0x1C);

impl Particle {
    pub fn velocity(&self) -> Vec3 {
        Vec3::new(f16_to_f32(self.velocity[0]), f16_to_f32(self.velocity[1]), f16_to_f32(self.velocity[2]))
    }

    /// `(total − remaining) / total`: 0 at birth, 1 at death.
    pub fn age(&self) -> f32 {
        (self.total_ms as f32 - self.remaining_ms as f32) / self.total_ms as f32
    }
}

/// What the host gives the emitter each frame.
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    /// The effect's bone in world space.
    pub bone: Mat4,
    /// The frame time, ms (clamped to 100).
    pub dt_ms: u32,
    /// The model's animation time, ms, which the emitter's tracks are sampled at. The client samples them at up to
    /// four blended sequences' times (`FUN_140318b80`); one time is used here.
    pub time_ms: u32,
    /// How far the model moved this frame (instance `+0xB0`), for the inherit-motion term.
    pub model_motion: Vec3,
    /// The instance's motion scalar that term divides by (instance vtable `+0x58`, `[unproven]` meaning); the term is
    /// skipped while it is not positive.
    pub model_speed: f32,
}

/// One effect's CPU emitter.
pub struct EmitterSim {
    particles: Vec<Particle>,
    /// Fractional spawns carried between frames (object `+0x420`).
    accumulator: f32,
    /// The on switch's value last frame (object `+0x50`).
    was_on: bool,
    /// The running spawn count (object `+0x424`).
    counter: u16,
    /// The bone's origin last frame (object `+0x3A0`), for spreading a frame's spawns along the emitter's path.
    prev_origin: Option<Vec3>,
    /// The particles' box grown by the bounding radius (object `+0xD0` / `+0xE0`), `None` with no particles.
    bounds: Option<(Vec3, Vec3)>,
    rng: Rng,
}

impl EmitterSim {
    /// An emitter for `effect`, if it has one this simulation runs (kind 0, the CPU emitter).
    pub fn new(effect: &Effect, seed: u64) -> Option<EmitterSim> {
        let emitter = effect.emitter.as_ref()?;
        if emitter.kind != 0 {
            log::debug!("particles: emitter kind {} is not simulated", emitter.kind);
            return None;
        }
        // An animated switch starts off, so it spawns at once when it first turns on; a constant one does not
        // (FUN_140318540 writes only a single key's value).
        let was_on = effect.enabled.len() == 1 && effect.enabled[0].1 != 0;
        Some(EmitterSim {
            particles: Vec::new(),
            accumulator: 0.0,
            was_on,
            counter: 0,
            prev_origin: None,
            bounds: None,
            rng: Rng::new(seed),
        })
    }

    pub fn particles(&self) -> &[Particle] {
        &self.particles
    }

    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        self.bounds
    }

    /// Advance one frame (`FUN_140314d80`). `effect` must be the one this emitter was made for.
    pub fn update(&mut self, effect: &Effect, frame: &Frame) {
        let Some(emitter) = effect.emitter.as_ref() else { return };
        let dt = frame.dt_ms.min(MAX_DT_MS);
        let p = Params::sample(emitter, frame.time_ms);
        let origin = frame.bone.w_axis.truncate();
        let rotation = Mat3::from_mat4(frame.bone);
        let ctx = StepContext {
            dt_ms: dt,
            acceleration: rotation * p.acceleration,
            target: if emitter.flags & FLAG_TARGET_TRACK != 0 { frame.bone.transform_point3(p.target) } else { origin },
            speed_curve: curve_points(&emitter.speed_curve, frame.time_ms, 1.0),
            emitter_motion: self.prev_origin.map_or(Vec3::ZERO, |prev| origin - prev),
        };

        // Move the particles, from the last; a dead one is replaced by the last (FUN_1403174a0).
        if dt != 0 {
            let mut i = self.particles.len();
            while i > 0 {
                i -= 1;
                if self.particles[i].remaining_ms > 0 {
                    step(&mut self.particles[i], effect, emitter, &ctx, frame);
                }
                if self.particles[i].remaining_ms < 1 {
                    self.particles.swap_remove(i);
                }
            }
        }

        let on = sample_u8(&effect.enabled, frame.time_ms) != 0;
        if on {
            self.spawn(emitter, &p, &ctx, frame, origin, rotation, dt);
        }
        self.was_on = on;

        let radius = curve_points(&emitter.size_curve, frame.time_ms, 0.0).iter().fold(0.0f32, |m, &(_, v)| m.max(v))
            * p.size[1];
        self.bounds = self.particles.iter().map(|q| Vec3::from(q.position)).fold(None, |b, x| match b {
            None => Some((x, x)),
            Some((lo, hi)) => Some((lo.min(x), hi.max(x))),
        });
        self.bounds = self.bounds.map(|(lo, hi)| (lo - Vec3::splat(radius), hi + Vec3::splat(radius)));
        self.prev_origin = Some(origin);
    }

    #[allow(clippy::too_many_arguments)]
    fn spawn(&mut self, e: &Emitter, p: &Params, ctx: &StepContext, frame: &Frame, origin: Vec3, rotation: Mat3, dt: u32) {
        if !self.was_on {
            self.accumulator = self.accumulator.max(1.0);
        }
        // The client draws the interval again when the first draw is at least 1.
        let interval = if self.rng.randi(p.interval[0], p.interval[1]) < 1 {
            1
        } else {
            self.rng.randi(p.interval[0], p.interval[1]).max(1)
        };
        // PROVISIONAL: the LOD and particle quality scale (DAT_140c42510..DAT_140c42610) is taken as 1.
        self.accumulator += dt as f32 / interval as f32;
        let whole = self.accumulator.floor();
        self.accumulator -= whole;
        let mut count = self.rng.randi(p.burst[0], p.burst[1]).saturating_mul(whole as u32);
        let cap = p.max_particles.min(MAX_PARTICLES);
        let live = self.particles.len() as u32;
        if count + live > cap {
            count = cap.saturating_sub(live);
        }
        if count == 0 {
            return;
        }

        // A stepped burst draws its jitter once (object +0x3D4 / +0x3D8).
        let mut batch = Batch::default();
        if e.shape_flags & SHAPE_FLAG_STEPPED != 0 {
            match e.shape {
                1 => batch.jitter = self.rng.range(0.0, p.shape[0] / count as f32),
                5 => {
                    batch.radius = self.rng.range(p.shape[0], p.shape[1]);
                    batch.jitter = self.rng.range(0.0, (p.shape[3] - p.shape[2]) / count as f32);
                }
                _ => {}
            }
        }
        // Spread this frame's spawns along the path the emitter moved since the last frame.
        let smear = self.prev_origin.map_or(Vec3::ZERO, |prev| (prev - origin) / count as f32);

        for i in 0..count {
            let offset = smear * (count - i - 1) as f32;
            let Some(local) = self.shape_position(e, p, &batch, i, count) else { continue };
            let position = frame.bone.transform_point3(local) + offset;
            let velocity = self.birth_velocity(e, p, ctx, rotation, local, position);
            let life = self.rng.randi(p.lifetime[0], p.lifetime[1]).min(MAX_LIFE_MS) as i16;
            let size = self.rng.range(p.size[0], p.size[1]).min(MAX_SIZE);
            self.particles.push(Particle {
                position: position.into(),
                velocity: pack_velocity(velocity),
                remaining_ms: life,
                total_ms: life,
                size: (size * SIZE_SCALE) as i16,
                counter: self.counter,
            });
            self.counter = self.counter.wrapping_add(1);
        }
    }

    /// Where shape `+0x08` puts particle `i` of `count`, in the bone's frame (`FUN_14032da00`, §6).
    fn shape_position(&mut self, e: &Emitter, p: &Params, batch: &Batch, i: u32, count: u32) -> Option<Vec3> {
        let stepped = e.shape_flags & SHAPE_FLAG_STEPPED != 0;
        let s = &p.shape;
        let half = |rng: &mut Rng, v: f32| rng.range(v * -0.5, v * 0.5);
        Some(match e.shape {
            0 => Vec3::ZERO,
            1 if stepped => Vec3::new(batch.jitter - s[0] * 0.5 + i as f32 * s[0] / count as f32, 0.0, 0.0),
            1 => Vec3::new(half(&mut self.rng, s[0]), 0.0, 0.0),
            3 => Vec3::new(half(&mut self.rng, s[0]), 0.0, half(&mut self.rng, s[1])),
            4 => Vec3::new(half(&mut self.rng, s[0]), half(&mut self.rng, s[1]), half(&mut self.rng, s[2])),
            5 => {
                let (radius, angle) = if stepped {
                    (batch.radius, s[2] + batch.jitter + (s[3] - s[2]) * i as f32 / count as f32)
                } else {
                    (self.rng.range(s[0], s[1]), self.rng.range(s[2], s[3]))
                };
                Vec3::new(angle.cos() * radius, 0.0, angle.sin() * radius)
            }
            6 => {
                let mut d;
                loop {
                    d = Vec3::new(self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0));
                    if d.x != 0.0 || d.y != 0.0 || d.z != 0.0 {
                        break;
                    }
                }
                d.normalize() * self.rng.range(s[0], s[1])
            }
            // 8..11 spawn on the model's mesh and 12 along the parent's attachment points: not built yet.
            _ => return None,
        })
    }

    /// The velocity a particle is born with (§7.1 step 4).
    fn birth_velocity(&mut self, e: &Emitter, p: &Params, ctx: &StepContext, rotation: Mat3, local: Vec3, at: Vec3) -> Vec3 {
        let v = if e.flags & FLAG_FLY_TO_TARGET != 0 {
            (ctx.target - at).normalize_or_zero() * p.speed
        } else {
            let along = cone(&mut self.rng, p.direction, p.cone);
            let radial = cone(&mut self.rng, local.normalize_or_zero(), p.radial_cone);
            rotation * (radial * p.radial_speed + along * p.speed) + cone(&mut self.rng, p.extra_velocity, p.cone)
        };
        v * self.rng.range(p.speed_scale[0], p.speed_scale[1])
    }
}

/// The values the frame's spawns and steps read, sampled from the emitter's tracks (`FUN_1403146b0`).
struct Params {
    burst: [u32; 2],
    interval: [u32; 2],
    lifetime: [u32; 2],
    max_particles: u32,
    direction: Vec3,
    extra_velocity: Vec3,
    speed_scale: [f32; 2],
    acceleration: Vec3,
    cone: [f32; 2],
    speed: f32,
    radial_cone: [f32; 2],
    radial_speed: f32,
    size: [f32; 2],
    target: Vec3,
    /// The spawn shape's parameters in the order its sub-block lists them.
    shape: [f32; 6],
}

impl Params {
    fn sample(e: &Emitter, t: u32) -> Params {
        let f = |track: &Track<f32>| sample_f32(track, t);
        let pair = |tracks: &[Track<f32>; 2]| [f(&tracks[0]), f(&tracks[1])];
        let v3 = |track: &Track<[f32; 3]>| Vec3::from(sample_vec3(track, t));
        let sp = &e.shape_params;
        let mut shape = [0.0f32; 6];
        let fill = |shape: &mut [f32; 6], tracks: &[Track<f32>]| {
            for (s, track) in shape.iter_mut().zip(tracks) {
                *s = f(track);
            }
        };
        match e.shape {
            1 => fill(&mut shape, std::slice::from_ref(&sp.line)),
            3 => fill(&mut shape, &sp.rectangle),
            4 => fill(&mut shape, &sp.cuboid),
            5 => fill(&mut shape, &sp.disc),
            6 => fill(&mut shape, &sp.sphere),
            8..=11 => fill(&mut shape, &sp.mesh),
            _ => {}
        }
        Params {
            burst: [sample_u16(&e.burst[0], t) as u32, sample_u16(&e.burst[1], t) as u32],
            interval: [sample_u32(&e.interval[0], t), sample_u32(&e.interval[1], t)],
            lifetime: [sample_u32(&e.lifetime[0], t), sample_u32(&e.lifetime[1], t)],
            max_particles: sample_u32(&e.max_particles, t),
            direction: v3(&e.direction),
            extra_velocity: v3(&e.extra_velocity),
            speed_scale: pair(&e.speed_scale),
            acceleration: v3(&e.acceleration),
            cone: pair(&e.cone),
            speed: f(&e.speed),
            radial_cone: pair(&e.radial_cone),
            radial_speed: f(&e.radial_speed),
            size: pair(&e.size),
            target: v3(&e.target),
            shape,
        }
    }
}

/// A stepped burst's draws, shared by its particles.
#[derive(Default)]
struct Batch {
    jitter: f32,
    radius: f32,
}

struct StepContext {
    dt_ms: u32,
    /// The acceleration in world space (object `+0x3B0`).
    acceleration: Vec3,
    /// The target point in world space (object `+0x3C0`).
    target: Vec3,
    /// The speed curve's points this frame.
    speed_curve: Vec<(f32, f32)>,
    /// How far the emitter moved since the last frame, for the follow term (object `+0x120`, **PROVISIONAL**).
    emitter_motion: Vec3,
}

/// One particle's frame (`FUN_1403174a0`, §7.3).
fn step(q: &mut Particle, effect: &Effect, e: &Emitter, ctx: &StepContext, frame: &Frame) {
    let t = ctx.dt_ms as f32 * 0.001;
    let age = q.age();
    // PROVISIONAL: the base acceleration (object +0x70), force fields and wind are not applied yet.
    let v = q.velocity() + ctx.acceleration * t;
    q.velocity = pack_velocity(v);
    let old = Vec3::from(q.position);
    let mut x = old + v * curve_at(&ctx.speed_curve, age, 1.0) * t;

    if effect.inherit_motion && frame.model_speed > 0.0 {
        let share = 1.0 - lerp(effect.inherit_share[0], effect.inherit_share[1], age);
        let k = (1.0 - (t * effect.inherit_rate / frame.model_speed) * share).max(0.0);
        x += frame.model_motion * k;
    }
    if effect.follow_emitter && ctx.emitter_motion.length_squared() > 0.0 {
        let share = lerp(effect.follow_share[0], effect.follow_share[1], age).max(0.0);
        x += ctx.emitter_motion * share;
    }
    q.position = x.into();

    if e.kill_axes != 0 {
        let mut arrived = 0;
        for (axis, bit) in [1u32, 2, 4].into_iter().enumerate() {
            if e.kill_axes & bit != 0
                && (old[axis] * x[axis] <= 0.0 || (x[axis] - ctx.target[axis]).abs() <= e.kill_tolerance)
            {
                arrived += 1;
            }
        }
        // PROVISIONAL: the count is compared with the emitter's vtable +0x80, taken as the axes switched on.
        if arrived == (e.kill_axes & 7).count_ones() {
            q.remaining_ms = 0;
            return;
        }
    }
    q.remaining_ms = q.remaining_ms.wrapping_sub(ctx.dt_ms as i16);
}

/// `FUN_14032ca60`: tilt `v` by `rand(a, b)` about an axis across it, then turn it about itself by `rand(0, 2π)`,
/// keeping its length. A zero vector stays zero.
fn cone(rng: &mut Rng, v: Vec3, [a, b]: [f32; 2]) -> Vec3 {
    let len = v.length();
    if len == 0.0 {
        return Vec3::ZERO;
    }
    let d = v / len;
    let across = if d.x != 0.0 || d.z != 0.0 { Vec3::Y.cross(d).normalize() } else { Vec3::X };
    let tilt = rng.range(a, b);
    let spin = rng.range(0.0, TAU);
    Quat::from_axis_angle(d, spin) * (Quat::from_axis_angle(across, tilt) * d) * len
}

/// A life curve's used points this frame: `(position, value)`, positions `0..1`. `empty` stands in for a curve with
/// no points.
fn curve_points(c: &Curve<f32>, t: u32, empty: f32) -> Vec<(f32, f32)> {
    let n = (c.points as usize).min(c.values.len());
    if n == 0 {
        return vec![(0.0, empty)];
    }
    (0..n).map(|i| (sample_f32(&c.positions[i], t), sample_f32(&c.values[i], t))).collect()
}

/// `FUN_140318840`: piecewise linear over the points, extended along the first and last segments outside them.
fn curve_at(points: &[(f32, f32)], age: f32, empty: f32) -> f32 {
    let n = points.len();
    if n == 0 {
        return empty;
    }
    let mut i = 0;
    for &(position, _) in &points[1..] {
        if age < position {
            break;
        }
        i += 1;
    }
    let (a, b) = if i == n - 1 {
        if n == 1 {
            return points[0].1;
        }
        (points[n - 2], points[n - 1])
    } else {
        (points[i], points[i + 1])
    };
    if a.0 == b.0 {
        return if i == n - 1 { b.1 } else { a.1 };
    }
    (b.1 - a.1) / (b.0 - a.0) * (age - a.0) + a.1
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    (b - a) * t + a
}

/// A track's value at `time` (`FUN_1403091c0`): linear between the keys around it, the first or last key's outside
/// them, `zero` without keys.
fn sample<T: Copy>(track: &[(u32, T)], time: u32, zero: T, mix: impl Fn(T, T, f32) -> T) -> T {
    match track {
        [] => zero,
        [(_, v)] => *v,
        _ => {
            let i = track.partition_point(|&(k, _)| k <= time);
            if i == 0 {
                track[0].1
            } else if i == track.len() {
                track[i - 1].1
            } else {
                let ((t0, v0), (t1, v1)) = (track[i - 1], track[i]);
                mix(v0, v1, (time - t0) as f32 / (t1 - t0) as f32)
            }
        }
    }
}

fn sample_f32(track: &Track<f32>, time: u32) -> f32 {
    sample(track, time, 0.0, lerp)
}

fn sample_vec3(track: &Track<[f32; 3]>, time: u32) -> [f32; 3] {
    sample(track, time, [0.0; 3], |a, b, t| [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)])
}

/// An integer track's value at `time` (`FUN_14030a400` for `u8`, `FUN_140319d10` for `u32`): the last key at or
/// before it, the first key's before them, `0` without keys. Only the main sequence's sample counts
/// (`FUN_140319720`). **PROVISIONAL** for `u16` tracks, whose sampler is not traced.
fn sample_step<T: Copy + Default>(track: &[(u32, T)], time: u32) -> T {
    match track.partition_point(|&(k, _)| k <= time) {
        _ if track.is_empty() => T::default(),
        0 => track[0].1,
        i => track[i - 1].1,
    }
}

fn sample_u16(track: &Track<u16>, time: u32) -> u16 {
    sample_step(track, time)
}

fn sample_u32(track: &Track<u32>, time: u32) -> u32 {
    sample_step(track, time)
}

fn sample_u8(track: &Track<u8>, time: u32) -> u8 {
    sample_step(track, time)
}

fn pack_velocity(v: Vec3) -> [u16; 4] {
    [f32_to_f16(v.x), f32_to_f16(v.y), f32_to_f16(v.z), 0]
}

/// Round to the nearest half float (`FUN_1401c9800`); out of range saturates to the largest finite one.
fn f32_to_f16(v: f32) -> u16 {
    let bits = v.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let abs = bits & 0x7FFF_FFFF;
    let h = if abs < 0x3380_0000 {
        0
    } else if abs < 0x3880_0000 {
        // A subnormal half.
        let shift = 0x71 - (abs >> 23);
        (((abs & 0x7F_FFFF) | 0x80_0000) >> shift).wrapping_add(0x1000) >> 13
    } else if abs < 0x477F_F000 {
        (abs.wrapping_add(0xC800_1000)) >> 13
    } else {
        0x7BFF
    };
    sign | h as u16
}

fn f16_to_f32(h: u16) -> f32 {
    let sign = ((h & 0x8000) as u32) << 16;
    let exp = ((h >> 10) & 0x1F) as u32;
    let mant = (h & 0x3FF) as u32;
    let bits = match exp {
        0 if mant == 0 => sign,
        0 => {
            // Subnormal: normalise.
            let mut e = 113u32;
            let mut m = mant;
            while m & 0x400 == 0 {
                m <<= 1;
                e -= 1;
            }
            sign | (e << 23) | ((m & 0x3FF) << 13)
        }
        31 => sign | 0x7F80_0000 | (mant << 13),
        _ => sign | ((exp + 112) << 23) | (mant << 13),
    };
    f32::from_bits(bits)
}

/// The emitter's random numbers (the client's generator is an object at emitter `+0x38`; its sequence is not
/// reproduced). xorshift64*.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Rng {
        Rng(seed | 1)
    }

    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform in `[a, b)` (vtable `+0x38`).
    fn range(&mut self, a: f32, b: f32) -> f32 {
        let u = (self.next() >> 40) as f32 / (1u64 << 24) as f32;
        a + (b - a) * u
    }

    /// Uniform in `[a, b]` (vtable `+0x40`; **PROVISIONAL** that `b` is included).
    fn randi(&mut self, a: u32, b: u32) -> u32 {
        if b <= a {
            return a;
        }
        a + (self.next() % (b as u64 - a as u64 + 1)) as u32
    }
}

/// Dev tool (`openstar --dump-particles <m3 path> [<seconds>]`): run a model's emitters at the origin for that long
/// (default 2 s) in 33 ms frames, from the start of its first sequence, and print each live count and box every
/// quarter second.
pub fn dump(fs: &openstar_vfs::FileSystem, path: &str, seconds: f32) -> anyhow::Result<()> {
    let model = openstar_vfs::m3::Model::parse(&fs.read(path)?)?;
    println!("{path}: {} effects", model.effects.len());
    let mut sims: Vec<(usize, EmitterSim)> = Vec::new();
    for (i, fx) in model.effects.iter().enumerate() {
        let Some(e) = &fx.emitter else {
            println!("  effect {i}: ribbon (not simulated)");
            continue;
        };
        println!(
            "  effect {i}: bone {} kind {} shape {} blend {} flags {:#x}{}",
            fx.bone,
            e.kind,
            e.shape,
            fx.blend,
            e.flags,
            if e.kind == 0 { "" } else { " (not simulated)" }
        );
        println!(
            "    on {:?} burst {:?} interval {:?} lifetime {:?} max {:?}",
            fx.enabled, e.burst, e.interval, e.lifetime, e.max_particles
        );
        if let Some(sim) = EmitterSim::new(fx, 0x9E37_79B9_7F4A_7C15 ^ i as u64) {
            sims.push((i, sim));
        }
    }
    let start = model.animations.first().map_or(0, |a| a.start_ms);
    println!("  sequence from {start} ms");
    let dt = 33u32;
    let frames = (seconds * 1000.0 / dt as f32).ceil() as u32;
    for f in 1..=frames {
        let frame = Frame {
            bone: Mat4::IDENTITY,
            dt_ms: dt,
            time_ms: start + f * dt,
            model_motion: Vec3::ZERO,
            model_speed: 0.0,
        };
        for (i, sim) in &mut sims {
            sim.update(&model.effects[*i], &frame);
        }
        if (f * dt) / 250 != ((f - 1) * dt) / 250 {
            let line: Vec<String> = sims
                .iter()
                .map(|(i, s)| match s.bounds() {
                    Some((lo, hi)) => format!("#{i} {} [{:.2} .. {:.2}]", s.particles().len(), lo, hi),
                    None => format!("#{i} 0"),
                })
                .collect();
            println!("{:>5} ms: {}", f * dt, line.join("  "));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn effect(emitter: Emitter) -> Effect {
        Effect {
            bone: 0,
            field_02: 0xFFFF,
            kind: 0,
            mode: 0,
            fogged: false,
            lighting: 0,
            blend: 2,
            depth_state: 0,
            field_24: 0,
            ground_snap: 0,
            wind: 0.0,
            track_38: Vec::new(),
            enabled: vec![(0, 1)],
            force_mask: 0,
            inherit_motion: false,
            inherit_rate: 0.0,
            inherit_share: [0.0; 2],
            follow_emitter: false,
            follow_share: [0.0; 2],
            soft_distance: 0.0,
            emitter: Some(emitter),
            has_ribbon: false,
        }
    }

    /// An emitter at the origin: `burst` particles every `interval` ms, living `life` ms, flying up at 1 unit/s.
    fn fountain(burst: u16, interval: u32, life: u32) -> Emitter {
        let mut e = Emitter::default();
        e.burst = [vec![(0, burst)], vec![(0, burst)]];
        e.interval = [vec![(0, interval)], vec![(0, interval)]];
        e.lifetime = [vec![(0, life)], vec![(0, life)]];
        e.max_particles = vec![(0, 1000)];
        e.direction = vec![(0, [0.0, 1.0, 0.0])];
        e.speed = vec![(0, 1.0)];
        e.speed_scale = [vec![(0, 1.0)], vec![(0, 1.0)]];
        e.size = [vec![(0, 0.5)], vec![(0, 0.5)]];
        e
    }

    fn frame(time_ms: u32, dt_ms: u32) -> Frame {
        Frame { bone: Mat4::IDENTITY, dt_ms, time_ms, model_motion: Vec3::ZERO, model_speed: 0.0 }
    }

    #[test]
    fn spawns_by_interval_and_retires_by_life() {
        let fx = effect(fountain(2, 100, 250));
        let mut sim = EmitterSim::new(&fx, 1).unwrap();
        // 50 ms frames: a spawn every second frame, two particles each, each living 250 ms.
        let mut counts = Vec::new();
        for f in 1..=12 {
            sim.update(&fx, &frame(f * 50, 50));
            counts.push(sim.particles().len());
        }
        assert_eq!(counts, [0, 2, 2, 4, 4, 6, 4, 6, 4, 6, 4, 6]);
        let q = sim.particles()[0];
        assert_eq!(q.total_ms, 250);
        assert_eq!(q.size, (0.5 * 255.0) as i16);
    }

    #[test]
    fn particles_fly_along_the_emit_direction() {
        let fx = effect(fountain(1, 800, 5000));
        let mut sim = EmitterSim::new(&fx, 7).unwrap();
        let mut f = frame(0, 0);
        f.bone = Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0));
        // The accumulator reaches 1 after one interval...
        for t in (100..=800).step_by(100) {
            f.time_ms = t;
            f.dt_ms = 100;
            sim.update(&fx, &f);
        }
        assert_eq!(sim.particles().len(), 1);
        let q = sim.particles()[0];
        assert_eq!(q.position, [10.0, 0.0, 0.0]);
        assert!((q.velocity() - Vec3::Y).length() < 1e-3);
        // ... and the next half second moves it up by half a unit.
        for t in (900..=1300).step_by(100) {
            f.time_ms = t;
            sim.update(&fx, &f);
        }
        let q = sim.particles()[0];
        assert!((Vec3::from(q.position) - Vec3::new(10.0, 0.5, 0.0)).length() < 1e-3, "{:?}", q.position);
        assert_eq!(q.remaining_ms, 5000 - 500);
    }

    #[test]
    fn an_animated_switch_spawns_when_it_turns_on() {
        let mut fx = effect(fountain(3, 1000, 5000));
        fx.enabled = vec![(0, 0), (200, 1)];
        let mut sim = EmitterSim::new(&fx, 3).unwrap();
        sim.update(&fx, &frame(100, 100));
        assert_eq!(sim.particles().len(), 0);
        sim.update(&fx, &frame(200, 100));
        assert_eq!(sim.particles().len(), 3);
    }

    #[test]
    fn the_cap_holds_live_particles() {
        let mut e = fountain(50, 10, 10_000);
        e.max_particles = vec![(0, 20)];
        let fx = effect(e);
        let mut sim = EmitterSim::new(&fx, 5).unwrap();
        for f in 1..=10 {
            sim.update(&fx, &frame(f * 33, 33));
        }
        assert_eq!(sim.particles().len(), 20);
    }

    #[test]
    fn shapes_place_particles_inside_them() {
        let mut e = fountain(40, 10, 10_000);
        e.shape = 5;
        e.shape_params.disc = [vec![(0, 2.0)], vec![(0, 3.0)], vec![(0, 0.0)], vec![(0, TAU)]];
        let fx = effect(e);
        let mut sim = EmitterSim::new(&fx, 11).unwrap();
        sim.update(&fx, &frame(33, 33));
        assert!(!sim.particles().is_empty());
        for q in sim.particles() {
            let r = Vec3::from(q.position).length();
            assert!((2.0..=3.0001).contains(&r) && q.position[1] == 0.0, "{:?}", q.position);
        }
    }

    #[test]
    fn the_kill_axes_retire_a_particle_crossing_the_target() {
        let mut e = fountain(1, 800, 10_000);
        e.kill_axes = 2;
        e.flags = FLAG_TARGET_TRACK;
        e.target = vec![(0, [0.0, 0.25, 0.0])];
        let fx = effect(e);
        let mut sim = EmitterSim::new(&fx, 2).unwrap();
        // Spawned at the origin, moving up 1 unit/s: it starts on the y = 0 plane, so it is retired on its first step.
        for f in 1..=11 {
            sim.update(&fx, &frame(f * 100, 100));
        }
        assert!(sim.particles().is_empty());
    }

    #[test]
    fn curves_extend_their_end_segments() {
        let pts = [(0.0, 1.0), (0.5, 3.0)];
        assert_eq!(curve_at(&pts, 0.25, 1.0), 2.0);
        assert_eq!(curve_at(&pts, 1.0, 1.0), 5.0);
        assert_eq!(curve_at(&[(0.0, 4.0)], 0.7, 1.0), 4.0);
        assert_eq!(curve_at(&[], 0.7, 1.0), 1.0);
    }

    #[test]
    fn tracks_interpolate_and_clamp() {
        let t: Track<f32> = vec![(100, 1.0), (200, 3.0)];
        assert_eq!(sample_f32(&t, 0), 1.0);
        assert_eq!(sample_f32(&t, 150), 2.0);
        assert_eq!(sample_f32(&t, 500), 3.0);
        assert_eq!(sample_f32(&Vec::new(), 5), 0.0);
    }

    #[test]
    fn integer_tracks_step() {
        let t: Track<u32> = vec![(100, 5), (200, 9)];
        assert_eq!(sample_u32(&t, 0), 5);
        assert_eq!(sample_u32(&t, 199), 5);
        assert_eq!(sample_u32(&t, 200), 9);
        assert_eq!(sample_u8(&vec![(10_000, 1), (10_533, 0)], 10_300), 1);
        assert_eq!(sample_u8(&Vec::new(), 5), 0);
    }

    #[test]
    fn halves_round_trip() {
        for v in [0.0f32, 1.0, -2.5, 0.333, 1000.0, 6.0e-5] {
            let back = f16_to_f32(f32_to_f16(v));
            assert!((back - v).abs() <= v.abs() * 1e-3 + 1e-7, "{v} -> {back}");
        }
        assert_eq!(f32_to_f16(1.0), 0x3C00);
        assert_eq!(f32_to_f16(-2.0), 0xC000);
    }

    #[test]
    fn a_cone_keeps_length_and_tilts_within_its_range() {
        let mut rng = Rng::new(9);
        for _ in 0..100 {
            let v = cone(&mut rng, Vec3::new(0.0, 2.0, 0.0), [0.1, 0.2]);
            assert!((v.length() - 2.0).abs() < 1e-4);
            let angle = v.normalize().dot(Vec3::Y).acos();
            assert!((0.0999..=0.2001).contains(&angle), "{angle}");
        }
    }
}
