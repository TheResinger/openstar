//! The water of the world (`spec/rules/water.md`): the tables that describe it, how its layers move, the fog in each
//! kind of it, and a tile's sheets laid out for drawing. [`crate::scene`] draws them (`scene/water_pass.rs`).

use std::collections::HashMap;
use std::sync::Arc;

use glam::Vec3;
use openstar_vfs::area::{Area, WaterMesh, WaterPoint};
use openstar_vfs::sky::fog::{Liquid, SkyFog};
use openstar_vfs::tbl::Tbl;
use openstar_vfs::FileSystem;

const DB: &str = "ClientData://DB";

/// The most rows of `WorldWaterLayer.tbl` and `WorldWaterFog.tbl` the shader has room for (`water.wgsl`); build 16042
/// has 84 and 12. The first layer is none at all.
pub const MAX_LAYERS: usize = 128;
pub const MAX_FOGS: usize = 16;

/// A `WorldWaterLayer.tbl` row: a pair of textures and how they move over the surface.
#[derive(Debug, Clone, Default, PartialEq)]
struct Layer {
    colour: String,
    normal: String,
    scale: f32,
    rotation: f32,
    speed: f32,
    osc_frequency: f32,
    osc_magnitude: f32,
    osc_rotation: f32,
    osc_phase: f32,
    osc_min_weight: f32,
    osc_max_weight: f32,
    osc_weight_phase: f32,
    material_blend: f32,
}

/// Where a layer has got to: `water.wgsl` `Layer`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LayerState {
    /// Its two rows of the texture transform; w of the first: how much of it there is.
    pub u: [f32; 4],
    /// w: its share of the second lighting material.
    pub v: [f32; 4],
}

impl Layer {
    /// The layer `ms` milliseconds into the world's clock (`FUN_140375160`, `FUN_140375590`): it scrolls along v, and
    /// swings about that along a direction of its own while its weight swings between two.
    fn state(&self, ms: u32) -> LayerState {
        // Both clocks go round in whole milliseconds; without a speed they stand.
        let clock = |per_second: f32, turn: f32| {
            let round = if per_second == 0.0 { 1 } else { (turn / per_second.abs()) as u32 };
            (ms % round.max(1)) as f32 * 0.001
        };
        let scroll_speed = self.speed * self.scale;
        let scroll = clock(scroll_speed, 1000.0) * scroll_speed;
        let swing = clock(self.osc_frequency, 1000.0 * std::f32::consts::TAU) + self.osc_weight_phase + self.osc_phase;
        let (sin, cos) = (swing * self.osc_frequency).sin_cos();
        let (toward_u, toward_v) = self.osc_rotation.sin_cos();
        let (s, c) = self.rotation.sin_cos();
        let weight = self.osc_min_weight + (self.osc_max_weight - self.osc_min_weight) * (cos + 1.0) * 0.5;
        LayerState {
            u: [self.scale * c, -self.scale * s, -sin * self.osc_magnitude * toward_u, weight],
            v: [self.scale * s, self.scale * c, -scroll - sin * self.osc_magnitude * toward_v, self.material_blend],
        }
    }

    /// How fast its picture goes over the texture coordinates at that time, u and v a second (layer `+0x60`,
    /// `0x14037567d` to `0x1403756ce`): what the scroll and the swing add up to, before the scale and the turn.
    fn flow(&self, ms: u32) -> [f32; 2] {
        if self.scale == 0.0 {
            return [0.0; 2];
        }
        let round = if self.osc_frequency == 0.0 { 1 } else { (1000.0 * std::f32::consts::TAU / self.osc_frequency.abs()) as u32 };
        let swing = (ms % round.max(1)) as f32 * 0.001 + self.osc_weight_phase + self.osc_phase;
        let swinging = (swing * self.osc_frequency).cos() * self.osc_magnitude * self.osc_frequency;
        let (toward_u, toward_v) = self.osc_rotation.sin_cos();
        let (u, v) = (swinging * toward_u, swinging * toward_v + self.speed * self.scale);
        let (s, c) = self.rotation.sin_cos();
        [(c * u + s * v) / self.scale, (c * v - s * u) / self.scale]
    }
}

/// A `WorldWaterFog.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct FogRow {
    /// Where the fog in the water starts and ends, and where it starts to dim and is done, seen from above.
    above: [f32; 4],
    /// The same from under water.
    under: [f32; 4],
    /// Which of the sky's liquids it is.
    colour: usize,
}

/// The fog in one kind of water: `water.wgsl` `WaterFog`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct WaterFog {
    /// The exponents and scales of the fog's curve and of the dimming's, seen from above.
    pub above: [f32; 4],
    pub under: [f32; 4],
    pub colour: [f32; 4],
    pub dim: [f32; 4],
}

/// The exponent and scale of water's fog over a range (`FUN_140254390`): `(2^(d x) - 1) y`, which reaches 1 at the end.
/// The air's is over the distance squared (`scene/fog.rs`). Zeros, no fog, when the end is not past the start.
fn curve(start: f32, end: f32) -> [f32; 2] {
    if end <= start {
        return [0.0; 2];
    }
    let x = -2.0 / (start + end);
    [x, 1.0 / ((end * x).exp2() - 1.0)]
}

fn along([x, y]: [f32; 2], distance: f32) -> f32 {
    ((distance * x).exp2() * y - y).clamp(0.0, 1.0)
}

impl FogRow {
    fn fog(&self, liquid: &Liquid, eye_under: bool) -> WaterFog {
        let curves = |[start, end, dim_start, dim_end]: [f32; 4]| {
            let ([x, y], [dx, dy]) = (curve(start, end), curve(dim_start, dim_end));
            [x, y, dx, dy]
        };
        // The colour is dimmed as much as what lies at the fog's end (`FUN_1402564a0`).
        let range = if eye_under { self.under } else { self.above };
        let dimmed = along(curve(range[2], range[3]), range[1]);
        let colour = std::array::from_fn(|i| (liquid.colour[i] * (1.0 + (liquid.dim[i] - 1.0) * dimmed)).clamp(0.0, 1.0));
        WaterFog { above: curves(self.above), under: curves(self.under), colour, dim: liquid.dim.map(|c| c.clamp(0.0, 1.0)) }
    }
}

/// `WorldWaterType.tbl`, `WorldWaterLayer.tbl` and `WorldWaterFog.tbl`.
#[derive(Debug, Default)]
pub struct WaterTables {
    layers: Vec<Layer>,
    layer_index: HashMap<u32, u32>,
    fogs: Vec<FogRow>,
    /// By `WorldWaterType` id: which of `fogs`, and whether it is a lake's or a river's (`SurfaceType` 1), not the sea's.
    types: HashMap<u32, (u32, bool)>,
    /// `WorldWaterType.particleFile`, what drifts in each kind that has something.
    motes: HashMap<u32, Arc<str>>,
}

impl WaterTables {
    pub fn load(fs: &FileSystem) -> WaterTables {
        let mut tables = WaterTables { layers: vec![Layer::default()], ..WaterTables::default() };
        rows(fs, "WorldWaterLayer", |row| {
            if tables.layers.len() == MAX_LAYERS {
                return;
            }
            tables.layer_index.insert(row.uint("ID"), tables.layers.len() as u32);
            tables.layers.push(Layer {
                colour: row.string("RippleColorTex"),
                normal: row.string("RippleNormalTex"),
                scale: row.float("Scale"),
                rotation: row.float("Rotation"),
                speed: row.float("Speed"),
                osc_frequency: row.float("OscFrequency"),
                osc_magnitude: row.float("OscMagnitude"),
                osc_rotation: row.float("OscRotation"),
                osc_phase: row.float("OscPhase"),
                osc_min_weight: row.float("OscMinLayerWeight"),
                osc_max_weight: row.float("OscMaxLayerWeight"),
                osc_weight_phase: row.float("OscLayerWeightPhase"),
                material_blend: row.float("materialBlend"),
            });
        });
        let mut fog_index = HashMap::new();
        rows(fs, "WorldWaterFog", |row| {
            if tables.fogs.len() == MAX_FOGS {
                return;
            }
            fog_index.insert(row.uint("ID"), tables.fogs.len() as u32);
            tables.fogs.push(FogRow {
                above: ["fogStart", "fogEnd", "modStart", "modEnd"].map(|c| row.float(c)),
                under: ["fogStartUW", "fogEndUW", "modStartUW", "modEndUW"].map(|c| row.float(c)),
                colour: row.uint("skyColorIndex") as usize,
            });
        });
        rows(fs, "WorldWaterType", |row| {
            let fog = fog_index.get(&row.uint("worldWaterFogId")).copied().unwrap_or(0);
            tables.types.insert(row.uint("ID"), (fog, row.uint("SurfaceType") != 0));
            let motes = row.string("particleFile");
            if !motes.is_empty() {
                tables.motes.insert(row.uint("ID"), motes.into());
            }
        });
        tables
    }

    /// Every layer at `ms` of the world's clock, the one that is none first.
    pub fn layer_states(&self, ms: u32) -> [LayerState; MAX_LAYERS] {
        std::array::from_fn(|i| self.layers.get(i).filter(|_| i != 0).map_or_else(LayerState::default, |l| l.state(ms)))
    }

    /// The fog in each kind of water under `sky`, for an eye above the water or under it.
    pub fn fogs(&self, sky: &SkyFog, eye_under: bool) -> [WaterFog; MAX_FOGS] {
        std::array::from_fn(|i| {
            let row = self.fogs.get(i).copied().unwrap_or_default();
            row.fog(sky.liquids.get(row.colour).unwrap_or(&Liquid::default()), eye_under)
        })
    }

    /// The current at a point of the water, `ms` into the world's clock, world X and Z in m/s (`0x140388344` to
    /// `0x140388476`): what its layers' pictures do there, by the weight of each, over the ground.
    pub fn current(&self, at: &WaterPoint, ms: u32) -> [f32; 2] {
        let mut flow = [0.0; 2];
        for (&layer, weight) in at.layers.iter().zip(at.weights) {
            if let Some(layer) = self.layers.get(self.index(layer) as usize).filter(|_| layer != 0) {
                let [u, v] = layer.flow(ms);
                flow = [flow[0] + u * weight, flow[1] + v * weight];
            }
        }
        let [[ux, uz], [vx, vz]] = at.texture_rows;
        let whole = ux * vz - uz * vx;
        if whole.abs() <= 1e-5 {
            return [0.0; 2];
        }
        [(vz * flow[0] - uz * flow[1]) / whole, (ux * flow[1] - vx * flow[0]) / whole]
    }

    /// The model of what drifts in a `WorldWaterType`.
    pub fn motes_of(&self, water_type: u32) -> Option<&Arc<str>> {
        self.motes.get(&water_type)
    }

    /// Which fog a `WorldWaterType` has.
    pub fn fog_of(&self, water_type: u32) -> u32 {
        self.types.get(&water_type).map_or(0, |t| t.0)
    }

    /// Place of `WorldWaterLayer` `id` in [`WaterTables::layer_states`], 0 without such a row.
    fn index(&self, id: u32) -> u32 {
        self.layer_index.get(&id).copied().unwrap_or(0)
    }

    /// The textures of the layer at `index`: colour, normal. Empty for none.
    pub fn textures(&self, index: u32) -> [&str; 2] {
        self.layers.get(index as usize).map_or([""; 2], |l| [&l.colour, &l.normal])
    }
}

struct Row<'a>(&'a Tbl, usize);

impl Row<'_> {
    fn field(&self, column: &str) -> Option<usize> {
        self.0.field_index(column)
    }

    fn uint(&self, column: &str) -> u32 {
        self.field(column).map_or(0, |f| self.0.get_uint(self.1, f))
    }

    fn float(&self, column: &str) -> f32 {
        self.field(column).map_or(0.0, |f| self.0.get_single(self.1, f))
    }

    fn string(&self, column: &str) -> String {
        self.field(column).map_or_else(String::new, |f| self.0.get_string(self.1, f))
    }
}

fn rows(fs: &FileSystem, table: &str, mut each: impl FnMut(Row)) {
    let path = format!("{DB}/{table}.tbl");
    match fs.read(&path).map_err(anyhow::Error::from).and_then(|b| Tbl::parse(&b).map_err(anyhow::Error::from)) {
        Ok(tbl) => (0..tbl.record_count()).for_each(|r| each(Row(&tbl, r))),
        Err(e) => log::warn!("water: {path}: {e:#}"),
    }
}

/// One corner as the vertex buffer holds it: `water.wgsl` `vs_water`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub tangent: [f32; 3],
    pub binormal: [f32; 3],
    pub uv: [f32; 2],
    pub colour: [u8; 4],
    pub weights: [u8; 4],
}

/// What a sheet is made of, by which a tile's are drawn together.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    /// Places in [`WaterTables::layer_states`]: the four layers, then the shore's waves.
    pub layers: [u32; 5],
    pub fog: u32,
    /// `SurfaceType` 1.
    pub inland: bool,
    pub shore: bool,
    pub shore_scale: f32,
    pub shore_tiling: f32,
}

/// The triangles of one material.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Draw {
    pub material: Material,
    pub first_index: u32,
    pub index_count: u32,
}

/// The water of a tile, laid out off the render thread.
#[derive(Default)]
pub struct TileWater {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub draws: Vec<Draw>,
    /// The sphere around it.
    pub centre: Vec3,
    pub radius: f32,
    /// The textures it names, decoded, by path.
    pub textures: Vec<Arc<Texture>>,
}

/// A layer's texture with its mip chain.
pub struct Texture {
    pub path: String,
    /// `None` when it is missing or fails to decode (logged).
    pub image: Option<openstar_vfs::tex::Levels>,
}

/// Lay out `area`'s sheets, those of one material together. The textures are left to the caller.
pub fn tile_water(area: &Area, tables: &WaterTables) -> TileWater {
    let mut sheets: Vec<(Material, &WaterMesh)> =
        area.cells.iter().flat_map(|c| &c.water).map(|w| (tables.material(w), w)).collect();
    // By material: neighbours in the list then share a draw.
    sheets.sort_by_key(|(m, _)| {
        (m.layers, m.fog, m.inland, m.shore, m.shore_scale.to_bits(), m.shore_tiling.to_bits())
    });
    let mut out = TileWater::default();
    let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
    for (material, sheet) in sheets {
        let (base, first_index) = (out.vertices.len() as u32, out.indices.len() as u32);
        let index_count = sheet.indices.len() as u32;
        out.indices.extend(sheet.indices.iter().map(|i| base + i));
        for v in &sheet.vertices {
            let position = Vec3::from_array(v.position);
            (low, high) = (low.min(position), high.max(position));
            out.vertices.push(Vertex {
                position: v.position,
                normal: v.normal,
                tangent: v.tangent,
                binormal: v.binormal,
                uv: v.uv,
                colour: v.colour,
                weights: v.weights,
            });
        }
        match out.draws.last_mut().filter(|d| d.material == material) {
            Some(d) => d.index_count += index_count,
            None => out.draws.push(Draw { material, first_index, index_count }),
        }
    }
    if !out.vertices.is_empty() {
        (out.centre, out.radius) = ((low + high) * 0.5, (high - low).length() * 0.5);
    }
    out
}

impl WaterTables {
    fn material(&self, w: &WaterMesh) -> Material {
        let [a, b, c, d] = w.layers;
        let (fog, inland) = self.types.get(&w.water_type).copied().unwrap_or((0, true));
        Material {
            layers: [a, b, c, d, w.shore_layer].map(|id| self.index(id)),
            fog,
            inland,
            shore: w.shore,
            shore_scale: w.shore_scale,
            shore_tiling: w.shore_tiling,
        }
    }
}

/// The water a point is in, if it is in any (`FUN_14036e3a0`, `FUN_140387910`): under the highest sheet over it, and not
/// below its cell's lowest ground. `(x, z)` is in the tile whose corner is `origin`.
pub fn water_over(area: &Area, origin: [f32; 2], point: Vec3) -> Option<WaterPoint> {
    water_at(area, origin, point).filter(|w| w.height > point.y)
}

/// The highest sheet of water at `point`, over it or under it; none for a point below its cell's lowest ground.
pub fn water_at(area: &Area, origin: [f32; 2], point: Vec3) -> Option<WaterPoint> {
    use openstar_vfs::area::CELL_SIZE;
    let place = |c: f32, from: f32| ((c - from) / CELL_SIZE).floor().max(0.0) as usize;
    let cell = area.cell(place(point.x, origin[0]), place(point.z, origin[1]))?;
    let sheets = cell.water.iter().filter_map(|w| w.point_at(point.x, point.z));
    let highest = sheets.max_by(|a, b| a.height.total_cmp(&b.height))?;
    let ground = cell.heights.iter().flat_map(|h| h.iter()).map(|&h| openstar_vfs::area::decode_height(h));
    (point.y >= ground.fold(highest.height, f32::min)).then_some(highest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_vfs::area::{TerrainCell, WaterVertex};

    fn layer() -> Layer {
        Layer { scale: 0.5, osc_min_weight: 0.25, osc_max_weight: 0.75, material_blend: 0.4, ..Layer::default() }
    }

    fn close(a: [f32; 4], b: [f32; 4]) {
        assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-4), "{a:?} {b:?}");
    }

    #[test]
    fn a_layer_scrolls_along_v() {
        let river = Layer { speed: 2.0, ..layer() };
        // One texture a second: a quarter of it after 250 ms, and round again after each second.
        close(river.state(250).v, [0.0, 0.5, -0.25, 0.4]);
        close(river.state(3250).v, [0.0, 0.5, -0.25, 0.4]);
        // It does not swing, and shows as much as it ever does.
        close(river.state(250).u, [0.5, 0.0, 0.0, 0.75]);
    }

    #[test]
    fn a_layer_swings_with_its_weight() {
        let pond = Layer { osc_frequency: std::f32::consts::PI, osc_magnitude: 0.1, ..layer() };
        // A turn takes two seconds: after half a second it is furthest along v, its weight halfway.
        close(pond.state(500).v, [0.0, 0.5, -0.1, 0.4]);
        assert!((pond.state(500).u[3] - 0.5).abs() < 1e-4);
        assert!((pond.state(1000).u[3] - 0.25).abs() < 1e-4);
    }

    #[test]
    fn a_river_flows_as_its_picture_scrolls() {
        // Its picture is 2 m long (u and v of 0.5 a metre, scaled by 0.5: 4 m) and goes round once a second along v.
        let river = Layer { speed: 2.0, ..layer() };
        let tables = WaterTables {
            layers: vec![Layer::default(), river, Layer { osc_frequency: 2.0, osc_magnitude: 0.25, ..layer() }],
            layer_index: HashMap::from([(98, 1), (99, 2)]),
            ..WaterTables::default()
        };
        let at = |layers: [u32; 4], texture_rows| WaterPoint {
            height: 0.0, normal: [0.0, 1.0, 0.0], water_type: 1, layers, weights: [1.0, 0.0, 0.0, 0.0], texture_rows,
        };
        let near = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() < 1e-4 && (a[1] - b[1]).abs() < 1e-4;
        let (along_z, along_x) = ([[0.5, 0.0], [0.0, 0.5]], [[0.0, 0.5], [0.5, 0.0]]);
        assert!(near(tables.current(&at([98, 0, 0, 0], along_z), 0), [0.0, 4.0]));
        assert!(near(tables.current(&at([98, 0, 0, 0], along_x), 700), [4.0, 0.0]));
        // One that swings goes back and forth; none, and a sheet without coordinates, stand.
        assert!(near(tables.current(&at([99, 0, 0, 0], along_z), 0), [0.0, 2.0]));
        assert!(near(tables.current(&at([0; 4], along_z), 0), [0.0; 2]) && near(tables.current(&at([98; 4], [[0.0; 2]; 2]), 0), [0.0; 2]));
    }

    #[test]
    fn a_layer_is_turned() {
        let turned = Layer { rotation: std::f32::consts::FRAC_PI_2, ..layer() }.state(0);
        close(turned.u, [0.0, -0.5, 0.0, 0.75]);
        close(turned.v, [0.5, 0.0, 0.0, 0.4]);
    }

    #[test]
    fn waters_fog_thickens_with_the_way_through_it() {
        let lake = curve(0.0, 30.0);
        assert_eq!(along(lake, 0.0), 0.0);
        assert!((along(lake, 15.0) - 2.0 / 3.0).abs() < 1e-4);
        assert!((along(lake, 30.0) - 1.0).abs() < 1e-4);
        assert_eq!(along(curve(0.0, 0.0), 100.0), 0.0);
    }

    #[test]
    fn the_fogs_colour_dims_with_its_reach() {
        let row = FogRow { above: [0.0, 10.0, 0.0, 10.0], under: [0.0, 0.0, 0.0, 0.0], colour: 0 };
        let liquid = Liquid { colour: [0.8; 4], dim: [0.5; 4] };
        assert!((row.fog(&liquid, false).colour[0] - 0.4).abs() < 1e-4);
        // From under water the dimming has no range here.
        assert!((row.fog(&liquid, true).colour[0] - 0.8).abs() < 1e-4);
        assert_eq!(row.fog(&liquid, false).dim, [0.5; 4]);
    }

    fn sheet(water_type: u32, x: f32, y: f32) -> WaterMesh {
        let corner = |dx: f32, dz: f32| WaterVertex {
            position: [x + dx, y, dz],
            normal: [0.0, 1.0, 0.0],
            tangent: [1.0, 0.0, 0.0],
            binormal: [0.0, 0.0, 1.0],
            uv: [0.0; 2],
            colour: [255; 4],
            weights: [255, 0, 0, 0],
        };
        WaterMesh {
            water_type,
            layers: [98, 0, 0, 0],
            shore_layer: 110,
            shore: true,
            shore_scale: 1.0,
            shore_tiling: 1.0,
            indices: vec![0, 2, 1, 1, 2, 3],
            vertices: vec![corner(0.0, 0.0), corner(8.0, 0.0), corner(0.0, 8.0), corner(8.0, 8.0)],
        }
    }

    fn cell(x: u8, water: Vec<WaterMesh>) -> TerrainCell {
        TerrainCell {
            x,
            z: 0,
            flags: 0,
            heights: Some(vec![((2048.0 - 20.0) * 8.0) as u16; 19 * 19].into()),
            low_heights: None,
            layers: None,
            sky_ids: None,
            sky_weights: None,
            blend_map: None,
            colour_map: None,
            zone_ids: None,
            zone_map: None,
            blend_detail: None,
            clutter_map: None,
            props: Vec::new(),
            water,
        }
    }

    #[test]
    fn a_tiles_sheets_are_drawn_by_material() {
        let tables = WaterTables {
            layers: vec![Layer::default(), layer()],
            layer_index: HashMap::from([(98, 1)]),
            fogs: Vec::new(),
            types: HashMap::from([(5, (4, true)), (1, (1, false))]),
            ..WaterTables::default()
        };
        let area = Area {
            props: Vec::new(),
            cells: vec![cell(0, vec![sheet(5, 0.0, 0.0), sheet(1, 0.0, 2.0)]), cell(1, vec![sheet(5, 32.0, 0.0)])],
        };
        let water = tile_water(&area, &tables);
        assert_eq!((water.vertices.len(), water.indices.len(), water.draws.len()), (12, 18, 2));
        let inland = water.draws.iter().find(|d| d.material.inland).unwrap();
        assert_eq!((inland.index_count, inland.material.fog, inland.material.layers), (12, 4, [1, 0, 0, 0, 0]));
        // Every triangle still has its own sheet's corners.
        for t in water.indices.as_chunks::<3>().0 {
            assert!(t.iter().all(|i| i / 4 == t[0] / 4));
        }
        assert_eq!((water.centre, tile_water(&Area::default(), &tables).draws.len()), (Vec3::new(20.0, 1.0, 4.0), 0));
    }

    #[test]
    fn knows_when_a_point_is_under_water() {
        let area = Area { props: Vec::new(), cells: vec![cell(0, vec![sheet(5, 0.0, 0.0), sheet(1, 0.0, 2.0)])] };
        let at = |y: f32| water_over(&area, [0.0; 2], Vec3::new(4.0, y, 4.0)).map(|w| (w.water_type, w.height - y));
        assert_eq!(at(-1.0), Some((1, 3.0)));
        assert_eq!((at(2.5), at(-30.0)), (None, None));
        assert_eq!(water_over(&area, [0.0; 2], Vec3::new(20.0, -1.0, 4.0)), None);
    }
}
