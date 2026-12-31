//! M3 particle effects: the effect records of header slot `0x2F8` and the particle emitter and ribbon blocks they
//! point to.
//!
//! Layout and meanings: `spec/rules/particles.md` §2..§6 and §11.1. The fix-ups this mirrors are `FUN_14030c6a0` (the
//! effect record), `FUN_14030bcc0` (the emitter block), `FUN_14030ba20` (the spawn shape's parameter sub-blocks) and
//! `FUN_14030c3d0` (the ribbon block). Only the layout is read here; how the client spawns, moves and draws the
//! particles is the spec's §7..§9, and the ribbons its §11.
//!
//! Every value that animates on the model's timeline is a [`Track`]: `(time in ms, value)` keys, a single key being a
//! constant. A track whose pointers do not resolve reads as empty, as everywhere else in the M3 reader.

use super::{
    align_up_16, f32_at, half_to_f32, i64_at, read_half3_track, read_half_track, read_track_header, read_vec3_track,
    resolve_array, u16_at, u16_le, u32_at, M3Error, Result, HEADER_SIZE,
};

/// Keys of an animated value: `(time in ms on the model's animation timeline, value)`.
pub type Track<T> = Vec<(u32, T)>;

/// Header slot of the effect table.
pub(super) const SLOT_EFFECTS: usize = 0x2F8;
const EFFECT_RECORD_SIZE: usize = 0xA0;
/// Header slot of the force fields, and a record's size.
const SLOT_FORCE_FIELDS: usize = 0x308;
const FORCE_FIELD_SIZE: usize = 0x50;
/// The particle emitter block's size; its own data is measured from its end.
const EMITTER_SIZE: usize = 0xED0;
/// The ribbon block's size (`FUN_14030c3d0`).
const RIBBON_SIZE: usize = 0x4B0;
/// A track descriptor's size: `u32` count, padding, `i64` key times, `i64` values.
const TRACK_SIZE: usize = 0x18;
/// Points in a life curve (§5.2).
const CURVE_POINTS: usize = 5;

/// The `u16` that marks a texture slot unused.
pub const NO_TEXTURE: u16 = 0xFFFF;

/// One effect record (§3): a particle emitter or a ribbon on a bone.
#[derive(Debug, Clone, PartialEq)]
pub struct Effect {
    /// The bone the effect follows (`+0x00`); the particles spawn in its frame.
    pub bone: u16,
    /// `+0x02`, `[unproven]`; `0xFFFF` in the samples.
    pub field_02: u16,
    /// `+0x04`: 0 = particle emitter, 1 = ribbon.
    pub kind: u32,
    /// `+0x08`, `[unproven]` mode: 2 turns on the wind and the ground snap and makes the follow term relative.
    pub mode: u32,
    /// `+0x14`: the particles are fogged.
    pub fogged: bool,
    /// `+0x18`: 0 = unlit, 1 = lit per vertex by the scene's ambient and sun, 2 `[unproven]`.
    pub lighting: u16,
    /// `+0x1C`: 0 = alpha blend (depth-sorted), 1 = multiply, 2 = additive, 3 = 2x multiply.
    pub blend: u32,
    /// `+0x20`: the depth state, `[unproven]` meaning.
    pub depth_state: u32,
    /// `+0x24`, passed to the device, `[unproven]`.
    pub field_24: u32,
    /// `+0x28`: with mode 2, the origin snaps to the ground under it. **PROVISIONAL**.
    pub ground_snap: u32,
    /// `+0x30`: how much the world's wind pushes the particles.
    pub wind: f32,
    /// `+0x38`: the effect's intensity, half floats, which multiplies the particles' colour (the particle object's
    /// `+0x60`, `FUN_140313c20`).
    pub intensity: Track<u16>,
    /// `+0x50`: spawning runs while this is non-zero.
    pub enabled: Track<u8>,
    /// `+0x68`: bit *i* makes the particles feel force field *i*.
    pub force_mask: u16,
    /// `+0x6C`: the particles inherit the model's motion.
    pub inherit_motion: bool,
    /// `+0x70`: the inherited motion's rate.
    pub inherit_rate: f32,
    /// `+0x74` / `+0x78`: the share of the motion kept at birth and at death.
    pub inherit_share: [f32; 2],
    /// `+0x7C`: the particles follow the emitter.
    pub follow_emitter: bool,
    /// `+0x80` / `+0x84`: the share followed at birth and at death.
    pub follow_share: [f32; 2],
    /// `+0x88`: the soft-particle fade distance.
    pub soft_distance: f32,
    /// The particle emitter block (`+0x90`), if the record has one.
    pub emitter: Option<Emitter>,
    /// The ribbon block (`+0x98`), if the record has one.
    pub ribbon: Option<Ribbon>,
}

/// A curve over a particle's life (§5.2): up to five points, each a value and a position (`0` = birth, `1` = death),
/// and each of those a track on the emitter's timeline.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Curve<T> {
    /// How many of the five points are used.
    pub points: u16,
    pub values: [Track<T>; CURVE_POINTS],
    /// The points' positions in the particle's life, `byte / 255`.
    pub positions: [Track<f32>; CURVE_POINTS],
}

/// The spawn shape's parameters (§6, `FUN_14030ba20`). Each shape reads its own; the others are empty. Every parameter
/// is an `f16` track.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShapeParams {
    /// `+0x28`, shape 1: the line's length.
    pub line: Track<f32>,
    /// `+0x30`: 12-byte elements, `[unproven]` use and type.
    pub elements_30: Vec<[u8; 12]>,
    /// `+0x38`, shape 3: the rectangle's two sides.
    pub rectangle: [Track<f32>; 2],
    /// `+0x40`, shape 4: the box's three sides.
    pub cuboid: [Track<f32>; 3],
    /// `+0x48`, shape 5: the disc's radius min / max and angle min / max.
    pub disc: [Track<f32>; 4],
    /// `+0x50`, shape 6: the sphere's radius min / max.
    pub sphere: [Track<f32>; 2],
    /// `+0x58`: 12-byte elements and two tracks, `[unproven]` use.
    pub elements_58: Vec<[u8; 12]>,
    pub tracks_58: [Track<f32>; 2],
    /// `+0x60`, the mesh shapes (8..11): six tracks, `[unproven]` meanings.
    pub mesh: [Track<f32>; 6],
}

/// A particle emitter block (§5, `0xED0` bytes).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Emitter {
    /// `+0x00`: 0 = CPU emitter, 1 = a second implementation `[unproven]`, 2 = environment particles.
    pub kind: u8,
    /// `+0x01`: the quads' orientation (§9.2): 0 = facing the camera, 1 = flat, 2 = upright, 3 / 4 = in the XY plane of
    /// the world's axes / the bone's.
    pub orientation: u8,
    /// `+0x08`: the spawn shape (§6).
    pub shape: u16,
    /// `+0x0A`: 1 = spread a burst evenly, 2 = mesh spawning tests a bounding box, 4 = limit to `geoset_keys`.
    pub shape_flags: u16,
    /// `+0x0C..+0x18`: the geosets mesh spawning is limited to (flag 4).
    pub geoset_keys: [u32; 4],
    pub shape_params: ShapeParams,

    /// `+0x68` / `+0x80`: particles per spawn, min / max.
    pub burst: [Track<u16>; 2],
    /// `+0x98` / `+0xB0`: the spawn interval in ms, min / max.
    pub interval: [Track<u32>; 2],
    /// `+0xC8` / `+0xE0`: not read by the CPU emitter.
    pub tracks_c8: [Track<u16>; 2],
    /// `+0xF8` / `+0x110`: the lifetime in ms, min / max.
    pub lifetime: [Track<u32>; 2],
    /// `+0x128`: the emit direction, in the bone's frame.
    pub direction: Track<[f32; 3]>,
    /// `+0x140`: extra velocity, in world space.
    pub extra_velocity: Track<[f32; 3]>,
    /// `+0x158` / `+0x170`: the spawn velocity's scale, min / max.
    pub speed_scale: [Track<f32>; 2],
    /// `+0x188`: acceleration (gravity), in the bone's frame.
    pub acceleration: Track<[f32; 3]>,
    /// `+0x1A0` / `+0x1B8`: the cone angle around the emit direction, radians, min / max.
    pub cone: [Track<f32>; 2],
    /// `+0x1D0`: the speed along the emit direction.
    pub speed: Track<f32>,
    /// `+0x1E8` / `+0x200`: the cone angle around the radial direction, min / max.
    pub radial_cone: [Track<f32>; 2],
    /// `+0x218`: the speed outward from the shape's centre.
    pub radial_speed: Track<f32>,
    /// `+0x230` / `+0x248`: the particle size, min / max.
    pub size: [Track<f32>; 2],
    /// `+0x260`: the most particles alive at once (the client caps it at 1024).
    pub max_particles: Track<u32>,
    /// `+0x278`: the target point, in the emitter's frame.
    pub target: Track<[f32; 3]>,
    /// `+0x960`, half floats: how long a velocity-aligned quad is, as a multiple of its size (`0x1403140ec`, the
    /// draw's `cb0[39].y`).
    pub quad_length: Track<u16>,

    /// `+0x294`: two colour curves; each particle draws a mix of the two. Packed, each byte `/ 255`.
    pub colour: [Curve<u32>; 2],
    /// `+0x400`: opacity, `byte / 255`.
    pub opacity: Curve<f32>,
    /// `+0x4F8`: the size multiplier.
    pub size_curve: Curve<f32>,
    /// `+0x5F0`: the speed multiplier.
    pub speed_curve: Curve<f32>,
    /// `+0x6E8`: the quad's pivot in UV (used with flag `0x8`).
    pub pivot: Curve<[f32; 2]>,
    /// `+0x86C`: the stretch of velocity-aligned quads.
    pub stretch: Curve<f32>,
    /// `+0x99C`, `+0xA90`, `+0xB88`, `+0xC80`: `[unproven]`; read with `curve_mode == 2`.
    pub extra_curves: [Curve<f32>; 4],
    /// `+0xD78`: sent to the vertex shader beside the pivot, `[unproven]` use; read with `curve_mode == 2`.
    pub curve_d78: Curve<f32>,

    /// Pixel shader constants of a lit emitter with a normal map (§9.3): `+0x290` how far its normal turns to the
    /// spherical one (flag `0x4`), `+0x7E0` the specular power, `+0x7F0..+0x7F8` the specular colour and `+0x800`
    /// the share of its colour the light leaves alone.
    pub shader_constants: [f32; 6],
    /// `+0x804`: 0 = spin about the view axis only; 1, 2 = rotate about all three axes.
    pub rotation_mode: u16,
    /// `+0x808..+0x84C`: (min, max) of angle, speed and acceleration for the Z, X and Y axes, in that order.
    pub rotation: [[f32; 2]; 9],
    /// `+0x850`: bits 1, 2, 4 kill particles past the X, Y, Z axes.
    pub kill_axes: u32,
    /// `+0x854`: the kill axes' tolerance.
    pub kill_tolerance: f32,
    /// `+0x858`: 1 = the size pulses, 2 = the opacity pulses.
    pub pulse: u8,
    /// `+0x85C` / `+0x860`: the pulse's period in ms, min / max.
    pub pulse_period: [u32; 2],
    /// `+0x864` / `+0x868`: the pulse's range.
    pub pulse_range: [f32; 2],
    /// `+0x978`: texture t0, an index into the model's textures (out of range = none).
    pub texture: u16,
    /// `+0x97C`, `[unproven]` (sample `pi/2`).
    pub field_97c: f32,
    /// `+0x980` / `+0x982`: flip U / V: 1 = at random per particle, another non-zero value = always.
    pub flip: [u16; 2],
    /// `+0x984`: 0 = none, 1 = blend t0 to t1 over life through the dissolve map t2, 2 = dissolve the alpha by t2, 3
    /// and 4 = the same two with no map.
    pub texture_blend: u16,
    /// `+0x988` / `+0x98C`: the blend's life range.
    pub blend_range: [f32; 2],
    /// `+0x990`: the blend's sharpness.
    pub blend_sharpness: f32,
    /// `+0x994`, `+0x996`, `+0x99A`: textures t1, t2 and t4 ([`NO_TEXTURE`] = none).
    pub textures: [u16; 3],
    /// `+0x998`, part of both shader keys: 1 = t4 is a normal map, which a lit emitter is lit by; 2 = the curves from
    /// `+0x99C` and `+0xD78` are read.
    pub curve_mode: u16,
    /// `+0xE70` / `+0xE74`: the texture sheet's first frame, min / max.
    pub sheet_first_frame: [u32; 2],
    /// `+0xE78`: ms per frame.
    pub sheet_frame_ms: u32,
    /// `+0xE7C` / `+0xE80`: a frame's size in UV (`1 x 1` = no sheet).
    pub sheet_frame_size: [f32; 2],
    /// `+0xE84`: log2 of the sheet's columns.
    pub sheet_columns_log2: u32,
    /// `+0xE8C`: the sheet's frame count.
    pub sheet_frames: u32,
    /// `+0xEA4..+0xEB0`: kind 2's re-spawn interval ranges.
    pub respawn: [u32; 4],
    /// `+0xEB8` / `+0xEC0`: `u16` values, `[unproven]`.
    pub list_eb8: Vec<u16>,
    /// `+0xEC8`: flags (§5).
    pub flags: u32,
}

impl Emitter {
    /// `+0xEC8` flag: the pivot curve is used.
    pub const FLAG_PIVOT: u32 = 0x8;
    /// `+0xEC8` flag: lit particles take a normal that points away from the target point.
    pub const FLAG_SPHERICAL_NORMAL: u32 = 0x4;
    /// `+0xEC8` flag: velocity-aligned quads.
    pub const FLAG_VELOCITY_ALIGNED: u32 = 0x80;
    /// `+0xEC8` flag: a velocity-aligned quad is as many times longer as the particle is fast.
    pub const FLAG_LENGTH_BY_SPEED: u32 = 0x100;
    /// `+0xEC8` flag: a velocity-aligned quad reaches no further than the target point.
    pub const FLAG_LENGTH_TO_TARGET: u32 = 0x200;
    /// `+0xEC8` flag: a velocity-aligned quad is no longer than the way the particle has come.
    pub const FLAG_LENGTH_TRAVELLED: u32 = 0x400;
    /// `+0xEC8` flag: the texture sheet animates.
    pub const FLAG_SHEET_ANIMATES: u32 = 0x800;
    /// `+0xEC8` flag: the texture sheet loops.
    pub const FLAG_SHEET_LOOPS: u32 = 0x1000;

    /// How its quads lie along their particles' velocities, 0 for not at all (`FUN_140315e40`, part of the vertex
    /// shader's key): 1 plainly, 2 no longer than the way come, 3 no further than the target point, 4 both.
    pub fn velocity_kind(&self) -> u8 {
        let has = |flag| self.flags & flag != 0;
        match (has(Self::FLAG_LENGTH_TRAVELLED), has(Self::FLAG_LENGTH_TO_TARGET)) {
            _ if !has(Self::FLAG_VELOCITY_ALIGNED) => 0,
            (true, true) => 4,
            (true, false) => 2,
            (false, true) => 3,
            (false, false) => 1,
        }
    }
}

/// A ribbon block (§11.1, `0x4B0` bytes): a trail of cross-sections.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ribbon {
    /// `+0x00`: 0 = sections are born over time, 1 = a fixed chain of sections between two bones.
    pub mode: u8,
    /// `+0x02`: mode 0: ms between sections; mode 1: the section count (the client makes it odd).
    pub interval: u16,
    /// `+0x04`: the cross-section: 0 = a strip facing the camera, 1 = the point list, 2 = the point list as two strips,
    /// 3 = a spline through the point list, 4 = the parent's `WEAPONTRAIL` attachment points.
    pub cross_section: u8,
    /// `+0x08` / `+0x10`: the point list, in the bone's frame.
    pub points: Vec<[f32; 3]>,
    /// `+0x18`: the cross-section's centre, in the bone's frame; the width scales the points about it.
    pub centre: [f32; 3],
    /// `+0x24`: cross-section 3's points.
    pub spline_points: u16,
    /// `+0x26`: a section's life, ms.
    pub life: u16,
    /// `+0x28`: flags (§11.1).
    pub flags: u32,
    /// `+0x30`: the sections' acceleration.
    pub acceleration: Track<[f32; 3]>,
    /// `+0x48`: two colour curves over a section's life, the second used with [`Ribbon::FLAG_TWO_COLOURS`]. Packed.
    pub colour: [Curve<u32>; 2],
    /// `+0x1B8`: opacity, `byte / 255`.
    pub opacity: Curve<f32>,
    /// `+0x2B0`: width (cross-section 0: metres; otherwise a scale about the centre).
    pub width: Curve<f32>,
    /// `+0x3A8`: the speed (m/s) at which the ageing of [`Ribbon::FLAG_SPEED_AGES`] takes `speed_ageing` in full.
    pub reference_speed: f32,
    /// `+0x3AC` / `+0x3B0`: the extra ageing at that speed, at birth and at death.
    pub speed_ageing: [f32; 2],
    /// `+0x3B4`: texture U per metre along the ribbon.
    pub u_per_metre: f32,
    /// `+0x3B8`: how many times the texture repeats across the ribbon (not cross-section 0).
    pub v_repeat: f32,
    /// `+0x3BC` / `+0x3C0`: the texture's scroll, U and V per second.
    pub scroll: [f32; 2],
    /// `+0x3C4`: texture t0, an index into the model's textures (out of range = none).
    pub texture: u16,
    /// `+0x3C8`: the texture's rotation, radians.
    pub texture_angle: f32,
    /// `+0x3CC`: the texture blend: 0 = none, 1 / 3 = t0 to t1, 2 / 4 = to nothing; 1 and 2 through the map t2.
    pub texture_blend: u16,
    /// `+0x3D0` / `+0x3D4`: the blend's range of the remaining life (1 = birth, 0 = death).
    pub blend_range: [f32; 2],
    /// `+0x3D8`: the blend's sharpness.
    pub blend_sharpness: f32,
    /// `+0x3DC`, `+0x3DE`: textures t1 and t2.
    pub textures: [u16; 2],
    /// `+0x3E0` / `+0x3E4`: the texture sheet's first frame, min / max.
    pub sheet_first_frame: [u32; 2],
    /// `+0x3E8`: ms per frame.
    pub sheet_frame_ms: u32,
    /// `+0x3EC` / `+0x3F0`: a frame's size in UV.
    pub sheet_frame_size: [f32; 2],
    /// `+0x3F4`: log2 of the sheet's columns.
    pub sheet_columns_log2: u32,
    /// `+0x3FC`: the sheet's frame count.
    pub sheet_frames: u32,
    /// `+0x400`: the specular power (surface 1 with lighting 2).
    pub specular_power: f32,
    /// `+0x404`: what the map t4 does: 0 = nothing, 1 = a normal map (lit ribbons), 2 = distorts the texture.
    pub surface: u16,
    /// `+0x406`: texture t4.
    pub surface_texture: u16,
    /// `+0x408`, `+0x40C`: the distortion map's scroll per second; `+0x410`: its turn, radians per second.
    pub surface_motion: [f32; 3],
    /// `+0x418`: the distortion's strength.
    pub distortion: Track<f32>,
    /// `+0x430`: the wave: 0 = none, 1 = shifts the texture across, 2 = shifts the ribbon sideways.
    pub wave: u8,
    /// `+0x438`: the wave's amplitude.
    pub wave_amplitude: Track<f32>,
    /// `+0x450`: the wave's phase along the ribbon, radians.
    pub wave_length: Track<f32>,
    /// `+0x468`: the wave's phase per ms.
    pub wave_speed: Track<f32>,
    /// `+0x480`: the distance from an end over which the wave fades.
    pub wave_fade: Track<f32>,
    /// `+0x498`: mode 1: how far the chain bends, a share of the distance between its bones.
    pub chain_bend: f32,
    /// `+0x49C` / `+0x49E`: mode 1's bones, the newest end's and the oldest end's.
    pub chain_bones: [u16; 2],
    /// `+0x4A0` / `+0x4A2`: mode 1: the ends' tangents: 1 = along the bone's Z axis, otherwise toward the other end.
    pub chain_tangents: [u16; 2],
}

impl Ribbon {
    /// `+0x28` flag: the texture is stretched over the ribbon's whole length.
    pub const FLAG_STRETCH: u32 = 0x1;
    /// `+0x28` flag: the strip narrows as it is seen end on (cross-section 0).
    pub const FLAG_NARROWS: u32 = 0x2;
    /// `+0x28` flag: the distortion map is stretched over the ribbon's length.
    pub const FLAG_STRETCH_DISTORTION: u32 = 0x4;
    /// `+0x28` flag: extra sections round a turn off.
    pub const FLAG_SMOOTH: u32 = 0x8;
    /// `+0x28` flag: a frame's time counts as at most 100 ms.
    pub const FLAG_CLAMP_TIME: u32 = 0x10;
    /// `+0x28` flag: the second colour curve is used, across the ribbon.
    pub const FLAG_TWO_COLOURS: u32 = 0x20;
    /// `+0x28` flag: sections age faster with the model's speed.
    pub const FLAG_SPEED_AGES: u32 = 0x40;
    /// `+0x28` flags: flip the texture's U, V.
    pub const FLAG_FLIP: [u32; 2] = [0x80, 0x100];
    /// `+0x28` flag: the texture sheet animates.
    pub const FLAG_SHEET_ANIMATES: u32 = 0x200;
    /// `+0x28` flag: the texture sheet loops.
    pub const FLAG_SHEET_LOOPS: u32 = 0x400;
    /// `+0x28` flag: the wave is a random mix of three sines.
    pub const FLAG_WAVE_RANDOM: u32 = 0x800;
    /// `+0x28` flag: the wave's phase runs over the ribbon once; without it, it is per metre.
    pub const FLAG_WAVE_ONCE: u32 = 0x1000;
    /// `+0x28` flags: the wave fades out toward the newest, the oldest end.
    pub const FLAG_WAVE_FADES: [u32; 2] = [0x2000, 0x4000];
    /// `+0x28` flag: mode 1, cross-section 0: the strip closes to a point at both ends.
    pub const FLAG_POINTED: u32 = 0x8000;
}

/// A force field (§7.2): it pushes the particles and ribbon sections of the effects whose
/// [`force_mask`](Effect::force_mask) has its bit.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ForceField {
    /// `+0x00`: the bone it follows.
    pub bone: u16,
    /// `+0x02`: 0 = toward the bone's origin, 1 = toward the plane through it across its Y axis.
    pub kind: u16,
    /// `+0x08`: the acceleration inside the inner radius, half floats; negative pushes away.
    pub strength: Track<f32>,
    /// `+0x20`, `+0x38`: the distances within which it acts in full and past which it does not, half floats.
    pub radii: [Track<f32>; 2],
}

/// Read the force fields (header slot `0x308`).
pub(super) fn read_force_fields(b: &[u8]) -> Result<Vec<ForceField>> {
    if u32_at(b, SLOT_FORCE_FIELDS)? == 0 {
        return Ok(Vec::new());
    }
    let (count, data) = resolve_array(b, SLOT_FORCE_FIELDS, HEADER_SIZE, FORCE_FIELD_SIZE)?;
    let nested = data + align_up_16(count * FORCE_FIELD_SIZE);
    (0..count)
        .map(|i| {
            let r = data + i * FORCE_FIELD_SIZE;
            let half = |at: usize| read_half_track(b, nested, r + at);
            Ok(ForceField {
                bone: u16_at(b, r)?,
                kind: u16_at(b, r + 0x02)?,
                strength: half(0x08)?,
                radii: [half(0x20)?, half(0x38)?],
            })
        })
        .collect()
}

/// Read the effect table (header slot `0x2F8`).
pub(super) fn read_effects(bytes: &[u8]) -> Result<Vec<Effect>> {
    if u32_at(bytes, SLOT_EFFECTS)? == 0 {
        return Ok(Vec::new());
    }
    let (count, data) = resolve_array(bytes, SLOT_EFFECTS, HEADER_SIZE, EFFECT_RECORD_SIZE)?;
    let nested = data + align_up_16(count * EFFECT_RECORD_SIZE);
    (0..count).map(|i| read_effect(bytes, data + i * EFFECT_RECORD_SIZE, nested)).collect()
}

fn read_effect(b: &[u8], r: usize, nested: usize) -> Result<Effect> {
    let emitter = match block(b, nested, r + 0x90, EMITTER_SIZE)? {
        Some(at) => Some(read_emitter(b, at)?),
        None => None,
    };
    let ribbon = match block(b, nested, r + 0x98, RIBBON_SIZE)? {
        Some(at) => Some(read_ribbon(b, at)?),
        None => None,
    };
    Ok(Effect {
        bone: u16_at(b, r)?,
        field_02: u16_at(b, r + 0x02)?,
        kind: u32_at(b, r + 0x04)?,
        mode: u32_at(b, r + 0x08)?,
        fogged: u32_at(b, r + 0x14)? != 0,
        lighting: u16_at(b, r + 0x18)?,
        blend: u32_at(b, r + 0x1C)?,
        depth_state: u32_at(b, r + 0x20)?,
        field_24: u32_at(b, r + 0x24)?,
        ground_snap: u32_at(b, r + 0x28)?,
        wind: f32_at(b, r + 0x30)?,
        intensity: u16_track(b, nested, r + 0x38)?,
        enabled: track(b, nested, r + 0x50, 1, |v| v[0])?,
        force_mask: u16_at(b, r + 0x68)?,
        inherit_motion: u32_at(b, r + 0x6C)? != 0,
        inherit_rate: f32_at(b, r + 0x70)?,
        inherit_share: [f32_at(b, r + 0x74)?, f32_at(b, r + 0x78)?],
        follow_emitter: u32_at(b, r + 0x7C)? != 0,
        follow_share: [f32_at(b, r + 0x80)?, f32_at(b, r + 0x84)?],
        soft_distance: f32_at(b, r + 0x88)?,
        emitter,
        ribbon,
    })
}

fn read_emitter(b: &[u8], e: usize) -> Result<Emitter> {
    // The block's tracks and sub-blocks are measured from its end.
    let n = e + EMITTER_SIZE;
    let half = |at: usize| read_half_track(b, n, e + at);
    let half2 = |at: usize| -> Result<[Track<f32>; 2]> { Ok([half(at)?, half(at + TRACK_SIZE)?]) };
    let u16x2 = |at: usize| -> Result<[Track<u16>; 2]> {
        Ok([u16_track(b, n, e + at)?, u16_track(b, n, e + at + TRACK_SIZE)?])
    };
    let u32x2 = |at: usize| -> Result<[Track<u32>; 2]> {
        Ok([u32_track(b, n, e + at)?, u32_track(b, n, e + at + TRACK_SIZE)?])
    };
    let f32s = |at: usize, count: usize| -> Result<Vec<f32>> { (0..count).map(|i| f32_at(b, e + at + i * 4)).collect() };
    let u32s = |at: usize, count: usize| -> Result<Vec<u32>> { (0..count).map(|i| u32_at(b, e + at + i * 4)).collect() };

    let half_curve =
        |count: usize, values: usize| curve(b, n, e + count, e + values, |v: &[u8; 2]| half_to_f32(u16_le(v, 0)));
    let colour_count = u16_at(b, e + 0x294)?;
    let colour_positions = byte_tracks(b, n, e + 0x298 + 2 * CURVE_POINTS * TRACK_SIZE)?;
    let colour_values = |set: usize| tracks(b, n, e + 0x298 + set * CURVE_POINTS * TRACK_SIZE, 4, le_u32);
    let colour = [
        Curve { points: colour_count, values: colour_values(0)?, positions: colour_positions.clone() },
        Curve { points: colour_count, values: colour_values(1)?, positions: colour_positions },
    ];

    let mut rotation = [[0.0f32; 2]; 9];
    for (i, pair) in rotation.iter_mut().enumerate() {
        *pair = [f32_at(b, e + 0x808 + i * 8)?, f32_at(b, e + 0x80C + i * 8)?];
    }
    let sc = f32s(0x7F0, 3)?;

    Ok(Emitter {
        kind: b[e],
        orientation: b[e + 1],
        shape: u16_at(b, e + 0x08)?,
        shape_flags: u16_at(b, e + 0x0A)?,
        geoset_keys: u32s(0x0C, 4)?.try_into().unwrap(),
        shape_params: read_shape_params(b, n, e)?,

        burst: u16x2(0x68)?,
        interval: u32x2(0x98)?,
        tracks_c8: u16x2(0xC8)?,
        lifetime: u32x2(0xF8)?,
        direction: read_half3_track(b, n, e + 0x128)?,
        extra_velocity: read_half3_track(b, n, e + 0x140)?,
        speed_scale: half2(0x158)?,
        acceleration: read_half3_track(b, n, e + 0x188)?,
        cone: half2(0x1A0)?,
        speed: half(0x1D0)?,
        radial_cone: half2(0x1E8)?,
        radial_speed: half(0x218)?,
        size: half2(0x230)?,
        max_particles: u32_track(b, n, e + 0x260)?,
        target: read_vec3_track(b, n, e + 0x278)?,
        quad_length: u16_track(b, n, e + 0x960)?,

        colour,
        opacity: curve(b, n, e + 0x400, e + 0x408, |v: &[u8; 1]| v[0] as f32 / 255.0)?,
        size_curve: half_curve(0x4F8, 0x500)?,
        speed_curve: half_curve(0x5F0, 0x5F8)?,
        // FUN_140318430 widens the 4-byte value as two halves (FUN_1401b2ce0).
        pivot: curve(b, n, e + 0x6E8, e + 0x6F0, |v: &[u8; 4]| [half_to_f32(u16_le(v, 0)), half_to_f32(u16_le(v, 2))])?,
        stretch: half_curve(0x86C, 0x870)?,
        extra_curves: [
            half_curve(0x99C, 0x9A0)?,
            half_curve(0xA90, 0xA98)?,
            half_curve(0xB88, 0xB90)?,
            half_curve(0xC80, 0xC88)?,
        ],
        curve_d78: half_curve(0xD78, 0xD80)?,

        shader_constants: [f32_at(b, e + 0x290)?, f32_at(b, e + 0x7E0)?, sc[0], sc[1], sc[2], f32_at(b, e + 0x800)?],
        rotation_mode: u16_at(b, e + 0x804)?,
        rotation,
        kill_axes: u32_at(b, e + 0x850)?,
        kill_tolerance: f32_at(b, e + 0x854)?,
        pulse: b[e + 0x858],
        pulse_period: [u32_at(b, e + 0x85C)?, u32_at(b, e + 0x860)?],
        pulse_range: [f32_at(b, e + 0x864)?, f32_at(b, e + 0x868)?],
        texture: u16_at(b, e + 0x978)?,
        field_97c: f32_at(b, e + 0x97C)?,
        flip: [u16_at(b, e + 0x980)?, u16_at(b, e + 0x982)?],
        texture_blend: u16_at(b, e + 0x984)?,
        blend_range: [f32_at(b, e + 0x988)?, f32_at(b, e + 0x98C)?],
        blend_sharpness: f32_at(b, e + 0x990)?,
        textures: [u16_at(b, e + 0x994)?, u16_at(b, e + 0x996)?, u16_at(b, e + 0x99A)?],
        curve_mode: u16_at(b, e + 0x998)?,
        sheet_first_frame: [u32_at(b, e + 0xE70)?, u32_at(b, e + 0xE74)?],
        sheet_frame_ms: u32_at(b, e + 0xE78)?,
        sheet_frame_size: [f32_at(b, e + 0xE7C)?, f32_at(b, e + 0xE80)?],
        sheet_columns_log2: u32_at(b, e + 0xE84)?,
        sheet_frames: u32_at(b, e + 0xE8C)?,
        respawn: u32s(0xEA4, 4)?.try_into().unwrap(),
        list_eb8: read_u16_array(b, n, e + 0xEB8)?,
        flags: u32_at(b, e + 0xEC8)?,
    })
}

fn read_ribbon(b: &[u8], r: usize) -> Result<Ribbon> {
    // The block's tracks and point list are measured from its end.
    let n = r + RIBBON_SIZE;
    let half = |at: usize| read_half_track(b, n, r + at);
    let f32s = |at: usize| -> Result<[f32; 2]> { Ok([f32_at(b, r + at)?, f32_at(b, r + at + 4)?]) };
    let u16s = |at: usize| -> Result<[u16; 2]> { Ok([u16_at(b, r + at)?, u16_at(b, r + at + 2)?]) };
    let vec3 = |at: usize| -> Result<[f32; 3]> { Ok([f32_at(b, at)?, f32_at(b, at + 4)?, f32_at(b, at + 8)?]) };

    let points = if u32_at(b, r + 0x08)? == 0 {
        Vec::new()
    } else {
        let (count, start) = resolve_array(b, r + 0x08, n, 12)?;
        (0..count).map(|i| vec3(start + i * 12)).collect::<Result<_>>()?
    };
    let colour_count = u16_at(b, r + 0x48)?;
    let colour_positions = byte_tracks(b, n, r + 0x50 + 2 * CURVE_POINTS * TRACK_SIZE)?;
    let colour_values = |set: usize| tracks(b, n, r + 0x50 + set * CURVE_POINTS * TRACK_SIZE, 4, le_u32);
    let colour = [
        Curve { points: colour_count, values: colour_values(0)?, positions: colour_positions.clone() },
        Curve { points: colour_count, values: colour_values(1)?, positions: colour_positions },
    ];

    Ok(Ribbon {
        mode: b[r],
        interval: u16_at(b, r + 0x02)?,
        cross_section: b[r + 0x04],
        points,
        centre: vec3(r + 0x18)?,
        spline_points: u16_at(b, r + 0x24)?,
        life: u16_at(b, r + 0x26)?,
        flags: u32_at(b, r + 0x28)?,
        acceleration: read_half3_track(b, n, r + 0x30)?,
        colour,
        opacity: curve(b, n, r + 0x1B8, r + 0x1C0, |v: &[u8; 1]| v[0] as f32 / 255.0)?,
        width: curve(b, n, r + 0x2B0, r + 0x2B8, |v: &[u8; 2]| half_to_f32(u16_le(v, 0)))?,
        reference_speed: f32_at(b, r + 0x3A8)?,
        speed_ageing: f32s(0x3AC)?,
        u_per_metre: f32_at(b, r + 0x3B4)?,
        v_repeat: f32_at(b, r + 0x3B8)?,
        scroll: f32s(0x3BC)?,
        texture: u16_at(b, r + 0x3C4)?,
        texture_angle: f32_at(b, r + 0x3C8)?,
        texture_blend: u16_at(b, r + 0x3CC)?,
        blend_range: f32s(0x3D0)?,
        blend_sharpness: f32_at(b, r + 0x3D8)?,
        textures: u16s(0x3DC)?,
        sheet_first_frame: [u32_at(b, r + 0x3E0)?, u32_at(b, r + 0x3E4)?],
        sheet_frame_ms: u32_at(b, r + 0x3E8)?,
        sheet_frame_size: f32s(0x3EC)?,
        sheet_columns_log2: u32_at(b, r + 0x3F4)?,
        sheet_frames: u32_at(b, r + 0x3FC)?,
        specular_power: f32_at(b, r + 0x400)?,
        surface: u16_at(b, r + 0x404)?,
        surface_texture: u16_at(b, r + 0x406)?,
        surface_motion: vec3(r + 0x408)?,
        distortion: half(0x418)?,
        wave: b[r + 0x430],
        wave_amplitude: half(0x438)?,
        wave_length: half(0x450)?,
        wave_speed: half(0x468)?,
        wave_fade: half(0x480)?,
        chain_bend: f32_at(b, r + 0x498)?,
        chain_bones: u16s(0x49C)?,
        chain_tangents: u16s(0x4A0)?,
    })
}

/// The spawn shape's sub-blocks (`FUN_14030ba20`). Each is an offset from the emitter's end (`-1` = none) to a block
/// whose own data is measured from its end, rounded up to 16 bytes.
fn read_shape_params(b: &[u8], n: usize, e: usize) -> Result<ShapeParams> {
    let mut p = ShapeParams::default();
    // +0x28: an offset to one track (FUN_14030ef10).
    if let Some(at) = block(b, n, e + 0x28, TRACK_SIZE)? {
        p.line = read_half_track(b, at + align_up_16(TRACK_SIZE), at)?;
    }
    // +0x30: a count and an offset to 12-byte elements.
    if let Some(at) = block(b, n, e + 0x30, 0x10)? {
        p.elements_30 = read_elements(b, at + 0x10, at)?;
    }
    if let Some(at) = block(b, n, e + 0x38, 2 * TRACK_SIZE)? {
        p.rectangle = half_tracks(b, at, 0, 2 * TRACK_SIZE)?;
    }
    if let Some(at) = block(b, n, e + 0x40, 3 * TRACK_SIZE)? {
        p.cuboid = half_tracks(b, at, 0, 3 * TRACK_SIZE)?;
    }
    if let Some(at) = block(b, n, e + 0x48, 4 * TRACK_SIZE)? {
        p.disc = half_tracks(b, at, 0, 4 * TRACK_SIZE)?;
    }
    if let Some(at) = block(b, n, e + 0x50, 2 * TRACK_SIZE)? {
        p.sphere = half_tracks(b, at, 0, 2 * TRACK_SIZE)?;
    }
    // +0x58: the 12-byte elements' header, then two tracks (FUN_14030b740).
    if let Some(at) = block(b, n, e + 0x58, 0x10 + 2 * TRACK_SIZE)? {
        let size = 0x10 + 2 * TRACK_SIZE;
        p.elements_58 = read_elements(b, at + size, at)?;
        p.tracks_58 = half_tracks(b, at, 0x10, size)?;
    }
    if let Some(at) = block(b, n, e + 0x60, 6 * TRACK_SIZE)? {
        p.mesh = half_tracks(b, at, 0, 6 * TRACK_SIZE)?;
    }
    Ok(p)
}

/// `N` consecutive `f16` tracks from `sub + first` in a sub-block of `size` bytes.
fn half_tracks<const N: usize>(b: &[u8], sub: usize, first: usize, size: usize) -> Result<[Track<f32>; N]> {
    let base = sub + align_up_16(size);
    let v: Vec<Track<f32>> =
        (0..N).map(|i| read_half_track(b, base, sub + first + i * TRACK_SIZE)).collect::<Result<_>>()?;
    Ok(v.try_into().unwrap())
}

/// Resolve an optional block offset at `at` (`-1` = none), measured from `nested`, that must hold `size` bytes.
fn block(b: &[u8], nested: usize, at: usize, size: usize) -> Result<Option<usize>> {
    let off = i64_at(b, at)?;
    if off == -1 {
        return Ok(None);
    }
    let start = (off >= 0).then(|| nested.checked_add(off as usize)).flatten();
    match start {
        Some(s) if s.checked_add(size).is_some_and(|end| end <= b.len()) => Ok(Some(s)),
        _ => Err(M3Error::Malformed(format!("particle block at 0x{at:X} runs past end of file"))),
    }
}

/// A `u32` count at `desc` and an `i64` offset at `desc + 8`, from `nested`, to that many 12-byte elements.
fn read_elements(b: &[u8], nested: usize, desc: usize) -> Result<Vec<[u8; 12]>> {
    if u32_at(b, desc)? == 0 {
        return Ok(Vec::new());
    }
    let (count, start) = resolve_array(b, desc, nested, 12)?;
    Ok((0..count).map(|i| b[start + i * 12..start + i * 12 + 12].try_into().unwrap()).collect())
}

fn read_u16_array(b: &[u8], nested: usize, desc: usize) -> Result<Vec<u16>> {
    if u32_at(b, desc)? == 0 {
        return Ok(Vec::new());
    }
    let (count, start) = resolve_array(b, desc, nested, 2)?;
    Ok((0..count).map(|i| u16_le(b, start + i * 2)).collect())
}

/// A track of `size`-byte values, each decoded by `decode` from its bytes.
fn track<T>(b: &[u8], nested: usize, desc: usize, size: usize, decode: impl Fn(&[u8]) -> T) -> Result<Track<T>> {
    let (times, values) = read_track_header(b, nested, desc, size)?;
    Ok(times.iter().enumerate().map(|(i, &t)| (t, decode(&b[values + i * size..values + (i + 1) * size]))).collect())
}

fn u16_track(b: &[u8], nested: usize, desc: usize) -> Result<Track<u16>> {
    track(b, nested, desc, 2, |v| u16_le(v, 0))
}

fn u32_track(b: &[u8], nested: usize, desc: usize) -> Result<Track<u32>> {
    track(b, nested, desc, 4, le_u32)
}

fn le_u32(v: &[u8]) -> u32 {
    u32::from_le_bytes([v[0], v[1], v[2], v[3]])
}

/// Five consecutive tracks of `size`-byte values from `first`.
fn tracks<T>(
    b: &[u8],
    nested: usize,
    first: usize,
    size: usize,
    decode: impl Fn(&[u8]) -> T + Copy,
) -> Result<[Track<T>; CURVE_POINTS]> {
    let v: Vec<Track<T>> =
        (0..CURVE_POINTS).map(|i| track(b, nested, first + i * TRACK_SIZE, size, decode)).collect::<Result<_>>()?;
    Ok(v.try_into().unwrap_or_else(|_| unreachable!()))
}

/// Five `u8` position tracks, as `byte / 255`.
fn byte_tracks(b: &[u8], nested: usize, first: usize) -> Result<[Track<f32>; CURVE_POINTS]> {
    tracks(b, nested, first, 1, |v| v[0] as f32 / 255.0)
}

/// A life curve: the `u16` point count at `count`, five value tracks from `values` (their size from `decode`'s
/// type), then five position tracks.
fn curve<T, const S: usize>(
    b: &[u8],
    nested: usize,
    count: usize,
    values: usize,
    decode: impl Fn(&[u8; S]) -> T + Copy,
) -> Result<Curve<T>> {
    Ok(Curve {
        points: u16_at(b, count)?,
        values: tracks(b, nested, values, S, |v| decode(v.try_into().unwrap()))?,
        positions: byte_tracks(b, nested, values + CURVE_POINTS * TRACK_SIZE)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn velocity_kinds_follow_the_flags() {
        let kind = |flags| Emitter { flags, ..Emitter::default() }.velocity_kind();
        assert_eq!([0x700, 0x80, 0x180, 0x480, 0x280, 0x680].map(kind), [0, 1, 1, 2, 3, 4]);
    }

    fn put(b: &mut [u8], at: usize, v: &[u8]) {
        b[at..at + v.len()].copy_from_slice(v);
    }

    /// A one-key track at `desc` whose key time and value are written at `data` (both measured from `nested`).
    fn one_key(b: &mut [u8], nested: usize, desc: usize, data: usize, time: u32, value: &[u8]) {
        put(b, desc, &1u32.to_le_bytes());
        put(b, desc + 8, &((data - nested) as i64).to_le_bytes());
        put(b, desc + 16, &((data + 4 - nested) as i64).to_le_bytes());
        put(b, data, &time.to_le_bytes());
        put(b, data + 4, value);
    }

    #[test]
    fn reads_a_force_field() {
        let mut b = vec![0u8; HEADER_SIZE + 0x200];
        put(&mut b, SLOT_FORCE_FIELDS, &1u32.to_le_bytes());
        let r = HEADER_SIZE;
        let nested = r + FORCE_FIELD_SIZE;
        put(&mut b, r, &[8, 0, 1, 0]);
        one_key(&mut b, nested, r + 0x08, nested + 0x10, 0, &0xC600u16.to_le_bytes());
        one_key(&mut b, nested, r + 0x20, nested + 0x20, 0, &0x3C00u16.to_le_bytes());
        one_key(&mut b, nested, r + 0x38, nested + 0x30, 0, &0x4200u16.to_le_bytes());
        let field = ForceField {
            bone: 8,
            kind: 1,
            strength: vec![(0, -6.0)],
            radii: [vec![(0, 1.0)], vec![(0, 3.0)]],
        };
        assert_eq!(read_force_fields(&b).unwrap(), [field]);
        put(&mut b, SLOT_FORCE_FIELDS, &0u32.to_le_bytes());
        assert!(read_force_fields(&b).unwrap().is_empty());
    }

    #[test]
    fn reads_an_effect_with_its_emitter() {
        let mut b = vec![0u8; 0x3000];
        // One effect record right after the header; its nested data starts after the (16-aligned) table.
        put(&mut b, SLOT_EFFECTS, &1u32.to_le_bytes());
        let r = HEADER_SIZE;
        let nested = r + EFFECT_RECORD_SIZE;
        put(&mut b, r, &3u16.to_le_bytes());
        put(&mut b, r + 0x1C, &2u32.to_le_bytes());
        put(&mut b, r + 0x88, &0.5f32.to_le_bytes());
        one_key(&mut b, nested, r + 0x50, 0x2F00, 0, &[1]);
        put(&mut b, r + 0x90, &0i64.to_le_bytes());
        put(&mut b, r + 0x98, &(-1i64).to_le_bytes());

        // The emitter sits at the nested base; its data is measured from its end.
        let e = nested;
        let n = e + EMITTER_SIZE;
        for at in (0x20..0x68).step_by(8) {
            put(&mut b, e + at, &(-1i64).to_le_bytes());
        }
        b[e + 1] = 2;
        put(&mut b, e + 0x08, &6u16.to_le_bytes());
        one_key(&mut b, n, e + 0x80, n + 0x10, 100, &7u16.to_le_bytes());
        one_key(&mut b, n, e + 0x110, n + 0x20, 0, &1500u32.to_le_bytes());
        put(&mut b, e + 0x294, &2u16.to_le_bytes());
        // Colour set 1, point 0, and point 1's position.
        one_key(&mut b, n, e + 0x298 + 5 * TRACK_SIZE, n + 0x30, 0, &0xFF00_80FFu32.to_le_bytes());
        one_key(&mut b, n, e + 0x388 + TRACK_SIZE, n + 0x40, 0, &[255]);
        // Pivot point 0: two halves (0.5, 1.0).
        one_key(&mut b, n, e + 0x6F0, n + 0x50, 0, &[0x00, 0x38, 0x00, 0x3C]);
        put(&mut b, e + 0xE8C, &16u32.to_le_bytes());
        put(&mut b, e + 0xEC8, &0x808u32.to_le_bytes());
        // Shape 6's sphere: a sub-block of two tracks at n + 0x100, its data from its end (0x30).
        let sub = n + 0x100;
        put(&mut b, e + 0x50, &0x100i64.to_le_bytes());
        one_key(&mut b, sub + 0x30, sub + TRACK_SIZE, sub + 0x40, 0, &0x4000u16.to_le_bytes());

        let effects = read_effects(&b).unwrap();
        assert_eq!(effects.len(), 1);
        let fx = &effects[0];
        assert_eq!((fx.bone, fx.blend, fx.soft_distance), (3, 2, 0.5));
        assert_eq!(fx.enabled, vec![(0, 1)]);
        assert!(fx.ribbon.is_none());
        let em = fx.emitter.as_ref().unwrap();
        assert_eq!((em.orientation, em.shape), (2, 6));
        assert_eq!(em.burst[1], vec![(100, 7)]);
        assert!(em.burst[0].is_empty());
        assert_eq!(em.lifetime[1], vec![(0, 1500)]);
        assert_eq!(em.colour[1].points, 2);
        assert_eq!(em.colour[1].values[0], vec![(0, 0xFF00_80FF)]);
        assert!(em.colour[0].values[0].is_empty());
        assert_eq!(em.colour[0].positions[1], vec![(0, 1.0)]);
        assert_eq!(em.pivot.values[0], vec![(0, [0.5, 1.0])]);
        assert_eq!(em.sheet_frames, 16);
        assert_eq!(em.flags & Emitter::FLAG_SHEET_ANIMATES, Emitter::FLAG_SHEET_ANIMATES);
        assert_eq!(em.shape_params.sphere[1], vec![(0, 2.0)]);
        assert!(em.shape_params.sphere[0].is_empty() && em.shape_params.disc[0].is_empty());
    }

    #[test]
    fn reads_an_effect_with_its_ribbon() {
        let mut b = vec![0u8; 0x3000];
        put(&mut b, SLOT_EFFECTS, &1u32.to_le_bytes());
        let rec = HEADER_SIZE;
        put(&mut b, rec + 0x04, &1u32.to_le_bytes());
        put(&mut b, rec + 0x90, &(-1i64).to_le_bytes());
        put(&mut b, rec + 0x98, &0x20i64.to_le_bytes());

        let r = rec + EFFECT_RECORD_SIZE + 0x20;
        let n = r + RIBBON_SIZE;
        put(&mut b, r + 0x02, &20u16.to_le_bytes());
        b[r + 0x04] = 1;
        // Two points, 0x100 past the block.
        put(&mut b, r + 0x08, &2u32.to_le_bytes());
        put(&mut b, r + 0x10, &0x100i64.to_le_bytes());
        put(&mut b, n + 0x100 + 12, &1.5f32.to_le_bytes());
        put(&mut b, r + 0x18 + 8, &(-2.0f32).to_le_bytes());
        put(&mut b, r + 0x26, &400u16.to_le_bytes());
        put(&mut b, r + 0x28, &0x21u32.to_le_bytes());
        put(&mut b, r + 0x48, &2u16.to_le_bytes());
        // Colour set 1, point 1, and the points' second position.
        one_key(&mut b, n, r + 0x50 + 6 * TRACK_SIZE, n + 0x10, 0, &0x0062_D8F7u32.to_le_bytes());
        one_key(&mut b, n, r + 0x140 + TRACK_SIZE, n + 0x20, 0, &[255]);
        // Opacity's first value, width's second value and position.
        one_key(&mut b, n, r + 0x1C0, n + 0x30, 0, &[51]);
        one_key(&mut b, n, r + 0x2B8 + TRACK_SIZE, n + 0x40, 0, &0x4000u16.to_le_bytes());
        one_key(&mut b, n, r + 0x330 + TRACK_SIZE, n + 0x50, 0, &[255]);
        put(&mut b, r + 0x3B4, &0.25f32.to_le_bytes());
        put(&mut b, r + 0x3C4, &3u16.to_le_bytes());
        one_key(&mut b, n, r + 0x480, n + 0x60, 0, &0x3C00u16.to_le_bytes());

        let effects = read_effects(&b).unwrap();
        assert_eq!(effects[0].kind, 1);
        assert!(effects[0].emitter.is_none());
        let rb = effects[0].ribbon.as_ref().unwrap();
        assert_eq!((rb.mode, rb.interval, rb.cross_section, rb.life), (0, 20, 1, 400));
        assert_eq!(rb.points, vec![[0.0; 3], [1.5, 0.0, 0.0]]);
        assert_eq!(rb.centre, [0.0, 0.0, -2.0]);
        assert_eq!(rb.flags, Ribbon::FLAG_STRETCH | Ribbon::FLAG_TWO_COLOURS);
        assert_eq!(rb.colour[1].points, 2);
        assert_eq!(rb.colour[1].values[1], vec![(0, 0x0062_D8F7)]);
        assert_eq!(rb.colour[0].positions[1], vec![(0, 1.0)]);
        assert_eq!(rb.opacity.values[0], vec![(0, 0.2)]);
        assert_eq!((&rb.width.values[1], &rb.width.positions[1]), (&vec![(0, 2.0)], &vec![(0, 1.0)]));
        assert_eq!((rb.u_per_metre, rb.texture), (0.25, 3));
        assert_eq!(rb.wave_fade, vec![(0, 1.0)]);
        assert!(rb.wave_amplitude.is_empty());
    }

    #[test]
    fn an_emitter_past_the_end_is_an_error() {
        let mut b = vec![0u8; HEADER_SIZE + EFFECT_RECORD_SIZE + 0x100];
        put(&mut b, SLOT_EFFECTS, &1u32.to_le_bytes());
        put(&mut b, HEADER_SIZE + 0x90, &0i64.to_le_bytes());
        put(&mut b, HEADER_SIZE + 0x98, &(-1i64).to_le_bytes());
        assert!(read_effects(&b).is_err());
    }

    /// Needs the game data: `OPENSTAR_DATA_PATH=<Patch dir> cargo test -p openstar-vfs -- --ignored particle`.
    #[test]
    #[ignore]
    fn reads_a_real_spell_effect() {
        let Ok(patch) = std::env::var("OPENSTAR_DATA_PATH") else { return };
        let fs = crate::FileSystem::mount(&patch).unwrap();
        let bytes = fs.read("ClientData://Art/FX/Model/Spells/Caster/Shock_BallBurst/Shock_BallBurst_BLU.m3").unwrap();
        let effects = read_effects(&bytes).unwrap();
        assert_eq!(effects.len(), 4);
        for fx in &effects {
            let em = fx.emitter.as_ref().expect("every effect here is an emitter");
            assert_eq!((fx.kind, em.kind, fx.blend), (0, 0, 2));
            assert!(!em.lifetime[1].is_empty() && em.sheet_frames >= 1);
            assert!(em.colour[0].points as usize <= CURVE_POINTS);
            eprintln!(
                "bone {} shape {} flags {:#x} size {:?} lifetime {:?} sheet {}x{:?} colour {:?}",
                fx.bone, em.shape, em.flags, em.size, em.lifetime, em.sheet_frames, em.sheet_frame_size,
                em.colour[0].values
            );
        }
    }
}
