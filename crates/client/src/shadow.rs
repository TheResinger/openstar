//! The sun shadows' geometry (`spec/rules/sun-shadows.md`): where the client's one shadow map lies for a camera, how
//! the light pass reads it, and what can cast into it. The map is drawn by `scene/shadow_pass.rs`.
//!
//! The light does not follow the sky's sun: `FUN_14036f190` shears everything along one fixed direction, onto a map
//! whose texels lie on the ground's plane and keep their places in the world as the camera moves.

use glam::{Mat4, Vec3, Vec4};
use openstar_vfs::m3::Material;

use crate::backdrop::CameraPose;

/// Toward the light, whatever the sky and the time of day (`DAT_140c7ac50`, set once by the initialiser at
/// `0x14093d470`).
pub const TO_LIGHT: Vec3 = Vec3::new(-0.5, std::f32::consts::FRAC_1_SQRT_2, -0.5);
/// The depth the map is fitted to, from the near plane, and the distance its shadows fade out at with a map of
/// [`REFERENCE_SIZE`] texels.
const REACH: f32 = 32.0;
/// `lod.shadowMapSize`'s default. A map of another size keeps the texels' size in the world, so it covers more or less.
const REFERENCE_SIZE: f32 = 2048.0;
/// The highest the map's near side is put (`DAT_140c7ac74`).
const HIGHEST: f32 = 32768.0;

/// `draw.shadows` and `lod.shadowMapSize`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShadowSettings {
    pub on: bool,
    pub map_size: u32,
}

impl Default for ShadowSettings {
    fn default() -> Self {
        ShadowSettings { on: true, map_size: REFERENCE_SIZE as u32 }
    }
}

/// The smallest sphere on the view axis around the part of the view between depths `near` and `far`: its centre's
/// depth and its radius. `corner` is the squared tangent of the angle from the axis to a corner of the view.
fn slice_sphere(corner: f32, near: f32, far: f32) -> (f32, f32) {
    let depth = (corner * (far * far - near * near) + far * far - near * near) * 0.5 / (far - near);
    if depth <= near {
        (near, (corner * near * near).sqrt())
    } else if depth >= far {
        (far, (corner * far * far).sqrt())
    } else {
        (depth, (corner * near * near + (depth - near) * (depth - near)).sqrt())
    }
}

/// `x` down to a multiple of `step`.
fn snapped(x: f32, step: f32) -> f32 {
    (x / step).floor() * step
}

/// Where the shadow map lies this frame.
#[derive(Debug, Clone, Copy)]
pub struct ShadowFit {
    /// World to the map's clip space (0..1 depth, 0 toward the light).
    pub view_proj: Mat4,
    pub eye: Vec3,
    pub map_size: u32,
    /// The sphere around every point that can be read as shadowed: in view, and before the fade's end.
    receivers: (Vec3, f32),
}

impl ShadowFit {
    /// The fit `FUN_14036f190` makes for a view of `aspect` from `near`, with `lod.viewDistance` at `view_distance`.
    pub fn new(camera: &CameraPose, aspect: f32, near: f32, view_distance: f32, map_size: u32) -> ShadowFit {
        let tan_y = (camera.fov_for_aspect(aspect) * 0.5).tan();
        let tan_x = tan_y * aspect;
        let corner = tan_x * tan_x + tan_y * tan_y;
        let size = map_size.max(1) as f32;
        let (depth, radius) = slice_sphere(corner, near, REACH);
        let centre = camera.eye + camera.forward * depth;

        let width = 2.0 * radius / TO_LIGHT.y * (size / REFERENCE_SIZE);
        let texel = width / size;
        // The texels stay put in the world: the centre's shadow on the plane y = 0 is moved onto their grid.
        let on_plane = centre - TO_LIGHT * (centre.y / TO_LIGHT.y);
        let centre = centre
            + Vec3::new(snapped(on_plane.x, texel) - on_plane.x, 0.0, snapped(on_plane.z, texel) - on_plane.z);

        let level = (TO_LIGHT.x * TO_LIGHT.x + TO_LIGHT.z * TO_LIGHT.z).sqrt();
        let top = ((radius * std::f32::consts::SQRT_2 + view_distance) * TO_LIGHT.y / level)
            .min(HIGHEST)
            .max(centre.y + radius);
        let bottom = centre.y - radius;
        // A point is its place on the map's plane (world X, and world Z down the map) and how far along the light.
        let from_light = Mat4::from_cols(
            Vec4::X,
            Vec4::NEG_Z,
            TO_LIGHT.extend(0.0),
            centre.extend(1.0),
        );
        let scale = 1.0 / (bottom - top);
        let projection = Mat4::from_cols(
            Vec4::new(2.0 / width, 0.0, 0.0, 0.0),
            Vec4::new(0.0, 2.0 / width, 0.0, 0.0),
            Vec4::new(0.0, 0.0, scale, 0.0),
            Vec4::new(0.0, 0.0, scale * (centre.y - top), 1.0),
        );
        let reach = fade_distance(map_size);
        let (seen, seen_radius) = slice_sphere(corner, near.min(reach * 0.5), reach);
        // The map's shadows are gone at `reach` from the eye, measured all round (`sun_shadow` fades by the squared
        // distance), so nothing farther receives them. In a wide view the slice's sphere is far larger than that:
        // at 120 degrees it is over three times the reach, and took in every caster of a town.
        let receivers = if seen_radius > reach { (camera.eye, reach) } else { (camera.eye + camera.forward * seen, seen_radius) };
        ShadowFit {
            view_proj: projection * from_light.inverse(),
            eye: camera.eye,
            map_size,
            receivers,
        }
    }

    /// Whether what is inside this sphere can shadow anything seen: it meets the receivers' sphere drawn out toward
    /// the light. The client draws all that the whole map holds; the rest of it is never read.
    pub fn casts(&self, centre: Vec3, radius: f32) -> bool {
        let (receivers, reach) = self.receivers;
        let to = centre - receivers;
        let along = to.dot(TO_LIGHT).max(0.0);
        (to - TO_LIGHT * along).length_squared() <= (reach + radius) * (reach + radius)
    }

    /// The constants the scene's shader reads the map with (`scene.wgsl` `Lighting.shadow`): the rows that take a
    /// world position to the map's texture coordinates and depth (`LightSunSkyPS` cb1[11..13]); the eye, with the
    /// fade's scale (cb1[14].w); and a texel's size (cb1[14].x and z), with 1 for a map in use.
    ///
    /// The client's rows also shift by half a texel, for its render targets' pixel centres; ours are where Vulkan has
    /// them.
    pub fn constants(&self) -> [[f32; 4]; 5] {
        let to_texture = Mat4::from_cols(
            Vec4::new(0.5, 0.0, 0.0, 0.0),
            Vec4::new(0.0, -0.5, 0.0, 0.0),
            Vec4::Z,
            Vec4::new(0.5, 0.5, 0.0, 1.0),
        ) * self.view_proj;
        let reach = fade_distance(self.map_size);
        [
            to_texture.row(0).to_array(),
            to_texture.row(1).to_array(),
            to_texture.row(2).to_array(),
            self.eye.extend(1.0 / (reach * reach)).to_array(),
            [1.0 / self.map_size as f32, 0.0, 0.0, 1.0],
        ]
    }
}

/// How far from the eye the map's shadows have gone: `FUN_14025e8c0` scales the squared distance by 2 / size, so 32
/// for 2048 texels, and the shader fades by the square of that.
pub fn fade_distance(map_size: u32) -> f32 {
    (REACH * REACH * map_size as f32 / REFERENCE_SIZE).sqrt()
}

/// Whether a submesh with `flags` is drawn into the shadow map (`FUN_140310f70` with its shadow flag 4): not one flagged
/// out of it (0x08; whether the colour pass draws it, 0x02, does not matter), and of a material that goes to the first of the draw lists, the only
/// one the pass draws (`FUN_140361170`).
pub fn submesh_casts(flags: u8, material: Option<&Material>) -> bool {
    if flags & 0x08 != 0 {
        return false;
    }
    // Forward materials (0x2) and the translucent blends are listed elsewhere.
    material.is_none_or(|m| m.flags & 0x2 == 0 && matches!(m.blend, 0 | 1 | 7))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera(eye: Vec3, forward: Vec3) -> CameraPose {
        CameraPose { eye, forward: forward.normalize(), up: Vec3::Y, fov_y: 1.0 }
    }

    fn fit(eye: Vec3, size: u32) -> ShadowFit {
        ShadowFit::new(&camera(eye, Vec3::new(0.3, -0.3, -1.0)), 16.0 / 9.0, 0.25, 640.0, size)
    }

    /// Texture coordinates and depth of `p`, by the shader's rows.
    fn on_map(f: &ShadowFit, p: Vec3) -> Vec3 {
        let rows = f.constants();
        Vec3::from_array([0, 1, 2].map(|i| Vec4::from_array(rows[i]).dot(p.extend(1.0))))
    }

    #[test]
    fn a_slice_is_held_by_its_sphere() {
        for corner in [0.05, 0.5, 1.4] {
            let (depth, radius) = slice_sphere(corner, 0.25, 32.0);
            for z in [0.25f32, 32.0] {
                let corner_distance = (corner * z * z + (depth - z) * (depth - z)).sqrt();
                assert!(corner_distance <= radius * 1.0001, "{corner} {z}: {corner_distance} > {radius}");
            }
        }
        // Wide views are held by the far side's own circle.
        assert_eq!(slice_sphere(1.4, 0.25, 32.0).0, 32.0);
    }

    #[test]
    fn a_wide_view_takes_no_caster_past_the_reach() {
        let eye = Vec3::new(-3629.0, -905.0, -6216.0);
        let forward = Vec3::new(0.0, 0.0, -1.0);
        let wide = CameraPose { eye, forward, up: Vec3::Y, fov_y: 120f32.to_radians() };
        let f = ShadowFit::new(&wide, 16.0 / 9.0, 0.25, 640.0, 2048);
        let reach = fade_distance(2048);
        // Level with the eye and off to the side, where the wide view's corner would be: out of every receiver's way.
        let side = Vec3::X.cross(TO_LIGHT).normalize();
        assert!(!f.casts(eye + side * (reach + 3.0), 1.0));
        assert!(f.casts(eye + side * (reach - 1.0), 1.0));
        // Toward the light it still casts, however far.
        assert!(f.casts(eye + TO_LIGHT * 200.0, 1.0));
    }

    #[test]
    fn a_point_falls_on_the_map_with_what_shades_it() {
        let f = fit(Vec3::new(-3629.0, -905.0, -6216.0), 2048);
        let ground = Vec3::new(-3625.0, -911.0, -6230.0);
        let above = ground + TO_LIGHT * 20.0;
        let (a, b) = (on_map(&f, ground), on_map(&f, above));
        assert!((a - b).truncate().length() < 1e-4, "{a} {b}");
        assert!(b.z < a.z, "nearer the light is nearer in the map");
        assert!((0.0..1.0).contains(&a.z) && (0.0..1.0).contains(&b.z));
        assert!((0.0..1.0).contains(&a.x) && (0.0..1.0).contains(&a.y));
    }

    #[test]
    fn the_texels_stay_put_as_the_camera_moves() {
        let p = Vec3::new(-3625.0, -911.0, -6230.0);
        // On the plane y = 0 the map's texels are a grid of the world's: a point's place in its texel does not change.
        let within = |eye: Vec3| {
            let at = on_map(&fit(eye, 2048), p) * 2048.0;
            (at.x.rem_euclid(1.0), at.y.rem_euclid(1.0))
        };
        let near = |a: f32, b: f32| (a - b).abs().min(1.0 - (a - b).abs()) < 0.08;
        let (ax, ay) = within(Vec3::new(-3629.0, -905.0, -6216.0));
        for step in [0.013, 0.31, 1.77] {
            let (bx, by) = within(Vec3::new(-3629.0 + step, -905.0, -6216.0 - step * 0.7));
            assert!(near(ax, bx) && near(ay, by), "{step}: {ax} {ay} / {bx} {by}");
        }
    }

    #[test]
    fn a_larger_map_covers_more_with_texels_as_large() {
        let width = |size| 2.0 / fit(Vec3::ZERO, size).view_proj.x_axis.x;
        assert!((width(4096) / width(2048) - 2.0).abs() < 1e-3);
        assert!((width(1024) / width(2048) - 0.5).abs() < 1e-3);
        assert_eq!(fade_distance(2048), 32.0);
        assert!((fade_distance(4096) - 45.25).abs() < 0.01);
        assert_eq!(fit(Vec3::ZERO, 2048).constants()[3][3], 1.0 / 1024.0);
    }

    #[test]
    fn what_stands_toward_the_light_casts_and_what_stands_away_does_not() {
        let f = fit(Vec3::ZERO, 2048);
        let (receivers, reach) = f.receivers;
        assert!(f.casts(receivers, 0.0));
        assert!(f.casts(receivers + TO_LIGHT * 300.0, 1.0));
        assert!(!f.casts(receivers - TO_LIGHT * (reach + 2.0), 1.0));
        let aside = Vec3::new(TO_LIGHT.z, 0.0, -TO_LIGHT.x).normalize();
        assert!(!f.casts(receivers + TO_LIGHT * 50.0 + aside * (reach + 2.0), 1.0));
        assert!(f.casts(receivers + TO_LIGHT * 50.0 + aside * (reach + 2.0), 3.0));
    }

    #[test]
    fn only_solid_submeshes_cast() {
        let material = |blend, flags| Material { blend, flags, ..Default::default() };
        assert!(submesh_casts(0, None));
        for (blend, casts) in [(0, true), (1, true), (2, false), (3, false), (4, false), (7, true)] {
            assert_eq!(submesh_casts(0, Some(&material(blend, 0))), casts, "blend {blend}");
        }
        assert!(!submesh_casts(0, Some(&material(0, 0x2))));
        // Kept out of the colour pass, a stand-in still casts; kept out of the shadows, nothing does.
        assert!(submesh_casts(0x02, None));
        assert!(!submesh_casts(0x08, None));
    }
}
