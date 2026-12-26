//! The world's fog (`spec/rules/fog.md`): the constants its shader (`fog.wgsl`) works from, and the land past the view
//! distance, which shows in the fog's colour alone.

use openstar_vfs::area;
use openstar_vfs::sky::fog::{Gradient, SkyFog, FOG_BANDS, FOG_BAND_HEIGHTS};

use super::*;
use crate::world::{FarTile, TileId};

const FOG_WGSL: &str = include_str!("../fog.wgsl");

/// `source` with the fog's functions, which read their constants from `block`.
pub(super) fn with_fog(source: &str, block: &str) -> String {
    format!("{source}\n{}", FOG_WGSL.replace("FOG_BLOCK", block))
}

/// vec4s of [`FogBlock`].
pub(super) const FOG_VEC4: usize = std::mem::size_of::<FogBlock>() / 16;

/// The view distance's share at which the fade to nothing but fog begins (`FUN_140367b30`).
const FADE_FROM: f32 = 0.75;
/// Where the farthest land's colour starts to turn past the view distance, the diagonal of a `_Low` cell, and where it
/// has turned (`FUN_140362750`: 256 × √2, and `DAT_140c44204`).
const LAND_TURN_FROM: f32 = area::LOW_CELL_SIZE * std::f32::consts::SQRT_2;
const LAND_TURNED: f32 = 2048.0;

/// `fog.wgsl` `Fog`: the fog, and the bands of the sky's own dome. All zeros is no fog and a dome with its light alone.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct FogBlock {
    sh: [[f32; 4]; SH_COEFFICIENTS],
    bands: [[f32; 4]; FOG_BANDS],
    heights: [[f32; 4]; FOG_BANDS / 4],
    up: [f32; 4],
    eye: [f32; 4],
    focus: [f32; 4],
    curve: [f32; 4],
    horizon: [f32; 4],
    land: [f32; 4],
    sky_up: [f32; 4],
    sky_bands: [[f32; 4]; FOG_BANDS],
}

/// The heights of the dome's rings as the shader has them.
fn band_heights() -> [[f32; 4]; FOG_BANDS / 4] {
    std::array::from_fn(|i| std::array::from_fn(|k| FOG_BAND_HEIGHTS[4 * i + k]))
}

impl FogBlock {
    /// The same without the fog.
    pub fn clear(mut self) -> FogBlock {
        self.eye[3] = 0.0;
        self
    }

    /// No fog, and a dome with this gradient added to its light.
    pub fn dome(sky: &Gradient) -> FogBlock {
        FogBlock { heights: band_heights(), ..FogBlock::default() }.with_sky(sky)
    }

    /// The same with the gradient of the sky's dome.
    pub fn with_sky(mut self, sky: &Gradient) -> FogBlock {
        let [x, y, z] = sky.up;
        (self.sky_up, self.sky_bands) = ([x, y, z, 0.0], sky.bands);
        self
    }

    /// `fog` seen from `eye` by a camera that looks at `focus`, with the land's detail drawn out to `view_distance` and its
    /// shape to `far_distance` (`lod.viewDistance`, `lod.farFogDistance`).
    pub fn new(fog: &SkyFog, eye: Vec3, focus: Vec3, view_distance: f32, far_distance: f32) -> FogBlock {
        let [fade, fade_bias] = ramp(FADE_FROM * view_distance, view_distance);
        let [turn, turn_bias] = ramp(view_distance + LAND_TURN_FROM, LAND_TURNED);
        let [x, y] = curve(fog.start, fog.end);
        FogBlock {
            sh: fog.sh.map(|[r, g, b]| [r, g, b, 0.0]),
            bands: fog.gradient.bands,
            heights: band_heights(),
            up: [fog.gradient.up[0], fog.gradient.up[1], fog.gradient.up[2], fog.sky_fog],
            eye: eye.extend(1.0).to_array(),
            focus: [focus.x, focus.z, fade, fade_bias],
            curve: [x, y, 0.0, 0.0],
            horizon: fog.horizon.map(|c| 2.0 * c),
            land: [turn, turn_bias, view_distance, far_distance],
            ..FogBlock::default()
        }
    }
}

/// The scale and offset of a ramp from 0 at `from` to 1 at `to`, zeros where it does not rise (`FUN_140262750`).
fn ramp(from: f32, to: f32) -> [f32; 2] {
    if from >= to {
        return [0.0; 2];
    }
    let scale = 1.0 / (to - from);
    [scale, -from * scale]
}

/// The exponent and the scale of the fog's distance curve (`FUN_140262750`): `(2^(d² x) − 1) y`, which passes about its
/// half midway between `start` and `end` and reaches 1 at `end`. Zeros, no fog, when the end is not past the start.
fn curve(start: f32, end: f32) -> [f32; 2] {
    if end <= start {
        return [0.0; 2];
    }
    let middle = 0.5 * (start + end);
    let x = -1.0 / (middle * middle);
    [x, 1.0 / ((end * end * x).exp2() - 1.0)]
}

/// The land over one tile's square past the view distance.
pub(super) struct FarLand {
    pub mesh: Mesh,
    centre: Vec3,
    radius: f32,
}

impl FarLand {
    /// Whether any of it is in `frustum` and past `view_distance` of `focus`, where it is drawn.
    pub fn shows(&self, tile: TileId, focus: Vec3, view_distance: f32, frustum: &Frustum) -> bool {
        let farthest = |index: u8, c: f32| {
            let near = area::tile_origin(index);
            (near - c).abs().max((near + area::TILE_SIZE - c).abs())
        };
        let (x, z) = (farthest(tile.0, focus.x), farthest(tile.1, focus.z));
        x * x + z * z >= view_distance * view_distance && frustum.intersects_sphere(self.centre, self.radius)
    }
}

/// The dome that lays the fog over the sky ([`build_dome_mesh`]'s, blended): the client's `fogSkyPS` pass, a quad of the
/// fog map (`FUN_140262160`).
pub(super) fn build_sky_fog_mesh(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    shared: &SharedSets,
) -> Result<Mesh> {
    let mut mesh = build_dome_mesh(device, allocator, shared)?;
    std::mem::swap(&mut mesh.opaque_draws, &mut mesh.alpha_draws);
    Ok(mesh)
}

impl Scene {
    /// Where the camera looks at, from which the far fade and the far land are measured.
    pub fn set_world_focus(&mut self, focus: Vec3) {
        if let Some(w) = &mut self.world {
            w.focus = focus;
        }
    }

    /// Add the far land over one tile's square.
    pub fn world_add_far(&mut self, tile: &FarTile) {
        if self.world.is_none() || tile.indices.is_empty() {
            return;
        }
        let shared = self.shared_sets();
        let (device, allocator, pool) = (&self.device, &self.allocator, self.command_pool);
        let mesh = (|| {
            let mut mesh = build_dome_mesh(device, allocator, &shared)?;
            let vertices = device_buffer(
                device, allocator, pool, bytemuck_cast(&tile.gpu_vertices.0), vk::BufferUsageFlags::VERTEX_BUFFER,
                "world.far.vertices",
            );
            let indices = device_buffer(
                device, allocator, pool, bytemuck_cast(&tile.indices), vk::BufferUsageFlags::INDEX_BUFFER,
                "world.far.indices",
            );
            let (mut vertices, mut indices) = match (vertices, indices) {
                (Ok(v), Ok(i)) => (v, i),
                (v, i) => {
                    mesh.destroy(device, allocator);
                    let (mut made, mut error) = (Vec::new(), None);
                    for b in [v, i] {
                        b.map_or_else(|e| error = Some(e), |b| made.push(b));
                    }
                    super::upload::discard(device, allocator, made, Vec::new());
                    return Err(error.unwrap_or_else(|| anyhow!("no buffer")));
                }
            };
            std::mem::swap(&mut mesh.vertex_buffer, &mut vertices);
            std::mem::swap(&mut mesh.index_buffer, &mut indices);
            free_buffer(device, allocator, &mut vertices);
            free_buffer(device, allocator, &mut indices);
            mesh.opaque_draws[0].index_count = tile.indices.len() as u32;
            (mesh.dome, mesh.far_land) = (false, true);
            Ok(mesh)
        })();
        let mesh = match mesh {
            Ok(mesh) => mesh,
            Err(e) => {
                crate::gpu_memory::log_failure("world: far land of tile", &format!("{:02x}{:02x}", tile.id.1, tile.id.0), &e);
                return;
            }
        };
        let [low, high] = tile.heights;
        let half = 0.5 * area::TILE_SIZE;
        let centre = Vec3::new(area::tile_origin(tile.id.0) + half, 0.5 * (low + high), area::tile_origin(tile.id.1) + half);
        let radius = Vec3::new(half, 0.5 * (high - low), half).length();
        let Some(w) = &mut self.world else { return };
        if let Some(old) = w.far_land.insert(tile.id, FarLand { mesh, centre, radius }) {
            w.retired_meshes.push((FRAMES_IN_FLIGHT + 1, old.mesh));
        }
    }

    /// Drop the far land over `tile`'s square.
    pub fn world_remove_far(&mut self, tile: TileId) {
        let Some(w) = &mut self.world else { return };
        if let Some(old) = w.far_land.remove(&tile) {
            w.retired_meshes.push((FRAMES_IN_FLIGHT + 1, old.mesh));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `fog.wgsl` `fog_curve` and `fog_both`, for what is in the G-buffer.
    fn amount(b: &FogBlock, distance: f32, density: f32, flat: f32) -> f32 {
        let [x, y, ..] = b.curve;
        let near = ((density * (distance * distance + distance) * x).exp2() * y - y).clamp(0.0, 1.0);
        let far = (flat * b.focus[2] + b.focus[3]).clamp(0.0, 1.0);
        near + far * (1.0 - near)
    }

    fn block(start: f32, end: f32) -> FogBlock {
        let fog = SkyFog { start, end, ..SkyFog::default() };
        FogBlock::new(&fog, Vec3::ZERO, Vec3::ZERO, 640.0, 1536.0)
    }

    #[test]
    fn the_fog_thickens_with_the_distance() {
        let b = block(50.0, 700.0);
        assert_eq!(amount(&b, 0.0, 1.0, 0.0), 0.0);
        // Midway between the two, 375, 2^-1 is left: a half and what the scale adds.
        let middle = amount(&b, 375.0, 1.0, 0.0);
        assert!((middle - 0.55).abs() < 0.01, "{middle}");
        assert!(amount(&b, 700.0, 1.0, 0.0) > 0.999);
        assert!(amount(&b, 100.0, 1.0, 0.0) < 0.06);
        // A thin band of the dome holds less of it.
        assert!(amount(&b, 375.0, 0.25, 0.0) < 0.2);
    }

    #[test]
    fn the_view_distance_ends_in_fog() {
        // No range, no fog but the fade at the end of the view distance.
        let b = block(700.0, 700.0);
        assert_eq!(amount(&b, 400.0, 1.0, 400.0), 0.0);
        assert!((amount(&b, 560.0, 1.0, 560.0) - 0.5).abs() < 1e-5);
        assert!((amount(&b, 640.0, 1.0, 640.0) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn the_farthest_land_turns_to_the_horizon() {
        let turn = |view: f32, at: f32| {
            let b = FogBlock::new(&SkyFog::default(), Vec3::ZERO, Vec3::ZERO, view, 1536.0);
            (at * b.land[0] + b.land[1]).clamp(0.0, 1.0)
        };
        assert_eq!(turn(640.0, 1000.0), 0.0);
        assert!((turn(640.0, 2048.0) - 1.0).abs() < 1e-5);
        assert!((turn(640.0, 1536.0) - 0.51).abs() < 0.01);
        assert_eq!(FogBlock::new(&SkyFog::default(), Vec3::ZERO, Vec3::ZERO, 640.0, 0.0).horizon, [1.0; 4]);
    }

    #[test]
    fn no_block_is_no_fog() {
        assert_eq!(FogBlock::default().eye[3], 0.0);
        // Nor does a stage's sky, whose dome has its bands at the rings' heights.
        let bands = Gradient { bands: [[0.0, 0.1, 0.2, 1.0]; FOG_BANDS], ..Gradient::default() };
        let dome = FogBlock::dome(&bands);
        assert_eq!((dome.eye[3], dome.sky_bands[7], dome.sky_up[1]), (0.0, [0.0, 0.1, 0.2, 1.0], 1.0));
        assert_eq!(dome.heights, block(0.0, 0.0).heights);
        assert_eq!((block(50.0, 700.0).eye[3], block(50.0, 700.0).clear().eye[3]), (1.0, 0.0));
        assert_eq!(FOG_VEC4, 52);
    }
}
