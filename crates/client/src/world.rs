//! Loading the world the server puts the player in (`ServerChangeWorld`).
//!
//! The server sends only a world id and a position; the client derives the
//! rest from `DB\World.tbl` and the map's `.area` tiles (docs/WORLD_LOADING.md).
//! This module is the CPU side and touches no GPU:
//!
//! - [`WorldDef`]: the World.tbl row (map folder, loading screen, bounds).
//! - [`terrain_mesh`]: a tile's terrain cells as one triangle mesh.
//! - [`Streamer`]: background threads that read the tiles around a point and
//!   the buildings ([`crate::structure`]) and prop models they place, decoding the models' textures too, so the
//!   render thread only uploads ([`crate::scene`]).
//!
//! The client keeps the terrain cells within `lod.viewDistance` of its focus
//! (the camera) loaded, 640 units by default ([`LOAD_RADIUS`]); we stream
//! whole tiles by the same distance, the setting's value
//! ([`crate::graphics`]). Past it, out to `lod.farFogDistance`, the shape of
//! the land comes from the map's `_Low` tiles ([`FarTile`]).

use std::borrow::Cow;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex, Weak};
use std::thread;

use glam::Vec3;
use openstar_vfs::area::{self, Area, Prop, TerrainCell};
use openstar_vfs::m3::Model;
use openstar_vfs::tbl::Tbl;
use openstar_vfs::tex::Texture;
use openstar_vfs::FileSystem;

use crate::backdrop;
use crate::scene::TextureSource;
use crate::structure::{self, Building, BuildingRef, SectorRef};
use crate::water::{self, TileWater, WaterTables};

/// Tiles whose square comes within `lod.viewDistance` units (in X/Z) of the
/// camera are loaded; this is the client's default (settings defaults at
/// `0x140c42a08`, read by `FUN_14043ddb0`). The client tests each 32-unit
/// cell's bounding box against it (`FUN_140368740`); we load whole tiles, so
/// we hold a little more. The setting varies with the quality level.
pub const LOAD_RADIUS: f32 = 640.0;
/// The client's default `lod.farFogDistance` (`DAT_140c44cf4`), how far the shape of the land past that is drawn
/// ([`FarTile`]).
pub const FAR_RADIUS: f32 = 1536.0;
/// Loaded tiles are dropped once their square is this far past the load
/// radius, so a tile on the edge does not load and unload as the camera
/// moves along it.
pub const UNLOAD_MARGIN: f32 = 256.0;

/// Background threads reading tiles and models: half the machine's threads, at least 3 and at most 8. Decoding the
/// props' textures is most of a world's load, and spreads across them.
pub fn workers() -> usize {
    thread::available_parallelism().map_or(3, |n| n.get() / 2).clamp(3, 8)
}

/// A tile's grid coordinates `(x, z)`, `0..128` each.
pub type TileId = (u8, u8);

/// A world's `DB\World.tbl` row: what the client loads for it.
#[derive(Debug, Clone)]
pub struct WorldDef {
    pub id: u32,
    /// The map folder, `assetPath` (`Map\Eastern`).
    pub asset_path: String,
    /// The loading screen's background texture (`screenPath`).
    pub screen_path: Option<String>,
    /// The loading screen's 3D model (`screenModelPath`). Not shown yet.
    pub screen_model_path: Option<String>,
    /// `chunkBounds` (minX, minZ, maxX, maxZ) in 32-unit chunks from the grid
    /// corner (docs/WORLD_LOADING.md).
    pub chunk_bounds: [u32; 4],
}

/// The loading screen the client falls back to when a world names none
/// (`FUN_1400360f0`, docs/WORLD_LOADING.md).
pub const DEFAULT_LOADING_SCREEN: &str = r"UI\Screens\UI_CRB_WorldID51_LoadScreen.tex";

impl WorldDef {
    /// The path of the map's files without their tile and extension: `Map/Eastern/Eastern` of `Map\Eastern`.
    pub fn map_stem(&self) -> String {
        let (dir, stem) = area::map_dir_and_stem(&self.asset_path);
        format!("{dir}/{stem}")
    }

    /// The row for `id`, or `None` when World.tbl has no such world (the
    /// client fails the load with `0x80004005` then) or no `assetPath`.
    pub fn load(fs: &FileSystem, id: u32) -> Option<WorldDef> {
        let tbl = fs.read("ClientData://DB/World.tbl").ok().and_then(|b| Tbl::parse(&b).ok())?;
        let record = tbl.record_for_id(id)?;
        let string = |name: &str| {
            tbl.field_index(name).map(|f| tbl.get_string(record, f)).filter(|s| !s.is_empty())
        };
        let uint = |name: &str| tbl.field_index(name).map_or(0, |f| tbl.get_uint(record, f));
        Some(WorldDef {
            id,
            asset_path: string("assetPath")?,
            screen_path: string("screenPath"),
            screen_model_path: string("screenModelPath"),
            chunk_bounds: [
                uint("chunkBounds00"),
                uint("chunkBounds01"),
                uint("chunkBounds02"),
                uint("chunkBounds03"),
            ],
        })
    }

    /// The loading screen's texture, the client's default when the world
    /// names none.
    pub fn loading_screen(&self) -> &str {
        self.screen_path.as_deref().unwrap_or(DEFAULT_LOADING_SCREEN)
    }
}

/// The terrain's `WorldZone.tbl` id under a moving point, for a session that streams no tiles (headless), or
/// before the tile under the player has streamed in.
/// It keeps the tile last read and loads the next one only when the point crosses into it. The client
/// reads the zone the same way, from the cell under the unit (`openstar_lua::zone`, `Area::zone_at`).
pub struct ZoneProbe {
    fs: Arc<FileSystem>,
    /// The world and its map folder, `None` when World.tbl has no row for it.
    world: Option<(u32, Option<String>)>,
    tile: Option<(TileId, Option<Area>)>,
}

impl ZoneProbe {
    pub fn new(fs: Arc<FileSystem>) -> ZoneProbe {
        ZoneProbe { fs, world: None, tile: None }
    }

    /// The zone at world `(x, z)` of world `world_id`; 0 where the map has no tile or the cell no zone.
    pub fn zone(&mut self, world_id: u32, x: f32, z: f32) -> u32 {
        if self.world.as_ref().map(|w| w.0) != Some(world_id) {
            let asset = WorldDef::load(&self.fs, world_id).map(|d| d.asset_path);
            self.world = Some((world_id, asset));
            self.tile = None;
        }
        let Some((_, Some(asset))) = &self.world else { return 0 };
        let Some(id) = area::tile_at(x, z) else { return 0 };
        if self.tile.as_ref().map(|t| t.0) != Some(id) {
            self.tile = Some((id, area::load_tile(&self.fs, asset, id.0, id.1)));
        }
        match &self.tile {
            Some((_, Some(a))) => a.zone_at(x - area::tile_origin(id.0), z - area::tile_origin(id.1)),
            _ => 0,
        }
    }
}

/// One vertex of a terrain mesh, in world space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TerrainVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    /// Where the vertex samples its cell's blend and colour maps in the
    /// tile's atlases ([`TileMaps`]).
    pub uv: [f32; 2],
}

/// One cell's triangles in a [`TerrainMesh`] and the layers it blends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CellDraw {
    pub first_index: u32,
    pub index_count: u32,
    /// `WorldLayer.tbl` ids (0 = none).
    pub layers: [u32; 4],
}

/// A tile's terrain as one indexed triangle list.
#[derive(Debug, Clone, Default)]
pub struct TerrainMesh {
    pub vertices: Vec<TerrainVertex>,
    pub indices: Vec<u32>,
    /// One range per meshed cell.
    pub cells: Vec<CellDraw>,
}

/// Cell maps across a tile's atlases: 16 cells of [`area::CELL_MAP_SIDE`].
pub const TILE_MAP_SIDE: usize = area::CELLS_PER_SIDE * area::CELL_MAP_SIDE;

/// A tile's cell maps packed into two [`TILE_MAP_SIDE`]² RGBA8 images, cell
/// `(x, z)` at texel `(68·x, 68·z)`: the blend maps (cells without one are
/// black, all layer 0) and the colour maps (cells without one neutral grey).
pub struct TileMaps {
    pub blend: Vec<u8>,
    pub colour: Vec<u8>,
}

/// The colour map's neutral value: the shader doubles it, so 0x80 leaves the
/// layers as they are.
const NEUTRAL_COLOUR: [u8; 4] = [0x80, 0x80, 0x80, 0xFF];

/// Decode every cell's blend (DXT1) and colour (DXT5) maps into the tile's
/// atlases. Rows run along Z and columns along X, as the heightmap's do:
/// that way neighbouring cells' shared edge texels match (`cell_map_seams`).
/// Blend R, G, B weigh layers 0..2 and layer 3 takes the rest
/// (`blend_channel_mapping`).
pub fn tile_maps(area: &Area) -> TileMaps {
    let side = TILE_MAP_SIDE;
    let mut blend = vec![0u8; side * side * 4];
    let mut colour: Vec<u8> = NEUTRAL_COLOUR.repeat(side * side);
    let cell_side = area::CELL_MAP_SIDE;
    let place = |atlas: &mut [u8], cell: &TerrainCell, rgba: &[u8]| {
        for row in 0..cell_side {
            let dst = ((cell.z as usize * cell_side + row) * side + cell.x as usize * cell_side) * 4;
            let src = row * cell_side * 4;
            atlas[dst..dst + cell_side * 4].copy_from_slice(&rgba[src..src + cell_side * 4]);
        }
    };
    for cell in &area.cells {
        if let Some(raw) = &cell.blend_map {
            place(&mut blend, cell, &openstar_vfs::tex::decode_blocks(raw, cell_side, cell_side, 13));
        }
        if let Some(raw) = &cell.colour_map {
            place(&mut colour, cell, &openstar_vfs::tex::decode_blocks(raw, cell_side, cell_side, 15));
        }
    }
    TileMaps { blend, colour }
}

/// Mesh every cell of `area` that has a heightmap: 17 × 17 vertices 2 units
/// apart per cell, each quad split along its (x+1, z)–(x, z+1) diagonal like
/// [`TerrainCell::height_at`], wound counter-clockwise seen from above. The
/// quads flagged as holes have no triangles.
/// Normals are central differences, which reach into the heightmap's border
/// (the neighbours' edge vertices), so they match across cell and tile seams.
pub fn terrain_mesh(area: &Area, tile: TileId) -> TerrainMesh {
    let side = area::CELL_VERTICES;
    let mut mesh = TerrainMesh::default();
    for cell in &area.cells {
        if cell.heights.is_none() {
            continue;
        }
        let base = mesh.vertices.len() as u32;
        let first_index = mesh.indices.len() as u32;
        let (ox, oz) = cell_origin(tile, cell);
        // The maps put a texel every half unit: vertex v on texel 4·v, read
        // at its centre.
        let map_uv = |cell_index: u8, v: f32| {
            let texel = cell_index as usize as f32 * area::CELL_MAP_SIDE as f32 + 4.0 * v;
            (texel + 0.5) / TILE_MAP_SIDE as f32
        };
        let h = |x: i32, z: i32| cell.vertex_height(x, z).unwrap_or(0.0);
        // n ∝ (h(x−1) − h(x+1), 2·spacing, h(z−1) − h(z+1)).
        let corner_normal = |vx: i32, vz: i32| {
            Vec3::new(h(vx - 1, vz) - h(vx + 1, vz), 2.0 * area::VERTEX_SPACING, h(vx, vz - 1) - h(vx, vz + 1))
                .normalize()
        };
        for vz in 0..side as i32 {
            for vx in 0..side as i32 {
                mesh.vertices.push(TerrainVertex {
                    position: [
                        ox + vx as f32 * area::VERTEX_SPACING,
                        h(vx, vz),
                        oz + vz as f32 * area::VERTEX_SPACING,
                    ],
                    normal: corner_normal(vx, vz).to_array(),
                    uv: [map_uv(cell.x, vx as f32), map_uv(cell.z, vz as f32)],
                });
            }
        }
        // The quad centres the client fans each quad around
        // (`TerrainCell::quad_triangles`); their normals blend the diagonals'
        // with the same weights as their heights (`FUN_14037d790`).
        let quads = side - 1;
        let centres = mesh.vertices.len() as u32;
        for qz in 0..quads as i32 {
            for qx in 0..quads as i32 {
                let (h00, h10, h01, h11) = (h(qx, qz), h(qx + 1, qz), h(qx, qz + 1), h(qx + 1, qz + 1));
                let wa = 1.0 / ((h00 - h11) * (h00 - h11) + 1.0);
                let wb = 1.0 / ((h10 - h01) * (h10 - h01) + 1.0);
                let n = (corner_normal(qx, qz) + corner_normal(qx + 1, qz + 1)) * wa
                    + (corner_normal(qx + 1, qz) + corner_normal(qx, qz + 1)) * wb;
                mesh.vertices.push(TerrainVertex {
                    position: [
                        ox + (qx as f32 + 0.5) * area::VERTEX_SPACING,
                        cell.quad_centre_height(qx, qz).unwrap_or(0.0),
                        oz + (qz as f32 + 0.5) * area::VERTEX_SPACING,
                    ],
                    normal: n.normalize().to_array(),
                    uv: [map_uv(cell.x, qx as f32 + 0.5), map_uv(cell.z, qz as f32 + 0.5)],
                });
            }
        }
        let at = |x: usize, z: usize| base + (z * side + x) as u32;
        for z in 0..quads {
            for x in 0..quads {
                // As the client fills a cell's index buffer (`FUN_14037e410`): a hole's quad has no triangles. The map
                // cuts the ground so where the mouth of a cave or a cellar goes through it.
                if cell.quad_is_hole(x as i32, z as i32) {
                    continue;
                }
                let c = centres + (z * quads + x) as u32;
                let (i00, i10, i01, i11) = (at(x, z), at(x + 1, z), at(x, z + 1), at(x + 1, z + 1));
                // Counter-clockwise seen from above (+y), as before.
                mesh.indices.extend_from_slice(&[c, i10, i00, c, i11, i10, c, i01, i11, c, i00, i01]);
            }
        }
        let index_count = mesh.indices.len() as u32 - first_index;
        if index_count == 0 {
            continue; // nothing but holes
        }
        mesh.cells.push(CellDraw {
            first_index,
            index_count,
            layers: cell.layers.unwrap_or([0; 4]),
        });
    }
    mesh
}

/// The shape of the land over one ordinary tile's square, from the map's `_Low` tile: 2 × 2 of its cells, drawn past
/// the view distance in the fog's colour alone (`spec/rules/fog.md` §5).
pub struct FarTile {
    pub id: TileId,
    /// Laid out for the scene, off the render thread; empty where the map has no such land.
    pub gpu_vertices: crate::scene::TerrainVertices,
    pub indices: Vec<u32>,
    /// Lowest and highest vertex.
    pub heights: [f32; 2],
}

/// The part of the `_Low` tile `low` over ordinary tile `tile`, in world space: 33 × 33 vertices 8 units apart per cell,
/// two triangles a square. **PROVISIONAL**: which diagonal the client's shared index buffer cuts them along is not read,
/// and the skirt its 35 × 35 vertices have around each cell is left out.
pub fn far_mesh(low: &Area, tile: TileId) -> (Vec<TerrainVertex>, Vec<u32>) {
    const SIDE: usize = area::LOW_CELL_VERTICES;
    let spacing = area::LOW_CELL_SIZE / (SIDE - 1) as f32;
    let (mut vertices, mut indices) = (Vec::new(), Vec::new());
    let cells = (area::TILE_SIZE / area::LOW_CELL_SIZE) as usize;
    let first = |i: u8| (i % area::LOW_TILE_SPAN) as usize * cells;
    for (cz, cx) in (0..cells).flat_map(|z| (0..cells).map(move |x| (z, x))) {
        let cell = low.cell(first(tile.0) + cx, first(tile.1) + cz);
        let Some(heights) = cell.and_then(|c| c.low_heights.as_ref()) else { continue };
        let corner = |index: u8, c: usize| area::tile_origin(index) + c as f32 * area::LOW_CELL_SIZE;
        let (ox, oz) = (corner(tile.0, cx), corner(tile.1, cz));
        let base = vertices.len() as u32;
        vertices.extend(heights.iter().take(SIDE * SIDE).enumerate().map(|(i, &h)| TerrainVertex {
            position: [
                ox + (i % SIDE) as f32 * spacing,
                area::decode_height(h),
                oz + (i / SIDE) as f32 * spacing,
            ],
            normal: [0.0, 1.0, 0.0],
            uv: [0.0; 2],
        }));
        for z in 0..SIDE - 1 {
            for x in 0..SIDE - 1 {
                let at = |x: usize, z: usize| base + (z * SIDE + x) as u32;
                let (i00, i10, i01, i11) = (at(x, z), at(x + 1, z), at(x, z + 1), at(x + 1, z + 1));
                indices.extend_from_slice(&[i00, i01, i10, i10, i01, i11]);
            }
        }
    }
    (vertices, indices)
}

/// World X/Z of a cell's corner (its smallest coordinates).
fn cell_origin(tile: TileId, cell: &TerrainCell) -> (f32, f32) {
    (
        area::tile_origin(tile.0) + cell.x as f32 * area::CELL_SIZE,
        area::tile_origin(tile.1) + cell.z as f32 * area::CELL_SIZE,
    )
}

/// The skies the client blends at most at one place (`FUN_140356560`).
const MAX_SKIES: usize = 4;

/// The `WorldSky.tbl` ids in effect at world `(x, z)` of `area` (tile `tile`) and their weights, the heaviest first
/// (`spec/rules/weather.md` §4). A cell holds four skies for each of its corners, corner `cx + 2 cz`; their weights are
/// blended over the cell between them. **PROVISIONAL**: that the client blends them bilinearly and keeps the four
/// heaviest.
pub fn skies_at(area: &Area, tile: TileId, x: f32, z: f32) -> Vec<(u32, f32)> {
    weigh_skies(area, tile, x, z).unwrap_or_default()
}

fn weigh_skies(area: &Area, tile: TileId, x: f32, z: f32) -> Option<Vec<(u32, f32)>> {
    let lx = x - area::tile_origin(tile.0);
    let lz = z - area::tile_origin(tile.1);
    let (cx, cz) = ((lx / area::CELL_SIZE).floor(), (lz / area::CELL_SIZE).floor());
    if !(0.0..area::CELLS_PER_SIDE as f32).contains(&cx) || !(0.0..area::CELLS_PER_SIDE as f32).contains(&cz) {
        return None;
    }
    let cell = area.cell(cx as usize, cz as usize)?;
    let (ids, weights) = (cell.sky_ids?, cell.sky_weights?);
    let (fx, fz) = (lx / area::CELL_SIZE - cx, lz / area::CELL_SIZE - cz);
    let mut skies: Vec<(u32, f32)> = Vec::new();
    for (i, (&id, w)) in ids.iter().zip(weights).enumerate() {
        let corner = i / 4;
        let along_x = if corner & 1 != 0 { fx } else { 1.0 - fx };
        let along_z = if corner & 2 != 0 { fz } else { 1.0 - fz };
        let weight = f32::from(w) / 255.0 * along_x * along_z;
        if id == 0 || weight <= 0.0 {
            continue;
        }
        match skies.iter_mut().find(|s| s.0 == id) {
            Some(s) => s.1 += weight,
            None => skies.push((id, weight)),
        }
    }
    skies.sort_by(|a, b| b.1.total_cmp(&a.1));
    skies.truncate(MAX_SKIES);
    Some(skies)
}

/// Distance in X/Z from `(x, z)` to the nearest point of a tile's square.
pub fn tile_distance(tile: TileId, x: f32, z: f32) -> f32 {
    let axis = |index: u8, c: f32| {
        let lo = area::tile_origin(index);
        let hi = lo + area::TILE_SIZE;
        (lo - c).max(0.0).max(c - hi)
    };
    let (dx, dz) = (axis(tile.0, x), axis(tile.1, z));
    (dx * dx + dz * dz).sqrt()
}

/// The tiles within `radius` of `(x, z)`, nearest first.
pub fn tiles_within(x: f32, z: f32, radius: f32) -> Vec<TileId> {
    let lo = |c: f32| area::tile_index(c - radius).clamp(0, 2 * area::TILE_ORIGIN - 1);
    let hi = |c: f32| area::tile_index(c + radius).clamp(0, 2 * area::TILE_ORIGIN - 1);
    let mut tiles: Vec<(f32, TileId)> = (lo(z)..=hi(z))
        .flat_map(|tz| (lo(x)..=hi(x)).map(move |tx| (tx as u8, tz as u8)))
        .map(|t| (tile_distance(t, x, z), t))
        .filter(|&(d, _)| d <= radius)
        .collect();
    tiles.sort_by(|a, b| a.0.total_cmp(&b.0));
    tiles.into_iter().map(|(_, t)| t).collect()
}

/// A tile read by the [`Streamer`].
pub struct LoadedTile {
    pub id: TileId,
    /// The parsed file, kept for height and sky queries. Empty when the map
    /// has no file for this tile (open sea, outside the map).
    pub area: Arc<Area>,
    pub terrain: TerrainMesh,
    /// `terrain`'s vertices laid out for the scene, off the render thread.
    pub gpu_vertices: crate::scene::TerrainVertices,
    pub maps: TileMaps,
    /// The ground layers its cells name, decoded (shared across tiles).
    pub layers: Vec<Arc<GroundLayer>>,
    /// Its water, with the textures decoded, and the tables that describe it.
    pub water: TileWater,
    pub water_tables: Arc<WaterTables>,
}

/// A `WorldLayer.tbl` row's colour map with its mip chain, decoded on a
/// streamer thread.
pub struct GroundLayer {
    pub id: u32,
    /// World units one repeat of the texture covers (`MetersPerTextureTile`).
    pub meters_per_tile: f32,
    /// How much of the second of the land's two lighting materials it takes, 0 to 1: the blue of its normal map, which
    /// `LandPS` adds up by the layers' weights into the G-buffer's mix of the two (o1.z). **PROVISIONAL**: its mean; it is
    /// the same all over in the maps looked at.
    pub second_material: f32,
    /// `(width, height, mips)`, mip 0 first; `None` when the texture is
    /// missing (the layer draws white).
    pub colour: Option<(u32, u32, Vec<Vec<u8>>)>,
}

/// The `WorldLayer.tbl` fields the ground uses, by id.
struct LayerRow {
    meters_per_tile: f32,
    colour_map: String,
    normal_map: String,
}

fn load_layer_rows(fs: &FileSystem) -> HashMap<u32, LayerRow> {
    let Some(tbl) = fs.read("ClientData://DB/WorldLayer.tbl").ok().and_then(|b| Tbl::parse(&b).ok()) else {
        log::warn!("world: WorldLayer.tbl unavailable; the ground draws untextured");
        return HashMap::new();
    };
    let (Some(id), Some(meters), Some(colour), Some(normal)) = (
        tbl.field_index("ID"),
        tbl.field_index("MetersPerTextureTile"),
        tbl.field_index("ColorMapPath"),
        tbl.field_index("NormalMapPath"),
    ) else {
        log::warn!("world: WorldLayer.tbl lacks its expected fields");
        return HashMap::new();
    };
    (0..tbl.record_count())
        .map(|r| {
            let row = LayerRow {
                meters_per_tile: tbl.get_single(r, meters),
                colour_map: tbl.get_string(r, colour),
                normal_map: tbl.get_string(r, normal),
            };
            (tbl.get_uint(r, id), row)
        })
        .collect()
}

/// What a `WorldLayer.tbl` row says of the ground for what steps on it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayerMaterial {
    /// `materialType`.
    pub material: u32,
    /// The layer's mean height: `AverageColor`'s alpha by `HeightScale`, plus `HeightOffset`.
    pub height: f32,
}

/// The [`LayerMaterial`]s by `WorldLayer` id.
pub fn layer_materials(fs: &FileSystem) -> HashMap<u32, LayerMaterial> {
    let tbl = fs.read("ClientData://DB/WorldLayer.tbl").ok().and_then(|b| Tbl::parse(&b).ok());
    let columns = tbl.as_ref().and_then(|t| {
        let column = |name| t.field_index(name);
        Some([column("ID")?, column("materialType")?, column("AverageColor")?, column("HeightScale")?, column("HeightOffset")?])
    });
    let (Some(tbl), Some([id, material, colour, scale, offset])) = (tbl, columns) else { return HashMap::new() };
    let row = |r| LayerMaterial {
        material: tbl.get_uint(r, material),
        height: (tbl.get_uint(r, colour) >> 24) as f32 / 255.0 * tbl.get_single(r, scale) + tbl.get_single(r, offset),
    };
    (0..tbl.record_count()).map(|r| (tbl.get_uint(r, id), row(r))).collect()
}

/// The `MaterialType` the ground is of where `layers` ([`ground_at`]) lie, 0 for none (`FUN_140387270`): each layer weighs
/// its share times its mean height, squared, and those of one material weigh together.
pub fn ground_material(layers: [(u32, u8); 4], rows: &HashMap<u32, LayerMaterial>) -> u32 {
    let (mut surfaces, mut weights, mut known) = ([0; 4], [0.0f32; 4], 0);
    for (layer, share) in layers.into_iter().filter(|&(layer, share)| layer != 0 && share != 0) {
        let Some(row) = rows.get(&layer).filter(|r| r.material != 0) else { continue };
        let weight = (share as f32 / 255.0 * row.height).powi(2);
        if weight == 0.0 {
            continue;
        }
        let at = surfaces[..known].iter().position(|&s| s == row.material).unwrap_or(known);
        known = known.max(at + 1);
        surfaces[at] = row.material;
        weights[at] += weight;
    }
    crate::collision::heaviest(surfaces, weights)
}

/// The `WorldLayer` ids of the ground at `(x, z)` with how much of it each covers, 0 to 255.
pub fn ground_at(area: &Area, tile: TileId, x: f32, z: f32) -> Option<[(u32, u8); 4]> {
    let (x, z) = (x - area::tile_origin(tile.0), z - area::tile_origin(tile.1));
    let cell = area.cell((x / area::CELL_SIZE) as usize, (z / area::CELL_SIZE) as usize)?;
    let layers = cell.layers?;
    let Some(blend) = &cell.blend_map else { return Some([(layers[0], 255), (0, 0), (0, 0), (0, 0)]) };
    // The 4 × 4 block of texels the point is in ([`tile_maps`]).
    let texel = |c: f32| (c.rem_euclid(area::CELL_SIZE) / area::CELL_SIZE * (area::CELL_MAP_USED - 1) as f32).round() as usize;
    let (u, v) = (texel(x), texel(z));
    let block = (v / 4 * (area::CELL_MAP_SIDE / 4) + u / 4) * 8;
    let texels = openstar_vfs::tex::decode_blocks(blend.get(block..block + 8)?, 4, 4, 13);
    let [r, g, b] = std::array::from_fn(|i| texels[(v % 4 * 4 + u % 4) * 4 + i]);
    let rest = 255u8.saturating_sub(r).saturating_sub(g).saturating_sub(b);
    Some([(layers[0], r), (layers[1], g), (layers[2], b), (layers[3], rest)])
}

/// Decode a ground layer's colour map and build its mips (2 × 2 box filter).
fn decode_layer(fs: &FileSystem, id: u32, row: Option<&LayerRow>) -> GroundLayer {
    let meters_per_tile = row.map_or(0.0, |r| r.meters_per_tile);
    let colour = row
        .filter(|r| !r.colour_map.is_empty())
        .and_then(|r| decode_mips(fs, &r.colour_map, &format!("ground layer {id}")));
    let normal = row.filter(|r| !r.normal_map.is_empty()).and_then(|r| {
        let bytes = fs.read(&backdrop::qualify(&r.normal_map)).ok()?;
        openstar_vfs::tex::decode(&bytes).map_err(|e| log::warn!("world: ground normal map {}: {e}", r.normal_map)).ok()
    });
    let blue = |t: Texture| {
        let sum: u64 = t.rgba.iter().skip(2).step_by(4).map(|&b| u64::from(b)).sum();
        sum as f32 / (255.0 * (t.rgba.len() / 4).max(1) as f32)
    };
    GroundLayer { id, meters_per_tile, colour, second_material: normal.map_or(1.0, blue) }
}

/// The texture at `path` as the data names it, for `what`: its width, height and mips. `None` when it is missing or
/// fails to decode (logged).
fn decode_mips(fs: &FileSystem, path: &str, what: &str) -> Option<(u32, u32, Vec<Vec<u8>>)> {
    let path = backdrop::qualify(path);
    let bytes = fs.read(&path).map_err(anyhow::Error::from);
    match bytes.and_then(|b| openstar_vfs::tex::decode(&b).map_err(anyhow::Error::from)) {
        Ok(tex) => Some((tex.width, tex.height, mip_chain(tex.width, tex.height, tex.rgba))),
        Err(e) => {
            log::warn!("world: {what} {path}: {e}");
            None
        }
    }
}

/// `rgba` (`width` × `height`) and its halvings down to 1 × 1, each texel
/// the mean of the 2 × 2 above it (edges clamp on odd sizes).
pub(crate) fn mip_chain(width: u32, height: u32, rgba: Vec<u8>) -> Vec<Vec<u8>> {
    let (mut w, mut h) = (width.max(1) as usize, height.max(1) as usize);
    let mut levels = vec![rgba];
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let src = levels.last().unwrap();
        let mut dst = vec![0u8; nw * nh * 4];
        for y in 0..nh {
            for x in 0..nw {
                for c in 0..4 {
                    let at = |sx: usize, sy: usize| src[(sy.min(h - 1) * w + sx.min(w - 1)) * 4 + c] as u32;
                    let sum = at(2 * x, 2 * y) + at(2 * x + 1, 2 * y) + at(2 * x, 2 * y + 1) + at(2 * x + 1, 2 * y + 1);
                    dst[(y * nw + x) * 4 + c] = ((sum + 2) / 4) as u8;
                }
            }
        }
        levels.push(dst);
        (w, h) = (nw, nh);
    }
    levels
}

/// A prop model read by the [`Streamer`], with its textures decoded.
pub struct LoadedModel {
    /// The prop path as the `.area` stores it, a creature display's key
    /// ([`crate::entities::model_key`]) or a building's sector's ([`SectorRef::key`]).
    pub path: String,
    /// It is a sector of a structure.
    pub sector: bool,
    /// `None` when the model is missing or fails to parse (logged), and for a sector that shows nothing.
    pub model: Option<Model>,
    /// What of a sector is solid.
    pub solid: Option<Arc<structure::Solid>>,
    /// A prop's drawn triangles, for the camera and the steps.
    pub drawn: Option<Arc<crate::collision::Drawn>>,
    /// The sky a sector's own file names, 0 for none.
    pub sky: u32,
    /// The zone, likewise.
    pub zone: u32,
    pub textures: DecodedTextures,
    /// The masks of its lights.
    pub masks: Vec<(String, crate::lights::Mask)>,
}

/// A building read by the [`Streamer`]: what its placements are made of. The models it names follow.
pub struct LoadedBuilding {
    /// [`BuildingRef::key`].
    pub key: String,
    pub building: Arc<Building>,
    /// The sectors its parts name.
    sectors: Vec<SectorRef>,
}

/// What the [`Streamer`] delivers.
pub enum Loaded {
    Tile(Box<LoadedTile>),
    Far(FarTile),
    Building(LoadedBuilding),
    Model(Box<LoadedModel>),
}

/// Textures decoded off the render thread, by normalised path, with the
/// archives as the fallback for any the model asks for that were not
/// decoded ahead.
pub struct DecodedTextures {
    fs: Arc<FileSystem>,
    by_path: HashMap<String, Arc<Texture>>,
}

impl DecodedTextures {
    /// Decode every texture `model` names, plus the flat normal map empty
    /// layers use (`scene::BLANK_NORMAL`).
    ///
    /// Each texture is decoded once per world: those the scene already holds are skipped (it keeps a world's
    /// uploads until it leaves, [`Streamer::mark_uploaded`]), and one that another model on its way carries is
    /// shared.
    fn decode(fs: Arc<FileSystem>, shared: &Shared, model: &Model) -> DecodedTextures {
        let mut by_path = HashMap::new();
        let paths = model
            .textures
            .iter()
            .map(|t| t.path.as_str())
            .chain(std::iter::once(r"Art\Dev\BLANK_Normal.tex"));
        for path in paths.filter(|p| !p.is_empty()) {
            let key = texture_key(path);
            if by_path.contains_key(&key) {
                continue;
            }
            {
                let share = shared.textures.lock().unwrap();
                if share.uploaded.contains(&key) {
                    continue;
                }
                if let Some(tex) = share.in_flight.get(&key).and_then(Weak::upgrade) {
                    by_path.insert(key, tex);
                    continue;
                }
            }
            // Failures are left to the fallback, which logs them on use.
            if let Ok(tex) = fs.read(&backdrop::qualify(path)).map_err(anyhow::Error::from).and_then(|b| {
                openstar_vfs::tex::decode(&b).map_err(anyhow::Error::from)
            }) {
                let tex = Arc::new(tex);
                let mut share = shared.textures.lock().unwrap();
                share.in_flight.retain(|_, t| t.strong_count() > 0);
                share.in_flight.insert(key.clone(), Arc::downgrade(&tex));
                by_path.insert(key, tex);
            }
        }
        DecodedTextures { fs, by_path }
    }

    /// The keys ([`texture_key`]) of the textures decoded.
    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.by_path.keys()
    }

    /// Decode every texture `models` name, plus the flat normal map, sharing nothing with the streamer: for
    /// meshes that do not keep their textures in the world's cache, such as the sky's.
    pub(crate) fn decode_all<'a>(fs: Arc<FileSystem>, models: impl IntoIterator<Item = &'a Model>) -> DecodedTextures {
        let mut by_path = HashMap::new();
        let paths = models
            .into_iter()
            .flat_map(|m| m.textures.iter().map(|t| t.path.as_str()))
            .chain(std::iter::once(r"Art\Dev\BLANK_Normal.tex"));
        for path in paths.filter(|p| !p.is_empty()) {
            let key = texture_key(path);
            if by_path.contains_key(&key) {
                continue;
            }
            if let Ok(tex) = fs.read(&backdrop::qualify(path)).map_err(anyhow::Error::from).and_then(|b| {
                openstar_vfs::tex::decode(&b).map_err(anyhow::Error::from)
            }) {
                by_path.insert(key, Arc::new(tex));
            }
        }
        DecodedTextures { fs, by_path }
    }
}

/// A `WorldSky` read and its textures decoded off the render thread ([`PreparedSky::load`]): the `.sky`, the
/// models it names and their textures, which the scene uploads without touching the archives. Anything not
/// read ahead falls back to the archives.
pub struct PreparedSky {
    pub id: u32,
    /// The `.sky`'s path from `WorldSky.tbl`; `None` when the row is missing.
    pub path: Option<String>,
    /// The sky itself, for its light.
    pub sky: Option<Arc<openstar_vfs::sky::Sky>>,
    files: HashMap<String, Vec<u8>>,
    textures: DecodedTextures,
}

impl PreparedSky {
    pub fn load(fs: Arc<FileSystem>, id: u32) -> PreparedSky {
        let path = backdrop::sky_path(&fs, id);
        let mut files = HashMap::new();
        let mut models = Vec::new();
        let mut parsed = None;
        if let Some(bytes) = path.as_deref().and_then(|p| fs.read(p).ok()) {
            if let Ok(mut sky) = openstar_vfs::sky::Sky::parse(&bytes) {
                sky.read_color_lut(|p| fs.read(&crate::scene::qualify_path(p)));
                for sm in &sky.models {
                    let qualified = crate::scene::qualify_path(&sm.path);
                    if files.contains_key(&qualified) {
                        continue;
                    }
                    if let Ok(b) = fs.read(&qualified) {
                        if let Ok(m) = Model::parse(&b) {
                            models.push(m);
                        }
                        files.insert(qualified, b);
                    }
                }
                parsed = Some(Arc::new(sky));
            }
            files.insert(path.clone().unwrap_or_default(), bytes);
        }
        let textures = DecodedTextures::decode_all(fs, &models);
        PreparedSky { id, path, sky: parsed, files, textures }
    }

    /// A file by its qualified path, read ahead or from the archives.
    pub fn read(&self, path: &str) -> anyhow::Result<Cow<'_, [u8]>> {
        match self.files.get(path) {
            Some(b) => Ok(Cow::Borrowed(b)),
            None => Ok(Cow::Owned(self.textures.fs.read(path)?)),
        }
    }
}

impl TextureSource for PreparedSky {
    fn texture(&self, path: &str) -> anyhow::Result<Cow<'_, Texture>> {
        self.textures.texture(path)
    }
}

impl TextureSource for DecodedTextures {
    fn texture(&self, path: &str) -> anyhow::Result<Cow<'_, Texture>> {
        match self.by_path.get(&texture_key(path)) {
            Some(tex) => Ok(Cow::Borrowed(&**tex)),
            None => self.fs.as_ref().texture(path),
        }
    }
}

/// `Art\Foo.tex`, `Art/foo.tex` and `ClientData://Art/Foo.tex` are one key.
pub(crate) fn texture_key(path: &str) -> String {
    let p = path.replace('\\', "/").to_ascii_lowercase();
    p.strip_prefix("clientdata://").map(str::to_string).unwrap_or(p)
}

/// Whether a prop is drawn as one `.m3` model. The structures, `.i3` and `.dgn`, are [`BuildingRef`]s.
pub fn is_drawn_prop(prop: &Prop) -> bool {
    !prop.path.is_empty() && prop.model_type == area::ModelType::M3
}

enum Job {
    Tile(TileId),
    Far(TileId),
    Building(BuildingRef),
    Model(ModelJob),
}

/// A model to read, with the key it is delivered under.
struct ModelJob {
    key: String,
    source: ModelSource,
}

enum ModelSource {
    /// A prop's `.m3`, keyed by its path, and whether its placement turns on every keyed part that is on by default
    /// ([`show_prop_parts`]).
    Prop(bool),
    /// A creature display's model (keyed by [`crate::entities::model_key`]): its path, and the display's mesh keys,
    /// which gate its submeshes, and the textures put in its substitution slots.
    Display(String, Vec<u16>, Vec<(u16, String)>),
    /// A map prop's model for the units that stand for one (keyed by [`crate::entities::prop_model_key`]): its path, and
    /// the flag as for [`ModelSource::Prop`]. It keeps all its sequences.
    Bound(String, bool),
    /// A sector of a structure.
    Sector(SectorRef),
}

/// The job queue the workers share. Tiles go ahead of models, so the ground
/// arrives first, then the far land, which is quickly read, and the buildings, which name more models.
#[derive(Default)]
struct Queue {
    tiles: VecDeque<TileId>,
    far: VecDeque<TileId>,
    buildings: VecDeque<BuildingRef>,
    models: VecDeque<ModelJob>,
}

struct Shared {
    queue: Mutex<Queue>,
    wake: Condvar,
    stop: AtomicBool,
    /// The keys of the models and buildings already queued in this world (each is read once).
    seen_models: Mutex<HashSet<String>>,
    /// The structures' indexes read so far, by [`texture_key`]; `None` where it could not be read.
    structures: Mutex<HashMap<String, Option<Arc<openstar_vfs::i3::Structure>>>>,
    /// `WorldLayer.tbl`, and the ground layers decoded so far.
    layer_rows: HashMap<u32, LayerRow>,
    layers: Mutex<HashMap<u32, Arc<GroundLayer>>>,
    /// The tables of the water, and its textures decoded so far, by path.
    water_tables: Arc<WaterTables>,
    water_textures: Mutex<HashMap<String, Arc<water::Texture>>>,
    textures: Mutex<TextureShare>,
    /// The map's `_Low` tiles read so far, by an eighth of the ordinary tiles' numbers; `None` where it has none.
    low: Mutex<HashMap<TileId, Option<Arc<Area>>>>,
}

/// Which textures the workers need not decode again.
#[derive(Default)]
struct TextureShare {
    /// Keys ([`texture_key`]) the scene holds uploaded for this world.
    uploaded: HashSet<String>,
    /// Decoded textures that delivered models, not yet uploaded, still carry.
    in_flight: HashMap<String, Weak<Texture>>,
}

/// Reads tiles and prop models on background threads. Dropping it stops the
/// threads (any read in progress finishes first).
pub struct Streamer {
    shared: Arc<Shared>,
    rx: Receiver<Loaded>,
    workers: Vec<thread::JoinHandle<()>>,
    /// Tiles requested and not yet unloaded.
    requested: HashSet<TileId>,
    /// The same of the far land's.
    requested_far: HashSet<TileId>,
    /// Models and buildings delivered by [`Streamer::poll`].
    models_delivered: usize,
}

impl Streamer {
    pub fn new(fs: Arc<FileSystem>, map_asset: String) -> Streamer {
        let shared = Arc::new(Shared {
            queue: Mutex::new(Queue::default()),
            wake: Condvar::new(),
            stop: AtomicBool::new(false),
            seen_models: Mutex::new(HashSet::new()),
            structures: Mutex::new(HashMap::new()),
            layer_rows: load_layer_rows(&fs),
            layers: Mutex::new(HashMap::new()),
            water_tables: Arc::new(WaterTables::load(&fs)),
            water_textures: Mutex::new(HashMap::new()),
            textures: Mutex::new(TextureShare::default()),
            low: Mutex::new(HashMap::new()),
        });
        let (tx, rx) = mpsc::channel();
        let workers = (0..workers())
            .map(|i| {
                let (fs, shared, tx, map) = (fs.clone(), shared.clone(), tx.clone(), map_asset.clone());
                thread::Builder::new()
                    .name(format!("world-loader-{i}"))
                    .spawn(move || worker(fs, map, shared, tx))
                    .expect("spawn world loader")
            })
            .collect();
        Streamer {
            shared, rx, workers, requested: HashSet::new(), requested_far: HashSet::new(), models_delivered: 0,
        }
    }

    /// As [`Streamer::update`] does for the tiles, for the far land's within `radius` (`lod.farFogDistance`).
    pub fn update_far(&mut self, x: f32, z: f32, radius: f32) -> Vec<TileId> {
        let gone = |t: &TileId| tile_distance(*t, x, z) > radius + UNLOAD_MARGIN;
        let far: Vec<TileId> = self.requested_far.iter().copied().filter(gone).collect();
        // Nothing to look for but when the point comes near a tile it has not asked for.
        let wanted: Vec<TileId> =
            tiles_within(x, z, radius).into_iter().filter(|t| !self.requested_far.contains(t)).collect();
        if far.is_empty() && wanted.is_empty() {
            return far;
        }
        let mut queue = self.shared.queue.lock().unwrap();
        for t in &far {
            self.requested_far.remove(t);
            queue.far.retain(|q| q != t);
        }
        self.requested_far.extend(&wanted);
        queue.far.extend(wanted);
        self.shared.wake.notify_all();
        far
    }

    /// Whether the far land over `tile` is requested (loaded or on its way).
    pub fn is_far_requested(&self, tile: TileId) -> bool {
        self.requested_far.contains(&tile)
    }

    /// Request the tiles within `radius` of `(x, z)` that are not loaded
    /// yet, nearest first, and return the loaded ones now too far away, which
    /// the caller should drop. Their queued reads are cancelled.
    pub fn update(&mut self, x: f32, z: f32, radius: f32) -> Vec<TileId> {
        let wanted = tiles_within(x, z, radius);
        let far: Vec<TileId> = self
            .requested
            .iter()
            .copied()
            .filter(|&t| tile_distance(t, x, z) > radius + UNLOAD_MARGIN)
            .collect();
        let mut queue = self.shared.queue.lock().unwrap();
        for t in &far {
            self.requested.remove(t);
            queue.tiles.retain(|q| q != t);
        }
        let mut added = false;
        for t in wanted {
            if self.requested.insert(t) {
                queue.tiles.push_back(t);
                added = true;
            }
        }
        if added {
            // Nearest first, across what was already waiting too.
            queue.tiles.make_contiguous().sort_by(|a, b| tile_distance(*a, x, z).total_cmp(&tile_distance(*b, x, z)));
            self.shared.wake.notify_all();
        }
        far
    }

    /// Read a creature display's model under `key` (once per world), its
    /// submeshes gated by `mesh_keys` as a costume piece's are.
    pub fn request_display_model(&mut self, key: String, path: String, mesh_keys: Vec<u16>, textures: Vec<(u16, String)>) {
        if !self.shared.seen_models.lock().unwrap().insert(key.clone()) {
            return;
        }
        let source = ModelSource::Display(path, mesh_keys, textures);
        self.shared.queue.lock().unwrap().models.push_back(ModelJob { key, source });
        self.shared.wake.notify_all();
    }

    /// Read the model of a map's prop under `key` (once per world) for the units that stand for one. `path` is as the
    /// map's own copy is kept under ([`prop_key`]), `flags` the placement's.
    pub fn request_bound_model(&mut self, key: &str, path: &str, flags: u32) {
        if self.shared.seen_models.lock().unwrap().contains(key) {
            return;
        }
        let path = path.split_once('|').map_or(path, |(path, _)| path);
        let source = ModelSource::Bound(path.to_string(), flags & ALL_DEFAULT_PARTS != 0);
        self.shared.queue_models(std::iter::once(ModelJob { key: key.to_string(), source }));
    }

    /// Note texture keys ([`texture_key`]) the scene now holds uploaded, which no model will need decoded again in
    /// this world. Call before the model that carried them is dropped.
    pub fn mark_uploaded(&self, keys: impl IntoIterator<Item = String>) {
        let mut share = self.shared.textures.lock().unwrap();
        for key in keys {
            share.in_flight.remove(&key);
            share.uploaded.insert(key);
        }
    }

    /// Forget having read the models and buildings of `keys` and having `textures` uploaded: the scene let go of them.
    pub fn forget(&mut self, keys: &[Arc<str>], textures: &[String]) {
        if !keys.is_empty() {
            let mut seen = self.shared.seen_models.lock().unwrap();
            let forgotten = keys.iter().filter(|key| seen.remove(&***key)).count();
            self.models_delivered = self.models_delivered.saturating_sub(forgotten);
        }
        if !textures.is_empty() {
            let mut share = self.shared.textures.lock().unwrap();
            for key in textures {
                share.uploaded.remove(key);
            }
        }
    }

    /// Have those of the models and buildings `area` places read that are not there nor on their way: the scene may have
    /// let go of one ([`Streamer::forget`]) after the tile was read.
    pub fn want_models(&self, area: &Area) {
        self.shared.queue_area(area);
    }

    /// The same of what a building is made of.
    pub fn want_building(&self, building: &LoadedBuilding) {
        self.shared.queue_models(building_jobs(&building.building, &building.sectors));
    }

    /// Whether `tile` is requested (loaded or on its way).
    pub fn is_requested(&self, tile: TileId) -> bool {
        self.requested.contains(&tile)
    }

    /// Reads still queued (tiles and far land, models).
    pub fn queued(&self) -> (usize, usize) {
        let queue = self.shared.queue.lock().unwrap();
        (queue.tiles.len() + queue.far.len(), queue.buildings.len() + queue.models.len())
    }

    /// Models and buildings found in the loaded tiles and not delivered yet (queued or
    /// being read).
    pub fn models_outstanding(&self) -> usize {
        self.shared.seen_models.lock().unwrap().len().saturating_sub(self.models_delivered)
    }

    /// What finished since the last call.
    pub fn poll(&mut self) -> Vec<Loaded> {
        let loaded: Vec<Loaded> = self.rx.try_iter().collect();
        self.models_delivered += loaded.iter().filter(|l| matches!(l, Loaded::Model(_) | Loaded::Building(_))).count();
        loaded
    }
}

impl Drop for Streamer {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::SeqCst);
        self.shared.wake.notify_all();
        for w in self.workers.drain(..) {
            let _ = w.join();
        }
    }
}

fn worker(fs: Arc<FileSystem>, map: String, shared: Arc<Shared>, tx: Sender<Loaded>) {
    loop {
        let job = {
            let mut queue = shared.queue.lock().unwrap();
            loop {
                if shared.stop.load(Ordering::SeqCst) {
                    return;
                }
                if let Some(t) = queue.tiles.pop_front() {
                    break Job::Tile(t);
                }
                if let Some(t) = queue.far.pop_front() {
                    break Job::Far(t);
                }
                if let Some(b) = queue.buildings.pop_front() {
                    break Job::Building(b);
                }
                if let Some(m) = queue.models.pop_front() {
                    break Job::Model(m);
                }
                queue = shared.wake.wait(queue).unwrap();
            }
        };
        let loaded = match job {
            Job::Far(id) => {
                let span = area::LOW_TILE_SPAN;
                // Held while the tile is read: its neighbours, next in the queue, want the same one.
                let low = shared.low.lock().unwrap().entry((id.0 / span, id.1 / span)).or_insert_with(|| {
                    area::load_low_tile(&fs, &map, id.0, id.1).map(Arc::new)
                }).clone();
                let (vertices, indices) = low.map(|low| far_mesh(&low, id)).unwrap_or_default();
                let heights = vertices.iter().map(|v| v.position[1]);
                let heights = heights.fold([f32::MAX, f32::MIN], |[lo, hi], y| [lo.min(y), hi.max(y)]);
                let mesh = TerrainMesh { vertices, ..Default::default() };
                Loaded::Far(FarTile { id, gpu_vertices: crate::scene::terrain_vertices(&mesh), indices, heights })
            }
            Job::Tile(id) => {
                let area = area::load_tile(&fs, &map, id.0, id.1).unwrap_or_default();
                let terrain = terrain_mesh(&area, id);
                let maps = tile_maps(&area);
                let layers = tile_layers(&fs, &shared, &area);
                let water = load_water(&fs, &shared, &area);
                // Queue the models and buildings this tile places that no tile has yet.
                shared.queue_area(&area);
                let gpu_vertices = crate::scene::terrain_vertices(&terrain);
                let water_tables = shared.water_tables.clone();
                Loaded::Tile(Box::new(LoadedTile {
                    id, area: Arc::new(area), terrain, gpu_vertices, maps, layers, water, water_tables,
                }))
            }
            Job::Building(building) => {
                let (parts, sectors) = structure::load(&fs, &building, |path| shared.structure(&fs, path));
                // Before the building itself, so that the models are waited for as soon as it is in.
                shared.queue_models(building_jobs(&parts, &sectors));
                log::debug!("world: read {}: {} parts", building.key(), parts.parts.len());
                Loaded::Building(LoadedBuilding { key: building.key(), building: Arc::new(parts), sectors })
            }
            Job::Model(ModelJob { key, source }) => {
                let start = std::time::Instant::now();
                let (mut solid, mut sky, mut zone) = (None, 0, 0);
                let model = match &source {
                    ModelSource::Prop(all) => read_model(&fs, &key).map(|mut m| {
                        show_prop_parts(&mut m, *all);
                        m
                    }),
                    ModelSource::Bound(path, all) => read_model(&fs, path).map(|mut m| {
                        show_prop_parts(&mut m, *all);
                        m
                    }),
                    ModelSource::Display(path, mesh_keys, textures) => read_creature(&fs, path).map(|mut m| {
                        crate::costume::dress_creature(&mut m, mesh_keys, textures, &key);
                        m
                    }),
                    ModelSource::Sector(sector) => {
                        let (model, walls, own) = structure::read_sector(&fs, sector);
                        (solid, [sky, zone]) = (walls.map(Arc::new), own);
                        model
                    }
                };
                let read = start.elapsed();
                let textures = match &model {
                    Some(m) => DecodedTextures::decode(fs.clone(), &shared, m),
                    None => DecodedTextures { fs: fs.clone(), by_path: HashMap::new() },
                };
                log::debug!(
                    "world: read {key} in {read:.1?}, {} textures in {:.1?}",
                    textures.by_path.len(),
                    start.elapsed() - read
                );
                let sector = matches!(source, ModelSource::Sector(_));
                let prop = matches!(source, ModelSource::Prop(_) | ModelSource::Bound(..));
                let drawn = model.as_ref().filter(|_| prop).and_then(crate::collision::Drawn::of).map(Arc::new);
                let masks = model.as_ref().map_or_else(Vec::new, |m| crate::lights::read_masks(&fs, m));
                Loaded::Model(Box::new(LoadedModel { path: key, sector, model, solid, drawn, sky, zone, textures, masks }))
            }
        };
        if tx.send(loaded).is_err() {
            return; // the streamer is gone
        }
    }
}

/// A placement's flag (`+0x44` of a map's record, a dressing prop's flags) that turns on every keyed part of the model
/// that is on by default.
pub const ALL_DEFAULT_PARTS: u32 = 0x800;
/// The keys a prop's parts may show by without that flag: `FX0` to `FX3` of `ModelMesh.tbl` (the table at `0x140af1418`).
const PROP_KEYS: std::ops::RangeInclusive<u16> = 61..=64;

/// The job that reads the prop model at `path`, for a placement with `flags`.
///
/// **PROVISIONAL**: a model is read once for all its placements, with the flag of the first that asks. In the maps
/// looked at a model that the flag changes is placed either always with it (weapons on racks) or never (the collision
/// volumes): none of `Map\Western`'s is placed both ways.
fn prop_job(path: &str, flags: u32) -> ModelJob {
    ModelJob { key: path.to_string(), source: ModelSource::Prop(flags & ALL_DEFAULT_PARTS != 0) }
}

/// Drop the keyed submeshes a placed prop does not show. As it places one the client either turns on every key whose
/// entry in the model's table is on by default (the model's vtable `+0x2E0`, `FUN_1402f9aa0`), when the placement has
/// flag `0x800`, or turns every key off and then on again those of 61 to 64 that are on by default (`+0x2E8`,
/// `FUN_1402f9b90`): `FUN_140376f30` for a map's prop, `FUN_140376790` for a dressing's. A submesh with a key is drawn
/// only while that key is on (`FUN_1402fd330`). So the collision volumes (`Art\FX\Collision`, key 75, placed without
/// the flag) are not seen, and a weapon on a rack (keys 166 and 170, placed with it) is whole. Checked against the
/// real client in Illium: no green boxes in Luminous Gardens.
pub fn show_prop_parts(model: &mut Model, all_defaults: bool) {
    let lut = std::mem::take(&mut model.geoset_lut);
    model.submeshes.retain(|s| prop_part_shown(lut.get(s.geoset_id as usize).copied(), all_defaults));
    model.geoset_lut = lut;
}

/// Whether a prop shows a submesh whose geoset has `entry` in the model's table (key in the low word, bit 16 on by
/// default); `None` for a submesh with no geoset, which is always drawn.
fn prop_part_shown(entry: Option<u32>, all_defaults: bool) -> bool {
    entry.is_none_or(|e| e & 0x1_0000 != 0 && (all_defaults || PROP_KEYS.contains(&(e as u16))))
}

/// The jobs that read the models of a building's `parts`, `sectors` being those they name.
fn building_jobs<'a>(parts: &'a Building, sectors: &'a [SectorRef]) -> impl Iterator<Item = ModelJob> + 'a {
    let sectors = sectors.iter().map(|s| ModelJob { key: s.key.to_string(), source: ModelSource::Sector(s.clone()) });
    sectors.chain(parts.parts.iter().filter(|p| !p.sector).map(|p| prop_job(&p.model, p.flags)))
}

impl Shared {
    /// Queue the models and the buildings `area` places that this world has not had yet.
    fn queue_area(&self, area: &Area) {
        self.queue_models(area.props.iter().filter(|p| is_drawn_prop(p)).map(|p| prop_job(&p.path, p.flags)));
        let fresh: Vec<BuildingRef> = {
            let mut seen = self.seen_models.lock().unwrap();
            area.props.iter().filter_map(BuildingRef::of).filter(|b| seen.insert(b.key())).collect()
        };
        if !fresh.is_empty() {
            self.queue.lock().unwrap().buildings.extend(fresh);
            self.wake.notify_all();
        }
    }

    /// Queue those of `jobs` whose model this world has not had yet.
    fn queue_models(&self, jobs: impl Iterator<Item = ModelJob>) {
        let fresh: Vec<ModelJob> = {
            let mut seen = self.seen_models.lock().unwrap();
            jobs.filter(|j| !seen.contains(&j.key) && seen.insert(j.key.clone())).collect()
        };
        if !fresh.is_empty() {
            self.queue.lock().unwrap().models.extend(fresh);
            self.wake.notify_all();
        }
    }

    /// The structure's index at `path`. Two threads may read the same new one at once; one copy is kept.
    fn structure(&self, fs: &FileSystem, path: &str) -> Option<Arc<openstar_vfs::i3::Structure>> {
        let key = texture_key(path);
        if let Some(known) = self.structures.lock().unwrap().get(&key) {
            return known.clone();
        }
        let read = structure::read_structure(fs, path).map(Arc::new);
        self.structures.lock().unwrap().entry(key).or_insert(read).clone()
    }
}

/// The ground layers `area`'s cells name, decoding those no tile had yet.
/// Two threads may decode the same new layer at once; one copy is kept.
fn tile_layers(fs: &FileSystem, shared: &Shared, area: &Area) -> Vec<Arc<GroundLayer>> {
    let ids: HashSet<u32> = area.cells.iter().filter_map(|c| c.layers).flatten().filter(|&id| id != 0).collect();
    ids.into_iter()
        .map(|id| {
            if let Some(layer) = shared.layers.lock().unwrap().get(&id) {
                return layer.clone();
            }
            let layer = Arc::new(decode_layer(fs, id, shared.layer_rows.get(&id)));
            shared.layers.lock().unwrap().entry(id).or_insert(layer).clone()
        })
        .collect()
}

/// `area`'s water laid out, with the textures its layers name, decoding those no tile had yet.
fn load_water(fs: &FileSystem, shared: &Shared, area: &Area) -> TileWater {
    let tables = &shared.water_tables;
    let mut water = water::tile_water(area, tables);
    let layers: HashSet<u32> = water.draws.iter().flat_map(|d| d.material.layers).collect();
    let paths: HashSet<&str> = layers.iter().flat_map(|&l| tables.textures(l)).filter(|p| !p.is_empty()).collect();
    water.textures = paths
        .into_iter()
        .map(|path| {
            if let Some(texture) = shared.water_textures.lock().unwrap().get(path) {
                return texture.clone();
            }
            let texture = Arc::new(water::Texture { path: path.to_string(), image: decode_mips(fs, path, "water") });
            shared.water_textures.lock().unwrap().entry(path.to_string()).or_insert(texture).clone()
        })
        .collect();
    water
}

/// A model with something to draw.
fn read_model(fs: &FileSystem, path: &str) -> Option<Model> {
    parse_model(fs, path).filter(|m| !m.indices.is_empty() || !m.lights.is_empty())
}

/// A creature's, which can be a camera alone: a cinematic's actors are such.
fn read_creature(fs: &FileSystem, path: &str) -> Option<Model> {
    parse_model(fs, path).filter(|m| !m.indices.is_empty() || !m.lights.is_empty() || !m.cameras.is_empty())
}

/// `AP_State0_Idle`, the sequence a placed prop plays when its placement names none (`FUN_1403773f0`).
const PLACED_SEQUENCE: u32 = 1118;

/// The key the model at `path` is read and kept under for a placement that has it play `sequence`: the path, and the
/// sequence behind it when it is not the usual one. [`parse_model`] takes it.
pub fn prop_key(path: &str, sequence: Option<u32>) -> String {
    match sequence.filter(|s| *s != PLACED_SEQUENCE) {
        Some(s) if !path.is_empty() => format!("{path}|{s}"),
        _ => path.to_string(),
    }
}

/// Have a prop's model stand in `sequence`, where it has it: that is the one it plays, and what collides is the mesh
/// that goes with it. **PROVISIONAL**: the client goes on to another sequence where the model has not this one.
fn stand_in(model: &mut Model, sequence: u16) {
    if !model.animations.iter().any(|a| a.sequence_id == sequence && a.end_ms > a.start_ms) {
        return;
    }
    model.animations.retain(|a| a.sequence_id == sequence);
    // What a prop plays is its stand (`PropAnimator`).
    model.animations.iter_mut().for_each(|a| a.sequence_id = 150);
    let record = model.collision_sequences.iter().find(|(s, _)| *s == sequence).map_or(0, |(_, r)| *r as usize);
    if record < model.collision.len() {
        model.collision.swap(0, record);
    }
}

/// Read a model by its path, or by a [`prop_key`].
pub fn parse_model(fs: &FileSystem, key: &str) -> Option<Model> {
    let (path, sequence) = match key.rsplit_once('|') {
        Some((path, s)) => (path, s.parse().ok()),
        None => (key, None),
    };
    let qualified = backdrop::qualify(path);
    match fs.read(&qualified).map_err(anyhow::Error::from).and_then(|b| Model::parse(&b).map_err(anyhow::Error::from)) {
        Ok(mut m) => {
            if let Some(s) = sequence {
                stand_in(&mut m, s);
            }
            Some(m)
        }
        Err(e) => {
            log::warn!("world: prop model {qualified}: {e}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_prop_shows_its_keyed_parts_by_its_placement() {
        // Key 75 on by default (a collision volume's box), 61 on by default, 62 off, 166 on by default, no geoset.
        let parts = [Some(0x1_004b), Some(0x1_003d), Some(0x3e), Some(0x1_00a6), None];
        assert_eq!(parts.map(|e| prop_part_shown(e, false)), [false, true, false, false, true]);
        assert_eq!(parts.map(|e| prop_part_shown(e, true)), [true, true, false, true, true]);
    }

    #[test]
    fn a_prop_stands_in_the_sequence_its_placement_names() {
        assert_eq!(prop_key("a.m3", None), "a.m3");
        assert_eq!(prop_key("a.m3", Some(1118)), "a.m3");
        assert_eq!(prop_key("a.m3", Some(1120)), "a.m3|1120");
        // A gate: shut in 150 and 1118, open in 1120 with a collision mesh of its own.
        let animation = |sequence_id, start_ms, end_ms| openstar_vfs::m3::Animation { sequence_id, start_ms, end_ms, ..Default::default() };
        let mesh = |x: f32| openstar_vfs::m3::CollisionMesh { vertices: vec![[x, 0.0, 0.0]], ..Default::default() };
        let gate = || Model {
            animations: vec![animation(150, 0, 33), animation(1118, 33, 67), animation(1120, 1667, 1700)],
            collision: vec![mesh(0.0), mesh(1.0)],
            collision_sequences: vec![(1109, 1), (1120, 1)],
            ..Default::default()
        };
        let mut open = gate();
        stand_in(&mut open, 1120);
        assert_eq!(open.animations.iter().map(|a| (a.sequence_id, a.start_ms)).collect::<Vec<_>>(), [(150, 1667)]);
        assert_eq!(open.collision[0].vertices[0][0], 1.0);
        // One it has not leaves it as it is.
        let mut other = gate();
        stand_in(&mut other, 210);
        assert_eq!((other.animations.len(), other.collision[0].vertices[0][0]), (3, 0.0));
    }

    #[test]
    fn a_maps_files_are_named_for_its_folder() {
        let def = WorldDef {
            id: 51,
            asset_path: r"Map\Eastern".into(),
            screen_path: None,
            screen_model_path: None,
            chunk_bounds: [0; 4],
        };
        assert_eq!(def.map_stem(), "Map/Eastern/Eastern");
    }

    /// A cell whose raw heights come from `f(vx, vz)` over the 19 × 19 grid
    /// (border included, so `vx`, `vz` run −1..=17).
    fn cell(x: u8, z: u8, f: impl Fn(i32, i32) -> f32) -> TerrainCell {
        let side = area::CELL_VERTICES + 2;
        let heights: Vec<u16> = (0..side * side)
            .map(|i| {
                let (vx, vz) = ((i % side) as i32 - 1, (i / side) as i32 - 1);
                ((f(vx, vz) + 2048.0) * 8.0) as u16
            })
            .collect();
        TerrainCell {
            x,
            z,
            flags: 1,
            heights: Some(heights.into_boxed_slice()),
            layers: None,
            low_heights: None,
            sky_ids: None,
            sky_weights: None,
            blend_map: None,
            colour_map: None,
            zone_ids: None,
            zone_map: None,
            blend_detail: None,
            clutter_map: None,
            water: Vec::new(),
        }
    }

    #[test]
    fn flat_cell_meshes_in_world_space() {
        let area = Area { props: Vec::new(), cells: vec![cell(1, 2, |_, _| 10.0)] };
        let mesh = terrain_mesh(&area, (64, 65));
        // 17 × 17 corners, then 16 × 16 quad centres; four triangles a quad.
        assert_eq!(mesh.vertices.len(), 17 * 17 + 16 * 16);
        assert_eq!(mesh.indices.len(), 16 * 16 * 12);
        assert_eq!(mesh.vertices[17 * 17].position, [33.0, 10.0, 512.0 + 65.0]);
        // Tile (64, 65) starts at x 0, z 512; cell (1, 2) 32 and 64 in.
        assert_eq!(mesh.vertices[0].position, [32.0, 10.0, 512.0 + 64.0]);
        assert_eq!(mesh.vertices[17 * 17 - 1].position, [64.0, 10.0, 512.0 + 96.0]);
        // Cell (1, 2)'s maps start at texel (68, 136); its last vertex is on
        // texel 64 of them.
        let texel = |t: f32| (t + 0.5) / TILE_MAP_SIDE as f32;
        assert_eq!(mesh.vertices[0].uv, [texel(68.0), texel(136.0)]);
        assert_eq!(mesh.vertices[17 * 17 - 1].uv, [texel(68.0 + 64.0), texel(136.0 + 64.0)]);
        // The first centre sits on texel 2 of them.
        assert_eq!(mesh.vertices[17 * 17].uv, [texel(70.0), texel(138.0)]);
        assert_eq!(mesh.cells, vec![CellDraw { first_index: 0, index_count: 16 * 16 * 12, layers: [0; 4] }]);
        assert!(mesh.vertices.iter().all(|v| v.normal == [0.0, 1.0, 0.0]));
        // Counter-clockwise seen from above: each triangle's normal is up.
        for tri in mesh.indices.chunks(3) {
            let p = |i: u32| mesh.vertices[i as usize].position;
            let (a, b, c) = (p(tri[0]), p(tri[1]), p(tri[2]));
            let (u, v) = ([b[0] - a[0], b[2] - a[2]], [c[0] - a[0], c[2] - a[2]]);
            // y of (b − a) × (c − a) for points in the y = const plane.
            assert!(u[1] * v[0] - u[0] * v[1] > 0.0);
        }
    }

    #[test]
    fn slope_normals_lean_downhill_and_use_the_border() {
        // Rising 1 unit per vertex along x: the normal leans toward −x.
        let area = Area { props: Vec::new(), cells: vec![cell(0, 0, |vx, _| vx as f32)] };
        let mesh = terrain_mesh(&area, (64, 64));
        let expected = {
            let n = [-2.0f32, 4.0, 0.0];
            let len = (n[0] * n[0] + n[1] * n[1]).sqrt();
            [n[0] / len, n[1] / len, 0.0]
        };
        // Vertex 0 reaches the border vertex at −1 for its left neighbour.
        for v in [&mesh.vertices[0], &mesh.vertices[16]] {
            for k in 0..3 {
                assert!((v.normal[k] - expected[k]).abs() < 1e-5, "{:?}", v.normal);
            }
        }
    }

    #[test]
    fn cells_without_heights_are_skipped() {
        let mut empty = cell(0, 0, |_, _| 0.0);
        empty.heights = None;
        let area = Area { props: Vec::new(), cells: vec![empty, cell(1, 0, |_, _| 0.0)] };
        let mesh = terrain_mesh(&area, (64, 64));
        assert_eq!(mesh.vertices.len(), 17 * 17 + 16 * 16);
        assert_eq!(*mesh.indices.iter().max().unwrap(), 17 * 17 + 16 * 16 - 1);
    }

    #[test]
    fn holes_are_left_out_of_the_ground() {
        let side = area::CELL_VERTICES + 2;
        let mut holed = cell(0, 0, |_, _| 0.0);
        // The quad whose first corner is vertex (3, 5) alone; the border and the last row and column flag none here.
        let heights = holed.heights.as_mut().unwrap();
        for (vx, vz) in [(3, 5), (-1, 5), (16, 5), (3, 16)] {
            heights[(vz + 1) as usize * side + (vx + 1) as usize] |= 0x8000;
        }
        let mut open = cell(1, 0, |_, _| 0.0);
        open.heights.as_mut().unwrap().iter_mut().for_each(|h| *h |= 0x8000);
        let area = Area { props: Vec::new(), cells: vec![holed, open] };
        let mesh = terrain_mesh(&area, (64, 64));
        assert_eq!(mesh.indices.len(), (16 * 16 - 1) * 12);
        assert!(!mesh.indices.contains(&(17 * 17 + 5 * 16 + 3)), "the hole's centre is in no triangle");
        assert!(mesh.indices.contains(&(17 * 17 + 5 * 16 + 2)));
        assert_eq!(mesh.cells.len(), 1, "a cell of holes alone draws nothing");
    }

    #[test]
    fn far_land_takes_its_tiles_cells() {
        const SIDE: usize = area::LOW_CELL_VERTICES;
        // Tile (69, 60) is the sixth along X and the fifth along Z of its `_Low` tile: cells 10 and 11, 8 and 9.
        let low_cell = |x: u8, z: u8| {
            // A raw height is an eighth of a unit from −2048.
            let heights = (0..SIDE * SIDE).map(|i| 2048 * 8 + (i % SIDE) as u16 * 8).collect();
            TerrainCell { heights: None, low_heights: Some(heights), x, z, ..cell(0, 0, |_, _| 0.0) }
        };
        let area = Area { cells: vec![low_cell(10, 9), low_cell(12, 8)], props: Vec::new() };
        let (vertices, indices) = far_mesh(&area, (69, 60));
        assert_eq!((vertices.len(), indices.len()), (SIDE * SIDE, 32 * 32 * 6));
        // Its corner: 5 tiles east of the origin's, 4 north, and one `_Low` cell down.
        assert_eq!(vertices[0].position, [2560.0, 0.0, -2048.0 + 256.0]);
        assert_eq!(vertices[SIDE * SIDE - 1].position, [2816.0, 32.0, -2048.0 + 512.0]);
        assert!(far_mesh(&area, (0, 0)).0.is_empty());
    }

    #[test]
    fn tiles_within_is_nearest_first() {
        // (100, 100) lies in tile (64, 64), 100 units from its low edges.
        let tiles = tiles_within(100.0, 100.0, 150.0);
        assert_eq!(tiles[0], (64, 64));
        assert_eq!(tiles.len(), 4);
        assert!(tiles.contains(&(63, 63)));
        assert!(!tiles_within(100.0, 100.0, 50.0).contains(&(63, 64)));
        assert_eq!(tile_distance((64, 64), 100.0, 100.0), 0.0);
        assert_eq!(tile_distance((66, 64), 100.0, 100.0), 924.0);
    }

    #[test]
    fn picks_the_heaviest_sky() {
        let mut c = cell(0, 0, |_, _| 0.0);
        let mut ids = [0u32; 16];
        let mut weights = [0u8; 16];
        (ids[0], weights[0]) = (375, 40);
        (ids[1], weights[1]) = (380, 200);
        (ids[2], weights[2]) = (0, 255);
        (c.sky_ids, c.sky_weights) = (Some(ids), Some(weights));
        let area = Area { props: Vec::new(), cells: vec![c] };
        let sky_at = |x, z| skies_at(&area, (64, 64), x, z).first().map(|s| s.0);
        assert_eq!(sky_at(5.0, 5.0), Some(380));
        assert_eq!(sky_at(40.0, 5.0), None);
    }

    #[test]
    fn a_cells_corners_blend_their_skies() {
        let mut c = cell(0, 0, |_, _| 0.0);
        // Sky 1 at the corner x = z = 0 and at the +z one, sky 2 at the +x one, half of each at the far one.
        let mut ids = [0u32; 16];
        let mut weights = [0u8; 16];
        for (i, id, w) in [(0, 1, 255), (5, 2, 255), (8, 1, 255), (12, 1, 128), (13, 2, 127)] {
            (ids[i], weights[i]) = (id, w);
        }
        (c.sky_ids, c.sky_weights) = (Some(ids), Some(weights));
        let area = Area { props: Vec::new(), cells: vec![c] };
        let at = |x: f32, z: f32| skies_at(&area, (64, 64), x, z);
        assert_eq!(at(0.0, 0.0), [(1, 1.0)]);
        // Three quarters of the way to the +x corner.
        assert_eq!(at(24.0, 0.0), [(2, 0.75), (1, 0.25)]);
        assert_eq!(at(0.0, 24.0), [(1, 1.0)]);
        // The middle: a quarter of each corner.
        let middle = at(16.0, 16.0);
        assert_eq!((middle[0].0, middle[1].0), (1, 2));
        assert!((middle[0].1 - (0.5 + 0.25 * 128.0 / 255.0)).abs() < 1e-6);
        assert!((middle[0].1 + middle[1].1 - 1.0).abs() < 1e-6);
    }

    #[test]
    fn mip_chain_halves_to_one_texel() {
        // 4 × 2: left half black, right half white.
        let rgba: Vec<u8> = (0..8).flat_map(|i| if i % 4 < 2 { [0u8; 4] } else { [255u8; 4] }).collect();
        let mips = mip_chain(4, 2, rgba);
        assert_eq!(mips.iter().map(Vec::len).collect::<Vec<_>>(), vec![32, 8, 4]);
        assert_eq!(mips[1], [0, 0, 0, 0, 255, 255, 255, 255]);
        assert_eq!(mips[2], [128; 4]);
    }

    #[test]
    fn cell_maps_land_in_the_atlas() {
        let mut c = cell(2, 1, |_, _| 0.0);
        // A DXT1 block whose colours are both pure red: every texel red.
        let block = [0x00, 0xF8, 0x00, 0xF8, 0, 0, 0, 0];
        c.blend_map = Some(block.repeat(17 * 17).into());
        let maps = tile_maps(&Area { props: Vec::new(), cells: vec![c] });
        let texel = |atlas: &[u8], x: usize, z: usize| atlas[(z * TILE_MAP_SIDE + x) * 4..][..4].to_vec();
        assert_eq!(texel(&maps.blend, 2 * 68, 68), [255, 0, 0, 255]);
        assert_eq!(texel(&maps.blend, 2 * 68 + 67, 68 + 67), [255, 0, 0, 255]);
        assert_eq!(texel(&maps.blend, 2 * 68 - 1, 68), [0, 0, 0, 0]);
        assert_eq!(texel(&maps.colour, 0, 0), NEUTRAL_COLOUR);
    }

    #[test]
    fn the_ground_is_made_of_its_layers() {
        let mut c = cell(2, 1, |_, _| 0.0);
        let mut area = Area { props: Vec::new(), cells: vec![c.clone()] };
        // Tile (64, 64) starts at 0, 0.
        assert_eq!(ground_at(&area, (64, 64), 70.0, 40.0), None);
        c.layers = Some([5, 6, 7, 8]);
        area.cells[0] = c.clone();
        assert_eq!(ground_at(&area, (64, 64), 70.0, 40.0).unwrap()[0], (5, 255));
        // Red, but for the block of texels 12 to 15 across and 16 to 19 down: that one is green.
        let (red, green) = ([0x00, 0xF8, 0x00, 0xF8, 0, 0, 0, 0], [0xE0, 0x07, 0xE0, 0x07, 0, 0, 0, 0]);
        let mut blocks = red.repeat(17 * 17);
        blocks[(4 * 17 + 3) * 8..][..8].copy_from_slice(&green);
        c.blend_map = Some(blocks.into());
        area.cells[0] = c;
        assert_eq!(ground_at(&area, (64, 64), 70.0, 33.0).unwrap(), [(5, 255), (6, 0), (7, 0), (8, 0)]);
        assert_eq!(ground_at(&area, (64, 64), 64.0 + 6.5, 32.0 + 8.5).unwrap(), [(5, 0), (6, 255), (7, 0), (8, 0)]);
    }

    #[test]
    fn the_ground_is_of_the_material_that_weighs_most() {
        let row = |material, height| LayerMaterial { material, height };
        let rows = HashMap::from([(5, row(8, 1.0)), (6, row(14, 1.0)), (7, row(14, 1.0)), (9, row(0, 9.0)), (10, row(3, 3.0))]);
        assert_eq!(ground_material([(5, 200), (6, 55), (0, 0), (0, 0)], &rows), 8);
        // Two layers of one material together, and a high layer over a wider one.
        assert_eq!(ground_material([(5, 100), (6, 78), (7, 77), (0, 0)], &rows), 14);
        assert_eq!(ground_material([(5, 180), (10, 75), (0, 0), (0, 0)], &rows), 3);
        // A layer of no material does not count.
        assert_eq!(ground_material([(9, 200), (5, 55), (0, 0), (0, 0)], &rows), 8);
        assert_eq!(ground_material([(9, 255), (0, 0), (0, 0), (0, 0)], &rows), 0);
    }

    /// Neighbouring cells share their edge texels, so with the maps the right
    /// way round the last column of cell x matches the first of cell x + 1
    /// (and likewise rows along z). Needs game data:
    /// `OPENSTAR_DATA_PATH=<Patch> cargo test -p openstar-client -- --ignored cell_map_seams`.
    #[test]
    #[ignore]
    fn cell_map_seams() {
        let fs = FileSystem::mount(std::env::var("OPENSTAR_DATA_PATH").expect("OPENSTAR_DATA_PATH")).unwrap();
        let used = area::CELL_MAP_USED;
        for (field, tile) in [(17, (0x3e, 0x3b)), (17, (0x46, 0x3c)), (13, (0x3e, 0x3b)), (13, (0x46, 0x3c))] {
            let a = area::load_tile(&fs, r"Map\Eastern", tile.0, tile.1).expect("tile");
            let mut hist = std::collections::BTreeMap::new();
            for c in &a.cells {
                *hist.entry(c.flags).or_insert(0) += 1;
            }
            println!("tile {tile:02x?}: {} cells, {} blend maps, {} colour maps, flags {hist:x?}", a.cells.len(), a.cells.iter().filter(|c| c.blend_map.is_some()).count(), a.cells.iter().filter(|c| c.colour_map.is_some()).count());
            let side = area::CELL_MAP_SIDE;
            let decode = |c: &TerrainCell| {
                let (raw, format) = if field == 17 { (c.blend_map.as_deref(), 13) } else { (c.colour_map.as_deref(), 15) };
                raw.map(|r| openstar_vfs::tex::decode_blocks(r, side, side, format))
            };
            let texel = |m: &[u8], col: usize, row: usize| -> [i32; 3] {
                let at = (row * side + col) * 4;
                [m[at] as i32, m[at + 1] as i32, m[at + 2] as i32]
            };
            // Mean |difference| across shared edges: as stored, and transposed.
            let (mut straight, mut transposed, mut n) = (0i64, 0i64, 0i64);
            for c in &a.cells {
                let Some(m) = decode(c) else { continue };
                let right = a.cell(c.x as usize + 1, c.z as usize).and_then(decode);
                let below = a.cell(c.x as usize, c.z as usize + 1).and_then(decode);
                for k in 0..used {
                    let diff = |p: [i32; 3], q: [i32; 3]| (0..3).map(|i| (p[i] - q[i]).abs() as i64).sum::<i64>();
                    if let Some(r) = &right {
                        straight += diff(texel(&m, used - 1, k), texel(r, 0, k));
                        transposed += diff(texel(&m, k, used - 1), texel(r, k, 0));
                        n += 1;
                    }
                    if let Some(b) = &below {
                        straight += diff(texel(&m, k, used - 1), texel(b, k, 0));
                        transposed += diff(texel(&m, used - 1, k), texel(b, 0, k));
                        n += 1;
                    }
                }
            }
            let (straight, transposed) = (straight as f64 / n.max(1) as f64, transposed as f64 / n.max(1) as f64);
            println!("field {field} tile {tile:02x?}: mean edge mismatch {straight:.2} as stored, {transposed:.2} transposed ({n} texels)");
            // Colour maps match exactly; blend maps match per layer only
            // (neighbours order their layers differently), but still better
            // as stored.
            assert!(n > 0 && straight < transposed);
            if field == 13 {
                assert!(straight < 1.0);
            }
        }
    }

    /// Which channel weighs which of a cell's four layers: with the right
    /// mapping, the weight of each layer id agrees across a cell edge even when
    /// the neighbours list their layers in different orders. Needs game data
    /// (see [`cell_map_seams`]).
    #[test]
    #[ignore]
    fn blend_channel_mapping() {
        let fs = FileSystem::mount(std::env::var("OPENSTAR_DATA_PATH").expect("OPENSTAR_DATA_PATH")).unwrap();
        let (side, used) = (area::CELL_MAP_SIDE, area::CELL_MAP_USED);
        // Each mapping turns a texel's RGBA into the four layers' weights.
        type Mapping = fn([f32; 4]) -> [f32; 4];
        let mappings: [(&str, Mapping); 5] = [
            ("layer0 = rest, 1..3 = RGB", |t| [1.0 - t[0] - t[1] - t[2], t[0], t[1], t[2]]),
            ("0..2 = RGB, layer3 = rest", |t| [t[0], t[1], t[2], 1.0 - t[0] - t[1] - t[2]]),
            ("layer0 = rest, 1..3 = BGR", |t| [1.0 - t[0] - t[1] - t[2], t[2], t[1], t[0]]),
            ("0..3 = RGBA", |t| [t[0], t[1], t[2], t[3]]),
            ("0..3 = ARGB", |t| [t[3], t[0], t[1], t[2]]),
        ];
        for tile in [(0x3e, 0x3b), (0x46, 0x3c), (0x40, 0x40)] {
            let Some(a) = area::load_tile(&fs, r"Map\Eastern", tile.0, tile.1) else { continue };
            let maps: HashMap<(u8, u8), Vec<u8>> = a
                .cells
                .iter()
                .filter_map(|c| Some(((c.x, c.z), openstar_vfs::tex::decode_blocks(c.blend_map.as_deref()?, side, side, 13))))
                .collect();
            for (name, map) in &mappings {
                let weights = |c: &TerrainCell, col: usize, row: usize| -> HashMap<u32, f32> {
                    let m = &maps[&(c.x, c.z)];
                    let at = (row * side + col) * 4;
                    let t = [0, 1, 2, 3].map(|i| m[at + i] as f32 / 255.0);
                    let mut out = HashMap::new();
                    for (id, w) in c.layers.unwrap_or([0; 4]).into_iter().zip(map(t)) {
                        *out.entry(id).or_insert(0.0) += w;
                    }
                    out
                };
                let (mut total, mut n) = (0.0f64, 0usize);
                for c in a.cells.iter().filter(|c| maps.contains_key(&(c.x, c.z))) {
                    let pairs = [
                        (a.cell(c.x as usize + 1, c.z as usize), true),
                        (a.cell(c.x as usize, c.z as usize + 1), false),
                    ];
                    for (other, along_x) in pairs {
                        let Some(o) = other.filter(|o| maps.contains_key(&(o.x, o.z))) else { continue };
                        for k in 0..used {
                            let (p, q) = if along_x {
                                (weights(c, used - 1, k), weights(o, 0, k))
                            } else {
                                (weights(c, k, used - 1), weights(o, k, 0))
                            };
                            let ids: HashSet<u32> = p.keys().chain(q.keys()).copied().collect();
                            total += ids.iter().map(|id| (p.get(id).unwrap_or(&0.0) - q.get(id).unwrap_or(&0.0)).abs() as f64).sum::<f64>();
                            n += 1;
                        }
                    }
                }
                let mismatch = total / n.max(1) as f64;
                println!("tile {tile:02x?} {name}: mean per-layer weight mismatch {mismatch:.4}");
                if name.starts_with("0..2 = RGB") {
                    // The mapping the shader uses: agreement to DXT1 rounding.
                    assert!(n > 0 && mismatch < 0.01, "{name}: {mismatch}");
                }
            }
        }
    }

    #[test]
    fn texture_keys_normalise() {
        assert_eq!(texture_key(r"Art\Foo\Bar.tex"), texture_key("ClientData://Art/foo/BAR.tex"));
    }
}
