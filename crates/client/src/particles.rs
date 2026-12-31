//! The CPU particle emitter (`spec/rules/particles.md` §5..§9): spawning a model effect's particles and moving them
//! each frame, as `FUN_140314d80` (the emitter object's update) does, and what the draw needs from the emitter: its 32
//! per-particle variations (`FUN_1403135b0`) and its life curves baked to ten samples ([`EmitterSim::look`]).
//! `scene/particle_pass.rs` draws them. A model's ribbons are played beside its emitters ([`FxSim`], `ribbons.rs`).
//!
//! An [`EmitterSim`] belongs to one effect record of one model instance. Each frame the host passes the effect's bone
//! (its skinning matrix, §7), the frame time and the model's animation time ([`Frame`]); the emitter samples its
//! tracks at that time, moves and retires its particles, then spawns new ones. The particles live in the space the
//! record's mode names ([`Space`]): the world, the model or the bone itself. [`EmitterSim::particles`] is laid out as
//! the client's particle array (`0x1C` bytes each), which is also the vertex shader's instance stream.
//!
//! The mesh shapes (8..11) spawn on a [`SpawnMesh`] as posed this frame ([`MeshPose`]): the effect model's own or the
//! unit it is attached to. The attachment path (12) spawns along the weapon-trail points of the model the effect is
//! attached to ([`Trail`]).
//!
//! Kind 2 emitters are the environment particles (§7.4): the weather of the skies, spread through a box around the
//! emitter that its particles wrap in, their positions kept relative to it.
//!
//! Not simulated yet: emitter kind 1 (`FUN_140319e40`), force fields (header slot `0x308`), the world's wind, the
//! ground snap, the LOD scale on the spawn rate, the base acceleration (object `+0x70`) and the depth sort, which needs
//! the camera. The particle scale on the spawn rate is the host's to set ([`EmitterSim::amount`]).

use std::f32::consts::TAU;

use glam::{Mat3, Mat4, Quat, Vec3};
use openstar_vfs::m3::{Curve, Effect, Emitter, Ribbon, Track, GLOBAL_SEQUENCES};

use crate::lights::{LightBlock, ModelLights};
use crate::ribbons::{FieldPush, RibbonSim, Rig};
use crate::scene::{FxDraw, ParticleDraw, RibbonDraw, View};

/// The most particles one emitter keeps (`FUN_140314d80` caps the maximum-particles track at `0x400`).
pub const MAX_PARTICLES: u32 = 1024;
/// The longest frame the emitter steps by, ms (the instance's frame time is clamped to 100).
const MAX_DT_MS: u32 = 100;
/// A particle's size is kept as `min(size, 127) × 255` in an `i16`.
const MAX_SIZE: f32 = 127.0;
const SIZE_SCALE: f32 = 255.0;
/// The longest life a particle can have, ms (its life is an `i16`).
const MAX_LIFE_MS: u32 = 0x7FFF;

/// `+0x00`: the CPU emitter of environment particles (§7.4).
const KIND_ENVIRONMENT: u8 = 2;
/// Half the side of the box around the emitter the environment particles spawn and wrap in (`DAT_140b7a034`).
const ENVIRONMENT_REACH: f32 = 10.0;

/// Whether the simulation runs an emitter of `kind`: the two the CPU moves.
fn is_simulated(kind: u8) -> bool {
    matches!(kind, 0 | KIND_ENVIRONMENT)
}

/// `+0xEC8` flags read by the simulation.
const FLAG_FLY_TO_TARGET: u32 = 0x1;
const FLAG_TARGET_TRACK: u32 = 0x2;
/// `+0x0A`: spread a burst evenly over the shape.
const SHAPE_FLAG_STEPPED: u16 = 0x1;
/// `+0x0A`: a mesh shape keeps only the particles inside the shape's box (§6).
const SHAPE_FLAG_BOX: u16 = 0x2;
/// `+0x0A`: a mesh shape spawns only on the submeshes of `geoset_keys` (§6.1).
const SHAPE_FLAG_GEOSETS: u16 = 0x4;
/// The shape that spawns along the parent's weapon-trail points (§6.2).
const SHAPE_TRAIL: u16 = 12;

/// The `ModelAttachment` points shape 12 runs through, in order (`DAT_140af1508`): `WEAPONTRAIL_1..4`.
pub const TRAIL_POINTS: [u16; 4] = [27, 28, 29, 30];
/// `WEAPONTRAIL_CENTER`: the point its particles move out from.
pub const TRAIL_CENTER: u16 = 31;

/// The weapon-trail points of the model an effect is attached to, in the world, as posed this frame: those of
/// [`TRAIL_POINTS`] and [`TRAIL_CENTER`] the model carries (the parent's vtable `+0x350` / `+0x358`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Trail {
    pub points: [Option<Vec3>; 4],
    pub center: Option<Vec3>,
}

/// Shape 12's path, as the emitter's update builds it when its parent changes (`FUN_140314d80`): the trail points up
/// to the first the parent lacks, as they stood then (object `+0x20`, count `+0x18`), and the running length to each
/// over the whole (`+0x3DC`; 0 for the first).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TrailPath {
    pub(crate) points: Vec<Vec3>,
    pub(crate) lengths: Vec<f32>,
}

impl TrailPath {
    /// `None` when the parent has not even the first point: the client then leaves its path as it was.
    pub(crate) fn new(trail: &Trail) -> Option<TrailPath> {
        let points: Vec<Vec3> = trail.points.iter().map_while(|p| *p).collect();
        if points.is_empty() {
            return None;
        }
        let mut total = 0.0;
        let mut lengths = vec![0.0];
        for w in points.windows(2) {
            total += (w[1] - w[0]).length();
            lengths.push(total);
        }
        // A path of no length divides by zero as the client's does: its lengths are NaN and nothing spawns on it.
        for l in &mut lengths {
            *l /= total;
        }
        Some(TrailPath { points, lengths })
    }
}

/// One particle, laid out as the client's (`0x1C` bytes, the vertex shader's instance stream: `POSITION`, `NORMAL`,
/// `TEXCOORD0`).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Particle {
    /// Position in the emitter's space ([`Space`]); in the world once [`EmitterSim::placed`].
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

/// The space an effect's particles or sections live in (`rec+0x08`, `FUN_140300fd0` at `0x14030521a` for the update and
/// `0x14032c7d2` for the draw): with mode 0 the effect's bone, which carries them wherever it goes, with 1 the model,
/// with 2 the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Space {
    pub to_world: Mat4,
    /// The inverse; 0 while the bone has no size, when nothing of the world has a place in it.
    pub from_world: Mat4,
}

impl Space {
    pub const WORLD: Space = Space { to_world: Mat4::IDENTITY, from_world: Mat4::IDENTITY };

    /// That of `effect`, whose bone is at `bone` and whose model is at `model` in the world. An environment emitter's
    /// is its bone in every file but one (`[data]`), which is taken alike.
    pub fn of(effect: &Effect, bone: Mat4, model: Mat4) -> Space {
        let environment = effect.emitter.as_ref().is_some_and(|e| e.kind == KIND_ENVIRONMENT);
        match effect.mode {
            0 => Space::at(bone),
            _ if environment => Space::at(bone),
            1 => Space::at(model),
            _ => Space::WORLD,
        }
    }

    fn at(to_world: Mat4) -> Space {
        let inverse = to_world.inverse();
        Space { to_world, from_world: if inverse.is_finite() { inverse } else { Mat4::ZERO } }
    }

    fn trail(&self, trail: &Trail) -> Trail {
        let put = |p: Option<Vec3>| Some(self.from_world.transform_point3(p?));
        Trail { points: trail.points.map(put), center: put(trail.center) }
    }
}

/// The axes in the world that a quad of `orientation` 3 or 4 is turned in and lies in the XY plane of
/// (`ParticleGPUVS`, `spec/rules/particles.md` §9.2 step 3): the world's own with 3 (constants `[4..6]`, the view alone),
/// those of the emitter's `bone` with 4 (`[16..18]`). The other orientations do not read them.
pub(crate) fn quad_axes(orientation: u8, bone: Mat3) -> Mat3 {
    if orientation == 4 { bone } else { Mat3::IDENTITY }
}

/// What the host gives the emitter each frame. The places are in the effect's [`Space`].
#[derive(Debug, Clone, Copy)]
pub struct Frame<'a> {
    pub space: Space,
    /// The effect's bone, its skinning matrix (instance `+0x338`); the identity in its own space.
    pub bone: Mat4,
    /// The length of the first row of that matrix in the world, which sizes the quads and the ribbons
    /// (`0x140316240`, `FUN_140323d50`; both get the bone's matrix, `0x14032c864`, not the model's).
    pub scale: f32,
    /// The frame time, ms (clamped to 100).
    pub dt_ms: u32,
    /// The main sequence's model time, ms: the integer tracks' (§4).
    pub time_ms: u32,
    /// The instance's playing sequences, oldest first, the main one last ([`At`]); empty for the main one alone.
    pub layers: &'a [Layer],
    /// How far the model moved this frame (instance `+0xB0`), for the inherit-motion term.
    pub model_motion: Vec3,
    /// The instance's motion scalar that term divides by (instance vtable `+0x58`, `[unproven]` meaning); the term is
    /// skipped while it is not positive.
    pub model_speed: f32,
    /// The effect model's own mesh, for shapes 8 and 9.
    pub own: Option<MeshPose<'a>>,
    /// The mesh of the model the effect is attached to (instance `+0x4C0`), for shapes 10 and 11; they use the own
    /// mesh without one.
    pub parent: Option<MeshPose<'a>>,
    /// The weapon-trail points of the model the effect is attached to, for shape 12; `None` without that model.
    pub trail: Option<&'a Trail>,
}

/// A model's mesh as the mesh spawn shapes read it (`FUN_14032da00`, §6): its vertices, their skin, its triangles and
/// the geometry record's spawn tables ([`openstar_vfs::m3::SpawnTables`]), in the model's space.
#[derive(Debug, Clone, Default)]
pub struct SpawnMesh {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    bones: Vec<[u16; 4]>,
    /// All zero for a model with no skeleton: its vertices are not skinned.
    weights: Vec<[f32; 4]>,
    /// Relative to their submesh's first vertex.
    indices: Vec<u32>,
    /// Per submesh, its first index and first vertex.
    submeshes: Vec<(u32, u32)>,
    /// Per submesh, its vertex count and the geoset key a geoset-limited shape matches it by: `None` when it has no
    /// geoset with a key, or its header slot `0x0F0` record is missing or has bit 4 (`FUN_14032f130`).
    limits: Vec<(u32, Option<u16>)>,
    tables: openstar_vfs::m3::SpawnTables,
}

/// An emitter's tables for spawning only on the submeshes of its geosets (shape flag 4, `FUN_14032f130`): per
/// submesh, the area (object `+0x400`) and the vertices (object `+0x3F0`) of the kept ones before it, then their
/// totals.
#[derive(Debug, Clone, Default, PartialEq)]
struct Limited {
    area: Vec<f32>,
    vertices: Vec<u32>,
}

impl SpawnMesh {
    /// `None` for a model with no mesh, or whose spawn tables do not cover its submeshes.
    pub fn new(model: &openstar_vfs::m3::Model) -> Option<SpawnMesh> {
        let t = &model.spawn;
        let n = model.submeshes.len();
        if model.vertices.is_empty() || n == 0 || t.first_vertex.len() <= n || t.first_triangle.len() <= n {
            return None;
        }
        let skinned = !model.bones.is_empty();
        let v = &model.vertices;
        Some(SpawnMesh {
            positions: v.iter().map(|v| Vec3::from(v.position)).collect(),
            normals: v.iter().map(|v| Vec3::from(v.normal)).collect(),
            bones: v.iter().map(|v| v.bone_indices).collect(),
            weights: v.iter().map(|v| if skinned { v.bone_weights } else { [0.0; 4] }).collect(),
            indices: model.indices.clone(),
            submeshes: model.submeshes.iter().map(|s| (s.start_index, s.start_vertex)).collect(),
            limits: model.submeshes.iter().map(|s| (s.vertex_count, limit_key(model, s))).collect(),
            tables: t.clone(),
        })
    }

    /// The tables of an emitter limited to the geosets with `keys` (`FUN_14032f130`). A submesh is kept when its key
    /// is one of them; its area is its share of the running areas.
    fn limited(&self, keys: &[u32; 4]) -> Limited {
        let t = &self.tables;
        let area = |i: usize| t.area.get(i).copied().unwrap_or(0.0);
        let (mut a, mut v) = (0.0f32, 0u32);
        let mut out = Limited::default();
        for (s, &(count, key)) in self.limits.iter().enumerate() {
            out.area.push(a);
            out.vertices.push(v);
            if key.is_some_and(|k| keys.contains(&u32::from(k))) {
                a += area(t.first_triangle[s + 1] as usize) - area(t.first_triangle[s] as usize);
                v += count;
            }
        }
        out.area.push(a);
        out.vertices.push(v);
        out
    }

    /// The submesh and its triangle (from 0) a draw `r` in `[0, total)` lands on with `limited`'s areas, `None` when
    /// the submesh's share is below `1e-5`. The draw is moved into the submesh's running areas, from its second
    /// triangle's, and rounded to a half float twice as the client's is.
    fn limited_triangle_at(&self, limited: &Limited, r: f32) -> Option<(usize, usize)> {
        let t = &self.tables;
        let area = |i: usize| t.area.get(i).copied().unwrap_or(f32::MAX);
        let c = &limited.area;
        let k = first_failing(1, self.submeshes.len(), |k| c[k] <= r);
        let share = c[k] - c[k - 1];
        if share < 1e-5 {
            return None;
        }
        let (start, end) = (t.first_triangle[k - 1] as usize, t.first_triangle[k] as usize);
        let from = area(start + 1);
        let half = |v: f32| f16_to_f32(f32_to_f16(v));
        let r = half(half((area(end) - from) * ((r - c[k - 1]) / share)) + from);
        Some((k - 1, first_failing(start + 1, end, |j| area(j) <= r) - start - 1))
    }

    /// The vertex a draw `v` of `limited`'s vertices takes, as [`SpawnMesh::vertex_for`] over its counts.
    fn limited_vertex_for(&self, limited: &Limited, v: u32) -> Option<usize> {
        let c = &limited.vertices;
        let k = first_failing(1, self.submeshes.len(), |k| c[k] <= v);
        usize::try_from(i64::from(self.submeshes[k - 1].1) - i64::from(c[k - 1]) + i64::from(v)).ok()
    }

    /// The submesh and its triangle (from 0) a draw `r` in `[0, 1)` lands on: the last submesh whose first running
    /// area is at most `r`, then the first of its triangles whose running area passes `r` (or its last).
    fn triangle_at(&self, r: f32) -> (usize, usize) {
        let t = &self.tables;
        let area = |i: usize| t.area.get(i).copied().unwrap_or(f32::MAX);
        let first = |s: usize| t.first_triangle[s] as usize;
        let k = first_failing(1, self.submeshes.len(), |k| area(first(k)) <= r);
        let start = first(k - 1);
        (k - 1, first_failing(start + 1, first(k), |j| area(j) <= r) - start - 1)
    }

    /// The vertex a draw `v` of the counted ones takes: the submesh it falls in by the vertices before each, at `v`'s
    /// place in it. A submesh the tables skip (no spawns on it) adds nothing to the count.
    fn vertex_for(&self, v: u32) -> Option<usize> {
        let t = &self.tables;
        let k = first_failing(1, self.submeshes.len(), |k| t.first_vertex[k] <= v);
        usize::try_from(i64::from(self.submeshes[k - 1].1) - i64::from(t.first_vertex[k - 1]) + i64::from(v)).ok()
    }
}

/// The geoset key submesh `s` is matched by in geoset-limited spawning (`FUN_14032f130`): its geoset's key (the low
/// half of its `geoset_lut` entry) when that is not 0 and its header slot `0x0F0` record exists without bit 4.
fn limit_key(model: &openstar_vfs::m3::Model, s: &openstar_vfs::m3::Submesh) -> Option<u16> {
    let key = model.geoset_lut.get(usize::from(s.geoset_id)).map(|&e| e as u16).filter(|&k| k != 0)?;
    let flags = model.flags_0f0.get(usize::from(s.field_18))?;
    (flags & 4 == 0).then_some(key)
}

/// A [`SpawnMesh`] as posed this frame: `skin` holds the skinning matrices its vertices' bones index (to the model's
/// space), `world` places the model in the world.
#[derive(Debug, Clone, Copy)]
pub struct MeshPose<'a> {
    pub mesh: &'a SpawnMesh,
    pub skin: &'a [Mat4],
    pub world: Mat4,
}

impl MeshPose<'_> {
    /// Vertex `v`'s skinning matrix: its bones' matrices by their weights, up to the first zero weight. A vertex with
    /// no weights is not skinned (`FUN_14032da00`).
    fn skin_matrix(&self, v: usize) -> Mat4 {
        let (b, w) = (self.mesh.bones[v], self.mesh.weights[v]);
        if w == [0.0; 4] {
            return Mat4::IDENTITY;
        }
        let bone = |i: usize| self.skin.get(usize::from(b[i])).copied().unwrap_or(Mat4::IDENTITY);
        let mut m = bone(0) * w[0];
        for (i, &weight) in w.iter().enumerate().skip(1) {
            if weight == 0.0 {
                break;
            }
            m += bone(i) * weight;
        }
        m
    }

    /// Vertex `v` skinned: its position and normal in the model's space.
    fn vertex_at(&self, v: usize) -> Option<(Vec3, Vec3)> {
        let p = *self.mesh.positions.get(v)?;
        let m = self.skin_matrix(v);
        Some((m.transform_point3(p), m.transform_vector3(self.mesh.normals[v])))
    }

    /// Shapes 8 and 10: a point on a triangle picked by area. A draw in `[0, 1)` finds the submesh, then the triangle
    /// in it, by the running areas; two more weigh its corners `(a, b, 1 − a − b)`, not folded back into the triangle.
    fn surface(&self, rng: &mut Rng) -> Option<(Vec3, Vec3)> {
        if self.mesh.tables.area.is_empty() {
            return None;
        }
        let (submesh, triangle) = self.mesh.triangle_at(rng.range(0.0, 1.0));
        self.on_triangle(rng, submesh, triangle)
    }

    /// Shapes 8 and 10 limited to geosets: as [`MeshPose::surface`], the draw in `[0, total)` over `limited`'s areas.
    fn limited_surface(&self, rng: &mut Rng, limited: &Limited) -> Option<(Vec3, Vec3)> {
        let total = *limited.area.last()?;
        if total == 0.0 {
            return None;
        }
        let (submesh, triangle) = self.mesh.limited_triangle_at(limited, rng.range(0.0, total))?;
        self.on_triangle(rng, submesh, triangle)
    }

    /// A point on `submesh`'s `triangle`, its corners weighed by two draws.
    fn on_triangle(&self, rng: &mut Rng, submesh: usize, triangle: usize) -> Option<(Vec3, Vec3)> {
        let mesh = self.mesh;
        let (first_index, first_vertex) = mesh.submeshes[submesh];
        let base = triangle * 3 + first_index as usize;
        let mut corners = [(Vec3::ZERO, Vec3::ZERO); 3];
        for (c, corner) in corners.iter_mut().enumerate() {
            let v = *mesh.indices.get(base + c)? + first_vertex;
            let (p, n) = self.vertex_at(v as usize)?;
            *corner = (p, n.normalize_or_zero());
        }
        let (a, b) = (rng.range(0.0, 1.0), rng.range(0.0, 1.0));
        let weights = [a, b, 1.0 - a - b];
        let weighed = corners.iter().zip(weights);
        Some(weighed.fold((Vec3::ZERO, Vec3::ZERO), |(p, n), (&(cp, cn), w)| (p + cp * w, n + cn * w)))
    }

    /// Shapes 9 and 11: a vertex drawn from those of the submeshes the tables count (geometry `+0x90`, their total),
    /// found in its submesh by the vertices before each.
    fn vertex(&self, rng: &mut Rng) -> Option<(Vec3, Vec3)> {
        let total = self.mesh.tables.first_vertex.last().copied().unwrap_or(0);
        if total == 0 {
            return None;
        }
        self.vertex_at(self.mesh.vertex_for(rng.randi(0, total - 1))?)
    }

    /// Shapes 9 and 11 limited to geosets: a vertex drawn from `limited`'s.
    fn limited_vertex(&self, rng: &mut Rng, limited: &Limited) -> Option<(Vec3, Vec3)> {
        let total = *limited.vertices.last()?;
        if total == 0 {
            return None;
        }
        self.vertex_at(self.mesh.limited_vertex_for(limited, rng.randi(0, total - 1))?)
    }
}

/// The first index in `lo..hi` where `passes` fails, `hi` if none does, for `passes` true then false over the range:
/// the client's binary searches over the spawn tables.
fn first_failing(mut lo: usize, mut hi: usize, passes: impl Fn(usize) -> bool) -> usize {
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if passes(mid) {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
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
    /// The 32 random variations the particles pick from by `counter mod 32` (§9.1).
    variations: [Variation; VARIATIONS],
    rng: Rng,
    /// The geoset-limited tables (shape flag 4) and the mesh they were built for, by address: the client builds them
    /// when the emitter is made and again when its model is attached or detached (`FUN_14032f130`).
    limited: Option<(usize, Limited)>,
    /// Shape 12's path, and how many points it was built from (§6.2).
    trail: Option<TrailPath>,
    /// The emitter's place in the world, whose motion an environment emitter's particles do not follow; `None` before
    /// the first update.
    place: Option<Vec3>,
    /// The space the particles live in and the size of the bone, as last updated.
    space: Space,
    scale: f32,
    /// That bone's matrix in the world, its place left out.
    bone: Mat3,
    /// The particles' acceleration as last updated (object `+0x3B0`).
    acceleration: Vec3,
    /// The target point as last updated (object `+0x3C0`).
    target: Vec3,
    /// An environment emitter's drift.
    drift: Drift,
    /// Whether its model was stopped: it spawns no more, and its particles live out their lives
    /// (`spec/rules/spell-visuals-and-beams.md` §6.10).
    stopped: bool,
    /// What the spawn accumulator's gain is multiplied by: `particle.envParticleScale` for the weather's emitters
    /// (`DAT_140c42610`, §7.1 step 2), 1 for every other. The host sets it.
    pub amount: f32,
}

/// The velocity an environment emitter's particles all share (object `+0x550`): it holds a while, then turns into a
/// newly drawn birth velocity over a while, and so on (`FUN_140314d80`, §7.4).
#[derive(Debug, Clone, Copy, Default)]
struct Drift {
    /// Object `+0x560`, `+0x570`.
    from: Vec3,
    to: Vec3,
    /// When the phase began and ends, ms of `clock_ms` (`+0x580`, `+0x584`); no phase yet while both are 0.
    start_ms: u64,
    end_ms: u64,
    /// Whether the phase coming next holds (`+0x588`).
    hold_next: bool,
    /// The emitter's clock, ms.
    clock_ms: u64,
}

impl Drift {
    /// The velocity now.
    fn now(&self) -> Vec3 {
        if self.end_ms <= self.start_ms {
            return self.to;
        }
        let k = (self.clock_ms - self.start_ms) as f32 / (self.end_ms - self.start_ms) as f32;
        self.from.lerp(self.to, k.min(1.0))
    }
}

/// `v` wrapped into `[-10, 10)` as `FUN_140314d80` wraps each axis.
fn wrap(v: f32) -> f32 {
    let r = ENVIRONMENT_REACH;
    if v >= 0.0 { (v + r) % (2.0 * r) - r } else { (v - r) % (2.0 * r) + r }
}

impl EmitterSim {
    /// An emitter for `effect`, if it has one this simulation runs (kinds 0 and 2, the CPU emitters).
    pub fn new(effect: &Effect, seed: u64) -> Option<EmitterSim> {
        let emitter = effect.emitter.as_ref()?;
        if !is_simulated(emitter.kind) {
            log::debug!("particles: emitter kind {} is not simulated", emitter.kind);
            return None;
        }
        // An animated switch starts off, so it spawns at once when it first turns on; a constant one does not
        // (FUN_140318540 writes only a single key's value).
        let was_on = effect.enabled.len() == 1 && effect.enabled[0].1 != 0;
        let mut rng = Rng::new(seed);
        let variations = std::array::from_fn(|_| Variation::new(emitter, &mut rng));
        Some(EmitterSim {
            particles: Vec::new(),
            accumulator: 0.0,
            was_on,
            counter: 0,
            prev_origin: None,
            bounds: None,
            variations,
            rng,
            limited: None,
            trail: None,
            place: None,
            space: Space::WORLD,
            scale: 1.0,
            bone: Mat3::IDENTITY,
            acceleration: Vec3::ZERO,
            target: Vec3::ZERO,
            drift: Drift::default(),
            stopped: false,
            amount: 1.0,
        })
    }

    /// Spawn no more; the particles there are live out their lives.
    pub fn stop(&mut self) {
        self.stopped = true;
    }

    pub fn particles(&self) -> &[Particle] {
        &self.particles
    }

    /// The particles in the world, to draw.
    pub fn placed(&self) -> Vec<Particle> {
        if self.space == Space::WORLD {
            return self.particles.clone();
        }
        let to_world = self.space.to_world;
        let put = |q: &Particle| Particle {
            position: to_world.transform_point3(q.position.into()).into(),
            velocity: pack_velocity(to_world.transform_vector3(q.velocity())),
            ..*q
        };
        self.particles.iter().map(put).collect()
    }

    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        self.bounds
    }

    /// What the draw reads from the emitter this frame (§9): its life curves baked with the instance's sequences
    /// `at`, its variations and its constants. `effect` must be the one this emitter was made for.
    pub fn look(&self, effect: &Effect, at: At) -> Option<Look> {
        let e = effect.emitter.as_ref()?;
        let time_ms = at.main;
        let curve = |c: &Curve<f32>, values: Values, empty: f32| {
            let points = curve_points(c, at, values, empty);
            std::array::from_fn(|i| curve_at(&points, i as f32 / (LOOK_SAMPLES - 1) as f32, empty))
        };
        let colour = |c: &Curve<u32>| -> [[f32; 3]; LOOK_SAMPLES] {
            let channels = colour_points(c, time_ms);
            std::array::from_fn(|s| {
                let age = s as f32 / (LOOK_SAMPLES - 1) as f32;
                std::array::from_fn(|k| curve_at(&channels[k], age, 1.0))
            })
        };
        let pivot: [[f32; 2]; LOOK_SAMPLES] = if e.flags & Emitter::FLAG_PIVOT != 0 {
            let n = (e.pivot.points as usize).min(e.pivot.values.len());
            let points: Vec<(f32, [f32; 2])> = (0..n)
                .map(|i| {
                    let mix = |a: [f32; 2], b: [f32; 2], t| [lerp(a[0], b[0], t), lerp(a[1], b[1], t)];
                    // Two half floats, blended (`FUN_140319530`).
                    let v = at.blend(|t| sample(&e.pivot.values[i], t, [0.5; 2], mix), mix);
                    (sample_f32(&e.pivot.positions[i], time_ms), v)
                })
                .collect();
            std::array::from_fn(|s| {
                let age = s as f32 / (LOOK_SAMPLES - 1) as f32;
                std::array::from_fn(|k| {
                    let channel: Vec<(f32, f32)> = points.iter().map(|&(at, v)| (at, v[k])).collect();
                    curve_at(&channel, age, 0.5)
                })
            })
        } else {
            [[0.5; 2]; LOOK_SAMPLES]
        };
        Some(Look {
            opacity: curve(&e.opacity, Values::Byte, 1.0),
            size: curve(&e.size_curve, Values::Half, 1.0),
            stretch: curve(&e.stretch, Values::Half, 1.0),
            speed: curve(&e.speed_curve, Values::Half, 1.0),
            pivot,
            colour: [colour(&e.colour[0]), colour(&e.colour[1])],
            variations: self.variations,
            orientation: e.orientation,
            rotation_mode: e.rotation_mode,
            velocity_kind: e.velocity_kind(),
            length_by_speed: e.flags & Emitter::FLAG_LENGTH_BY_SPEED != 0,
            length: if e.quad_length.is_empty() { 1.0 } else { at.blend(|t| sample_half(&e.quad_length, t), lerp) },
            acceleration: self.space.to_world.transform_vector3(self.acceleration).into(),
            space_size: self.space.to_world.x_axis.truncate().length(),
            frame_size: e.sheet_frame_size,
            frame_ms: e.sheet_frame_ms.max(1),
            columns: 1 << e.sheet_columns_log2.min(16),
            frames: e.sheet_frames.max(1),
            sheet_animates: e.flags & Emitter::FLAG_SHEET_ANIMATES != 0,
            sheet_loops: e.flags & Emitter::FLAG_SHEET_LOOPS != 0,
            pulse: e.pulse,
            pulse_range: e.pulse_range,
            soft_distance: effect.soft_distance,
            near_fade: if e.kind == KIND_ENVIRONMENT { NEAR_FADE_ENVIRONMENT } else { NEAR_FADE },
            blend: effect.blend,
            lighting: Lighting::of(effect, e, self.space.to_world.transform_point3(self.target)),
            fogged: effect.fogged,
            texture_blend: TextureBlend::of(e),
        })
    }

    /// Advance one frame (`FUN_140314d80`). `effect` must be the one this emitter was made for.
    pub fn update(&mut self, effect: &Effect, frame: &Frame) {
        let Some(emitter) = effect.emitter.as_ref() else { return };
        let dt = frame.dt_ms.min(MAX_DT_MS);
        let at = At::of(frame);
        let p = Params::sample(emitter, at);
        (self.space, self.scale) = (frame.space, frame.scale);
        self.bone = Mat3::from_mat4(frame.space.to_world * frame.bone);
        let place = frame.space.to_world.transform_point3(frame.bone.w_axis.truncate());
        let moved = self.place.map_or(Vec3::ZERO, |was| place - was);
        self.place = Some(place);
        // Environment particles live in the bone's space, but are put back by its motion so that they stay where they
        // were in the world.
        let environment = emitter.kind == KIND_ENVIRONMENT;
        if environment {
            let moved = frame.space.from_world.transform_vector3(moved);
            for q in &mut self.particles {
                q.position = (Vec3::from(q.position) - moved).into();
            }
        }
        let origin = frame.bone.w_axis.truncate();
        let rotation = Mat3::from_mat4(frame.bone);
        let mut ctx = StepContext {
            dt_ms: dt,
            drift: Vec3::ZERO,
            // Along the world's axes, whatever the bone's turn and size (`FUN_140314d80`'s fourth argument).
            acceleration: frame.space.from_world.transform_vector3(p.acceleration),
            target: if emitter.flags & FLAG_TARGET_TRACK != 0 { frame.bone.transform_point3(p.target) } else { origin },
            speed_curve: curve_points(&emitter.speed_curve, at, Values::Half, 1.0),
            emitter_motion: self.prev_origin.map_or(Vec3::ZERO, |prev| origin - prev),
        };

        self.acceleration = ctx.acceleration;
        self.target = ctx.target;

        if environment {
            self.drift.clock_ms += u64::from(frame.dt_ms);
            if !self.particles.is_empty() {
                self.turn_drift(emitter, &p, &ctx, frame, rotation);
            }
            ctx.drift = self.drift.now();
        }

        // Move the particles, from the last; a dead one is replaced by the last (FUN_1403174a0).
        if dt != 0 {
            let mut i = self.particles.len();
            while i > 0 {
                i -= 1;
                if self.particles[i].remaining_ms > 0 {
                    step(&mut self.particles[i], effect, emitter, &ctx, frame);
                    if environment {
                        self.particles[i].position = self.particles[i].position.map(wrap);
                    }
                }
                if self.particles[i].remaining_ms < 1 {
                    self.particles.swap_remove(i);
                }
            }
        }

        // The client rebuilds the path when the parent model changes. **PROVISIONAL**: a host passes no model identity,
        // so ours is rebuilt when the number of points the parent carries changes.
        if let Some(trail) = frame.trail.filter(|_| emitter.shape == SHAPE_TRAIL) {
            let count = trail.points.iter().take_while(|p| p.is_some()).count();
            if self.trail.as_ref().is_none_or(|t| t.points.len() != count) {
                self.trail = TrailPath::new(trail).or(self.trail.take());
            }
        }

        let on = sample_u8(&effect.enabled, frame.time_ms) != 0 && !self.stopped;
        if on {
            self.spawn(emitter, &p, &ctx, frame, origin, rotation, dt);
        }
        self.was_on = on;

        let radius = curve_points(&emitter.size_curve, at, Values::Half, 0.0).iter().fold(0.0f32, |m, &(_, v)| m.max(v))
            * p.size[1] * frame.scale;
        let to_world = frame.space.to_world;
        self.bounds = self.particles.iter().map(|q| to_world.transform_point3(q.position.into())).fold(None, |b, x| match b {
            None => Some((x, x)),
            Some((lo, hi)) => Some((lo.min(x), hi.max(x))),
        });
        self.bounds = self.bounds.map(|(lo, hi)| (lo - Vec3::splat(radius), hi + Vec3::splat(radius)));
        self.prev_origin = Some(origin);
    }

    /// Start the drift's next phase once this one's end has come: a hold of `randi(+0xEA4, +0xEA8)` ms at the
    /// velocity reached, or a turn into a new birth velocity over `randi(+0xEAC, +0xEB0)` ms, in turn, a turn first.
    ///
    /// **PROVISIONAL**: the client's first turn counts from its clock's 0, so it starts all but over; ours starts at
    /// the velocity drawn.
    fn turn_drift(&mut self, e: &Emitter, p: &Params, ctx: &StepContext, frame: &Frame, rotation: Mat3) {
        if self.drift.clock_ms < self.drift.end_ms {
            return;
        }
        let first = self.drift.end_ms == 0;
        let hold = self.drift.hold_next;
        let [low, high] = if hold { [e.respawn[0], e.respawn[1]] } else { [e.respawn[2], e.respawn[3]] };
        let length = self.rng.randi(low, high);
        self.drift.from = self.drift.to;
        if !hold {
            if let Some((at, outward)) = self.shape_position(e, p, &Batch::default(), frame, 0, 1) {
                self.drift.to = self.birth_velocity(e, p, ctx, rotation, outward, at);
            }
            if first {
                self.drift.from = self.drift.to;
            }
        }
        self.drift.start_ms = self.drift.end_ms;
        self.drift.end_ms = self.drift.clock_ms + u64::from(length).max(1);
        if first {
            self.drift.start_ms = self.drift.clock_ms;
        }
        self.drift.hold_next = !hold;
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
        // The client scales the gain alone: a burst keeps its size and the cap its number. PROVISIONAL: the LOD scale
        // (DAT_140c42510) is taken as 1.
        self.accumulator += dt as f32 / interval as f32 * self.amount;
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
            let Some((position, outward)) = self.shape_position(e, p, &batch, frame, i, count) else { continue };
            // Environment particles spawn anywhere in the box; the shape only gives their direction (`0x14032de23`).
            let position = if e.kind == KIND_ENVIRONMENT {
                let r = ENVIRONMENT_REACH;
                rotation * Vec3::from_array(std::array::from_fn(|_| self.rng.range(-r, r)))
            } else {
                position
            };
            // The mesh and trail shapes' particles are not spread along the path.
            let position = if (8..=SHAPE_TRAIL).contains(&e.shape) {
                position
            } else {
                position + smear * (count - i - 1) as f32
            };
            let velocity = self.birth_velocity(e, p, ctx, rotation, outward, position);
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

    /// Where shape `+0x08` puts particle `i` of `count` in the emitter's space, and the outward direction in the bone's frame
    /// (`FUN_14032da00`, §6).
    #[allow(clippy::too_many_arguments)]
    fn shape_position(
        &mut self,
        e: &Emitter,
        p: &Params,
        batch: &Batch,
        frame: &Frame,
        i: u32,
        count: u32,
    ) -> Option<(Vec3, Vec3)> {
        if (8..=11).contains(&e.shape) {
            return self.mesh_position(e, p, frame);
        }
        if e.shape == SHAPE_TRAIL {
            return self.trail_position(frame);
        }
        let local = self.local_position(e, p, batch, i, count)?;
        Some((frame.bone.transform_point3(local), local.normalize_or_zero()))
    }

    /// Shapes 8..11: a point of the own (8, 9) or parent (10, 11) model's mesh, posed, in the emitter's space, and its
    /// normal in the bone's frame. With shape flag 2 a point outside the box the shape's six values bound in the bone's frame
    /// (`[p0, p1) × [p2, p3) × [p4, p5)`) spawns nothing.
    fn mesh_position(&mut self, e: &Emitter, p: &Params, frame: &Frame) -> Option<(Vec3, Vec3)> {
        let pose = if e.shape >= 10 { frame.parent.or(frame.own) } else { frame.own }?;
        let surface = e.shape.is_multiple_of(2);
        let (at, normal) = if e.shape_flags & SHAPE_FLAG_GEOSETS != 0 {
            let id = std::ptr::from_ref(pose.mesh) as usize;
            if self.limited.as_ref().is_none_or(|(at, _)| *at != id) {
                self.limited = Some((id, pose.mesh.limited(&e.geoset_keys)));
            }
            let (_, limited) = self.limited.as_ref()?;
            if surface { pose.limited_surface(&mut self.rng, limited) } else { pose.limited_vertex(&mut self.rng, limited) }
        } else if surface {
            pose.surface(&mut self.rng)
        } else {
            pose.vertex(&mut self.rng)
        }?;
        let at = pose.world.transform_point3(at);
        let to_bone = frame.bone.inverse();
        if e.shape_flags & SHAPE_FLAG_BOX != 0 {
            let (l, s) = (to_bone.transform_point3(at), &p.shape);
            let inside = |v: f32, lo: f32, hi: f32| lo <= v && v < hi;
            if !(inside(l.x, s[0], s[1]) && inside(l.y, s[2], s[3]) && inside(l.z, s[4], s[5])) {
                return None;
            }
        }
        Some((at, to_bone.transform_vector3(pose.world.transform_vector3(normal)).normalize_or_zero()))
    }

    /// Shape 12 (§6.2): a point drawn along the parent's trail path, at the same share of its length on the live
    /// points, and the direction from the parent's trail centre (else the path's first point as built) to it in the
    /// bone's frame. Needs a parent and a path of two points at least.
    fn trail_position(&mut self, frame: &Frame) -> Option<(Vec3, Vec3)> {
        let trail = frame.trail?;
        let path = self.trail.as_ref().filter(|t| t.points.len() >= 2)?;
        let r = self.rng.range(0.0, 1.0);
        let l = &path.lengths;
        // The first segment whose end reaches r, else the last; with NaN lengths the first.
        let mut i = 0;
        while i < l.len() - 2 && l[i + 1] <= r && r != l[i + 1] {
            i += 1;
        }
        let span = l[i + 1] - l[i];
        let at = if span == 0.0 {
            path.points[i]
        } else {
            // The live points; a point the parent no longer carries reads as the origin (**PROVISIONAL**).
            let (a, b) = (trail.points[i].unwrap_or(Vec3::ZERO), trail.points[i + 1].unwrap_or(Vec3::ZERO));
            a.lerp(b, (r - l[i]) / span)
        };
        // The client's NaN would reach the particle; ours spawns nothing instead.
        if !at.is_finite() {
            return None;
        }
        let from = trail.center.unwrap_or(path.points[0]);
        Some((at, frame.bone.inverse().transform_vector3(at - from).normalize_or_zero()))
    }

    /// Shapes 0..6: the position in the bone's frame.
    fn local_position(&mut self, e: &Emitter, p: &Params, batch: &Batch, i: u32, count: u32) -> Option<Vec3> {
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
            _ => return None,
        })
    }

    /// The velocity a particle is born with (§7.1 step 4); `outward` is the radial direction in the bone's frame.
    fn birth_velocity(
        &mut self,
        e: &Emitter,
        p: &Params,
        ctx: &StepContext,
        rotation: Mat3,
        outward: Vec3,
        at: Vec3,
    ) -> Vec3 {
        let v = if e.flags & FLAG_FLY_TO_TARGET != 0 {
            (ctx.target - at).normalize_or_zero() * p.speed
        } else {
            let along = cone(&mut self.rng, p.direction, p.cone);
            let radial = cone(&mut self.rng, outward, p.radial_cone);
            rotation * (radial * p.radial_speed + along * p.speed) + cone(&mut self.rng, p.extra_velocity, p.cone)
        };
        v * self.rng.range(p.speed_scale[0], p.speed_scale[1])
    }
}

/// How many variations an emitter keeps (§9.1).
pub const VARIATIONS: usize = 32;
/// The samples the life curves are baked to, at ages `0, 1/9, …, 1` (`DAT_140af1490`).
pub const LOOK_SAMPLES: usize = 10;

/// `+0xEC8` flags giving each axis's rotation a random sign per variation: Z, X, Y.
const FLAG_SIGN: [u32; 3] = [0x10, 0x20, 0x40];

/// One of an emitter's per-particle variations (`FUN_1403135b0`, packed by `FUN_140313a00` into four vec4, §9.1).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Variation {
    /// Rotation angle, speed (per s) and acceleration (per s²), each `[x, y, z]`.
    pub angle: [f32; 3],
    pub speed: [f32; 3],
    pub acceleration: [f32; 3],
    /// The mix between the two colour curves.
    pub colour_mix: f32,
    /// The texture sheet's first frame.
    pub first_frame: u32,
    /// The pulse's period, ms.
    pub pulse_period: u32,
    /// `1` or `-1`: whether U and V are flipped.
    pub flip: [f32; 2],
}

impl Variation {
    fn new(e: &Emitter, rng: &mut Rng) -> Variation {
        // `rotation` is Z, X, Y, each angle, speed, acceleration.
        let draw = |rng: &mut Rng, i: usize| rng.range(e.rotation[i][0], e.rotation[i][1]);
        let mut by_axis = [[0.0f32; 3]; 3];
        for (axis, row) in by_axis.iter_mut().enumerate() {
            for (k, v) in row.iter_mut().enumerate() {
                *v = draw(rng, axis * 3 + k);
            }
            if e.flags & FLAG_SIGN[axis] != 0 && rng.next() & 1 != 0 {
                row.iter_mut().for_each(|v| *v = -*v);
            }
        }
        let [z, x, y] = by_axis;
        let colour_mix = rng.range(0.0, 1.0);
        let first_frame = rng.randi(e.sheet_first_frame[0], e.sheet_first_frame[1]);
        let pulse_period = rng.randi(e.pulse_period[0], e.pulse_period[1]);
        // FUN_14032f8b0: 1 flips at random per particle, another non-zero value always.
        let flip = e.flip.map(|f| match f {
            0 => 1.0,
            1 if rng.next() & 1 != 0 => -1.0,
            1 => 1.0,
            _ => -1.0,
        });
        Variation {
            angle: [x[0], y[0], z[0]],
            speed: [x[1], y[1], z[1]],
            acceleration: [x[2], y[2], z[2]],
            colour_mix,
            first_frame,
            pulse_period,
            flip,
        }
    }
}

/// What the vertex and pixel shaders read from one emitter (§9.2, §9.3).
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    /// The life curves at the [`LOOK_SAMPLES`] ages.
    pub opacity: [f32; LOOK_SAMPLES],
    pub size: [f32; LOOK_SAMPLES],
    pub stretch: [f32; LOOK_SAMPLES],
    /// The speed curve, which the way a particle has come and a length by speed take in.
    pub speed: [f32; LOOK_SAMPLES],
    /// The quad's pivot in UV, `(0.5, 0.5)` without `+0xEC8 & 8`.
    pub pivot: [[f32; 2]; LOOK_SAMPLES],
    /// The two colour curves, RGB.
    pub colour: [[[f32; 3]; LOOK_SAMPLES]; 2],
    pub variations: [Variation; VARIATIONS],
    /// `+0x01`: 0 facing the camera, 1 flat in the world's XZ plane, 2 upright.
    pub orientation: u8,
    /// `+0x804`: 0 spins about the view axis only, 1 about Z, X and Y in turn, 2 about Z, Y and X.
    pub rotation_mode: u16,
    /// How the quads lie along the velocities ([`Emitter::velocity_kind`]), 0 for not at all. Such a quad is half its
    /// size wide and [`length`](Self::length) × [`stretch`](Self::stretch) × its size long, times the speed too with
    /// `length_by_speed`.
    pub velocity_kind: u8,
    pub length_by_speed: bool,
    /// `+0x960`.
    pub length: f32,
    /// The particles' acceleration in the world (object `+0x3B0`).
    pub acceleration: [f32; 3],
    /// How long a unit of the particles' own space is in the world: their speeds count in that space.
    pub space_size: f32,
    /// The texture sheet: a frame's size in UV, ms per frame, columns, frame count.
    pub frame_size: [f32; 2],
    pub frame_ms: u32,
    pub columns: u32,
    pub frames: u32,
    pub sheet_animates: bool,
    pub sheet_loops: bool,
    /// `+0x858`: 1 pulses the size, 2 the opacity, between `pulse_range`.
    pub pulse: u8,
    pub pulse_range: [f32; 2],
    /// `rec+0x88`.
    pub soft_distance: f32,
    /// The fade by the depth in front of the camera, `saturate(depth × [0] + [1])` ([`NEAR_FADE`]).
    pub near_fade: [f32; 2],
    /// `rec+0x1C`: 0 alpha, 1 multiply, 2 additive, 3 2× multiply.
    pub blend: u32,
    /// `rec+0x14`: the fog goes over them.
    pub fogged: bool,
    /// How the scene's light falls on them, `None` for unlit particles (`rec+0x18` = 0).
    pub lighting: Option<Lighting>,
    /// How their texture changes over their life, `None` when it does not (`+0x984` = 0).
    pub texture_blend: Option<TextureBlend>,
}

/// An emitter's texture blend over its particles' life (§9.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextureBlend {
    /// `+0x984`: 1 turns the texture into t1 through the map t2, 2 takes the alpha away through t2, 3 and 4 do the same
    /// two with no map.
    pub mode: u8,
    /// Where in the life it starts (`+0x988`), 1 / how much of the life it takes (to `+0x98C`), and its sharpness
    /// (`+0x990`).
    pub start: f32,
    pub rate: f32,
    pub sharpness: f32,
}

impl TextureBlend {
    fn of(e: &Emitter) -> Option<TextureBlend> {
        let [start, end] = e.blend_range;
        let mode = u8::try_from(e.texture_blend).ok().filter(|m| (1..=4).contains(m))?;
        // No emitter of the shipped effects has an empty range.
        let rate = if end == start { 0.0 } else { 1.0 / (end - start) };
        Some(TextureBlend { mode, start, rate, sharpness: e.blend_sharpness })
    }

    /// Which of the emitter's textures it takes: t1 and t2.
    fn textures(&self, e: &Emitter) -> [Option<usize>; 2] {
        let [t1, t2, _] = e.textures.map(usize::from);
        [matches!(self.mode, 1 | 3).then_some(t1), matches!(self.mode, 1 | 2).then_some(t2)]
    }
}

/// The light on a lit emitter's particles (§9.2 step 7, §9.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lighting {
    /// `+0x998` = 1: the light is worked out per pixel, by the normal map t4. Otherwise per vertex.
    pub normal_map: bool,
    /// The signs the normal map's X and Y are taken with: −1 where the texture is flipped (`+0x980`, `+0x982`).
    pub flip: [f32; 2],
    /// The specular colour (`+0x7F0..+0x7F8`) and power (`+0x7E0`): only `rec+0x18` = 2 with a normal map has any.
    pub specular: Option<[f32; 4]>,
    /// The share of the colour the light leaves alone, with a normal map (`+0x800`).
    pub unlit: f32,
    /// `+0xEC8 & 4`: the point in the world the normals point away from, and how far those of a normal map turn to
    /// that (`+0x290`).
    pub spherical: Option<([f32; 3], f32)>,
}

impl Lighting {
    /// That of `effect`, whose target point is at `target` in the world.
    fn of(effect: &Effect, e: &Emitter, target: Vec3) -> Option<Lighting> {
        let [turn, power, r, g, b, unlit] = e.shader_constants;
        let normal_map = e.curve_mode == 1;
        (effect.lighting != 0).then(|| Lighting {
            normal_map,
            flip: e.flip.map(|f| if f != 0 { -1.0 } else { 1.0 }),
            specular: (normal_map && effect.lighting == 2).then_some([r, g, b, power]),
            unlit,
            spherical: (e.flags & Emitter::FLAG_SPHERICAL_NORMAL != 0).then_some((target.into(), turn)),
        })
    }
}

/// [`Look::near_fade`] (`0x1403170c8`): gone within a unit of the camera.
const NEAR_FADE: [f32; 2] = [1.0, 0.0];
/// And for environment particles: whole up to 7 units away, gone at 10, the edge of their box.
const NEAR_FADE_ENVIRONMENT: [f32; 2] = [-1.0 / 3.0, 10.0 / 3.0];

/// An effect model loaded for its particles and ribbons: the model and the textures they use, decoded. Shared by
/// every play of it.
pub struct FxModel {
    model: openstar_vfs::m3::Model,
    /// The model's textures, decoded, by index; `None` where one is not used or does not load.
    textures: Vec<Option<(String, std::sync::Arc<openstar_vfs::tex::Levels>)>>,
    /// The model's mesh, kept when an emitter spawns on a mesh (shapes 8..11: 10 and 11 fall back to it).
    mesh: Option<SpawnMesh>,
    /// The bones' inverse bind matrices, which make their posed matrices skinning ones.
    inverse_bind: Vec<Mat4>,
    /// The textures of the model's own mesh, decoded, when it has one to draw ([`FxModel::decode_mesh_textures`]).
    mesh_textures: Option<crate::world::DecodedTextures>,
    /// The lights it carries. **PROVISIONAL**: their masks are left out.
    lights: Option<ModelLights>,
}

/// One effect of a play: a particle emitter or a ribbon.
pub enum FxSim {
    Emitter(Box<EmitterSim>),
    Ribbon(Box<RibbonSim>),
}

impl FxSim {
    fn new(effect: &Effect, seed: u64) -> Option<FxSim> {
        let emitter = EmitterSim::new(effect, seed).map(|s| FxSim::Emitter(s.into()));
        emitter.or_else(|| Some(FxSim::Ribbon(RibbonSim::new(effect, seed)?.into())))
    }

    /// Spawn no more; what is there lives out its life.
    pub fn stop(&mut self) {
        match self {
            FxSim::Emitter(s) => s.stop(),
            FxSim::Ribbon(s) => s.stop(),
        }
    }

    /// Whether it has nothing left to draw.
    fn is_empty(&self, effect: &Effect) -> bool {
        match self {
            FxSim::Emitter(s) => s.particles().is_empty(),
            FxSim::Ribbon(s) => s.is_empty(effect),
        }
    }
}

/// One play's effects, by their record.
pub type FxSims = Vec<(usize, FxSim)>;

impl FxModel {
    /// Read and decode the model at `path` (a game path, qualified or not). Heavy: off the render thread.
    pub fn load(fs: &openstar_vfs::FileSystem, path: &str) -> anyhow::Result<FxModel> {
        let model = openstar_vfs::m3::Model::parse(&fs.read(&crate::scene::qualify_path(path))?)?;
        let used: std::collections::HashSet<usize> = model
            .effects
            .iter()
            .flat_map(|fx| {
                let emitter = fx.emitter.as_ref().filter(|e| is_simulated(e.kind));
                let texture = emitter.map(|e| usize::from(e.texture));
                let lit_by_map = emitter.filter(|e| fx.lighting != 0 && e.curve_mode == 1);
                let normal_map = lit_by_map.map(|e| usize::from(e.textures[2]));
                let blend = emitter.and_then(|e| Some(TextureBlend::of(e)?.textures(e)));
                let blend = blend.into_iter().flatten().flatten();
                texture.into_iter().chain(normal_map).chain(blend).chain(fx.ribbon.iter().flat_map(ribbon_textures))
            })
            .collect();
        let textures = model
            .textures
            .iter()
            .enumerate()
            .map(|(i, t)| {
                if !used.contains(&i) {
                    return None;
                }
                let qualified = crate::scene::qualify_path(&t.path);
                let decoded =
                    fs.read(&qualified).map_err(anyhow::Error::from).and_then(|b| crate::textures::of_world(&b));
                match decoded {
                    Ok(tex) => Some((qualified, std::sync::Arc::new(tex))),
                    Err(e) => {
                        log::warn!("particles: texture {qualified}: {e:#}");
                        None
                    }
                }
            })
            .collect();
        let on_mesh = model.effects.iter().any(|fx| fx.emitter.as_ref().is_some_and(|e| (8..=11).contains(&e.shape)));
        let mesh = if on_mesh { SpawnMesh::new(&model) } else { None };
        let inverse_bind = model.bones.iter().map(|b| Mat4::from_cols_array(&b.inverse_bind)).collect();
        let lights = ModelLights::of(&model, |_| None);
        Ok(FxModel { model, textures, mesh, inverse_bind, mesh_textures: None, lights })
    }

    /// `model` with no textures (tests).
    #[cfg(test)]
    pub fn bare(model: openstar_vfs::m3::Model) -> FxModel {
        let inverse_bind = model.bones.iter().map(|b| Mat4::from_cols_array(&b.inverse_bind)).collect();
        FxModel { model, textures: Vec::new(), mesh: None, inverse_bind, mesh_textures: None, lights: None }
    }

    /// The model.
    pub fn model(&self) -> &openstar_vfs::m3::Model {
        &self.model
    }

    /// Whether the model has triangles of its own to draw, besides its particles.
    pub fn has_mesh(&self) -> bool {
        self.model.submeshes.iter().any(|s| s.index_count >= 3)
    }

    /// Whether it shows anything but particles: a mesh or lights ([`crate::scene::EffectMeshDraw`]).
    pub fn has_body(&self) -> bool {
        self.has_mesh() || self.lights.is_some()
    }

    /// Its lights as they shine with the model at `world`, its bones posed as `skin` and its sequences at `layers`, on the
    /// states that build on `root` ([`FxModel::submesh_states`]). **PROVISIONAL**: a play's tint does not reach them.
    pub fn lights(&self, layers: &[Layer], root: StateValue, world: Mat4, skin: &[Mat4]) -> Vec<LightBlock> {
        let (Some(lights), Some(&(time, _))) = (&self.lights, layers.last()) else { return Vec::new() };
        lights.pose_in(At { main: time.max(0.0) as u32, layers }, root, skin).at(world, glam::Vec4::ONE).collect()
    }

    /// Decode the textures of the model's own mesh, when it has one, and of its glow on what it hangs on. Heavy: off the
    /// render thread.
    pub fn decode_mesh_textures(&mut self, fs: std::sync::Arc<openstar_vfs::FileSystem>) {
        if self.has_mesh() || self.model.glows_on_holder() {
            self.mesh_textures = Some(crate::world::DecodedTextures::decode_all(fs, std::slice::from_ref(&self.model)));
        }
    }

    /// The textures of the model's own mesh, `None` before [`FxModel::decode_mesh_textures`] or without a mesh.
    pub fn mesh_textures(&self) -> Option<&crate::world::DecodedTextures> {
        self.mesh_textures.as_ref()
    }

    /// What each submesh is drawn with, with the instance's sequences at `layers` (oldest first, the main one last),
    /// from the render state it takes ([`render_states`], [`StateValue::draw`]): `None` for one not drawn. `tint` is
    /// the instance's ([`crate::scene::ParticleDraw::tint`]), whose colour replaces the states' own; `root` the
    /// state the records without a parent build on ([`render_states`]).
    pub fn submesh_states(&self, layers: &Layers, tint: [f32; 4], root: StateValue) -> Vec<Option<EffectSubmesh>> {
        if layers.is_empty() {
            return Vec::new();
        }
        let tint = (tint[3] != 0.0).then(|| glam::Vec4::from_array(tint));
        let at = |r: &openstar_vfs::m3::RenderState| At::layers(layers.of(self.bone_flags(r.bone.into())));
        let submeshes = &self.model.submeshes;
        let states = render_states_by(&self.model.render_states, at, tint, root);
        let drawn = drawn_with(&states, submeshes.iter().map(|s| state_and_blend(&self.model, s)));
        let uv = |(s, draw): (_, Option<EffectSubmesh>)| Some(EffectSubmesh { uv: self.texture_rows(s, layers), ..draw? });
        submeshes.iter().zip(drawn).map(uv).collect()
    }

    /// The flags of the render state bone `bone` takes, which say what global sequences it plays; 0 without one.
    fn bone_flags(&self, bone: usize) -> u16 {
        let state = self.model.bones.get(bone).map(|b| usize::from(b.render_state));
        state.and_then(|s| self.model.render_states.get(s)).map_or(0, |s| s.flags)
    }

    /// What the model's tracks are sampled at with the instance's sequences at `playing` (oldest first, the main one last)
    /// and its global ones `global_ms` into their loops ([`global_start`] on from its start). The bones whose render state
    /// takes a global sequence play it over the others by the weight the header gives it at `playing`
    /// (`FUN_1402f02e0`, `spec/rules/spell-animation.md` §5.6).
    pub fn layers(&self, playing: impl Into<Vec<Layer>>, global_ms: f32) -> Layers {
        let mut layers = Layers::from(playing.into());
        if self.model.global_weights.iter().all(Vec::is_empty) {
            return layers;
        }
        for state in &self.model.render_states {
            let flags = state.flags & GLOBAL_BITS;
            if flags != 0 && layers.over.iter().all(|(f, _)| *f != flags) {
                let over = self.global_layers(&layers.playing, flags, global_ms);
                layers.over.push((flags, over));
            }
        }
        layers
    }

    /// [`FxModel::layers`] of the bones with `flags`.
    fn global_layers(&self, playing: &[Layer], flags: u16, global_ms: f32) -> Vec<Layer> {
        let at = At::layers(playing);
        // By their shares of the whole, not over one another.
        let mut shares: Vec<Layer> = Vec::new();
        for (i, (track, id)) in self.model.global_weights.iter().zip(GLOBAL_SEQUENCES).enumerate() {
            if flags & openstar_vfs::m3::RenderState::global_bit(i) == 0 || track.is_empty() {
                continue;
            }
            let (weight, Some((from, to))) = (byte_at(track, at), self.window(id)) else { continue };
            if weight >= 1e-5 {
                shares.push((from as f32 + global_ms % ((to - from).max(1) as f32), weight));
            }
        }
        let total: f32 = shares.iter().map(|s| s.1).sum();
        if total == 0.0 {
            return playing.to_vec();
        }
        if total >= 1.0 {
            shares.iter_mut().for_each(|s| s.1 /= total);
        } else {
            let mut left = 1.0 - total;
            for (i, &(time, weight)) in playing.iter().enumerate().rev() {
                let share = if i == 0 { left } else { left * weight };
                shares.push((time, share));
                left -= share;
            }
        }
        // The strongest last, whose sample the tracks that are not mixed take.
        shares.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut below = 0.0;
        for s in &mut shares {
            below += s.1;
            s.1 = if below > 0.0 { s.1 / below } else { 0.0 };
        }
        shares
    }

    /// The texture coordinates of `submesh`'s layers with the instance's sequences at `layers`, `None` when no layer's are
    /// animated. The tracks are on the model's timeline as its bones are (`FUN_140300fd0`), so a swipe that is uncovered
    /// along its arc is so from the play's start.
    fn texture_rows(&self, submesh: &openstar_vfs::m3::Submesh, layers: &Layers) -> Option<[[f32; 4]; 8]> {
        let mut rows = crate::scene::UV_IDENTITY;
        let mut animated = false;
        for (layer, &index) in submesh.uv_animations.iter().enumerate() {
            if let Some(a) = self.model.texture_animations.get(usize::from(index)) {
                let layers = layers.of(self.bone_flags(a.bone as usize));
                rows[2 * layer..2 * layer + 2].copy_from_slice(&crate::scene::texture_rows(a, layers));
                animated = true;
            }
        }
        animated.then_some(rows)
    }

    /// What it does to the colours of the model it hangs on with its sequences at `layers`, or to its own when it hangs on
    /// none ([`openstar_vfs::m3::Model::overlay`]); `None` for a model that does nothing.
    pub fn overlay(&self, layers: &[Layer]) -> Option<StateValue> {
        let (overlay, &(time, _)) = (self.model.overlay.as_deref()?, layers.last()?);
        let at = At { main: time.max(0.0) as u32, layers };
        render_states(std::slice::from_ref(overlay), at, None, StateValue::DEFAULT).pop()
    }

    /// The state its render states build on when it hangs on nothing.
    pub fn own_root(&self, layers: &[Layer]) -> StateValue {
        self.overlay(layers).unwrap_or(StateValue::DEFAULT)
    }

    /// The model's skins ([`openstar_vfs::m3::Model::skins`]) with the instance's sequences at `layers`, as
    /// [`FxModel::submesh_states`] takes them, by record.
    pub fn skin_values(&self, layers: &[Layer]) -> Vec<SkinValue> {
        let Some(&(time, _)) = layers.last() else { return Vec::new() };
        let main = time as u32;
        self.model.skins.iter().map(|s| SkinValue::at(s, At { main, layers })).collect()
    }

    /// [`FxModel::skin_values`] as they show on the model's own submeshes while it hangs on a unit. A skin of its whole
    /// model goes on the list of the model it hangs on then (`FUN_140300fd0`, from `0x140304900`), and a visual effect's
    /// model takes none from there: `FUN_14071c0b0` makes it with flag 1, at which the walk up its parents stops
    /// (`FUN_140310f70`, `0x140311306`). So it is off here, and on the unit instead ([`FxModel::holder_skin_values`]).
    pub fn held_skin_values(&self, layers: &[Layer]) -> Vec<SkinValue> {
        let mut values = self.skin_values(layers);
        for (value, skin) in values.iter_mut().zip(&self.model.skins) {
            if skin.scope != openstar_vfs::m3::Skin::OF_GROUP {
                value.value = 0.0;
            }
        }
        values
    }

    /// [`FxModel::skin_values`] as they show on the unit the model hangs on: its glows of a whole model, the others off.
    /// `None` when all are. `item`: it hangs on an item the unit holds, whose alone a skin of scope 1 is (left out).
    /// **PROVISIONAL**: a dissolve of a whole model is left out too.
    pub fn holder_skin_values(&self, layers: &[Layer], item: bool) -> Option<Vec<SkinValue>> {
        if !self.model.glows_on_holder() {
            return None;
        }
        let mut values = self.skin_values(layers);
        for (value, skin) in values.iter_mut().zip(&self.model.skins) {
            if !skin.glows_on_holder() || (item && skin.scope != 0) {
                value.value = 0.0;
            }
        }
        values.iter().any(|v| v.value != 0.0).then_some(values)
    }

    /// Whether an emitter spawns on the mesh of the model the effect is attached to (shapes 10 and 11).
    pub fn wants_parent(&self) -> bool {
        self.model.effects.iter().any(|fx| fx.emitter.as_ref().is_some_and(|e| matches!(e.shape, 10 | 11)))
    }

    /// Whether an emitter spawns along the weapon-trail points of the model the effect is attached to (shape 12), or a
    /// ribbon is laid along them (cross-section 4).
    pub fn wants_trail(&self) -> bool {
        self.model.effects.iter().any(|fx| {
            fx.emitter.as_ref().is_some_and(|e| e.shape == SHAPE_TRAIL)
                || fx.ribbon.as_ref().is_some_and(|r| r.cross_section == 4)
        })
    }

    /// Its bones' matrices in the model's space, posed from `layers` (oldest first, the main one last) as
    /// [`FxModel::advance`] poses them.
    pub fn bones(&self, layers: &Layers) -> Vec<Mat4> {
        crate::scene::compose_pose(&self.model.bones, &self.locals(layers))
    }

    /// Its bones' local poses, each from the sequences it plays.
    fn locals(&self, layers: &Layers) -> Vec<crate::scene::LocalTransform> {
        let sets: Vec<&[Layer]> = std::iter::once(&*layers.playing).chain(layers.over.iter().map(|o| &*o.1)).collect();
        let state = |b: &openstar_vfs::m3::Bone| self.model.render_states.get(usize::from(b.render_state));
        crate::scene::mixed_locals(&self.model.bones, &sets, |b| layers.set(state(b).map_or(0, |s| s.flags)))
    }

    /// Attachment point `id` (`ModelAttachment`) in the model's space, of `bones` from [`FxModel::bones`]: its bone's
    /// skinning matrix, as on a unit (`FUN_1402fb310`). `None` for a model without that point.
    pub fn point(&self, bones: &[Mat4], id: u16) -> Option<Mat4> {
        let a = self.model.attachments.iter().find(|a| a.id == id)?;
        Some(*bones.get(a.bone)? * *self.inverse_bind.get(a.bone)?)
    }

    /// Whether the model carries attachment point `id`.
    pub fn has_point(&self, id: u16) -> bool {
        self.model.attachments.iter().any(|a| a.id == id)
    }

    /// Fresh emitters and ribbons for one play, drawn from `seed`.
    pub fn sims(&self, seed: u64) -> FxSims {
        let effects = self.model.effects.iter().enumerate();
        effects.filter_map(|(i, fx)| FxSim::new(fx, seed ^ (i as u64).wrapping_mul(0x9E37_79B9))
            .map(|s| (i, s))).collect()
    }

    /// Whether nothing of `sims` is left to draw.
    pub fn is_over(&self, sims: &FxSims) -> bool {
        sims.iter().all(|(i, s)| s.is_empty(&self.model.effects[*i]))
    }

    /// Sequence `id`'s window of the animation timeline, ms, if the model carries it.
    pub fn window(&self, id: u16) -> Option<(u32, u32)> {
        let a = self.model.animations.iter().find(|a| a.sequence_id == id)?;
        Some((a.start_ms, a.end_ms.max(a.start_ms)))
    }

    /// Whether sequence `id` loops (`Animation::loops`), `false` if the model lacks it.
    pub fn loops(&self, id: u16) -> bool {
        self.model.animations.iter().find(|a| a.sequence_id == id).is_some_and(|a| a.loops())
    }

    /// Sequence `id`'s own blend time, ms (`Animation::blend_ms`), 0 if the model lacks it.
    pub fn blend_ms(&self, id: u16) -> u32 {
        self.model.animations.iter().find(|a| a.sequence_id == id).map_or(0, |a| u32::from(a.blend_ms))
    }

    /// How the model stands on sloping ground while it plays sequence `id` (`Animation::ground_align`), 0 if the model
    /// lacks it.
    pub fn ground_align(&self, id: u16) -> u16 {
        self.model.animations.iter().find(|a| a.sequence_id == id).map_or(0, |a| a.ground_align)
    }

    /// The first sequence's window, or two seconds from 0 for a model with none.
    pub fn first_window(&self) -> (u32, u32) {
        self.model.animations.first().map_or((0, 2000), |a| (a.start_ms, a.end_ms.max(a.start_ms + 1)))
    }

    /// Advance `sims` by `dt_ms` with the instance's sequences at `layers` (oldest first, the main one last), with
    /// the model placed at `world`. The bones, which carry the emitters, are posed from every layer as a unit's are.
    /// `parent` is the posed mesh of the model the effect is attached to, for the shapes that spawn on it, and `trail`
    /// that model's weapon-trail points. Returns the bones' skinning matrices when the model has a mesh (to draw or
    /// to spawn on), else none.
    #[allow(clippy::too_many_arguments)]
    pub fn advance(
        &self,
        sims: &mut FxSims,
        dt_ms: f32,
        layers: &Layers,
        world: Mat4,
        parent: Option<MeshPose>,
        trail: Option<&Trail>,
        view: Option<View>,
    ) -> Vec<Mat4> {
        let bones = crate::scene::standing_transforms(&self.model.bones, &self.locals(layers), world, view, &[]);
        self.advance_posed(sims, dt_ms, layers, world, &bones, parent, trail)
    }

    /// [`FxModel::advance`] of a model nothing holds, with the bones whose ids are in `held` standing where that says
    /// in the world ([`crate::scene::standing_transforms`]).
    pub fn advance_held(
        &self,
        sims: &mut FxSims,
        dt_ms: f32,
        layers: &Layers,
        world: Mat4,
        held: &[(u16, Mat4)],
        view: Option<View>,
    ) -> Vec<Mat4> {
        let bones = crate::scene::standing_transforms(&self.model.bones, &self.locals(layers), world, view, held);
        self.advance_posed(sims, dt_ms, layers, world, &bones, None, None)
    }

    #[allow(clippy::too_many_arguments)]
    fn advance_posed(
        &self,
        sims: &mut FxSims,
        dt_ms: f32,
        layers: &[Layer],
        world: Mat4,
        bones: &[Mat4],
        parent: Option<MeshPose>,
        trail: Option<&Trail>,
    ) -> Vec<Mat4> {
        let Some(&(time, _)) = layers.last() else { return Vec::new() };
        let time_ms = time as u32;
        // The emitters, the ribbons and the force fields all go by the skinning matrices (instance `+0x338`): a bone's
        // inverse bind gives its effect a size, a turn and a place that its tracks do not.
        let skin: Vec<Mat4> = bones.iter().zip(&self.inverse_bind).map(|(b, i)| *b * *i).collect();
        let at = At { main: time_ms, layers };
        for (i, sim) in sims.iter_mut() {
            let effect = &self.model.effects[*i];
            let bone = world * skin.get(effect.bone as usize).copied().unwrap_or(Mat4::IDENTITY);
            let space = Space::of(effect, bone, world);
            let world = space.from_world * world;
            let own = self.mesh.as_ref().map(|mesh| MeshPose { mesh, skin: &skin, world });
            let parent = parent.map(|p| MeshPose { world: space.from_world * p.world, ..p });
            let trail = trail.map(|t| space.trail(t));
            let frame = Frame {
                space,
                bone: space.from_world * bone,
                scale: bone.x_axis.truncate().length(),
                dt_ms: dt_ms.max(0.0).round() as u32,
                time_ms,
                layers,
                model_motion: Vec3::ZERO,
                model_speed: 0.0,
                own,
                parent,
                trail: trail.as_ref(),
            };
            match sim {
                FxSim::Emitter(sim) => sim.update(effect, &frame),
                FxSim::Ribbon(sim) => {
                    let field = |f: &openstar_vfs::m3::ForceField| {
                        FieldPush::new(f, world * skin.get(usize::from(f.bone)).copied().unwrap_or(Mat4::IDENTITY), at)
                    };
                    let fields: Vec<Option<FieldPush>> = self.model.force_fields.iter().map(field).collect();
                    sim.update(effect, &frame, &Rig { world, bones: &skin, fields: &fields });
                }
            }
        }
        if self.mesh.is_some() || self.has_body() { skin } else { Vec::new() }
    }

    /// The emitters and ribbons of `sims` to draw, in the model's order, with the instance's playing sequences at
    /// `layers` (their model times and weights, oldest first, the main one last: [`intensity`]); `tint` is the
    /// instance's ([`crate::scene::ParticleDraw::tint`]), which each effect's intensity multiplies.
    pub fn draws(&self, sims: &FxSims, layers: &[Layer], tint: [f32; 4]) -> Vec<FxDraw> {
        let Some(&(time, _)) = layers.last() else { return Vec::new() };
        let main = time as u32;
        let at = At { main, layers };
        let texture = |i: usize| self.textures.get(i).cloned().flatten();
        sims.iter()
            .filter_map(|(i, sim)| {
                let effect = &self.model.effects[*i];
                let tint = tint.map(|c| c * intensity(effect, at));
                match sim {
                    FxSim::Emitter(sim) if sim.particles().is_empty() => None,
                    FxSim::Emitter(sim) => {
                        let look = sim.look(effect, at)?;
                        let e = effect.emitter.as_ref()?;
                        let lit_by_map = look.lighting.is_some_and(|l| l.normal_map);
                        let normal_map = lit_by_map.then(|| texture(usize::from(e.textures[2]))).flatten();
                        let blend_textures =
                            look.texture_blend.map_or([None; 2], |b| b.textures(e)).map(|t| texture(t?));
                        let texture = texture(usize::from(e.texture));
                        let (particles, scale) = (sim.placed(), sim.scale);
                        let axes = quad_axes(e.orientation, sim.bone);
                        Some(FxDraw::Particles(
                            ParticleDraw { look, scale, axes, tint, particles, texture, normal_map, blend_textures }
                                .into(),
                        ))
                    }
                    FxSim::Ribbon(sim) => Some(FxDraw::Ribbon(Box::new(RibbonDraw {
                        strip: sim.strip(effect, at)?,
                        blend: effect.blend,
                        tint,
                        soft_distance: if effect.depth_state != 0 { effect.soft_distance } else { 0.0 },
                        fogged: effect.fogged,
                        textures: ribbon_textures(effect.ribbon.as_ref()?).map(texture),
                    }))),
                }
            })
            .collect()
    }
}

/// The textures a ribbon is drawn with: t0, t1 and t2.
fn ribbon_textures(r: &Ribbon) -> [usize; 3] {
    [r.texture, r.textures[0], r.textures[1]].map(usize::from)
}

/// A model's effects played on their own at a place in the world, for `OPENSTAR_WORLD_FX`: the model's first sequence
/// over and over, with a second's pause between, so that its emitters' switches turn on again each time.
pub struct FxInstance {
    path: std::sync::Arc<str>,
    fx: std::sync::Arc<FxModel>,
    sims: FxSims,
    /// The first sequence's window of the animation timeline, ms.
    window: (u32, u32),
    /// How far into the loop, ms.
    clock_ms: f32,
    time_ms: u32,
    /// How long it has played ([`FxModel::layers`]).
    global_ms: f32,
    /// Where it stands and its bones' skinning matrices, for its own mesh.
    world: Mat4,
    skin: Vec<Mat4>,
}

/// The pause between an [`FxInstance`]'s loops, ms.
const FX_PAUSE_MS: u32 = 1000;

impl FxInstance {
    pub fn load(fs: &std::sync::Arc<openstar_vfs::FileSystem>, path: &str) -> anyhow::Result<FxInstance> {
        let mut fx = FxModel::load(fs, path)?;
        fx.decode_mesh_textures(fs.clone());
        let sims = fx.sims(0x9E37_79B9_7F4A_7C15);
        let window = fx.first_window();
        log::info!("particles: {path}: {} of {} effects simulated", sims.len(), fx.model.effects.len());
        let (world, skin) = (Mat4::IDENTITY, Vec::new());
        let (path, fx) = (path.into(), fx.into());
        Ok(FxInstance { path, fx, sims, window, clock_ms: 0.0, time_ms: window.0, global_ms: 0.0, world, skin })
    }

    /// Advance by `dt` seconds with the model placed at `world`.
    pub fn tick(&mut self, dt: f32, world: Mat4, view: View) {
        let dt_ms = (dt * 1000.0).max(0.0);
        let (start, end) = self.window;
        let period = (end - start + FX_PAUSE_MS) as f32;
        self.clock_ms = (self.clock_ms + dt_ms) % period;
        // Past the sequence's end the time holds there, where the switches are off.
        self.time_ms = start + (self.clock_ms as u32).min(end - start);
        self.global_ms += dt_ms;
        let layers = self.layers();
        self.skin = self.fx.advance(&mut self.sims, dt_ms, &layers, world, None, None, Some(view));
        self.world = world;
    }

    /// This frame's mesh of the model to draw, `None` for a model without one.
    pub fn mesh_draw(&self) -> Option<crate::scene::EffectMeshDraw> {
        (self.fx.has_body() && !self.skin.is_empty()).then(|| crate::scene::EffectMeshDraw { outline: None,
            id: u64::MAX,
            path: self.path.clone(),
            fx: self.fx.clone(),
            world: self.world,
            skin: self.skin.clone(),
            states: self.fx.submesh_states(&self.layers(), crate::scene::NO_TINT, self.fx.own_root(&self.layers())),
            skins: self.fx.skin_values(&self.layers()),
            lights: self.fx.lights(&self.layers(), StateValue::DEFAULT, self.world, &self.skin),
        })
    }

    fn layers(&self) -> Layers {
        self.fx.layers([(self.time_ms as f32, 1.0)], self.global_ms)
    }

    /// This frame's emitters and ribbons to draw.
    pub fn draws(&self) -> Vec<FxDraw> {
        self.fx.draws(&self.sims, &self.layers(), crate::scene::NO_TINT)
    }
}

/// A model instance's render state as evaluated for a frame (`FUN_140300fd0`, the instance's `+0x1f0` states, `0x60`
/// bytes each), the parts the forward pass reads (`FUN_1403283c0`, `spec/rules/spell-animation.md` §5.1). The
/// deferred passes' `[10]`, `[11]`, `[14]`, `[15]` and `[12]` are not kept.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StateValue {
    /// `[0..4]`: the colour, R, G, B, A.
    pub colour: glam::Vec4,
    /// `[4..8]`: the added colour.
    pub add: glam::Vec4,
    /// `[8]`: the opacity.
    pub opacity: f32,
    /// `[9]`: the distortion pass's strength (`ModelPS` `cb2[1].z`).
    pub value_9: f32,
    /// `[13]` (`u16`): whether it is shown.
    pub visible: bool,
    /// `[16..20]`: the rim colour, premultiplied by its strength, and the strength.
    pub rim: glam::Vec4,
    /// `[20]`: the rim's exponent.
    pub rim_power: f32,
}

/// What a submesh of an effect model is drawn with from its render state ([`StateValue::draw`]): the forward
/// `ModelPS`'s per-draw values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectSubmesh {
    /// The colour's R, G, B and the opacity, which multiply the lit colour and the alpha.
    pub tint: [f32; 4],
    /// Added to the emissive colour (`cb2[3]`).
    pub add: [f32; 3],
    /// The rim's colour and strength (`cb2[9]`).
    pub rim: [f32; 4],
    /// The rim's exponent (`cb2[10].x`).
    pub rim_power: f32,
    /// Its layers' animated texture coordinates at the play's own time, two rows a layer
    /// ([`crate::scene::texture_rows`]); `None` for a submesh whose texture stands still.
    pub uv: Option<[[f32; 4]; 8]>,
    /// Its layers' glow colours at the unit's own time (R, G, B, 0), in place of the material's; `None` for a submesh
    /// whose material's stand still, and for an effect's, whose tracks are not followed yet.
    pub glow: Option<[[f32; 4]; 4]>,
}

impl EffectSubmesh {
    /// Whether it is drawn as it would be without a render state.
    pub fn is_plain(&self) -> bool {
        self.tint == [1.0; 4] && self.add == [0.0; 3] && self.rim[3] == 0.0 && self.uv.is_none() && self.glow.is_none()
    }
}

/// A model's skin as evaluated for a frame: what `FUN_140328ba4` fills the pixel shader's `cb3` from
/// (`spec/rules/spell-animation.md` §5.2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkinValue {
    /// [`openstar_vfs::m3::Skin::kind`].
    pub kind: u16,
    /// How far along the ramp it is: the shader reads the ramp at twice this less the mask.
    pub value: f32,
    /// The least mask value it touches.
    pub threshold: f32,
    /// Whether the mask's alpha gates it.
    pub gated: bool,
    /// The ramp's row.
    pub row: u16,
    /// The selector the mask is dotted with, then the scale and offset of what it picks.
    pub channels: [f32; 4],
    pub scale: [f32; 2],
    /// A glow's colour (doubled) and strength.
    pub colour: [f32; 4],
}

impl SkinValue {
    /// `skin` with the instance's sequences `at`. **PROVISIONAL**: what a track without keys leaves (nearly every
    /// one of the last three) is set where the states are evaluated (`FUN_140300fd0`, not read). Taken here: value and
    /// row 0; the mask's red channel as it is, which the files that do key the selector and scale spell out
    /// (`Test_SkinFX.m3`: `1, 0, 0, 0` and `1, 0`, and masks are grey); and the neutral grey and full strength that
    /// file's colour track starts from.
    fn at(skin: &openstar_vfs::m3::Skin, at: At) -> SkinValue {
        let signed = |track: &[(u32, [i8; 4])]| match track {
            [] => [1.0, 0.0, 0.0, 0.0],
            keys => sample_step(keys, at.main).map(f32::from),
        };
        let scale = signed(&skin.scale);
        let colour = match skin.colour.is_empty() {
            true => glam::Vec4::new(128.0 / 255.0, 128.0 / 255.0, 128.0 / 255.0, 1.0),
            false => colour_with_alpha_at(&skin.colour, at),
        };
        SkinValue {
            kind: skin.kind,
            value: at.blend(|t| sample(&skin.value, t, 0.0, lerp), lerp),
            threshold: if skin.flags & 1 != 0 { 1.0 / 255.0 } else { 0.0 },
            gated: skin.flags & 2 != 0,
            row: sample_step(&skin.row, at.main),
            channels: signed(&skin.channels),
            scale: [scale[0], scale[1]],
            colour: (colour.truncate() * 2.0).extend(colour.w).to_array(),
        }
    }
}

impl StateValue {
    /// The instance's own state the records without a parent build on (instance `+0x190`): its colour and frame
    /// parameters, white, opaque and shown for an effect. A model of its own takes the frame parameters of the static
    /// block `DAT_140dc0cf0` (`FUN_140300dd0`: `[9]`, the rim and its exponent 0) over the constructor's instance
    /// values (`FUN_1402f22e0`: `+0xcc` 0, `+0xc8` 1, colour 1, add 0), which is this. A model held at an attachment
    /// point takes its parent's state on that point's bone instead (bone `+0x06`, `FUN_140305b60`): with the default
    /// instance values that state is the root as it stands, `[9]` being `0 ⊕ p = p` and the added colour `p + 0`.
    pub const DEFAULT: StateValue = StateValue {
        colour: glam::Vec4::ONE,
        add: glam::Vec4::ZERO,
        opacity: 1.0,
        value_9: 0.0,
        visible: true,
        rim: glam::Vec4::ZERO,
        rim_power: 0.0,
    };

    /// This state under `over`, what the models hanging on its model do to it, or its own header does (`FUN_140305c20`): the
    /// colour and the opacity are multiplied, the added colour is added, the rim laid over.
    pub fn under(&self, over: &StateValue) -> StateValue {
        StateValue {
            colour: self.colour * over.colour,
            add: self.add + over.add,
            opacity: self.opacity * over.opacity,
            value_9: self.value_9 + over.value_9 - self.value_9 * over.value_9,
            visible: self.visible,
            rim: self.rim + over.rim * (1.0 - self.rim.w),
            rim_power: self.rim_power.max(over.rim_power),
        }
    }

    /// The tint a submesh taking this state is drawn with, `None` when it is not drawn: `FUN_140310f70` leaves out a
    /// submesh whose state is hidden or has both `[8]` and `[9]` zero. In the forward `ModelPS` the colour's R, G, B
    /// multiply the lit colour (`cb2[6]` / `cb2[7]`, their `.w` never read) and the opacity the alpha (the instance
    /// row the vertex shader passes as `v6.x`); the tint does both. Its alpha multiplies the layer opacity before
    /// the client's alpha floor rather than after, which differs only for blends 0 and 1. The distortion `[9]` is
    /// drawn by a pass not built yet.
    pub fn tint(&self) -> Option<[f32; 4]> {
        if !self.visible || (self.opacity == 0.0 && self.value_9 == 0.0) {
            return None;
        }
        let c = self.colour;
        Some([c.x, c.y, c.z, self.opacity])
    }

    /// What a submesh whose material has blend `blend` is drawn with ([`StateValue::tint`] for whether it is): the
    /// per-draw constants `FUN_1403283c0` builds from the state. The added colour is zeroed for blends 3 to 6; the
    /// rim colour is unpremultiplied, `[16..19] / ([19] + 1e-5)`, and its exponent is `[20] + 1e-5`.
    pub fn draw(&self, blend: u32) -> Option<EffectSubmesh> {
        let tint = self.tint()?;
        let add = if (3..=6).contains(&blend) { [0.0; 3] } else { self.add.truncate().to_array() };
        let strength = self.rim.w;
        let rim = (self.rim.truncate() / (strength + 1e-5)).extend(strength).to_array();
        Some(EffectSubmesh { tint, add, rim, rim_power: self.rim_power + 1e-5, uv: None, glow: None })
    }
}

/// Evaluate a model's render states with the instance's sequences `at` (`FUN_140300fd0`), each over its parent's (or
/// over `root` when its parent is one past the records, the instance's own: [`StateValue::DEFAULT`] for a model of its
/// own, the state of the parent's bone for one held at an attachment point, [`StateValue::DEFAULT`]'s doc):
/// - the colour track (`+0x08`) multiplies the parent's colour, unless the instance has a tint, whose colour replaces
///   it (`instance + 0x110` set, the colour at `+0x100`);
/// - the opacity track (`+0x38`) multiplies the parent's opacity, unless that is already 0;
/// - the `+0x50` track `a` makes `[9]` `a + b − ab` over the parent's `b`;
/// - the visibility track (`+0x80`, stepped) hides it when 0, and it is hidden with its parent.
///
/// A record without a track takes its parent's value. The client evaluates the records in order, so one whose parent
/// comes after it reads that parent's value from the frame before; this reads `root` instead.
pub fn render_states(
    records: &[openstar_vfs::m3::RenderState],
    at: At,
    tint: Option<glam::Vec4>,
    root: StateValue,
) -> Vec<StateValue> {
    render_states_by(records, |_| at, tint, root)
}

/// [`render_states`] with each record's tracks sampled at what `at` says of it.
fn render_states_by<'a>(
    records: &[openstar_vfs::m3::RenderState],
    at: impl Fn(&openstar_vfs::m3::RenderState) -> At<'a>,
    tint: Option<glam::Vec4>,
    root: StateValue,
) -> Vec<StateValue> {
    let mut out: Vec<StateValue> = Vec::with_capacity(records.len());
    for r in records {
        let at = at(r);
        let parent = out.get(usize::from(r.parent)).copied().unwrap_or(root);
        let colour = match tint {
            Some(t) => t,
            None if r.colour.is_empty() => parent.colour,
            None => colour_at(&r.colour, at) * parent.colour,
        };
        let opacity = match r.scalar_38.is_empty() || parent.opacity == 0.0 {
            true => parent.opacity,
            false => byte_at(&r.scalar_38, at) * parent.opacity,
        };
        let value_9 = match r.scalar_50.is_empty() {
            true => parent.value_9,
            false => {
                let a = byte_at(&r.scalar_50, at);
                a + parent.value_9 - a * parent.value_9
            }
        };
        let add = match r.add.is_empty() {
            true => parent.add,
            false => colour_at(&r.add, at) + parent.add,
        };
        // Over the parent's by its alpha, premultiplied (`FUN_140306b90`: a single key keeps its alpha).
        let rim = match r.colour_98.is_empty() {
            true => parent.rim,
            false => {
                let v = colour_with_alpha_at(&r.colour_98, at);
                (v.truncate() * v.w).extend(v.w) + parent.rim * (1.0 - v.w)
            }
        };
        let rim_power = r.value_b0.max(parent.rim_power);
        let visible = match r.visible.is_empty() || !parent.visible {
            true => parent.visible,
            false => sample_u8(&r.visible, at.main) != 0,
        };
        out.push(StateValue { colour, add, opacity, value_9, visible, rim, rim_power });
    }
    out
}

/// The render state a submesh takes and its material's blend.
fn state_and_blend(model: &openstar_vfs::m3::Model, s: &openstar_vfs::m3::Submesh) -> (u16, u32) {
    (s.field_18, s.material.and_then(|m| model.materials.get(m)).map_or(0, |m| m.blend))
}

/// What submeshes of these render states and blends are drawn with ([`render_states`], [`StateValue::draw`]): `None`
/// for one not drawn.
fn submesh_draws(
    records: &[openstar_vfs::m3::RenderState], submeshes: impl Iterator<Item = (u16, u32)>, at: At,
    tint: Option<glam::Vec4>, root: StateValue,
) -> Vec<Option<EffectSubmesh>> {
    drawn_with(&render_states(records, at, tint, root), submeshes)
}

/// [`submesh_draws`] from the evaluated `states`.
fn drawn_with(states: &[StateValue], submeshes: impl Iterator<Item = (u16, u32)>) -> Vec<Option<EffectSubmesh>> {
    submeshes.map(|(state, blend)| states.get(usize::from(state)).unwrap_or(&StateValue::DEFAULT).draw(blend)).collect()
}

/// A model's render states apart from it, for one that is drawn as a prop is: its texture animations run on the
/// scene's clock.
pub struct MeshStates {
    records: std::sync::Arc<[openstar_vfs::m3::RenderState]>,
    submeshes: Vec<(u16, u32)>,
    /// What its header does to all of them ([`openstar_vfs::m3::Model::overlay`]).
    overlay: Option<Box<openstar_vfs::m3::RenderState>>,
    /// By submesh, its material's layers' glow tracks ([`MeshStates::of_unit`]); empty when none is animated.
    glows: Vec<Option<GlowTracks>>,
}

/// The glow of a material's layers over its model's timeline, linear.
type GlowTracks = [GlowTrack; 4];

#[derive(Debug, Clone, Default)]
struct GlowTrack {
    /// Layer `+0x108`; white without keys.
    colour: Vec<(u32, [f32; 3])>,
    /// What the glow channel is multiplied by (layer `+0x60`), 1 without keys: of a model that went through
    /// [`free_glow`].
    strength: Vec<(u32, f32)>,
}

/// The glow channel of a layer's tracks.
const GLOW: usize = 3;

/// Whether `layer`'s glow channel changes over its model's timeline.
fn glow_moves(layer: &openstar_vfs::m3::MaterialLayer) -> bool {
    let track = &layer.channel_tracks[GLOW];
    (layer.sources[GLOW] == 0 || layer.gates[GLOW] != 0) && track.iter().any(|k| k.1 != track[0].1)
}

/// Take the glow that changes over the model's timeline out of its materials, which are then drawn as if it were 1, for
/// [`MeshStates::of_stage`] to give it.
pub fn free_glow(model: &mut openstar_vfs::m3::Model) {
    for layer in model.materials.iter_mut().flat_map(|m| &mut m.layers).filter(|l| glow_moves(l)) {
        layer.channel_values[GLOW] = Some(1.0);
    }
}

fn lerp3(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    std::array::from_fn(|i| lerp(a[i], b[i], k))
}

/// The glow tracks of a material whose glow colour, or with `strength` the glow itself, changes over its model's
/// timeline.
fn glow_tracks(material: &openstar_vfs::m3::Material, strength: bool) -> Option<GlowTracks> {
    let moves = |t: &[(u32, [f32; 3])]| t.iter().any(|k| k.1 != t[0].1);
    let track = |l: &openstar_vfs::m3::MaterialLayer| GlowTrack {
        colour: l.glow_colour_track.clone(),
        strength: if strength && glow_moves(l) { l.channel_tracks[GLOW].clone() } else { Vec::new() },
    };
    let changes = material.layers.iter().any(|l| moves(&l.glow_colour_track) || strength && glow_moves(l));
    changes.then(|| std::array::from_fn(|i| material.layers.get(i).map(track).unwrap_or_default()))
}

impl MeshStates {
    /// `None` when they change nothing about how `model` is drawn.
    pub fn of(model: &openstar_vfs::m3::Model) -> Option<MeshStates> {
        let submeshes: Vec<(u16, u32)> = model.submeshes.iter().map(|s| state_and_blend(model, s)).collect();
        let changes = model.overlay.is_some() || !model.render_states.iter().all(|r| r.changes_nothing());
        changes.then(|| MeshStates {
            records: model.render_states.clone().into(), submeshes, overlay: model.overlay.clone(), glows: Vec::new(),
        })
    }

    /// The same for a unit's model or a map's prop, with the glow colours of its materials, which are on the model's
    /// timeline too (an Eldan circuit's stand is red, its AP_State0 green; a lantern is dimmer in the state a prop plays).
    pub fn of_unit(model: &openstar_vfs::m3::Model) -> Option<MeshStates> {
        MeshStates::glowing(model, false)
    }

    /// The same for a model a script stands on a stage, which went through [`free_glow`]: with how much its materials glow,
    /// too (the light behind each faction on the character creation's race page comes up so).
    pub fn of_stage(model: &openstar_vfs::m3::Model) -> Option<MeshStates> {
        MeshStates::glowing(model, true)
    }

    fn glowing(model: &openstar_vfs::m3::Model, strength: bool) -> Option<MeshStates> {
        let tracks = |s: &openstar_vfs::m3::Submesh| glow_tracks(model.materials.get(s.material?)?, strength);
        let glows: Vec<Option<GlowTracks>> = model.submeshes.iter().map(tracks).collect();
        match MeshStates::of(model) {
            states if glows.iter().all(Option::is_none) => states,
            Some(states) => Some(MeshStates { glows, ..states }),
            None => {
                let submeshes = model.submeshes.iter().map(|s| state_and_blend(model, s)).collect();
                Some(MeshStates { records: model.render_states.clone().into(), submeshes, overlay: None, glows })
            }
        }
    }

    /// The state the model's own build on.
    fn root(&self, at: At) -> StateValue {
        let overlay = self.overlay.as_deref();
        let state = overlay.and_then(|o| render_states(std::slice::from_ref(o), at, None, StateValue::DEFAULT).pop());
        state.unwrap_or(StateValue::DEFAULT)
    }

    /// What each submesh is drawn with, with the model's sequences at `layers` (oldest first, the main one last);
    /// nothing when each is drawn as it is without a state. **PROVISIONAL**: the glow colours are blended over the
    /// sequences as the other half-float tracks are.
    pub fn at_layers(&self, layers: &[Layer]) -> Vec<Option<EffectSubmesh>> {
        let Some(&(time, _)) = layers.last() else { return Vec::new() };
        let at = At { main: time.max(0.0) as u32, layers };
        let mut out = submesh_draws(&self.records, self.submeshes.iter().copied(), at, None, self.root(at));
        for (draw, tracks) in out.iter_mut().zip(&self.glows) {
            let (Some(draw), Some(tracks)) = (draw, tracks) else { continue };
            draw.glow = Some(tracks.each_ref().map(|t| {
                // An empty track leaves the layer's glow white (`MaterialUniform::from_material`).
                let [r, g, b] = at.blend(|ms| sample(&t.colour, ms, [1.0; 3], lerp3), lerp3);
                [r, g, b, at.blend(|ms| sample(&t.strength, ms, 1.0, lerp), lerp)]
            }));
        }
        if out.iter().all(|s| s.as_ref().is_some_and(EffectSubmesh::is_plain)) { Vec::new() } else { out }
    }

    /// What each submesh is drawn with at `time_ms` of the model's timeline.
    pub fn at(&self, time_ms: f32) -> Vec<Option<EffectSubmesh>> {
        let at = At { main: time_ms.max(0.0) as u32, layers: &[] };
        submesh_draws(&self.records, self.submeshes.iter().copied(), at, None, self.root(at))
    }
}

/// A render state's colour track (`FUN_1403068b0`): packed `u32`s whose bytes are B, G, R, A over 255, linear between
/// keys and blended over the sequences as the half-float tracks are ([`At::blend`]). A single key is read with its
/// alpha forced to 255.
pub(crate) fn colour_at(track: &[(u32, [u8; 4])], at: At) -> glam::Vec4 {
    match track {
        [(_, v)] => bgra(*v).truncate().extend(1.0),
        _ => colour_with_alpha_at(track, at),
    }
}

/// Packed `u32` colour bytes B, G, R, A as R, G, B, A over 255.
fn bgra([b, g, r, a]: [u8; 4]) -> glam::Vec4 {
    glam::Vec4::new(r.into(), g.into(), b.into(), a.into()) / 255.0
}

/// A render state's colour track read as [`colour_at`] reads it, but with a single key's alpha kept, as the rim
/// colour's (`+0x98`, `FUN_140306b90`) is.
fn colour_with_alpha_at(track: &[(u32, [u8; 4])], at: At) -> glam::Vec4 {
    let keys: Vec<(u32, glam::Vec4)> = track.iter().map(|&(t, v)| (t, bgra(v))).collect();
    at.blend(|t| sample(&keys, t, glam::Vec4::ZERO, |a, b, k| a.lerp(b, k)), |a, b, k| a.lerp(b, k))
}

/// A render state's byte track (`FUN_140306730`): bytes over 255, linear between keys and blended over the sequences
/// as the half-float tracks are ([`At::blend`]).
fn byte_at(track: &[(u32, u8)], at: At) -> f32 {
    let keys: Vec<(u32, f32)> = track.iter().map(|&(t, v)| (t, f32::from(v) / 255.0)).collect();
    at.blend(|t| sample(&keys, t, 0.0, lerp), lerp)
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
    /// The half-float tracks and the target point (three `f32`s, `FUN_140319150`) blended over the sequences `at`,
    /// the integer ones at the main one's time.
    fn sample(e: &Emitter, at: At) -> Params {
        let t = at.main;
        let f = |track: &Track<f32>| at.f32(track);
        let pair = |tracks: &[Track<f32>; 2]| [f(&tracks[0]), f(&tracks[1])];
        let v3 = |track: &Track<[f32; 3]>| at.vec3(track);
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
    /// The environment particles' shared drift velocity (object `+0x550`), 0 for the others.
    drift: Vec3,
    /// The acceleration (object `+0x3B0`).
    acceleration: Vec3,
    /// The target point (object `+0x3C0`).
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
    let mut x = old + (v * curve_at(&ctx.speed_curve, age, 1.0) + ctx.drift) * t;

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
/// no points. The positions are bytes, sampled at the main sequence's time; the values as `values` says.
pub(crate) fn curve_points(c: &Curve<f32>, at: At, values: Values, empty: f32) -> Vec<(f32, f32)> {
    let n = (c.points as usize).min(c.values.len());
    if n == 0 {
        return vec![(0.0, empty)];
    }
    let value = |track: &Track<f32>| match values {
        Values::Half => at.f32(track),
        Values::Byte => sample_f32(track, at.main),
    };
    (0..n).map(|i| (sample_f32(&c.positions[i], at.main), value(&c.values[i]))).collect()
}

/// A colour curve's used points at `time`, by channel (R, G, B): `(position, value)`, none for a curve without points.
/// `FUN_140318300`: each byte / 255, alpha forced to `0xFF`; the samples' blue emitters put red in the third byte
/// (`0x00RRGGBB`).
pub(crate) fn colour_points(c: &Curve<u32>, time: u32) -> [Vec<(f32, f32)>; 3] {
    let n = (c.points as usize).min(c.values.len());
    [16u32, 8, 0].map(|shift| {
        let channel = |i: usize| ((sample_step(&c.values[i], time) >> shift) & 0xFF) as f32 / 255.0;
        (0..n).map(|i| (sample_f32(&c.positions[i], time), channel(i))).collect()
    })
}

/// `FUN_140318840`: piecewise linear over the points, extended along the first and last segments outside them.
pub(crate) fn curve_at(points: &[(f32, f32)], age: f32, empty: f32) -> f32 {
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

pub(crate) fn lerp(a: f32, b: f32, t: f32) -> f32 {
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

/// One of a model instance's playing sequences: its model time, ms, and its weight over the ones before it. The bones
/// are posed at the time as it stands, since a bone can move 11 cm in a millisecond (*Mind Burst*'s way out); the other
/// tracks are sampled at the whole millisecond.
pub type Layer = (f32, f32);

/// The flags of a render state that say which global sequences its bones play ([`openstar_vfs::m3::RenderState::global_bit`]).
const GLOBAL_BITS: u16 = 0x78;

/// What a model's tracks are sampled at ([`FxModel::layers`]): the instance's sequences, as which it is read, and what the
/// bones that take global sequences play instead. **PROVISIONAL**: its emitters, ribbons and lights go by the instance's
/// alone.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Layers {
    playing: Vec<Layer>,
    /// By [`GLOBAL_BITS`].
    over: Vec<(u16, Vec<Layer>)>,
}

impl Layers {
    /// Which set the bones of a render state with `flags` play: 0 the instance's, `n` the `n - 1`th of `over`.
    fn set(&self, flags: u16) -> usize {
        self.over.iter().position(|o| o.0 == flags & GLOBAL_BITS).map_or(0, |i| i + 1)
    }

    fn of(&self, flags: u16) -> &[Layer] {
        self.set(flags).checked_sub(1).map_or(&self.playing, |i| &self.over[i].1)
    }
}

impl std::ops::Deref for Layers {
    type Target = [Layer];
    fn deref(&self) -> &[Layer] {
        &self.playing
    }
}

/// Of a model that plays no global sequences.
impl From<Vec<Layer>> for Layers {
    fn from(playing: Vec<Layer>) -> Layers {
        Layers { playing, over: Vec::new() }
    }
}

/// Where in their loops an instance's global sequences start, ms, from its `seed`: anywhere (`FUN_1402f9480`).
pub fn global_start(seed: u64) -> f32 {
    (seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 48) as f32
}

/// The effect's intensity with the instance's sequences `at` (§3, record `+0x38`): the particle object's `+0x60`,
/// which the draw multiplies the tint by (`FUN_140315e90`), all four parts. The update binds it to the track
/// (`FUN_140313c20` → `FUN_140317ec0`): 0 without keys, the key's half float with one, else an animator blending it
/// over the playing sequences ([`At::blend`]).
pub fn intensity(effect: &Effect, at: At) -> f32 {
    at.blend(|t| sample_half(&effect.intensity, t), lerp)
}

/// The instance's playing sequences a track is sampled with: their model times and weights, the oldest first, and
/// the main one's time.
#[derive(Debug, Clone, Copy)]
pub struct At<'a> {
    pub main: u32,
    /// Empty for the main sequence alone.
    pub layers: &'a [Layer],
}

impl<'a> At<'a> {
    /// With the main one last.
    fn layers(layers: &'a [Layer]) -> At<'a> {
        At { main: layers.last().map_or(0, |l| l.0.max(0.0) as u32), layers }
    }

    pub(crate) fn of(frame: &Frame<'a>) -> At<'a> {
        At { main: frame.time_ms, layers: frame.layers }
    }

    /// A half-float track's value (`FUN_140318b80`, `FUN_140318f60` for three, `FUN_140319530` for two): sampled at
    /// every playing sequence's time, the oldest first, each newer one's sample `s` mixed in by that sequence's
    /// weight `w`, `v = s + (v − s)(1 − w)` (the oldest's weight is not read). Integer tracks keep the main
    /// sequence's sample alone (§4).
    pub(crate) fn blend<T: Copy>(&self, sample: impl Fn(u32) -> T, mix: impl Fn(T, T, f32) -> T) -> T {
        let Some(((first, _), newer)) = self.layers.split_first() else { return sample(self.main) };
        newer.iter().fold(sample(*first as u32), |v, &(t, w)| mix(sample(t as u32), v, 1.0 - w))
    }

    pub(crate) fn f32(&self, track: &Track<f32>) -> f32 {
        self.blend(|t| sample_f32(track, t), lerp)
    }

    pub(crate) fn vec3(&self, track: &Track<[f32; 3]>) -> Vec3 {
        self.blend(|t| Vec3::from(sample_vec3(track, t)), |a, b, k| a.lerp(b, k))
    }
}

/// Whether a life curve's point values are half floats, blended over the sequences, or bytes, the main one's alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Values {
    Half,
    Byte,
}

/// A half-float track's value at `time` (`FUN_1403091c0`): linear between the keys around it, the first or last
/// key's outside them, 0 without keys.
fn sample_half(track: &Track<u16>, time: u32) -> f32 {
    let half = |i: usize| f16_to_f32(track[i].1);
    match track.partition_point(|&(k, _)| k <= time) {
        _ if track.is_empty() => 0.0,
        0 => half(0),
        i if i == track.len() => half(i - 1),
        i => lerp(half(i - 1), half(i), (time - track[i - 1].0) as f32 / (track[i].0 - track[i - 1].0) as f32),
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

pub(crate) fn sample_u8(track: &Track<u8>, time: u32) -> u8 {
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
pub(crate) struct Rng(u64);

impl Rng {
    pub(crate) fn new(seed: u64) -> Rng {
        Rng(seed | 1)
    }

    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform in `[a, b)` (vtable `+0x38`).
    pub(crate) fn range(&mut self, a: f32, b: f32) -> f32 {
        let u = (self.next() >> 40) as f32 / (1u64 << 24) as f32;
        a + (b - a) * u
    }

    /// Uniform in `[a, b]` (vtable `+0x40`; **PROVISIONAL** that `b` is included).
    pub(crate) fn randi(&mut self, a: u32, b: u32) -> u32 {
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
    let model = openstar_vfs::m3::Model::parse(&fs.read(&crate::scene::qualify_path(path))?)?;
    println!("{path}: {} effects", model.effects.len());
    let mut sims: FxSims = Vec::new();
    for (i, fx) in model.effects.iter().enumerate() {
        let Some(e) = &fx.emitter else {
            if let Some(r) = &fx.ribbon {
                let texture = model.textures.get(usize::from(r.texture)).map_or("none", |t| t.path.as_str());
                println!(
                    "  effect {i}: ribbon, bone {} mode {} cross-section {} blend {} flags {:#x}",
                    fx.bone, r.mode, r.cross_section, fx.blend, r.flags
                );
                println!(
                    "    on {:?} interval {} life {} texture {texture} wave {} bones {:?}",
                    fx.enabled, r.interval, r.life, r.wave, r.chain_bones
                );
                sims.extend(FxSim::new(fx, i as u64).map(|sim| (i, sim)));
            }
            continue;
        };
        println!(
            "  effect {i}: bone {} kind {} shape {} (flags {:#x}, geosets {:?}) blend {} flags {:#x}{}",
            fx.bone,
            e.kind,
            e.shape,
            e.shape_flags,
            e.geoset_keys,
            fx.blend,
            e.flags,
            if is_simulated(e.kind) { "" } else { " (not simulated)" }
        );
        println!(
            "    on {:?} burst {:?} interval {:?} lifetime {:?} max {:?}",
            fx.enabled, e.burst, e.interval, e.lifetime, e.max_particles
        );
        let intensity: Vec<(u32, f32)> = fx.intensity.iter().map(|&(k, v)| (k, f16_to_f32(v))).collect();
        println!("    intensity {intensity:?}");
        println!("    fogged {} lighting {:?} soft distance {}", fx.fogged, fx.lighting, fx.soft_distance);
        println!("    size {:?} opacity {:?} size curve {:?}", e.size, e.opacity, e.size_curve);
        let texture = model.textures.get(e.texture as usize).map_or("none", |t| t.path.as_str());
        let colours: Vec<Vec<String>> = e
            .colour
            .iter()
            .map(|c| {
                let points = c.values.iter().take(c.points as usize);
                points.map(|t| format!("{:08x?}", t.first().map(|k| k.1))).collect()
            })
            .collect();
        let (orientation, sheet) = (e.orientation, e.sheet_frame_size);
        println!("    texture {texture} orientation {orientation} colours {colours:?} sheet {sheet:?}");
        sims.extend(FxSim::new(fx, 0x9E37_79B9_7F4A_7C15 ^ i as u64).map(|sim| (i, sim)));
    }
    let sequences: Vec<(u16, u32, u32, u16)> =
        model.animations.iter().map(|a| (a.sequence_id, a.start_ms, a.end_ms, a.blend_ms)).collect();
    println!("  sequences (id, start, end, blend ms): {sequences:?}");
    let start = model.animations.first().map_or(0, |a| a.start_ms);
    println!("  sequence from {start} ms");
    let dt = 33u32;
    let frames = (seconds * 1000.0 / dt as f32).ceil() as u32;
    let mesh = SpawnMesh::new(&model);
    let inverse_bind: Vec<Mat4> = model.bones.iter().map(|b| Mat4::from_cols_array(&b.inverse_bind)).collect();
    for f in 1..=frames {
        let time_ms = start + f * dt;
        let bones = crate::scene::blended_world_transforms(&model.bones, std::iter::once((time_ms as f32, 1.0)));
        let skin: Vec<Mat4> = bones.iter().zip(&inverse_bind).map(|(b, i)| *b * *i).collect();
        let own = mesh.as_ref().map(|mesh| MeshPose { mesh, skin: &skin, world: Mat4::IDENTITY });
        let frame = Frame {
            space: Space::WORLD,
            bone: Mat4::IDENTITY,
            scale: 1.0,
            dt_ms: dt,
            time_ms,
            layers: &[],
            model_motion: Vec3::ZERO,
            model_speed: 0.0,
            own,
            parent: None,
            trail: None,
        };
        for (i, sim) in &mut sims {
            let fx = &model.effects[*i];
            // Only the bone's size and place: what lives in the bone's or the model's space is taken to live in the
            // world, where the model stands still.
            let bone = skin.get(usize::from(fx.bone)).copied().unwrap_or(Mat4::IDENTITY);
            let frame = Frame { bone, scale: bone.x_axis.truncate().length(), ..frame };
            match sim {
                FxSim::Emitter(sim) => sim.update(fx, &frame),
                FxSim::Ribbon(sim) => {
                    sim.update(fx, &frame, &Rig { world: Mat4::IDENTITY, bones: &skin, fields: &[] })
                }
            }
        }
        if (f * dt) / 250 != ((f - 1) * dt) / 250 {
            let line: Vec<String> = sims
                .iter()
                .map(|(i, s)| match s {
                    FxSim::Emitter(s) => match s.bounds() {
                        Some((lo, hi)) => format!("#{i} {} [{:.2} .. {:.2}]", s.particles().len(), lo, hi),
                        None => format!("#{i} 0"),
                    },
                    FxSim::Ribbon(s) => {
                        let strip = s.strip(&model.effects[*i], At { main: time_ms, layers: &[] });
                        format!("#{i} {}", strip.map_or("no ribbon".into(), |s| s.describe()))
                    }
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

    /// The sequences at `layers`, the main one last.
    fn at(layers: &[Layer]) -> At<'_> {
        At { main: layers.last().map_or(0, |l| l.0 as u32), layers }
    }

    #[test]
    fn the_intensity_is_the_half_float_track_sampled_linearly() {
        let mut fx = effect(Emitter::default());
        assert_eq!(intensity(&fx, at(&[(100.0, 1.0)])), 0.0);
        // 1.0 and 2.0 as half floats.
        fx.intensity = vec![(0, 0x3C00)];
        assert_eq!(intensity(&fx, at(&[(500.0, 1.0)])), 1.0);
        fx.intensity = vec![(100, 0x3C00), (300, 0x4000)];
        assert_eq!(intensity(&fx, at(&[(0.0, 1.0)])), 1.0);
        assert!((intensity(&fx, at(&[(200.0, 1.0)])) - 1.5).abs() < 1e-6);
        assert_eq!(intensity(&fx, at(&[(900.0, 1.0)])), 2.0);
    }

    #[test]
    fn float_tracks_blend_over_the_sequences_and_integer_ones_keep_the_main() {
        let mut e = Emitter::default();
        e.speed = vec![(100, 1.0), (300, 3.0)];
        e.direction = vec![(100, [0.0, 1.0, 0.0]), (300, [1.0, 0.0, 0.0])];
        e.burst[0] = vec![(100, 1), (300, 5)];
        e.target = vec![(100, [0.0; 3]), (300, [4.0, 0.0, 0.0])];
        // The old sequence at 100 ms, the new one at 300 ms, half in.
        let layers = [(100.0, 1.0), (300.0, 0.5)];
        let p = Params::sample(&e, at(&layers));
        assert_eq!(p.speed, 2.0);
        assert_eq!(p.direction, Vec3::new(0.5, 0.5, 0.0));
        assert_eq!(p.burst[0], 5);
        assert_eq!(p.target, Vec3::new(2.0, 0.0, 0.0));
        // A curve's half-float values blend; its byte positions, and the byte opacity's values, do not.
        let mut c = Curve { points: 1, ..Curve::default() };
        c.values[0] = vec![(100, 1.0), (300, 3.0)];
        c.positions[0] = vec![(100, 0.0), (300, 1.0)];
        assert_eq!(curve_points(&c, at(&layers), Values::Half, 0.0), [(1.0, 2.0)]);
        assert_eq!(curve_points(&c, at(&layers), Values::Byte, 0.0), [(1.0, 3.0)]);
    }

    fn state(parent: u16) -> openstar_vfs::m3::RenderState {
        openstar_vfs::m3::RenderState { parent, ..Default::default() }
    }

    #[test]
    fn a_skin_runs_along_its_ramp() {
        use openstar_vfs::m3::Skin;
        // Keyed as `ZombieHand_arm_StartTarget.m3`'s glow is: a value and a row, nothing else.
        let hand = Skin { kind: Skin::GLOW, value: vec![(0, 0.0), (1000, 1.0)], row: vec![(0, 1)], ..Skin::default() };
        let s = SkinValue::at(&hand, at(&[(500.0, 1.0)]));
        assert_eq!((s.kind, s.value, s.row, s.threshold, s.gated), (2, 0.5, 1, 0.0, false));
        // Without keys: the mask's red as it is, and the ramp's own colours.
        assert_eq!((s.channels, s.scale), ([1.0, 0.0, 0.0, 0.0], [1.0, 0.0]));
        assert!(s.colour.iter().all(|c| (c - 1.0).abs() < 0.005), "{:?}", s.colour);
        // As `Test_SkinFX.m3`: inverted, by blue.
        let keyed = Skin {
            channels: vec![(0, [0, 0, 1, 0])], scale: vec![(0, [-1, 1, 0, 0])], colour: vec![(0, [255, 128, 0, 255])],
            flags: 3, ..hand
        };
        let s = SkinValue::at(&keyed, at(&[(3000.0, 1.0)]));
        assert_eq!((s.value, s.channels, s.scale), (1.0, [0.0, 0.0, 1.0, 0.0], [-1.0, 1.0]));
        assert_eq!((s.colour[0], s.colour[2], s.colour[3]), (0.0, 2.0, 1.0));
        assert!(s.gated && s.threshold > 0.0);
    }

    /// `PRP_Floor_Circuit_LongWalkway_000.m3`: its stand (150, from 13333) is red and AP_State0 (1118, from 20000) green.
    #[test]
    fn a_units_glow_is_at_its_own_sequence() {
        const RED: [f32; 3] = [1.5, 0.0, 0.0];
        const GREEN: [f32; 3] = [0.05, 1.5, 0.47];
        let track = vec![(0, GREEN), (10000, GREEN), (13333, RED), (16333, RED), (20000, GREEN), (30000, GREEN)];
        let mut tracks = GlowTracks::default();
        tracks[0].colour = track;
        let glows = vec![Some(tracks), None];
        let states = MeshStates { records: vec![state(u16::MAX)].into(), submeshes: vec![(0, 0); 2], overlay: None, glows };
        let glow = |layers: &[Layer]| states.at_layers(layers)[0].unwrap().glow.unwrap()[0];
        assert_eq!(glow(&[(14000.0, 1.0)]), [1.5, 0.0, 0.0, 1.0]);
        assert_eq!(glow(&[(25000.0, 1.0)]), [0.05, 1.5, 0.47, 1.0]);
        // Half way over from one to the other.
        assert_eq!(glow(&[(14000.0, 1.0), (25000.0, 0.5)])[1], 0.75);
        // The other submesh has no glow of its own, and a layer without a track stays white.
        let drawn = states.at_layers(&[(14000.0, 1.0)]);
        assert_eq!((drawn[1].unwrap().glow, drawn[0].unwrap().glow.unwrap()[1]), (None, [1.0; 4]));
        // One that changes nothing is left as it is.
        let still = MeshStates { records: vec![state(u16::MAX)].into(), submeshes: vec![(0, 0)], overlay: None, glows: Vec::new() };
        assert!(still.at_layers(&[(14000.0, 1.0)]).is_empty());
    }

    #[test]
    fn a_global_sequence_plays_over_the_bones_that_take_it() {
        use openstar_vfs::m3::{Animation, Bone, Model, RenderState};
        // As *Nullifier*'s `Field_GridNeedleCube_10mL_10mW_GRN.m3`: its needles are shrunk away in the stand and pulse in
        // the first global sequence, whose weight comes up in the birth.
        let sequence = |sequence_id, start_ms, end_ms| Animation { sequence_id, start_ms, end_ms, flags: 1, ..Default::default() };
        let bone = |render_state| Bone {
            id: 0, name_hash: 0, parent: None, flags: 0, render_state, scale_divisor: Vec::new(), rotation: Vec::new(),
            translation: Vec::new(), bind: Mat4::IDENTITY.to_cols_array(), inverse_bind: Mat4::IDENTITY.to_cols_array(),
            bind_position: [0.0; 3],
            scale: vec![(0, [0.0; 3]), (3000, [1.0; 3]), (4000, [3.0; 3]), (6000, [0.5; 3]), (7000, [0.5; 3])],
        };
        let mut model = Model {
            animations: vec![sequence(1334, 0, 1000), sequence(150, 6000, 7000), sequence(7504, 3000, 4000)],
            bones: vec![bone(0), bone(1)].into(),
            render_states: vec![state(u16::MAX), RenderState { flags: 8, bone: 1, ..state(0) }],
            ..Default::default()
        };
        model.global_weights[0] = vec![(0, 0), (1000, 255), (6000, 255)];
        let fx = FxModel::bare(model);
        let size = |playing: &[Layer], global_ms: f32| {
            let bones = fx.bones(&fx.layers(playing, global_ms));
            [bones[0].x_axis.x, bones[1].x_axis.x]
        };
        // In the stand the second bone is in the global sequence, which goes round.
        assert_eq!(size(&[(6500.0, 1.0)], 500.0), [0.5, 2.0]);
        assert_eq!(size(&[(6500.0, 1.0)], 2250.0), [0.5, 1.5]);
        // At the birth's start it is not, and a fifth of the way on it is by a fifth.
        assert_eq!(size(&[(0.0, 1.0)], 500.0), [0.0, 0.0]);
        let [own, mixed] = size(&[(200.0, 1.0)], 500.0);
        assert!((mixed - (own * 0.8 + 2.0 * 0.2)).abs() < 1e-3, "{own} {mixed}");
        // The main sequence is still the one the rest goes by.
        assert_eq!(*fx.layers([(6500.0, 1.0)], 0.0), [(6500.0, 1.0)]);
    }

    #[test]
    fn render_states_build_on_their_parents() {
        // 0 is the instance's own child; 1 fades over 0 and takes a colour; 2 is hidden from 100 ms.
        let mut fade = state(0);
        fade.colour = vec![(0, [0, 128, 255, 0])];
        fade.scalar_38 = vec![(0, 0), (100, 255)];
        let mut hidden = state(1);
        hidden.visible = vec![(0, 1), (100, 0)];
        let records = [state(u16::MAX), fade, hidden];
        let s = render_states(&records, at(&[(50.0, 1.0)]), None, StateValue::DEFAULT);
        assert_eq!(s[0], StateValue::DEFAULT);
        // B, G, R bytes; the single key's alpha is read as 255.
        assert_eq!(s[1].colour, glam::Vec4::new(1.0, 128.0 / 255.0, 0.0, 1.0));
        assert!((s[1].opacity - 127.5 / 255.0).abs() < 1e-6);
        assert_eq!((s[2].colour, s[2].opacity, s[2].visible), (s[1].colour, s[1].opacity, true));
        assert!(!render_states(&records, at(&[(100.0, 1.0)]), None, StateValue::DEFAULT)[2].visible);
        // The instance's tint replaces the colour tracks.
        let tint = glam::Vec4::new(0.5, 0.5, 0.5, 1.0);
        assert_eq!(render_states(&records, at(&[(50.0, 1.0)]), Some(tint), StateValue::DEFAULT)[1].colour, tint);
    }

    #[test]
    fn a_props_overlay_comes_and_goes_with_its_state() {
        // The login planet's hologram: nothing, then a flare.
        let mut flare = state(0);
        flare.scalar_38 = vec![(1000, 0), (1100, 255), (2000, 0)];
        let states = MeshStates { records: vec![state(u16::MAX), flare].into(), submeshes: vec![(0, 0), (1, 4)], overlay: None, glows: Vec::new() };
        assert!(states.at(500.0)[0].is_some() && states.at(500.0)[1].is_none());
        assert_eq!(states.at(1100.0)[1].unwrap().tint, [1.0; 4]);
        assert_eq!(states.at(1550.0)[1].unwrap().tint[3], 0.5);
    }

    #[test]
    fn an_attached_models_states_build_on_its_parents_bone_state() {
        // The parent's bone: a red rim at half strength, exponent 0.5, half faded, hidden.
        let bone = StateValue {
            rim: glam::Vec4::new(0.5, 0.0, 0.0, 0.5),
            rim_power: 0.5,
            opacity: 0.5,
            ..StateValue::DEFAULT
        };
        let mut fade = state(0);
        fade.scalar_38 = vec![(0, 0), (100, 255)];
        let s = render_states(&[state(u16::MAX), fade], at(&[(50.0, 1.0)]), None, bone);
        assert_eq!(s[0], bone);
        assert_eq!((s[1].rim, s[1].rim_power), (bone.rim, 0.5));
        assert!((s[1].opacity - 0.25).abs() < 1e-3);
        let hidden = StateValue { visible: false, ..bone };
        assert!(render_states(&[state(u16::MAX)], at(&[(0.0, 1.0)]), None, hidden)[0].tint().is_none());
    }

    #[test]
    fn a_faded_out_state_stays_out_and_its_submeshes_are_not_drawn() {
        let mut out = state(u16::MAX);
        out.scalar_38 = vec![(0, 0)];
        let mut back = state(0);
        back.scalar_38 = vec![(0, 255)];
        let s = render_states(&[out, back], at(&[(0.0, 1.0)]), None, StateValue::DEFAULT);
        assert_eq!((s[0].opacity, s[1].opacity), (0.0, 0.0));
        assert_eq!(s[1].tint(), None);
        let hidden = StateValue { visible: false, ..StateValue::DEFAULT };
        assert_eq!(hidden.tint(), None);
        // Alpha is the opacity alone, not the colour's.
        let c = StateValue { colour: glam::Vec4::new(1.0, 0.5, 0.0, 0.0), opacity: 0.25, ..StateValue::DEFAULT };
        assert_eq!(c.tint(), Some([1.0, 0.5, 0.0, 0.25]));
    }

    #[test]
    fn the_added_colour_adds_up_and_the_rim_lies_over_its_parent_by_its_alpha() {
        let mut base = state(u16::MAX);
        base.add = vec![(0, [0, 0, 51, 0])];
        base.colour_98 = vec![(0, [0, 0, 255, 255])];
        base.value_b0 = 2.0;
        let mut over = state(0);
        over.add = vec![(0, [51, 0, 0, 0])];
        // Blue at half strength: a single key keeps its alpha.
        over.colour_98 = vec![(0, [255, 0, 0, 128])];
        over.value_b0 = 1.0;
        let s = render_states(&[base, over], at(&[(0.0, 1.0)]), None, StateValue::DEFAULT);
        assert_eq!(s[1].add, glam::Vec4::new(0.2, 0.0, 0.2, 2.0));
        let k = 128.0 / 255.0;
        assert!((s[1].rim - glam::Vec4::new(1.0 - k, 0.0, k, 1.0)).abs().max_element() < 1e-6);
        assert_eq!(s[1].rim_power, 2.0);

        // Drawn: the rim unpremultiplied, the added colour dropped for the additive blends.
        let d = s[1].draw(2).unwrap();
        assert_eq!(d.add, [0.2, 0.0, 0.2]);
        assert!((glam::Vec4::from_array(d.rim) - glam::Vec4::new(1.0 - k, 0.0, k, 1.0)).abs().max_element() < 1e-4);
        assert_eq!(d.rim_power, 2.0 + 1e-5);
        assert_eq!(s[1].draw(3).unwrap().add, [0.0; 3]);
    }

    #[test]
    fn render_state_tracks_blend_over_the_sequences() {
        let mut fade = state(u16::MAX);
        fade.scalar_38 = vec![(0, 0), (1000, 255)];
        let s = render_states(&[fade], at(&[(0.0, 1.0), (1000.0, 0.25)]), None, StateValue::DEFAULT);
        assert!((s[0].opacity - 0.25).abs() < 1e-6);
    }

    #[test]
    fn the_intensity_mixes_each_newer_sequence_in_by_its_weight() {
        let mut fx = effect(Emitter::default());
        // 1.0 up to 100 ms, 2.0 from 300 ms.
        fx.intensity = vec![(100, 0x3C00), (300, 0x4000)];
        // The old sequence at 1.0, the new one a quarter in at 2.0.
        assert!((intensity(&fx, at(&[(0.0, 1.0), (900.0, 0.25)])) - 1.25).abs() < 1e-6);
        // Fully in, the old one no longer counts; the oldest's weight is not read.
        assert_eq!(intensity(&fx, at(&[(0.0, 0.0), (900.0, 1.0)])), 2.0);
        // Three: 2.0 under 1.0 at a half, then 2.0 at a half again.
        assert!((intensity(&fx, at(&[(900.0, 1.0), (0.0, 0.5), (900.0, 0.5)])) - 1.75).abs() < 1e-6);
        // A constant ignores the sequences.
        fx.intensity = vec![(0, 0x4000)];
        assert_eq!(intensity(&fx, at(&[(0.0, 1.0), (900.0, 0.5)])), 2.0);
    }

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
            intensity: Vec::new(),
            enabled: vec![(0, 1)],
            force_mask: 0,
            inherit_motion: false,
            inherit_rate: 0.0,
            inherit_share: [0.0; 2],
            follow_emitter: false,
            follow_share: [0.0; 2],
            soft_distance: 0.0,
            emitter: Some(emitter),
            ribbon: None,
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

    fn frame(time_ms: u32, dt_ms: u32) -> Frame<'static> {
        Frame {
            space: Space::WORLD,
            bone: Mat4::IDENTITY,
            scale: 1.0,
            dt_ms,
            time_ms,
            layers: &[],
            model_motion: Vec3::ZERO,
            model_speed: 0.0,
            own: None,
            parent: None,
            trail: None,
        }
    }

    #[test]
    fn a_velocity_aligned_quads_length_is_the_blocks() {
        let mut e = fountain(1, 10, 100);
        let look = |e: &Emitter| {
            let fx = effect(e.clone());
            EmitterSim::new(&fx, 1).unwrap().look(&fx, At { main: 0, layers: &[] }).unwrap()
        };
        let plain = look(&e);
        assert_eq!((plain.velocity_kind, plain.length, plain.stretch[0], plain.length_by_speed), (0, 1.0, 1.0, false));
        // `+0x960` is a half float: 0x4200 is 3. Flag 0x100 brings the speed in, 0x400 makes it kind 2.
        e.quad_length = vec![(0, 0x4200)];
        e.flags = 0x580;
        let l = look(&e);
        assert_eq!((l.velocity_kind, l.length, l.length_by_speed), (2, 3.0, true));
    }

    #[test]
    fn a_lit_emitter_takes_its_light_from_the_block() {
        let mut fx = effect(fountain(1, 10, 100));
        let look = |fx: &Effect| EmitterSim::new(fx, 1).unwrap().look(fx, At { main: 0, layers: &[] }).unwrap().lighting;
        assert_eq!(look(&fx), None);
        // A snowflake's: kind 2 with a normal map, half its colour left alone.
        fx.lighting = 2;
        let e = fx.emitter.as_mut().unwrap();
        e.curve_mode = 1;
        e.flip = [0, 1];
        e.shader_constants = [1.0, 8.0, 0.1, 0.2, 0.3, 0.5];
        let l = look(&fx).unwrap();
        assert!(l.normal_map && l.spherical.is_none());
        assert_eq!((l.flip, l.specular, l.unlit), ([1.0, -1.0], Some([0.1, 0.2, 0.3, 8.0]), 0.5));
        // Without the map there is no specular, whatever the block's leftovers say; nor with kind 1.
        fx.emitter.as_mut().unwrap().curve_mode = 0;
        assert_eq!(look(&fx).unwrap().specular, None);
        fx.lighting = 1;
        let e = fx.emitter.as_mut().unwrap();
        (e.curve_mode, e.flags) = (1, Emitter::FLAG_SPHERICAL_NORMAL);
        let l = look(&fx).unwrap();
        assert!(l.normal_map && l.specular.is_none());
        assert_eq!(l.spherical, Some(([0.0; 3], 1.0)));
    }

    #[test]
    fn a_texture_blend_takes_the_textures_of_its_mode() {
        let mut e = fountain(1, 100, 1000);
        (e.textures, e.blend_range, e.blend_sharpness) = ([5, 6, 7], [0.25, 0.75], 1.5);
        assert_eq!(TextureBlend::of(&e), None);
        let wanted = [(1, [Some(5), Some(6)]), (2, [None, Some(6)]), (3, [Some(5), None]), (4, [None, None])];
        for (mode, textures) in wanted {
            e.texture_blend = mode;
            let b = TextureBlend::of(&e).unwrap();
            assert_eq!(b, TextureBlend { mode: mode as u8, start: 0.25, rate: 2.0, sharpness: 1.5 });
            assert_eq!(b.textures(&e), textures);
        }
    }

    /// Two submeshes in the XZ plane: a triangle of area 1/4 of the whole with two unused vertices, then one of 3/4.
    fn two_triangles() -> SpawnMesh {
        let p = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        SpawnMesh {
            positions: vec![
                p(0.0, 0.0),
                p(1.0, 0.0),
                p(0.0, 1.0),
                Vec3::ZERO,
                Vec3::ZERO,
                p(5.0, 0.0),
                p(8.0, 0.0),
                p(5.0, 2.0),
            ],
            normals: vec![Vec3::Y; 8],
            bones: vec![[0; 4]; 8],
            weights: vec![[0.0; 4]; 8],
            indices: vec![0, 1, 2, 0, 1, 2],
            submeshes: vec![(0, 0), (3, 5)],
            limits: vec![(5, Some(61)), (3, Some(62))],
            tables: openstar_vfs::m3::SpawnTables {
                first_vertex: vec![0, 5, 8],
                area: vec![0.0, 0.25, 1.0],
                first_triangle: vec![0, 1, 2],
            },
        }
    }

    #[test]
    fn a_surface_draw_lands_on_the_triangle_whose_area_covers_it() {
        let mesh = two_triangles();
        assert_eq!(mesh.triangle_at(0.1), (0, 0));
        assert_eq!(mesh.triangle_at(0.25), (1, 0));
        assert_eq!(mesh.triangle_at(0.9), (1, 0));
        // Several triangles in one submesh.
        let mut many = two_triangles();
        many.submeshes.truncate(1);
        many.tables.first_triangle = vec![0, 4];
        many.tables.area = vec![0.0, 0.1, 0.2, 0.7, 1.0];
        assert_eq!(many.triangle_at(0.15), (0, 1));
        assert_eq!(many.triangle_at(0.7), (0, 3));
    }

    #[test]
    fn a_vertex_draw_is_placed_in_its_submesh() {
        let mut mesh = two_triangles();
        assert_eq!(mesh.vertex_for(3), Some(3));
        assert_eq!(mesh.vertex_for(5), Some(5));
        // A submesh whose first vertex is not the count before it: the draw is placed from its first vertex.
        mesh.tables.first_vertex = vec![0, 3, 6];
        assert_eq!(mesh.vertex_for(2), Some(2));
        assert_eq!(mesh.vertex_for(3), Some(5));
        assert_eq!(mesh.vertex_for(5), Some(7));
    }

    #[test]
    fn geoset_limited_tables_keep_the_submeshes_with_the_emitters_keys() {
        let mut mesh = two_triangles();
        let only_second = mesh.limited(&[62, 0, 0, 0]);
        assert_eq!(only_second, Limited { area: vec![0.0, 0.0, 0.75], vertices: vec![0, 0, 3] });
        assert_eq!(mesh.limited(&[61, 62, 0, 0]), Limited { area: vec![0.0, 0.25, 1.0], vertices: vec![0, 5, 8] });
        // A submesh with no key is never kept, even for a key of 0.
        mesh.limits[0].1 = None;
        assert_eq!(mesh.limited(&[0; 4]).vertices, [0, 0, 0]);

        // Any draw lands on the second submesh; a vertex draw starts at its first vertex.
        assert_eq!(mesh.limited_triangle_at(&only_second, 0.0), Some((1, 0)));
        assert_eq!(mesh.limited_triangle_at(&only_second, 0.7), Some((1, 0)));
        assert_eq!(mesh.limited_vertex_for(&only_second, 0), Some(5));
        assert_eq!(mesh.limited_vertex_for(&only_second, 2), Some(7));
        // A draw past a submesh with no share spawns nothing.
        let only_first = Limited { area: vec![0.0, 0.25, 0.25], vertices: vec![0, 5, 5] };
        assert_eq!(mesh.limited_triangle_at(&only_first, 0.3), None);
    }

    #[test]
    fn a_geoset_limited_shape_spawns_only_on_its_geosets() {
        let mesh = two_triangles();
        let mut e = fountain(40, 100, 5000);
        e.shape = 9;
        e.shape_flags = SHAPE_FLAG_GEOSETS;
        e.geoset_keys = [62, 0, 0, 0];
        let fx = effect(e);
        let mut sim = EmitterSim::new(&fx, 9).unwrap();
        let mut f = frame(100, 100);
        f.own = Some(MeshPose { mesh: &mesh, skin: &[], world: Mat4::IDENTITY });
        sim.update(&fx, &f);
        assert_eq!(sim.particles().len(), 40);
        assert!(sim.particles().iter().all(|q| q.position[0] >= 5.0));
    }

    #[test]
    fn a_vertex_is_skinned_by_its_weights_up_to_the_first_zero() {
        let mut mesh = two_triangles();
        mesh.bones[0] = [1, 2, 0, 0];
        mesh.weights[0] = [0.5, 0.5, 0.0, 1.0];
        let skin = [
            Mat4::from_translation(Vec3::new(100.0, 0.0, 0.0)),
            Mat4::from_translation(Vec3::X),
            Mat4::from_translation(Vec3::new(3.0, 0.0, 0.0)),
        ];
        let pose = MeshPose { mesh: &mesh, skin: &skin, world: Mat4::IDENTITY };
        assert_eq!(pose.vertex_at(0).unwrap().0, Vec3::new(2.0, 0.0, 0.0));
        // No weights: not skinned.
        assert_eq!(pose.vertex_at(1).unwrap().0, Vec3::X);
    }

    #[test]
    fn mesh_shapes_spawn_on_the_posed_mesh_in_the_world() {
        let mesh = two_triangles();
        let world = Mat4::from_translation(Vec3::new(0.0, 10.0, 0.0));
        let mut e = fountain(20, 100, 5000);
        e.shape = 8;
        let fx = effect(e);
        let mut sim = EmitterSim::new(&fx, 3).unwrap();
        let mut f = frame(100, 100);
        f.own = Some(MeshPose { mesh: &mesh, skin: &[], world });
        sim.update(&fx, &f);
        assert_eq!(sim.particles().len(), 20);
        // On the triangles' plane, moved by the model's place; the weights are not folded, so not always inside.
        assert!(sim.particles().iter().all(|q| (q.position[1] - 10.0).abs() < 1e-4));

        // Shape 10 takes the parent's mesh when there is one.
        let mut e = fountain(20, 100, 5000);
        e.shape = 11;
        let fx = effect(e);
        let mut sim = EmitterSim::new(&fx, 3).unwrap();
        let mut f = frame(100, 100);
        f.own = Some(MeshPose { mesh: &mesh, skin: &[], world });
        f.parent = Some(MeshPose { mesh: &mesh, skin: &[], world: Mat4::from_translation(Vec3::new(0.0, -4.0, 0.0)) });
        sim.update(&fx, &f);
        assert_eq!(sim.particles().len(), 20);
        let vertices: Vec<Vec3> = mesh.positions.iter().map(|p| *p - Vec3::new(0.0, 4.0, 0.0)).collect();
        assert!(sim.particles().iter().all(|q| vertices.contains(&Vec3::from(q.position))));
    }

    #[test]
    fn a_boxed_mesh_shape_keeps_only_the_points_in_its_box() {
        let mesh = two_triangles();
        let mut e = fountain(40, 100, 5000);
        e.shape = 9;
        e.shape_flags = SHAPE_FLAG_BOX;
        // x in [4, 10), y in [-1, 1), z in [-1, 1): the second triangle's two vertices on the X axis.
        e.shape_params.mesh = [-1.0f32, 1.0, -1.0, 1.0, 4.0, 10.0].map(|v| vec![(0, v)]);
        e.shape_params.mesh.swap(0, 4);
        e.shape_params.mesh.swap(1, 5);
        let fx = effect(e);
        let mut sim = EmitterSim::new(&fx, 5).unwrap();
        let mut f = frame(100, 100);
        f.own = Some(MeshPose { mesh: &mesh, skin: &[], world: Mat4::IDENTITY });
        sim.update(&fx, &f);
        assert!(!sim.particles().is_empty() && sim.particles().len() < 40);
        assert!(sim.particles().iter().all(|q| q.position[2] == 0.0 && q.position[0] >= 5.0));
    }

    #[test]
    fn a_trail_path_runs_to_the_first_missing_point_over_its_whole_length() {
        let x = |v: f32| Some(Vec3::new(v, 0.0, 0.0));
        let path = TrailPath::new(&Trail { points: [x(0.0), x(1.0), x(4.0), None], center: None }).unwrap();
        assert_eq!(path.points.len(), 3);
        assert_eq!(path.lengths, [0.0, 0.25, 1.0]);
        // A gap ends the path, even with later points.
        let path = TrailPath::new(&Trail { points: [x(0.0), None, x(4.0), x(5.0)], center: None }).unwrap();
        assert_eq!(path.points.len(), 1);
        assert!(TrailPath::new(&Trail::default()).is_none());
    }

    #[test]
    fn a_trail_shape_spawns_along_the_live_points() {
        let x = |v: f32| Some(Vec3::new(v, 0.0, 0.0));
        let mut e = fountain(30, 100, 5000);
        e.shape = SHAPE_TRAIL;
        let fx = effect(e);

        // No parent, or a parent with a single point: nothing.
        let mut sim = EmitterSim::new(&fx, 9).unwrap();
        sim.update(&fx, &frame(100, 100));
        let one = Trail { points: [x(0.0), None, None, None], center: None };
        sim.update(&fx, &Frame { trail: Some(&one), ..frame(200, 100) });
        assert!(sim.particles().is_empty());

        let mut sim = EmitterSim::new(&fx, 9).unwrap();
        let built = Trail { points: [x(0.0), x(1.0), x(3.0), None], center: x(1.5) };
        sim.update(&fx, &Frame { trail: Some(&built), ..frame(100, 100) });
        assert_eq!(sim.particles().len(), 30);
        assert!(sim.particles().iter().all(|q| q.position[1] == 0.0 && (0.0..=3.0).contains(&q.position[0])));

        // The same points moved up: the path keeps its lengths and the particles follow the points.
        let up = |v: f32| Some(Vec3::new(v, 2.0, 0.0));
        let moved = Trail { points: [up(0.0), up(1.0), up(3.0), None], center: up(1.5) };
        let mut sim = EmitterSim::new(&fx, 9).unwrap();
        sim.update(&fx, &Frame { trail: Some(&built), ..frame(100, 0) });
        sim.update(&fx, &Frame { trail: Some(&moved), ..frame(200, 100) });
        assert_eq!(sim.trail.as_ref().unwrap().points[2], Vec3::new(3.0, 0.0, 0.0));
        assert!(!sim.particles().is_empty());
        assert!(sim.particles().iter().all(|q| q.position[1] == 2.0));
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

    /// A model of one bone, whose inverse bind is `inverse_bind`, with `effect` on it.
    fn model_with(effect: Effect, inverse_bind: Mat4) -> FxModel {
        let bone = openstar_vfs::m3::Bone {
            id: 7, name_hash: 0, parent: None, flags: 0, render_state: 0, scale: Vec::new(), scale_divisor: Vec::new(),
            translation: Vec::new(), rotation: Vec::new(), bind: inverse_bind.inverse().to_cols_array(),
            inverse_bind: inverse_bind.to_cols_array(), bind_position: [0.0; 3],
        };
        FxModel::bare(openstar_vfs::m3::Model { bones: vec![bone].into(), effects: vec![effect], ..Default::default() })
    }

    /// The draw of `fx`'s one emitter, the model at `world`, after `frames` frames of 10 ms.
    fn drawn(fx: &FxModel, sims: &mut FxSims, from: u32, frames: u32, world: Mat4) -> ParticleDraw {
        for f in from + 1..=from + frames {
            fx.advance(sims, 10.0, &vec![((f * 10) as f32, 1.0)].into(), world, None, None, None);
        }
        let mut draws = fx.draws(sims, &[(((from + frames) * 10) as f32, 1.0)], [0.0; 4]);
        match draws.remove(0) {
            FxDraw::Particles(d) => *d,
            FxDraw::Ribbon(_) => panic!("a ribbon"),
        }
    }

    #[test]
    fn a_bones_inverse_bind_sizes_and_places_its_particles() {
        // As Energy_CosmicAnomaly_Buff_GRN.m3's emitters: a bone without tracks and a tenth in its inverse bind.
        for mode in 0..3 {
            let mut fx = effect(fountain(1, 10, 1000));
            fx.mode = mode;
            let fx = model_with(fx, Mat4::from_translation(Vec3::new(0.0, 1.0, 0.0)) * Mat4::from_scale(Vec3::splat(0.1)));
            let mut sims = fx.sims(1);
            let world = Mat4::from_translation(Vec3::new(5.0, 0.0, 0.0)) * Mat4::from_scale(Vec3::splat(2.0));
            let d = drawn(&fx, &mut sims, 0, 11, world);
            // The quads' size and the speed of 1 are the bone's: 0.1 × 2.
            assert!((d.scale - 0.2).abs() < 1e-5, "mode {mode}: {}", d.scale);
            let oldest = d.particles.iter().map(|q| Vec3::from(q.position)).max_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
            assert!((oldest - Vec3::new(5.0, 2.02, 0.0)).length() < 3e-3, "mode {mode}: {oldest}");
            assert!((d.particles[0].velocity() - Vec3::new(0.0, 0.2, 0.0)).length() < 1e-3);
        }
    }

    #[test]
    fn particles_go_with_the_space_they_live_in() {
        for (mode, follows) in [(0, true), (1, true), (2, false)] {
            let mut fx = effect(fountain(1, 10, 1000));
            fx.mode = mode;
            let fx = model_with(fx, Mat4::from_scale(Vec3::splat(0.5)));
            let mut sims = fx.sims(1);
            drawn(&fx, &mut sims, 0, 3, Mat4::IDENTITY);
            let d = drawn(&fx, &mut sims, 3, 1, Mat4::from_translation(Vec3::new(8.0, 0.0, 0.0)));
            assert_eq!(d.particles.iter().all(|q| q.position[0] > 7.9), follows, "mode {mode}");
        }
    }

    #[test]
    fn the_acceleration_is_along_the_worlds_axes_in_every_space() {
        for mode in 0..3 {
            let mut e = fountain(1, 5000, 5000);
            (e.speed, e.acceleration) = (vec![(0, 0.0)], vec![(0, [0.0, 10.0, 0.0])]);
            let mut fx = effect(e);
            (fx.mode, fx.enabled) = (mode, vec![(0, 0), (10, 1)]);
            // Turned on its side and shrunk.
            let bind = Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2) * Mat4::from_scale(Vec3::splat(0.25));
            let fx = model_with(fx, bind);
            let mut sims = fx.sims(1);
            let d = drawn(&fx, &mut sims, 0, 11, Mat4::IDENTITY);
            assert!((d.particles[0].velocity() - Vec3::Y).length() < 0.02, "{mode}: {}", d.particles[0].velocity());
            assert!((Vec3::from(d.look.acceleration) - Vec3::new(0.0, 10.0, 0.0)).length() < 1e-3);
        }
    }

    #[test]
    fn quads_in_a_plane_lie_by_the_bone_or_the_world() {
        // A bone turned a quarter about Y and shrunk, on a model turned another and grown.
        let quarter = Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2);
        let (bind, world) = (quarter * Mat4::from_scale(Vec3::splat(0.5)), quarter * Mat4::from_scale(Vec3::splat(4.0)));
        for mode in 0..3 {
            let axes = |orientation| {
                let mut e = fountain(1, 10, 1000);
                e.orientation = orientation;
                let mut fx = effect(e);
                fx.mode = mode;
                let fx = model_with(fx, bind);
                drawn(&fx, &mut fx.sims(1), 0, 3, world).axes
            };
            // Half a turn and twice the size, whichever space the particles live in.
            let by_bone = Mat3::from_diagonal(Vec3::new(-2.0, 2.0, -2.0));
            assert!(axes(4).abs_diff_eq(by_bone, 1e-4), "mode {mode}: {}", axes(4));
            assert_eq!(axes(3), Mat3::IDENTITY, "mode {mode}");
        }
    }

    #[test]
    fn a_bone_without_size_draws_nothing_wrong() {
        let mut fx = effect(fountain(1, 10, 1000));
        fx.mode = 0;
        let space = Space::of(&fx, Mat4::from_scale(Vec3::ZERO), Mat4::IDENTITY);
        assert_eq!(space.from_world, Mat4::ZERO);
        let fx = model_with(fx, Mat4::IDENTITY);
        let d = drawn(&fx, &mut fx.sims(1), 0, 3, Mat4::from_scale(Vec3::ZERO));
        assert!(d.scale == 0.0 && d.particles.iter().all(|q| Vec3::from(q.position).is_finite()));
    }

    #[test]
    fn a_models_point_has_its_inverse_bind_and_a_held_bone_does_not() {
        let mut fx = model_with(effect(fountain(1, 10, 1000)), Mat4::from_translation(Vec3::new(0.0, 0.0, 2.0)));
        fx.model.attachments = vec![openstar_vfs::m3::Attachment { id: 44, bone: 0 }];
        let bones = fx.bones(&vec![(0.0, 1.0)].into());
        assert_eq!(fx.point(&bones, 44).unwrap().w_axis.truncate(), Vec3::new(0.0, 0.0, 2.0));
        assert!(fx.point(&bones, 45).is_none());
        // A beam's end is where it is held (`0x140301cd7` writes the skinning matrix itself).
        let mut sims = fx.sims(1);
        let at = Mat4::from_translation(Vec3::new(3.0, 4.0, 5.0));
        for _ in 0..2 {
            fx.advance_held(&mut sims, 10.0, &vec![(10.0, 1.0)].into(), Mat4::IDENTITY, &[(7, at)], None);
        }
        let FxDraw::Particles(d) = fx.draws(&sims, &[(10.0, 1.0)], [0.0; 4]).remove(0) else { panic!() };
        assert!((Vec3::from(d.particles[0].position) - Vec3::new(3.0, 4.0, 5.0)).length() < 0.05);
    }

    /// An environment emitter: `burst` particles every 10 ms, living 30 s, still but for the drift, which holds
    /// `respawn[0..2]` ms and turns `respawn[2..4]` ms.
    fn environment(burst: u16, respawn: [u32; 4]) -> Effect {
        let mut e = fountain(burst, 10, 30_000);
        e.kind = KIND_ENVIRONMENT;
        e.respawn = respawn;
        e.speed_curve = Curve { points: 1, ..Curve::default() };
        e.speed_curve.positions[0] = vec![(0, 0.0)];
        e.speed_curve.values[0] = vec![(0, 0.0)];
        effect(e)
    }

    #[test]
    fn the_particle_scale_slows_the_spawning_and_keeps_the_bursts_and_the_cap() {
        // The live particles after each of ten frames of 100 ms, of an emitter that spawns 20 every 100 ms.
        let run = |amount: f32, max: u32| {
            let mut e = fountain(20, 100, 30_000);
            e.max_particles = vec![(0, max)];
            let fx = effect(e);
            let mut sim = EmitterSim::new(&fx, 3).unwrap();
            sim.amount = amount;
            (1..=10).map(|i| {
                sim.update(&fx, &frame(i * 100, 100));
                sim.particles().len()
            }).collect::<Vec<_>>()
        };
        let whole = run(1.0, 1000);
        assert_eq!(whole, (1..=10).map(|i| 20 * i).collect::<Vec<_>>());
        // At a quarter a burst is due every fourth frame, and is of 20 all the same.
        assert_eq!(run(0.25, 1000), [0, 0, 0, 20, 20, 20, 20, 40, 40, 40]);
        // The cap on the live particles is not scaled.
        assert_eq!(run(0.25, 30).last(), Some(&30));
    }

    fn at_place(place: Vec3, time_ms: u32, dt_ms: u32) -> Frame<'static> {
        Frame { space: Space::at(Mat4::from_translation(place)), ..frame(time_ms, dt_ms) }
    }

    #[test]
    fn environment_particles_fill_the_box_around_the_emitter() {
        let fx = environment(200, [1000; 4]);
        let mut sim = EmitterSim::new(&fx, 5).unwrap();
        let place = Vec3::new(4000.0, -600.0, 100.0);
        sim.update(&fx, &at_place(place, 10, 10));
        assert_eq!(sim.particles().len(), 200);
        let from = |q: &Particle| Vec3::from(q.position) - place;
        let placed = sim.placed();
        assert!(placed.iter().all(|q| from(q).abs().max_element() <= ENVIRONMENT_REACH + 1e-2));
        // On all three axes, on both sides.
        for axis in 0..3 {
            assert!(placed.iter().any(|q| from(q)[axis] > 8.0) && placed.iter().any(|q| from(q)[axis] < -8.0));
        }
        let (lo, hi) = sim.bounds().unwrap();
        assert!((lo - place).max_element() < -8.0 && (hi - place).min_element() > 8.0);
        assert_eq!(sim.look(&fx, at(&[(10.0, 1.0)])).unwrap().near_fade, NEAR_FADE_ENVIRONMENT);
    }

    #[test]
    fn environment_particles_stay_in_the_world_and_wrap_as_the_emitter_moves() {
        let mut fx = environment(100, [1000; 4]);
        let mut sim = EmitterSim::new(&fx, 5).unwrap();
        sim.update(&fx, &at_place(Vec3::ZERO, 10, 10));
        // No more of them, and no drift.
        fx.enabled = vec![(0, 0)];
        fx.emitter.as_mut().unwrap().speed = vec![(0, 0.0)];
        let before = sim.placed();
        let place = Vec3::new(3.0, 0.0, 0.0);
        sim.update(&fx, &at_place(place, 20, 10));
        let after = sim.placed();
        assert_eq!(before.len(), after.len());
        let mut wrapped = 0;
        for (b, a) in before.iter().zip(&after) {
            let d = Vec3::from(a.position) - Vec3::from(b.position);
            // Still where it was, or come in at the far side once left behind.
            assert!(d.length() < 1e-3 || (d - Vec3::new(20.0, 0.0, 0.0)).length() < 1e-3, "{d}");
            wrapped += u32::from(d.length() > 1.0);
            assert!((a.position[0] - place.x).abs() <= ENVIRONMENT_REACH + 1e-3);
        }
        assert!((1..60).contains(&wrapped), "{wrapped}");
        assert_eq!((wrap(9.0), wrap(11.0), wrap(-11.0), wrap(131.0)), (9.0, -9.0, 9.0, -9.0));
    }

    #[test]
    fn the_drift_carries_every_environment_particle_alike_and_turns() {
        // The direction swings with the time, so each new drift is another velocity.
        let mut fx = environment(3, [100, 100, 200, 200]);
        let direction = vec![(0, [0.0, -1.0, 0.0]), (150, [0.0, -1.0, 0.0]), (151, [1.0, 0.0, 0.0])];
        fx.emitter.as_mut().unwrap().direction = direction;
        let mut sim = EmitterSim::new(&fx, 5).unwrap();
        sim.update(&fx, &frame(10, 10));
        // With particles there, the first drift: a birth velocity at once.
        sim.update(&fx, &frame(20, 10));
        assert!((sim.drift.now() - Vec3::NEG_Y).length() < 1e-3);
        fx.enabled = vec![(0, 0)];
        let before: Vec<Vec3> = sim.placed().iter().map(|q| Vec3::from(q.position)).collect();
        sim.update(&fx, &frame(30, 10));
        for (b, q) in before.iter().zip(sim.placed()) {
            let d = Vec3::from(q.position) - *b;
            assert!((d - Vec3::new(0.0, -0.01, 0.0)).length() < 1e-4 || d.y > 19.0, "{d}");
        }
        // It turned for 200 ms, holds for 100, then turns into the new direction over 200.
        for t in 4..=32 {
            sim.update(&fx, &frame(t * 10, 10));
        }
        assert!((sim.drift.now() - Vec3::NEG_Y).length() < 1e-3);
        for t in 33..=42 {
            sim.update(&fx, &frame(t * 10, 10));
        }
        let halfway = sim.drift.now();
        assert!(halfway.x > 0.2 && halfway.y < -0.2, "{halfway}");
        for t in 43..=54 {
            sim.update(&fx, &frame(t * 10, 10));
        }
        assert!((sim.drift.now() - Vec3::X).length() < 1e-3, "{}", sim.drift.now());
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

    #[test]
    fn a_stages_model_glows_by_its_sequence() {
        use openstar_vfs::m3::{Material, MaterialLayer, Model, RenderState, Submesh};
        // A plane that adds, dark in one sequence and glowing in the next.
        let track = vec![(0, 0.0), (1000, 0.0), (2000, 1.0), (3000, 1.0)];
        let mut layer = MaterialLayer { glow_colour_track: vec![(0, [0.0, 0.2, 0.4])], ..Default::default() };
        (layer.channel_values[GLOW], layer.channel_tracks[GLOW]) = (Some(0.0), track);
        let submesh = Submesh {
            start_index: 0, index_count: 3, start_vertex: 0, vertex_count: 3, material: Some(0), group_id: -1,
            anatomy_id: 0, geoset_id: 0xFFFF, flags: 0, queries: 0, uv_animations: [0xFFFF; 4], field_18: 0,
            layer_uv_sets: [3; 4], skin: None, over_part: false, part_rank: 0,
        };
        let mut model = Model {
            submeshes: vec![submesh],
            materials: vec![Material { layers: vec![layer], blend: 3, ..Default::default() }],
            render_states: vec![RenderState { parent: 0xFFFF, ..Default::default() }],
            ..Default::default()
        };
        // Only its glow changes, which a unit's states do not follow.
        assert!(MeshStates::of_unit(&model).is_none());
        free_glow(&mut model);
        assert_eq!(model.materials[0].layers[0].channel_values[GLOW], Some(1.0));
        let states = MeshStates::of_stage(&model).unwrap();
        let glow = |ms: f32| states.at_layers(&[(ms, 1.0)])[0].unwrap().glow.unwrap()[0];
        assert_eq!((glow(500.0), glow(1500.0), glow(2500.0)), ([0.0, 0.2, 0.4, 0.0], [0.0, 0.2, 0.4, 0.5], [0.0, 0.2, 0.4, 1.0]));
    }
}
