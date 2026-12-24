//! The lights that models carry ([`openstar_vfs::m3::Light`]): what they are at a moment of the model's timeline, as
//! `scene.wgsl` `model_lights` takes them. `spec/rules/model-lights.md`.
//!
//! The PreGame stage's actors light its figures with theirs (`scene/stage.rs`). A light's masks are not drawn yet, so
//! a masked one shines as if it had none (**PROVISIONAL**).

use std::sync::Arc;

use glam::{Mat4, Vec3, Vec4};
use openstar_vfs::m3::{Light, LightKind, Model, RenderState};

use crate::backdrop::sample_scalar;
use crate::particles::{colour_track, render_states, At, StateValue};

/// How many lights a frame can have (`scene.wgsl` `MODEL_LIGHTS`).
pub const MAX_LIGHTS: usize = 32;

/// One light as `LightPS` takes it (cb0[7..16], `FUN_14025d7f0`), in world space instead of the camera's.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightBlock {
    /// Where it shines from; w: its intensity.
    pub position: Vec4,
    /// Which way (not for a point light); w: what a depth along -z is multiplied by for the way the light went.
    pub direction: Vec4,
    /// Its bone's axes, of length 1. x's w: the kind, 0 to 4 as in the file.
    pub x: Vec4,
    pub y: Vec4,
    pub z: Vec4,
    pub ambient: Vec4,
    pub colour: Vec4,
    /// Its edge, as two ramps `saturate(v · scale + bias)`: the first (xy), and the second axis's (zw).
    pub edge: Vec4,
    /// Its ramps over the distance: up from nothing nearby (xy) and down to nothing far off (zw).
    pub reach: Vec4,
}

/// The lights of a model and the render states of the bones they are on.
#[derive(Clone)]
pub struct ModelLights {
    lights: Arc<[Light]>,
    states: Arc<[RenderState]>,
    /// The render state of each light's bone.
    of: Arc<[u16]>,
}

impl ModelLights {
    /// `None` for a model without lights.
    pub fn of(model: &Model) -> Option<ModelLights> {
        let of = model.lights.iter().map(|l| model.bones.get(l.bone).map_or(u16::MAX, |b| b.render_state)).collect();
        (!model.lights.is_empty()).then(|| ModelLights {
            lights: model.lights.clone().into(),
            states: model.render_states.clone().into(),
            of,
        })
    }

    /// Those that shine at `time_ms` of the model's timeline, with the model at `world` and its bones' skinning
    /// matrices `skin` (`FUN_1402fc240`: the light sits on its bone as an attachment point does).
    pub fn at(&self, time_ms: f32, world: Mat4, skin: &[Mat4]) -> Vec<LightBlock> {
        let at = At { main: time_ms.max(0.0) as u32, layers: &[] };
        let states = render_states(&self.states, at, None, StateValue::DEFAULT);
        let shining = self.lights.iter().zip(self.of.iter()).filter_map(|(light, &state)| {
            let state = states.get(usize::from(state)).unwrap_or(&StateValue::DEFAULT);
            let bone = skin.get(light.bone)?;
            state.visible.then(|| light_block(light, time_ms, world * *bone, state)).flatten()
        });
        shining.collect()
    }
}

/// `light` at `time_ms`, its bone standing at `at`: `None` when it is too dim to be drawn (`0x1402605d7`).
fn light_block(light: &Light, time_ms: f32, at: Mat4, state: &StateValue) -> Option<LightBlock> {
    let value = |track: &[(u32, f32)], default: f32| sample_scalar(track, time_ms).unwrap_or(default);
    let zero = |track: &[(u32, f32)]| value(track, 0.0);
    let intensity = value(&light.intensity, 1.0) * state.opacity;
    if intensity < 1e-5 {
        return None;
    }
    // The three axes are divided by the length of z, and the distances with them.
    let [x, y, z] = [at.x_axis, at.y_axis, at.z_axis].map(|a| a.truncate());
    let scale = z.length_recip();
    let (origin, unit) = (at.w_axis.truncate(), z * scale);
    let (origin, direction) = match light.kind {
        LightKind::Point => (origin, (-unit).extend(1.0)),
        LightKind::Cone | LightKind::Pyramid => (origin + z * zero(&light.tip), (-unit).extend(1.0)),
        LightKind::Cylinder | LightKind::Box => {
            let [sx, sy] = [0, 1].map(|i| zero(&light.slant[i]).tan());
            let d = (y * sy + x * sx - z).normalize_or(-unit);
            (origin, d.extend(-1.0 / d.dot(unit)))
        }
    };
    let [e0, e1, e2, e3] = [0, 1, 2, 3].map(|i| zero(&light.edge[i]));
    let edge = match light.kind {
        LightKind::Point => [0.0; 4],
        LightKind::Cone => [cone_edge(e0, e1), [0.0; 2]].concat().try_into().unwrap(),
        LightKind::Pyramid => [cone_edge(e0, e1), cone_edge(e2, e3)].concat().try_into().unwrap(),
        LightKind::Cylinder => [falling(e0, e1, scale), [0.0; 2]].concat().try_into().unwrap(),
        LightKind::Box => [falling(e0, e1, scale), falling(e2, e3, scale)].concat().try_into().unwrap(),
    };
    let ([n0, n1], [f0, f1]) = ([0, 1].map(|i| zero(&light.near[i])), [0, 1].map(|i| zero(&light.far[i])));
    let ([a, b], [c, d]) = (rising(n0, n1, scale), falling(f0, f1, scale));
    let colour = |track: &[(u32, [u8; 4])], default: Vec3| {
        let c = if track.is_empty() { default } else { colour_track(track, time_ms).truncate() };
        (c * state.colour.truncate()).extend(0.0)
    };
    Some(LightBlock {
        position: origin.extend(intensity),
        direction,
        x: (x * scale).extend(light.kind as u32 as f32),
        y: (y * scale).extend(0.0),
        z: unit.extend(0.0),
        ambient: colour(&light.ambient, Vec3::ZERO),
        colour: colour(&light.colour, Vec3::ONE),
        edge: Vec4::from_array(edge),
        reach: Vec4::new(a, b, c, d),
    })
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
}
