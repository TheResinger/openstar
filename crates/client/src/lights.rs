//! The lights that models carry ([`openstar_vfs::m3::Light`]): what they are at a moment of the model's timeline, as
//! `scene.wgsl` `model_lights` takes them. `spec/rules/model-lights.md`.
//!
//! The PreGame stage's actors light its figures with theirs (`scene/stage.rs`), and in the world every placed prop,
//! unit and spell effect does, and a structure its rooms with those of its index ([`structure_light`]). Which lights
//! reach which pixel is [`crate::light_grid`]'s. A light can shine through a mask, a picture that colours it by where it goes
//! ([`Mask`]), one near by that turns into another far off.

use std::sync::Arc;

use glam::{Mat4, Vec3, Vec4};
use openstar_vfs::{i3, tex, FileSystem};
use openstar_vfs::m3::{Light, LightKind, Model, RenderState};

use crate::backdrop::sample_scalar;
use crate::particles::{colour_at, render_states, At, StateValue};

/// How many lights a frame can have (`scene.wgsl` `MODEL_LIGHTS`). The client has no such limit.
pub const MAX_LIGHTS: usize = 512;

/// [`LightBlock::set_rooms`]'s for a light that shines in every room and outside.
pub const EVERY_ROOM: u32 = u32::MAX;

/// One light as `LightPS` takes it (cb0[7..16], `FUN_14025d7f0`), in world space instead of the camera's.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightBlock {
    /// Where it shines from; w: its intensity.
    pub position: Vec4,
    /// Which way (not for a point light); w: what a depth along -z is multiplied by for the way the light went.
    pub direction: Vec4,
    /// Its bone's axes, of length 1. x's w: the kind, 0 to 4 as in the file. y's and z's: the low and the high half of
    /// the bits of the rooms it shines in ([`LightBlock::set_rooms`]).
    pub x: Vec4,
    pub y: Vec4,
    pub z: Vec4,
    /// w: its near mask, 0 for none ([`MaskPlace::code`]).
    pub ambient: Vec4,
    /// w: its far mask.
    pub colour: Vec4,
    /// Its edge, as two ramps `saturate(v · scale + bias)`: the first (xy), and the second axis's (zw).
    pub edge: Vec4,
    /// Its ramps over the distance: up from nothing nearby (xy) and down to nothing far off (zw).
    pub reach: Vec4,
}

/// The longest side a mask is kept at: the files' larger ones are halved down to it. **PROVISIONAL**: the client reads them
/// whole, up to 1024.
const MASK_SIDE: u32 = 256;

/// A light's mask, decoded: one picture, or the six sides of a cube.
#[derive(Debug, Clone, PartialEq)]
pub struct Mask {
    /// The length of its sides, a power of two from 4 to [`MASK_SIDE`].
    pub side: u32,
    /// RGBA, side by side.
    pub texels: Vec<u8>,
}

impl Mask {
    /// `None` for one that is not square or whose sides are no power of two, as none of the files'.
    fn new(faces: Vec<tex::Texture>) -> Option<Mask> {
        let first = faces.first()?;
        let whole = first.width;
        if whole != first.height || !whole.is_power_of_two() || whole < 4 {
            return None;
        }
        let halvings = (whole / MASK_SIDE).max(1).ilog2();
        let level = |f: tex::Texture| crate::world::mip_chain(whole, whole, f.rgba).swap_remove(halvings as usize);
        Some(Mask { side: whole >> halvings, texels: faces.into_iter().flat_map(level).collect() })
    }

    pub fn is_cube(&self) -> bool {
        self.texels.len() as u32 > self.side * self.side * 4
    }
}

/// Where a mask lies in the shader's buffer of them (`scene.wgsl` `light_masks`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaskPlace {
    /// In steps of [`MaskPlace::STEP`] texels.
    pub start: u32,
    pub side: u32,
    pub cube: bool,
}

impl MaskPlace {
    pub const STEP: usize = 4096;

    /// It as one number that a float holds exactly, over 0.
    pub fn code(&self) -> f32 {
        (1 + (self.start << 4 | (self.side.ilog2() - 2) << 1 | u32::from(self.cube))) as f32
    }
}

/// The masks `model`'s lights name, by path as stored. One that cannot be read is logged and left out.
pub fn read_masks(fs: &FileSystem, model: &Model) -> Vec<(String, Mask)> {
    let mut masks: Vec<(String, Mask)> = Vec::new();
    for texture in model.lights.iter().flat_map(|l| l.masks).flatten().filter_map(|i| model.textures.get(i)) {
        if texture.path.is_empty() || masks.iter().any(|m| m.0 == texture.path) {
            continue;
        }
        let path = crate::backdrop::qualify(&texture.path);
        let faces = fs.read(&path).map_err(|e| e.to_string()).and_then(|b| tex::decode_faces(&b).map_err(|e| e.to_string()));
        match faces.and_then(|f| Mask::new(f).ok_or_else(|| "an odd shape for a light's mask".into())) {
            Ok(mask) => masks.push((texture.path.clone(), mask)),
            Err(e) => log::warn!("light mask {path}: {e}"),
        }
    }
    masks
}

impl LightBlock {
    /// The rooms it shines in, a bit each (`scene.wgsl` `Item.room`), the first being the open air.
    pub fn set_rooms(&mut self, rooms: u32) {
        (self.y.w, self.z.w) = ((rooms & 0xFFFF) as f32, (rooms >> 16) as f32);
    }

    /// How much of it reaches `p`, as `scene.wgsl` `light_reach` has it, but for the edges of a [`LightKind::Pyramid`], which
    /// are left out: to tell in a log what lights a place.
    pub fn at(&self, p: Vec3) -> f32 {
        let ramp = |scale: f32, bias: f32, v: f32| (v * scale + bias).clamp(0.0, 1.0);
        let d = p - self.position.truncate();
        let way = self.direction.truncate();
        let (depth, edge) = match self.x.w as u32 {
            0 | 2 => (d.length(), 1.0),
            1 => (d.length(), ramp(self.edge.x, self.edge.y, d.normalize_or(way).dot(way))),
            kind => {
                let depth = -d.dot(self.z.truncate());
                let off = d - way * (depth * self.direction.w);
                let across = |axis: Vec4| off.dot(axis.truncate()).abs();
                let edge = match kind {
                    3 => ramp(self.edge.x, self.edge.y, off.length()),
                    _ => ramp(self.edge.x, self.edge.y, across(self.x)) * ramp(self.edge.z, self.edge.w, across(self.y)),
                };
                (depth, if depth < 0.0 { 0.0 } else { edge })
            }
        };
        self.position.w * edge * ramp(self.reach.x, self.reach.y, depth) * ramp(self.reach.z, self.reach.w, depth)
    }

    /// What it can reach, `None` when that is nothing. The client draws a box around the same (`FUN_14025f120`).
    pub fn extent(&self) -> Option<Extent> {
        // Where a ramp that falls gets to 0.
        let end = |scale: f32, bias: f32| if scale < 0.0 { -bias / scale } else { 0.0 };
        let far = end(self.reach.z, self.reach.w);
        if far <= 0.0 {
            return None;
        }
        // The cosine its edge ends at.
        let outer = |scale: f32, bias: f32| if scale > 0.0 { (-bias / scale).clamp(-1.0, 1.0) } else { -1.0 };
        let (from, way) = (self.position.truncate(), self.direction.truncate());
        let half = match self.x.w as u32 {
            0 => std::f32::consts::PI,
            1 => outer(self.edge.x, self.edge.y).acos(),
            2 => {
                let [a, b] = [outer(self.edge.x, self.edge.y), outer(self.edge.z, self.edge.w)].map(f32::acos);
                // Its corners are further off than its sides.
                if a.max(b) < 1.4 { a.tan().hypot(b.tan()).atan() } else { std::f32::consts::PI }
            }
            kind => {
                let side = end(self.edge.x, self.edge.y);
                let wide = if kind == 4 { side.hypot(end(self.edge.z, self.edge.w)) } else { side };
                // Its ends lie across its bone's z, not across its way.
                let long = self.direction.w.max(1.0);
                let skew = wide * (1.0 - 1.0 / (long * long)).sqrt();
                return Some(Extent { from, way, far: far * long, shape: Shape::Beam { wide, skew } });
            }
        };
        let shape = if half < std::f32::consts::FRAC_PI_2 { Shape::Cone { half } } else { Shape::Ball };
        Some(Extent { from, way, far, shape })
    }

    /// A sphere around all it can reach.
    pub fn bounds(&self) -> Option<(Vec3, f32)> {
        self.extent().map(|e| e.bounds())
    }
}

/// What a light can reach.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Extent {
    from: Vec3,
    way: Vec3,
    /// How far from there it goes.
    far: f32,
    shape: Shape,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Shape {
    Ball,
    /// All within an angle, under a right one, of its way.
    Cone { half: f32 },
    /// All within a distance of its axis, its ends reaching so far past where they cross that.
    Beam { wide: f32, skew: f32 },
}

impl Extent {
    /// A sphere around it.
    pub fn bounds(&self) -> (Vec3, f32) {
        let Extent { from, way, far, shape } = *self;
        match shape {
            Shape::Ball => (from, far),
            Shape::Cone { half } if half > std::f32::consts::FRAC_PI_4 => (from + way * far * half.cos(), far * half.sin()),
            Shape::Cone { half } => {
                let radius = 0.5 * far / half.cos();
                (from + way * radius, radius)
            }
            Shape::Beam { wide, skew } => (from + way * 0.5 * far, (0.25 * far * far + wide * wide + far * skew).sqrt()),
        }
    }

    /// Whether it may reach into a sphere: false only when it does not.
    pub fn touches(&self, centre: Vec3, radius: f32) -> bool {
        let to = centre - self.from;
        let along = to.dot(self.way);
        let off = (to.length_squared() - along * along).max(0.0).sqrt();
        match self.shape {
            Shape::Ball => to.length() <= self.far + radius,
            Shape::Cone { half } => {
                along >= -radius && along <= self.far + radius && off * half.cos() - along * half.sin() <= radius
            }
            Shape::Beam { wide, skew } => {
                along >= -radius - skew && along <= self.far + radius + skew && off <= wide + radius
            }
        }
    }
}

/// What a light is at a moment, on its bone and in its bone's measure.
#[derive(Debug, Clone, Copy, PartialEq)]
struct LightState {
    kind: LightKind,
    intensity: f32,
    tip: f32,
    slant: [f32; 2],
    ambient: Vec3,
    colour: Vec3,
    edge: [f32; 4],
    near: [f32; 2],
    far: [f32; 2],
    /// Its masks' codes, 0 for none.
    masks: [f32; 2],
}

/// A model's lights at a moment, each with the skinning matrix of its bone: the same for all the placements that share
/// the pose.
#[derive(Debug, Clone, Default)]
pub struct PosedLights(Vec<(Mat4, LightState)>);

impl PosedLights {
    /// They as they shine with the model at `world`, multiplied by `tint`: the instance's colour, and its opacity, which
    /// takes from their intensity (`FUN_1402fc240`; the render states build on both).
    pub fn at(&self, world: Mat4, tint: Vec4) -> impl Iterator<Item = LightBlock> + '_ {
        let tinted = self.0.iter().map(move |(bone, light)| (bone, light.tinted(tint)));
        tinted.filter(|(_, light)| light.intensity >= DIM).map(move |(bone, light)| light.block(world * *bone))
    }
}

/// The light a structure's index lists ([`i3::Light`]), with the building at `world` and its colours multiplied by
/// `tint` (`FUN_1402d28b0`, which fills what `FUN_1402fc240` does for a model's). `None` for kind 5, a portal's shape
/// (none is in the files), and for one too dim to be drawn. **PROVISIONAL**: a cone's tip and a beam's slants, 0 in every
/// file.
pub fn structure_light(light: &i3::Light, world: Mat4, tint: Vec4) -> Option<LightBlock> {
    let kind = match light.kind {
        0 => LightKind::Point,
        1 => LightKind::Cone,
        2 => LightKind::Pyramid,
        3 => LightKind::Cylinder,
        4 => LightKind::Box,
        _ => return None,
    };
    let p = &light.placement;
    // The placement's scale is not used (`FUN_1402d2550`).
    let at = Mat4::from_rotation_translation(glam::Quat::from_array(p.rotation), Vec3::from_array(p.position));
    let [n0, n1, f0, f1] = light.falloff;
    let state = LightState {
        kind,
        intensity: light.intensity,
        tip: 0.0,
        slant: [0.0; 2],
        ambient: Vec3::from_array(light.ambient),
        colour: Vec3::from_array(light.colour),
        edge: light.shape,
        near: [n0, n1],
        far: [f0, f1],
        // Its textures are none in every file.
        masks: [0.0; 2],
    }
    .tinted(tint);
    (state.intensity >= DIM).then(|| state.block(world * at))
}

/// The lights of a model and the render states of the bones they are on.
#[derive(Clone)]
pub struct ModelLights {
    lights: Arc<[Light]>,
    states: Arc<[RenderState]>,
    /// The render state of each light's bone.
    of: Arc<[u16]>,
    /// The codes of each light's masks, 0 for none.
    masks: Arc<[[f32; 2]]>,
}

impl ModelLights {
    /// `None` for a model without lights. `mask` gives where the mask of a path lies, `None` when it is not there. A light has
    /// masks only with both, of the same kind.
    pub fn of(model: &Model, mask: impl Fn(&str) -> Option<MaskPlace>) -> Option<ModelLights> {
        let masks = model.lights.iter().map(|l| {
            let place = |m: Option<usize>| mask(&model.textures.get(m?)?.path);
            match l.masks.map(place) {
                [Some(near), Some(far)] if near.cube == far.cube => [near.code(), far.code()],
                _ => [0.0; 2],
            }
        });
        let masks = masks.collect();
        let of = model.lights.iter().map(|l| model.bones.get(l.bone).map_or(u16::MAX, |b| b.render_state)).collect();
        (!model.lights.is_empty()).then(|| ModelLights {
            lights: model.lights.clone().into(),
            states: model.render_states.clone().into(),
            of,
            masks,
        })
    }

    /// Those that shine with the model's sequences at `layers`, on its bones as `skin` poses them.
    pub fn pose_layers(&self, layers: &[crate::particles::Layer], skin: &[Mat4]) -> PosedLights {
        let main = layers.last().map_or(0.0, |l| l.0).max(0.0) as u32;
        self.pose_in(At { main, layers }, StateValue::DEFAULT, skin)
    }

    /// Those that shine at `time_ms` of the model's timeline, on its bones as `skin` poses them.
    pub fn pose(&self, time_ms: f32, skin: &[Mat4]) -> PosedLights {
        self.pose_in(At { main: time_ms.max(0.0) as u32, layers: &[] }, StateValue::DEFAULT, skin)
    }

    /// The same of a model whose render states are `at` and build on `root`.
    pub fn pose_in(&self, at: At, root: StateValue, skin: &[Mat4]) -> PosedLights {
        let states = render_states(&self.states, at, None, root);
        let shining = self.lights.iter().zip(self.of.iter()).zip(self.masks.iter()).filter_map(|((light, &state), &masks)| {
            let state = states.get(usize::from(state)).unwrap_or(&StateValue::DEFAULT);
            let bone = skin.get(light.bone)?;
            state.visible.then(|| Some((*bone, LightState { masks, ..light_state(light, at, state)? }))).flatten()
        });
        PosedLights(shining.collect())
    }

    /// Those that shine at `time_ms` of the model's timeline, with the model at `world` and its bones' skinning
    /// matrices `skin` (`FUN_1402fc240`: the light sits on its bone as an attachment point does).
    pub fn at(&self, time_ms: f32, world: Mat4, skin: &[Mat4]) -> Vec<LightBlock> {
        self.pose(time_ms, skin).at(world, Vec4::ONE).collect()
    }
}

/// An intensity under this is left out (`0x1402605d7`).
const DIM: f32 = 1e-5;

/// `light` with its model's sequences at `at`, blended as the bones are (`FUN_140306cb0`, `FUN_1403068b0`): `None` when
/// it is too dim to be drawn.
fn light_state(light: &Light, at: At, state: &StateValue) -> Option<LightState> {
    let value = |track: &[(u32, f32)], default: f32| {
        at.blend(|t| sample_scalar(track, t as f32).unwrap_or(default), |a, b, k| a + (b - a) * k)
    };
    let zero = |track: &[(u32, f32)]| value(track, 0.0);
    let intensity = value(&light.intensity, 1.0) * state.opacity;
    let colour = |track: &[(u32, [u8; 4])], default: Vec3| {
        let c = if track.is_empty() { default } else { colour_at(track, at).truncate() };
        c * state.colour.truncate()
    };
    (intensity >= DIM).then(|| LightState {
        kind: light.kind,
        intensity,
        tip: zero(&light.tip),
        slant: [0, 1].map(|i| zero(&light.slant[i])),
        ambient: colour(&light.ambient, Vec3::ZERO),
        colour: colour(&light.colour, Vec3::ONE),
        edge: [0, 1, 2, 3].map(|i| zero(&light.edge[i])),
        near: [0, 1].map(|i| zero(&light.near[i])),
        far: [0, 1].map(|i| zero(&light.far[i])),
        masks: [0.0; 2],
    })
}

impl LightState {
    /// It on an instance of colour and opacity `tint`.
    fn tinted(&self, tint: Vec4) -> LightState {
        let (ambient, colour) = (self.ambient * tint.truncate(), self.colour * tint.truncate());
        LightState { ambient, colour, intensity: self.intensity * tint.w, ..*self }
    }

    /// As `LightPS` takes it, its bone standing at `at` in the world. It shines in every room.
    fn block(&self, at: Mat4) -> LightBlock {
        // The three axes are divided by the length of z, and the distances with them.
        let [x, y, z] = [at.x_axis, at.y_axis, at.z_axis].map(|a| a.truncate());
        let scale = z.length_recip();
        let (origin, unit) = (at.w_axis.truncate(), z * scale);
        let (origin, direction) = match self.kind {
            LightKind::Point => (origin, (-unit).extend(1.0)),
            LightKind::Cone | LightKind::Pyramid => (origin + z * self.tip, (-unit).extend(1.0)),
            LightKind::Cylinder | LightKind::Box => {
                let [sx, sy] = self.slant.map(f32::tan);
                let d = (y * sy + x * sx - z).normalize_or(-unit);
                (origin, d.extend(-1.0 / d.dot(unit)))
            }
        };
        let [e0, e1, e2, e3] = self.edge;
        let [a, b] = match self.kind {
            LightKind::Point => [[0.0; 2]; 2],
            LightKind::Cone => [cone_edge(e0, e1), [0.0; 2]],
            LightKind::Pyramid => [cone_edge(e0, e1), cone_edge(e2, e3)],
            LightKind::Cylinder => [falling(e0, e1, scale), [0.0; 2]],
            LightKind::Box => [falling(e0, e1, scale), falling(e2, e3, scale)],
        };
        let (near, far) = (rising(self.near[0], self.near[1], scale), falling(self.far[0], self.far[1], scale));
        let mut block = LightBlock {
            position: origin.extend(self.intensity),
            direction,
            x: (x * scale).extend(self.kind as u32 as f32),
            y: (y * scale).extend(0.0),
            z: unit.extend(0.0),
            ambient: self.ambient.extend(self.masks[0]),
            colour: self.colour.extend(self.masks[1]),
            edge: Vec4::new(a[0], a[1], b[0], b[1]),
            reach: Vec4::new(near[0], near[1], far[0], far[1]),
        };
        block.set_rooms(EVERY_ROOM);
        block
    }
}

/// The ramp of the angle's cosine from 1 inside the half angle `inner` to 0 outside `outer`.
fn cone_edge(inner: f32, outer: f32) -> [f32; 2] {
    let scale = 1.0 / (inner.cos() - outer.cos()).max(0.001);
    [scale, -outer.cos() * scale]
}

/// The ramp from 1 at `full` down to 0 at `none`, over distances that are `scale` times as long. Nothing without a
/// length.
fn falling(full: f32, none: f32, scale: f32) -> [f32; 2] {
    if full == 0.0 && none == 0.0 {
        return [0.0; 2];
    }
    let per = 1.0 / (full - none).min(-0.001);
    [per * scale, -none * per]
}

/// The ramp from 0 at `none` up to 1 at `full`: 1 all along without a length.
fn rising(none: f32, full: f32, scale: f32) -> [f32; 2] {
    if full == 0.0 && none == 0.0 {
        return [0.0, 1.0];
    }
    let per = 1.0 / (full - none).max(0.001);
    [per * scale, -none * per]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(v: f32) -> Vec<(u32, f32)> {
        vec![(0, v)]
    }

    /// The first light of `CC_LIT_CharacterSelected.m3`: straight down on the one selected, coming up over the first
    /// 200 ms of its state.
    fn beam() -> Light {
        Light {
            kind: LightKind::Cylinder,
            bone: 0,
            masks: [None; 2],
            tip: Vec::new(),
            slant: Default::default(),
            ambient: Vec::new(),
            colour: vec![(0, [0, 51, 255, 0])],
            intensity: vec![(1000, 0.0), (1200, 2.0)],
            edge: [one(0.1), one(0.7), Vec::new(), Vec::new()],
            near: [one(0.1), one(0.2)],
            far: [one(3.0), one(5.0)],
        }
    }

    fn light_block(light: &Light, time_ms: f32, at: Mat4, state: &StateValue) -> Option<LightBlock> {
        light_state(light, At { main: time_ms as u32, layers: &[] }, state).map(|l| l.block(at))
    }

    fn ramp(r: [f32; 2], v: f32) -> f32 {
        (v * r[0] + r[1]).clamp(0.0, 1.0)
    }

    #[test]
    fn a_beam_shines_down_its_bone() {
        // z up, 2 m over the ground, in a model twice its size.
        let at = Mat4::from_translation(Vec3::Y * 2.0) * Mat4::from_rotation_x(-std::f32::consts::FRAC_PI_2)
            * Mat4::from_scale(Vec3::splat(2.0));
        assert_eq!(light_block(&beam(), 1000.0, at, &StateValue::DEFAULT), None);
        let l = light_block(&beam(), 1100.0, at, &StateValue::DEFAULT).unwrap();
        assert!((l.position - Vec4::new(0.0, 2.0, 0.0, 1.0)).length() < 1e-5);
        assert!((l.direction - Vec4::new(0.0, -1.0, 0.0, 1.0)).length() < 1e-5);
        assert_eq!((l.x.w, l.ambient.truncate()), (3.0, Vec3::ZERO));
        assert!((l.colour.truncate() - Vec3::new(1.0, 0.2, 0.0)).length() < 1e-5);
        // Its measures are the model's: 0.7 m from its middle is 1.4 m in the world.
        let edge = [l.edge.x, l.edge.y];
        assert_eq!([ramp(edge, 0.2), ramp(edge, 1.4)], [1.0, 0.0]);
        assert!((ramp(edge, 0.8) - 0.5).abs() < 1e-5);
        let (near, far) = ([l.reach.x, l.reach.y], [l.reach.z, l.reach.w]);
        assert!((ramp(near, 0.3) - 0.5).abs() < 1e-5 && (ramp(far, 8.0) - 0.5).abs() < 1e-5);
    }

    #[test]
    fn a_slanted_beam_goes_further_than_it_goes_deep() {
        let light = Light { slant: [one(std::f32::consts::FRAC_PI_4), Vec::new()], ..beam() };
        let l = light_block(&light, 1200.0, Mat4::IDENTITY, &StateValue::DEFAULT).unwrap();
        let half = std::f32::consts::FRAC_1_SQRT_2;
        assert!((l.direction - Vec4::new(half, 0.0, -half, std::f32::consts::SQRT_2)).length() < 1e-5);
    }

    #[test]
    fn a_cone_is_cut_by_its_angles_from_its_tip() {
        let light = Light { kind: LightKind::Cone, tip: one(5.0), edge: [one(0.2), one(0.4), vec![], vec![]], ..beam() };
        let state = StateValue { opacity: 0.5, colour: Vec4::new(0.5, 1.0, 1.0, 1.0), ..StateValue::DEFAULT };
        let l = light_block(&light, 1200.0, Mat4::IDENTITY, &state).unwrap();
        assert_eq!(l.position, Vec4::new(0.0, 0.0, 5.0, 1.0));
        assert_eq!(l.colour.x, 0.5);
        let edge = [l.edge.x, l.edge.y];
        assert_eq!([ramp(edge, 0.2f32.cos()), ramp(edge, 0.4f32.cos())].map(|v| (v * 1e3).round()), [1000.0, 0.0]);
        // Without lengths: the near ramp lets all through, the far one nothing.
        assert_eq!((rising(0.0, 0.0, 1.0), falling(0.0, 0.0, 1.0)), ([0.0, 1.0], [0.0, 0.0]));
    }

    #[test]
    fn a_lights_sphere_holds_all_it_reaches() {
        let at = Mat4::from_translation(Vec3::new(3.0, 1.0, -2.0)) * Mat4::from_rotation_y(0.7) * Mat4::from_scale(Vec3::splat(1.5));
        let cone = |outer: f32| Light { kind: LightKind::Cone, edge: [one(0.1), one(outer), vec![], vec![]], ..beam() };
        let lights = [
            Light { kind: LightKind::Point, ..beam() }, cone(0.4), cone(1.2), cone(2.5),
            beam(), Light { slant: [one(0.6), one(-0.3)], ..beam() },
        ];
        for light in &lights {
            let l = light_block(light, 1200.0, at, &StateValue::DEFAULT).unwrap();
            let (centre, radius) = l.bounds().unwrap();
            assert!(radius <= 5.0 * 1.5 * 1.3, "{:?}: {radius}", light.kind);
            let mut lit = 0;
            for i in 0..40 * 40 * 40 {
                let p = Vec3::new((i % 40) as f32, (i / 40 % 40) as f32, (i / 1600) as f32) * 0.5 - Vec3::splat(9.75);
                let p = p + l.position.truncate();
                if l.at(p) > 0.0 {
                    lit += 1;
                    assert!((p - centre).length() <= radius + 1e-3, "{:?} at {p}", light.kind);
                    assert!(l.extent().unwrap().touches(p, 1e-3), "{:?} at {p}", light.kind);
                }
            }
            assert!(lit > 0, "{:?}", light.kind);
            // Nor does it take all there is.
            assert!(!l.extent().unwrap().touches(l.position.truncate() + Vec3::splat(20.0), 1.0));
        }
        // Without a far end it lights nothing.
        let dark = Light { far: Default::default(), ..beam() };
        assert_eq!(light_block(&dark, 1200.0, at, &StateValue::DEFAULT).unwrap().bounds(), None);
    }

    #[test]
    fn a_mask_is_kept_small_and_found_by_its_code() {
        let face = |side: u32, v: u8| tex::Texture { width: side, height: side, rgba: vec![v; (side * side * 4) as usize] };
        let mask = Mask::new(vec![face(1024, 9)]).unwrap();
        assert_eq!((mask.side, mask.texels.len(), mask.is_cube()), (256, 256 * 256 * 4, false));
        let cube = Mask::new((0..6).map(|v| face(4, v)).collect()).unwrap();
        assert_eq!((cube.side, cube.is_cube(), cube.texels[64 * 5]), (4, true, 5));
        assert_eq!(Mask::new(vec![tex::Texture { width: 8, height: 4, rgba: vec![0; 128] }]), None);
        // As `scene.wgsl` `light_mask` takes it apart.
        for place in [MaskPlace { start: 0, side: 4, cube: false }, MaskPlace { start: 1023, side: 256, cube: true }] {
            let code = place.code() as u32 - 1;
            assert_eq!((code >> 4, 4 << (code >> 1 & 7), code & 1 == 1), (place.start, place.side, place.cube));
        }
    }

    #[test]
    fn a_light_has_masks_only_in_pairs() {
        let texture = |path: &str| openstar_vfs::m3::TextureRef { slot: None, path: path.into(), address: Default::default(), density: 1.0 };
        let light = |masks| Light { masks, ..beam() };
        let model = Model {
            lights: vec![light([Some(0), Some(1)]), light([Some(0), None]), light([Some(0), Some(2)])],
            textures: vec![texture("a"), texture("b"), texture("cube")],
            ..Default::default()
        };
        let place = |path: &str| Some(MaskPlace { start: u32::from(path == "b"), side: 64, cube: path == "cube" });
        let lights = ModelLights::of(&model, place).unwrap();
        assert_eq!(*lights.masks, [[9.0, 25.0], [0.0; 2], [0.0; 2]]);
        let blocks = lights.at(1200.0, Mat4::IDENTITY, &[Mat4::IDENTITY]);
        assert_eq!((blocks[0].ambient.w, blocks[0].colour.w, blocks[1].colour.w), (9.0, 25.0, 0.0));
    }

    #[test]
    fn a_props_colour_is_its_lights_too() {
        // The beam over the tutorial's hoverboard platform: 2 of a dim warm colour, not of white.
        let model = Model { lights: vec![beam()], ..Default::default() };
        let posed = ModelLights::of(&model, |_| None).unwrap().pose(1200.0, &[Mat4::IDENTITY]);
        let l = posed.at(Mat4::IDENTITY, Vec4::new(0.34, 0.25, 0.16, 0.5)).next().unwrap();
        assert!((l.colour.truncate() - Vec3::new(0.34, 0.05, 0.0)).length() < 1e-5);
        assert_eq!(l.position.w, 1.0);
        assert_eq!(posed.at(Mat4::IDENTITY, Vec4::new(1.0, 1.0, 1.0, 0.0)).count(), 0);
    }

    #[test]
    fn a_light_keeps_its_rooms() {
        let mut l = light_block(&beam(), 1200.0, Mat4::IDENTITY, &StateValue::DEFAULT).unwrap();
        assert_eq!((l.y.w, l.z.w), (65535.0, 65535.0));
        l.set_rooms(1 << 31 | 5);
        assert_eq!((l.y.w, l.z.w), (5.0, 32768.0));
    }

    #[test]
    fn a_light_fades_from_one_sequence_into_the_next() {
        let night = Light { intensity: vec![(0, 0.0), (3300, 0.0), (6633, 1.0), (9967, 1.0)], ..beam() };
        let at = |layers: &[crate::particles::Layer]| {
            light_state(&night, At { main: 0, layers }, &StateValue::DEFAULT).map(|l| l.intensity)
        };
        assert_eq!(at(&[(3300.0, 1.0)]), None);
        assert_eq!(at(&[(3300.0, 1.0), (6883.0, 0.25)]), Some(0.25));
        assert_eq!(at(&[(7700.0, 1.0)]), Some(1.0));
    }

    #[test]
    fn a_structures_light_is_a_models() {
        let placement = i3::Placement { position: [1.0, 2.0, 3.0], scale: [0.1; 3], rotation: [0.0, 0.0, 0.0, 1.0] };
        let light = i3::Light {
            name: String::new(),
            placement,
            sector: 0,
            portal: None,
            kind: 0,
            ambient: [0.0; 3],
            colour: [1.0, 0.5, 0.25],
            intensity: 2.0,
            shape: [0.0; 4],
            falloff: [0.0001, 0.01, 2.0, 8.0],
        };
        let l = structure_light(&light, Mat4::from_translation(Vec3::X), Vec3::splat(0.5).extend(0.5)).unwrap();
        assert_eq!((l.position, l.x.w), (Vec4::new(2.0, 2.0, 3.0, 1.0), 0.0));
        assert_eq!(l.colour.truncate(), Vec3::new(0.5, 0.25, 0.125));
        // Its scale, 0.1 in every file, does not shorten it.
        assert!((ramp([l.reach.z, l.reach.w], 5.0) - 0.5).abs() < 1e-5);
        assert_eq!(structure_light(&i3::Light { kind: 5, ..light }, Mat4::IDENTITY, Vec4::ONE), None);
    }
}
