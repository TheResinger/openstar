//! Loading the world the server puts the player in (`ServerChangeWorld`).
//!
//! The server sends only a world id and a position; the client derives the
//! rest from `DB\World.tbl` and the map's `.area` tiles (WORLD_LOADING.md).
//! This module is the CPU side and touches no GPU:
//!
//! - [`WorldDef`]: the World.tbl row (map folder, loading screen, bounds).
//! - [`terrain_mesh`]: a tile's terrain cells as one triangle mesh.
//! - [`Streamer`]: background threads that read the tiles around a point and
//!   the prop models they place, decoding the models' textures too, so the
//!   render thread only uploads ([`crate::scene`]).
//!
//! The client keeps the terrain cells within `lod.viewDistance` of its focus
//! (the camera) loaded, 640 units by default ([`LOAD_RADIUS`]); we stream
//! whole tiles by the same distance. The `_Low` tiles out to
//! `lod.farFogDistance` are not drawn yet (WORLD_LOADING.md).

use std::borrow::Cow;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

use openstar_vfs::area::{self, Area, Prop, TerrainCell};
use openstar_vfs::m3::Model;
use openstar_vfs::tbl::Tbl;
use openstar_vfs::tex::Texture;
use openstar_vfs::FileSystem;

use crate::backdrop;
use crate::scene::TextureSource;

/// Tiles whose square comes within this many units (in X/Z) of the camera
/// are loaded: the client's default `lod.viewDistance` (settings defaults at
/// `0x140c42a08`, read by `FUN_14043ddb0`). The client tests each 32-unit
/// cell's bounding box against it (`FUN_140368740`); we load whole tiles, so
/// we hold a little more. The setting varies with the quality level.
pub const LOAD_RADIUS: f32 = 640.0;
/// Loaded tiles are dropped once their square is this far away, a margin
/// past [`LOAD_RADIUS`] so a tile on the edge does not load and unload as
/// the camera moves along it.
pub const UNLOAD_RADIUS: f32 = LOAD_RADIUS + 256.0;

/// Background threads reading tiles and models.
const WORKERS: usize = 3;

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
    /// corner (WORLD_LOADING.md).
    pub chunk_bounds: [u32; 4],
}

/// The loading screen the client falls back to when a world names none
/// (`FUN_1400360f0`, WORLD_LOADING.md).
pub const DEFAULT_LOADING_SCREEN: &str = r"UI\Screens\UI_CRB_WorldID51_LoadScreen.tex";

impl WorldDef {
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

/// One vertex of a terrain mesh, in world space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TerrainVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    /// Cell-local texture coordinates, 0..1 across the cell (where a cell's
    /// blend map will be sampled once it is read).
    pub uv: [f32; 2],
}

/// A tile's terrain as one indexed triangle list.
#[derive(Debug, Clone, Default)]
pub struct TerrainMesh {
    pub vertices: Vec<TerrainVertex>,
    pub indices: Vec<u32>,
}

/// Mesh every cell of `area` that has a heightmap: 17 × 17 vertices 2 units
/// apart per cell, each quad split along its (x+1, z)–(x, z+1) diagonal like
/// [`TerrainCell::height_at`], wound counter-clockwise seen from above.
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
        let (ox, oz) = cell_origin(tile, cell);
        for vz in 0..side as i32 {
            for vx in 0..side as i32 {
                let h = |x: i32, z: i32| cell.vertex_height(x, z).unwrap_or(0.0);
                let y = h(vx, vz);
                // n ∝ (h(x−1) − h(x+1), 2·spacing, h(z−1) − h(z+1)).
                let n = [
                    h(vx - 1, vz) - h(vx + 1, vz),
                    2.0 * area::VERTEX_SPACING,
                    h(vx, vz - 1) - h(vx, vz + 1),
                ];
                let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                let last = (side - 1) as f32;
                mesh.vertices.push(TerrainVertex {
                    position: [
                        ox + vx as f32 * area::VERTEX_SPACING,
                        y,
                        oz + vz as f32 * area::VERTEX_SPACING,
                    ],
                    normal: [n[0] / len, n[1] / len, n[2] / len],
                    uv: [vx as f32 / last, vz as f32 / last],
                });
            }
        }
        let at = |x: usize, z: usize| base + (z * side + x) as u32;
        for z in 0..side - 1 {
            for x in 0..side - 1 {
                let (i0, i1, i2, i3) = (at(x, z), at(x + 1, z), at(x, z + 1), at(x + 1, z + 1));
                mesh.indices.extend_from_slice(&[i0, i2, i1, i1, i2, i3]);
            }
        }
    }
    mesh
}

/// World X/Z of a cell's corner (its smallest coordinates).
fn cell_origin(tile: TileId, cell: &TerrainCell) -> (f32, f32) {
    (
        area::tile_origin(tile.0) + cell.x as f32 * area::CELL_SIZE,
        area::tile_origin(tile.1) + cell.z as f32 * area::CELL_SIZE,
    )
}

/// The `WorldSky.tbl` id with the largest weight in the cell under world
/// `(x, z)` of `area` (tile `tile`). **PROVISIONAL**: how the client blends a
/// cell's 16 sky ids by their weights is not traced; this takes the main one.
pub fn sky_at(area: &Area, tile: TileId, x: f32, z: f32) -> Option<u32> {
    let lx = x - area::tile_origin(tile.0);
    let lz = z - area::tile_origin(tile.1);
    let (cx, cz) = ((lx / area::CELL_SIZE).floor(), (lz / area::CELL_SIZE).floor());
    if !(0.0..area::CELLS_PER_SIDE as f32).contains(&cx) || !(0.0..area::CELLS_PER_SIDE as f32).contains(&cz) {
        return None;
    }
    let cell = area.cell(cx as usize, cz as usize)?;
    let (ids, weights) = (cell.sky_ids?, cell.sky_weights?);
    ids.iter()
        .zip(weights)
        .filter(|&(&id, w)| id != 0 && w > 0)
        .max_by_key(|&(_, w)| w)
        .map(|(&id, _)| id)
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
}

/// A prop model read by the [`Streamer`], with its textures decoded.
pub struct LoadedModel {
    /// The prop path as the `.area` stores it.
    pub path: String,
    /// `None` when the model is missing or fails to parse (logged).
    pub model: Option<Model>,
    pub textures: DecodedTextures,
}

/// What the [`Streamer`] delivers.
pub enum Loaded {
    Tile(LoadedTile),
    Model(Box<LoadedModel>),
}

/// Textures decoded off the render thread, by normalised path, with the
/// archives as the fallback for any the model asks for that were not
/// decoded ahead.
pub struct DecodedTextures {
    fs: Arc<FileSystem>,
    by_path: HashMap<String, Texture>,
}

impl DecodedTextures {
    /// Decode every texture `model` names, plus the flat normal map empty
    /// layers use (`scene::BLANK_NORMAL`).
    fn decode(fs: Arc<FileSystem>, model: &Model) -> DecodedTextures {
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
            // Failures are left to the fallback, which logs them on use.
            if let Ok(tex) = fs.read(&backdrop::qualify(path)).map_err(anyhow::Error::from).and_then(|b| {
                openstar_vfs::tex::decode(&b).map_err(anyhow::Error::from)
            }) {
                by_path.insert(key, tex);
            }
        }
        DecodedTextures { fs, by_path }
    }
}

impl TextureSource for DecodedTextures {
    fn texture(&self, path: &str) -> anyhow::Result<Cow<'_, Texture>> {
        match self.by_path.get(&texture_key(path)) {
            Some(tex) => Ok(Cow::Borrowed(tex)),
            None => self.fs.as_ref().texture(path),
        }
    }
}

/// `Art\Foo.tex`, `Art/foo.tex` and `ClientData://Art/Foo.tex` are one key.
fn texture_key(path: &str) -> String {
    let p = path.replace('\\', "/").to_ascii_lowercase();
    p.strip_prefix("clientdata://").map(str::to_string).unwrap_or(p)
}

/// Whether a prop is drawn: `.m3` models only. **PROVISIONAL**: `.i3` and
/// `.dgn` props (under 1 % of Eastern's) are not read yet.
pub fn is_drawn_prop(prop: &Prop) -> bool {
    !prop.path.is_empty() && prop.model_type == area::ModelType::M3
}

enum Job {
    Tile(TileId),
    Model(String),
}

/// The job queue the workers share. Tiles go ahead of models, so the ground
/// arrives first.
#[derive(Default)]
struct Queue {
    tiles: VecDeque<TileId>,
    models: VecDeque<String>,
}

struct Shared {
    queue: Mutex<Queue>,
    wake: Condvar,
    stop: AtomicBool,
    /// Model paths already queued in this world (each is read once).
    seen_models: Mutex<HashSet<String>>,
}

/// Reads tiles and prop models on background threads. Dropping it stops the
/// threads (any read in progress finishes first).
pub struct Streamer {
    shared: Arc<Shared>,
    rx: Receiver<Loaded>,
    workers: Vec<thread::JoinHandle<()>>,
    /// Tiles requested and not yet unloaded.
    requested: HashSet<TileId>,
    /// Models delivered by [`Streamer::poll`].
    models_delivered: usize,
}

impl Streamer {
    pub fn new(fs: Arc<FileSystem>, map_asset: String) -> Streamer {
        let shared = Arc::new(Shared {
            queue: Mutex::new(Queue::default()),
            wake: Condvar::new(),
            stop: AtomicBool::new(false),
            seen_models: Mutex::new(HashSet::new()),
        });
        let (tx, rx) = mpsc::channel();
        let workers = (0..WORKERS)
            .map(|i| {
                let (fs, shared, tx, map) = (fs.clone(), shared.clone(), tx.clone(), map_asset.clone());
                thread::Builder::new()
                    .name(format!("world-loader-{i}"))
                    .spawn(move || worker(fs, map, shared, tx))
                    .expect("spawn world loader")
            })
            .collect();
        Streamer { shared, rx, workers, requested: HashSet::new(), models_delivered: 0 }
    }

    /// Request the tiles around `(x, z)` that are not loaded yet, nearest
    /// first, and return the loaded ones now too far away, which the caller
    /// should drop. Their queued reads are cancelled.
    pub fn update(&mut self, x: f32, z: f32) -> Vec<TileId> {
        let wanted = tiles_within(x, z, LOAD_RADIUS);
        let far: Vec<TileId> = self
            .requested
            .iter()
            .copied()
            .filter(|&t| tile_distance(t, x, z) > UNLOAD_RADIUS)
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

    /// Whether `tile` is requested (loaded or on its way).
    pub fn is_requested(&self, tile: TileId) -> bool {
        self.requested.contains(&tile)
    }

    /// Reads still queued (tiles, models).
    pub fn queued(&self) -> (usize, usize) {
        let queue = self.shared.queue.lock().unwrap();
        (queue.tiles.len(), queue.models.len())
    }

    /// Models found in the loaded tiles and not delivered yet (queued or
    /// being read).
    pub fn models_outstanding(&self) -> usize {
        self.shared.seen_models.lock().unwrap().len().saturating_sub(self.models_delivered)
    }

    /// What finished since the last call.
    pub fn poll(&mut self) -> Vec<Loaded> {
        let loaded: Vec<Loaded> = self.rx.try_iter().collect();
        self.models_delivered += loaded.iter().filter(|l| matches!(l, Loaded::Model(_))).count();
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
                if let Some(m) = queue.models.pop_front() {
                    break Job::Model(m);
                }
                queue = shared.wake.wait(queue).unwrap();
            }
        };
        let loaded = match job {
            Job::Tile(id) => {
                let area = area::load_tile(&fs, &map, id.0, id.1).unwrap_or_default();
                let terrain = terrain_mesh(&area, id);
                // Queue the models this tile places that no tile has yet.
                let fresh: Vec<String> = {
                    let mut seen = shared.seen_models.lock().unwrap();
                    area.props
                        .iter()
                        .filter(|p| is_drawn_prop(p))
                        .filter(|p| seen.insert(p.path.clone()))
                        .map(|p| p.path.clone())
                        .collect()
                };
                if !fresh.is_empty() {
                    shared.queue.lock().unwrap().models.extend(fresh);
                    shared.wake.notify_all();
                }
                Loaded::Tile(LoadedTile { id, area: Arc::new(area), terrain })
            }
            Job::Model(path) => {
                let start = std::time::Instant::now();
                let model = read_model(&fs, &path);
                let read = start.elapsed();
                let textures = match &model {
                    Some(m) => DecodedTextures::decode(fs.clone(), m),
                    None => DecodedTextures { fs: fs.clone(), by_path: HashMap::new() },
                };
                log::debug!(
                    "world: read {path} in {read:.1?}, {} textures in {:.1?}",
                    textures.by_path.len(),
                    start.elapsed() - read
                );
                Loaded::Model(Box::new(LoadedModel { path, model, textures }))
            }
        };
        if tx.send(loaded).is_err() {
            return; // the streamer is gone
        }
    }
}

fn read_model(fs: &FileSystem, path: &str) -> Option<Model> {
    let qualified = backdrop::qualify(path);
    match fs.read(&qualified).map_err(anyhow::Error::from).and_then(|b| Model::parse(&b).map_err(anyhow::Error::from)) {
        Ok(m) if !m.indices.is_empty() => Some(m),
        Ok(_) => None,
        Err(e) => {
            log::warn!("world: prop model {qualified}: {e}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            sky_ids: None,
            sky_weights: None,
        }
    }

    #[test]
    fn flat_cell_meshes_in_world_space() {
        let area = Area { props: Vec::new(), cells: vec![cell(1, 2, |_, _| 10.0)] };
        let mesh = terrain_mesh(&area, (64, 65));
        assert_eq!(mesh.vertices.len(), 17 * 17);
        assert_eq!(mesh.indices.len(), 16 * 16 * 6);
        // Tile (64, 65) starts at x 0, z 512; cell (1, 2) 32 and 64 in.
        assert_eq!(mesh.vertices[0].position, [32.0, 10.0, 512.0 + 64.0]);
        assert_eq!(mesh.vertices[17 * 17 - 1].position, [64.0, 10.0, 512.0 + 96.0]);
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
        assert_eq!(mesh.vertices.len(), 17 * 17);
        assert_eq!(*mesh.indices.iter().max().unwrap(), 17 * 17 - 1);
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
        assert_eq!(sky_at(&area, (64, 64), 5.0, 5.0), Some(380));
        assert_eq!(sky_at(&area, (64, 64), 40.0, 5.0), None);
    }

    #[test]
    fn texture_keys_normalise() {
        assert_eq!(texture_key(r"Art\Foo\Bar.tex"), texture_key("ClientData://Art/foo/BAR.tex"));
    }
}
