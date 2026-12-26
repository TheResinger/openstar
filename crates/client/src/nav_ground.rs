//! The walkable grid of a part of a world, for the headless client: what the mover collides with there
//! ([`CollisionWorld`] and the terrain, the same as the window client's world has), read with no window and no GPU, and
//! handed to `openstar-nav`, which reads nothing itself. The window client has no use for it: the game has no
//! pathfinding for the player.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use glam::Vec3;
use openstar_nav::bake::{self, BakeReport, Terrain, QUADS};
use openstar_nav::grid::{Nav, CELL, EASY_SLOPE_DEG, EASY_STEP, MAX_SLOPE_DEG, NO_REGION, ORIGIN, SAMPLES, STEP, TILE};
use openstar_nav::path::{self, Found, Search};
use openstar_vfs::area::{self, Area, TerrainCell};
use openstar_vfs::i3::Structure;
use openstar_vfs::FileSystem;

use crate::collision::{CollisionWorld, WorldTriangles};
use crate::structure::{self, Building, BuildingRef, SectorRef, Solid};
use crate::world::{self, TileId, WorldDef};

/// How far a grid reaches round what it is made for (m): the way round what stands between two places.
pub const MARGIN: f32 = 160.0;
/// The nodes a search of cells may open, one stretch of a long way at a time.
const SEARCH_NODES: usize = 150_000;
/// A way is searched by regions first when its ends are farther apart than this (m), this many regions at a time.
const NEAR: f32 = 96.0;
const STRETCH: usize = 14;
/// How far from a place the floor taken for it may be, sideways, up and down (m): a unit may stand on a crate or a step
/// the walk does not reach.
const SNAP: f32 = 3.0;
const SNAP_UP: f32 = 2.5;
const SNAP_DOWN: f32 = 6.0;

/// The ground of a world round some places.
pub struct Ground {
    fs: Arc<FileSystem>,
    /// The map folder.
    map: String,
    areas: HashMap<TileId, Arc<Area>>,
    /// The tiles asked for, those the map does not have among them.
    tiles: HashSet<TileId>,
    props: CollisionWorld,
    buildings: HashSet<String>,
    /// The sectors of the buildings read, by the key their solid part goes under.
    sectors: HashMap<Arc<str>, SectorRef>,
    structures: Mutex<HashMap<String, Option<Arc<Structure>>>>,
}

impl Ground {
    /// `None` when `World.tbl` has no such world.
    pub fn new(fs: Arc<FileSystem>, world_id: u32) -> Option<Ground> {
        let map = WorldDef::load(&fs, world_id)?.asset_path;
        Some(Ground {
            fs,
            map,
            areas: HashMap::new(),
            tiles: HashSet::new(),
            props: CollisionWorld::default(),
            buildings: HashSet::new(),
            sectors: HashMap::new(),
            structures: Mutex::default(),
        })
    }

    /// Hold exactly `tiles`, reading those not held yet, on threads of its own while the caller waits.
    pub fn hold(&mut self, tiles: &[TileId]) {
        let gone: Vec<TileId> = self.tiles.iter().copied().filter(|t| !tiles.contains(t)).collect();
        for tile in &gone {
            self.tiles.remove(tile);
            self.areas.remove(tile);
            self.props.remove_tile(*tile);
        }
        let fresh: Vec<TileId> = tiles.iter().copied().filter(|t| self.tiles.insert(*t)).collect();
        let (fs, map) = (&self.fs, &self.map);
        let areas = on_threads(&fresh, |t| area::load_tile(fs, map, t.0, t.1));
        let mut wanted: Vec<BuildingRef> = Vec::new();
        for (tile, mut area) in fresh.into_iter().zip(areas).filter_map(|(t, a)| Some((t, a?))) {
            self.props.add_tile(tile, &area);
            wanted.extend(area.props.iter().filter_map(BuildingRef::of).filter(|b| self.buildings.insert(b.key())));
            // Only the heights are read from here on.
            area.props = Vec::new();
            for c in &mut area.cells {
                (c.blend_map, c.colour_map, c.zone_map, c.blend_detail, c.clutter_map) = (None, None, None, None, None);
                c.water = Vec::new();
            }
            self.areas.insert(tile, Arc::new(area));
        }
        let structures = &self.structures;
        let read_structure = |path: &str| {
            let key = world::texture_key(path);
            if let Some(known) = structures.lock().unwrap().get(&key) {
                return known.clone();
            }
            let read = structure::read_structure(fs, path).map(Arc::new);
            structures.lock().unwrap().entry(key).or_insert(read).clone()
        };
        let read: Vec<(Building, Vec<SectorRef>)> = on_threads(&wanted, |b| structure::load(fs, b, read_structure));
        for (building, (parts, sectors)) in wanted.iter().zip(read) {
            self.props.add_building(&building.key(), Arc::new(parts));
            self.sectors.extend(sectors.into_iter().map(|s| (s.key.clone(), s)));
        }
        // What the solid things among them are made of.
        let mut missing: Vec<String> = self.props.missing_meshes().into_iter().map(str::to_owned).collect();
        missing.sort_unstable();
        enum Read {
            Sector(Option<Arc<Solid>>),
            Model(Option<Box<openstar_vfs::m3::Model>>),
        }
        let sectors = &self.sectors;
        let read = on_threads(&missing, |key| match sectors.get(key.as_str()) {
            Some(s) => Read::Sector(structure::read_sector(fs, s).1.map(Arc::new)),
            None => Read::Model(world::parse_model(fs, key).map(|m| {
                // Its drawn triangles, which only a camera would be kept out of, are not needed.
                Box::new(openstar_vfs::m3::Model {
                    collision: m.collision,
                    collision_min: m.collision_min,
                    collision_max: m.collision_max,
                    ..Default::default()
                })
            })),
        });
        for (key, read) in missing.iter().zip(read) {
            match read {
                Read::Sector(solid) => self.props.add_sector(key, solid),
                Read::Model(model) => self.props.add_model(key, model.as_deref(), None),
            }
        }
    }

    /// What the mover meets here.
    pub fn triangles(&self) -> WorldTriangles<'_> {
        WorldTriangles { areas: &self.areas, props: &self.props }
    }

    /// Bake the grid of the box `[x0, z0, x1, z1]`, of the tiles held, with the slopes and ledges the mover takes
    /// easily, or `steep` all it can.
    pub fn grid(&self, window: [f32; 4], steep: bool) -> Grid {
        let bounds = window.map(|v| (v / TILE).floor() as i32 + ORIGIN);
        let mut terrain = Vec::new();
        for (tile, area) in &self.areas {
            for c in &area.cells {
                // The grid's tiles are quarters of a cell.
                let at = |tile: u8, c: u8| (tile as i32 * area::CELLS_PER_SIDE as i32 + c as i32) * 2;
                for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let (gx, gz) = (at(tile.0, c.x) + dx, at(tile.1, c.z) + dz);
                    if (bounds[0]..=bounds[2]).contains(&gx) && (bounds[1]..=bounds[3]).contains(&gz) {
                        terrain.extend(terrain_of(c, (dx, dz), gx, gz));
                    }
                }
            }
        }
        terrain.sort_by_key(|t| (t.gz, t.gx));
        let (max_slope, max_step) = if steep { (MAX_SLOPE_DEG, STEP) } else { (EASY_SLOPE_DEG, EASY_STEP) };
        let (bytes, report) = bake::bake(&bake::Inputs { terrain, solids: self.props.solids(), max_slope, max_step }, bounds);
        Grid::new(bytes, report, window)
    }
}

/// A quarter of a terrain cell as the grid takes it, a tile with the global index `(gx, gz)`.
fn terrain_of(cell: &TerrainCell, quarter: (i32, i32), gx: i32, gz: i32) -> Option<Terrain> {
    cell.heights.as_ref()?;
    let (x0, z0) = (quarter.0 * QUADS as i32, quarter.1 * QUADS as i32);
    let mut corners = Box::new([0u16; SAMPLES * SAMPLES]);
    for (k, q) in corners.iter_mut().enumerate() {
        *q = openstar_nav::grid::q_of(cell.vertex_height(x0 + (k % SAMPLES) as i32, z0 + (k / SAMPLES) as i32)?);
    }
    let mut centres = Box::new([f32::NAN; QUADS * QUADS]);
    for (k, y) in centres.iter_mut().enumerate() {
        let (x, z) = (x0 + (k % QUADS) as i32, z0 + (k / QUADS) as i32);
        if !cell.quad_is_hole(x, z) {
            *y = cell.quad_centre_height(x, z)?;
        }
    }
    Some(Terrain { gx, gz, corners, centres })
}

/// `f` of each of `items`, on a few threads.
fn on_threads<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let mut done: Vec<(usize, R)> = std::thread::scope(|scope| {
        let work = || {
            let mut out = Vec::new();
            loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(item) = items.get(i) else { return out };
                out.push((i, f(item)));
            }
        };
        let threads: Vec<_> = (0..world::workers().min(items.len())).map(|_| scope.spawn(work)).collect();
        threads.into_iter().flat_map(|t| t.join().expect("a thread reading the ground")).collect()
    });
    done.sort_unstable_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

/// The box `margin` round some places, and the tiles it lies in.
pub fn window_round(places: &[Vec3], margin: f32) -> ([f32; 4], Vec<TileId>) {
    let (lo, hi) = places.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
    let window = [lo.x - margin, lo.z - margin, hi.x + margin, hi.z + margin];
    let index = |v: f32| area::tile_index(v).clamp(0, 2 * area::TILE_ORIGIN - 1) as u8;
    let tiles = (index(window[1])..=index(window[3])).flat_map(|z| (index(window[0])..=index(window[2])).map(move |x| (x, z)));
    (window, tiles.collect())
}

/// A walkable grid and what is known of it.
pub struct Grid {
    pub nav: Nav,
    /// The connected part each region is of ([`Nav::region_components`]).
    pub parts: Vec<u32>,
    pub report: BakeReport,
    window: [f32; 4],
}

/// The grids of one box: the easy ground, and with the steep as well once a way asked for it.
pub struct Grids {
    pub easy: Arc<Grid>,
    steep: Option<Arc<Grid>>,
}

impl Grids {
    pub fn new(ground: &Ground, window: [f32; 4]) -> Grids {
        Grids { easy: Arc::new(ground.grid(window, false)), steep: None }
    }

    /// [`Grid::way`] over easy ground, or else over steep, with the grid it lies on. The easy way is taken however long: a
    /// steep one the mover may not get up. `ground` is what the grids were
    /// made of.
    pub fn way(&mut self, ground: &Ground, search: &mut Search, from: Vec3, to: Vec3) -> Result<(Vec<Vec3>, Arc<Grid>), NoWay> {
        if let Ok(way) = self.easy.way(search, from, to) {
            return Ok((way, self.easy.clone()));
        }
        let steep = self.steep.get_or_insert_with(|| Arc::new(ground.grid(self.easy.window, true)));
        Ok((steep.way(search, from, to)?, steep.clone()))
    }
}

/// Why there is no way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoWay {
    /// No floor by the start or by the goal.
    NoStart,
    NoGoal,
    /// The grid has no way from the one to the other.
    CutOff,
    /// The search gave up.
    TooFar,
}

impl std::fmt::Display for NoWay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            NoWay::NoStart => "no walkable floor where we stand",
            NoWay::NoGoal => "no walkable floor at the goal",
            NoWay::CutOff => "the grid has no way there",
            NoWay::TooFar => "the search gave up",
        })
    }
}

impl Grid {
    /// The grid baked as `bytes` over the box `window`.
    pub fn new(bytes: Vec<u8>, report: BakeReport, window: [f32; 4]) -> Grid {
        let nav = Nav::from_bytes(bytes).expect("a grid just baked");
        Grid { parts: nav.region_components(), nav, report, window }
    }

    /// Whether the grid reaches `margin` round `p`.
    pub fn covers(&self, p: Vec3, margin: f32) -> bool {
        let [x0, z0, x1, z1] = self.window;
        p.x - margin >= x0 && p.z - margin >= z0 && p.x + margin <= x1 && p.z + margin <= z1
    }

    /// The floors that may be taken for `p`, nearest first: the nearest of each connected part of the grid, as how far
    /// it is, the part and where.
    fn floors_by(&self, p: Vec3) -> Vec<(f32, u32, Vec3)> {
        let mut near: Vec<(f32, u32, Vec3)> = Vec::new();
        let r = (SNAP / CELL).ceil() as i32;
        for (dx, dz) in (-r..=r).flat_map(|dx| (-r..=r).map(move |dz| (dx, dz))) {
            let (x, z) = (middle(p.x + dx as f32 * CELL), middle(p.z + dz as f32 * CELL));
            let Some((tile, cell)) = self.nav.cell_at(x, z) else { continue };
            for f in self.nav.floors(&tile, cell).filter(|f| f.walkable() && f.region != NO_REGION) {
                let at = Vec3::new(x, f.top, z);
                let up = at.y - p.y;
                // Under one's own feet the cell is this one, wherever its middle is.
                let flat = if (dx, dz) == (0, 0) { 0.0 } else { Vec3::new(at.x - p.x, 0.0, at.z - p.z).length() };
                if flat > SNAP || !(-SNAP_DOWN..=SNAP_UP).contains(&up) {
                    continue;
                }
                let (far, part) = (flat + up.abs(), self.parts[(tile.first_region + f.region as u32) as usize]);
                match near.iter_mut().find(|n| n.1 == part) {
                    Some(n) if n.0 <= far => {}
                    Some(n) => *n = (far, part, at),
                    None => near.push((far, part, at)),
                }
            }
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near
    }

    /// The way from `from` to `to`: its corners, the last by the floor nearest `to`.
    pub fn way(&self, search: &mut Search, from: Vec3, to: Vec3) -> Result<Vec<Vec3>, NoWay> {
        let (starts, goals) = (self.floors_by(from), self.floors_by(to));
        if starts.is_empty() || goals.is_empty() {
            return Err(if starts.is_empty() { NoWay::NoStart } else { NoWay::NoGoal });
        }
        let pairs = starts.iter().flat_map(|s| goals.iter().filter(move |g| g.1 == s.1).map(move |g| (s, g)));
        let Some((start, goal)) = pairs.min_by(|a, b| (a.0 .0 + a.1 .0).total_cmp(&(b.0 .0 + b.1 .0))) else {
            return Err(NoWay::CutOff);
        };
        let goal = goal.2.to_array();
        let mut way: Vec<Vec3> = Vec::new();
        // Where the walker stands on no floor the way goes from, first onto the one it does.
        let cell = |p: Vec3| (middle(p.x), middle(p.z));
        let mut at = if cell(from) != cell(start.2) {
            way.push(start.2);
            start.2.to_array()
        } else {
            [from.x, start.2.y, from.z]
        };
        // A long way comes in stretches.
        for _ in 0..200 {
            let found = path::route(search, &self.nav, at, goal, 0.75, NEAR, STRETCH, &());
            let last = search.corners.last().copied();
            way.extend(search.corners.iter().map(|c| Vec3::from_array(*c)));
            match (found, last) {
                (Found::Full, _) => return Ok(way),
                (Found::Partial, Some(last)) if last != at => at = last,
                _ => return Err(NoWay::TooFar),
            }
        }
        Err(NoWay::TooFar)
    }

    /// The height of the floor under a walker that was at `p`'s height a step ago.
    pub fn floor(&self, p: Vec3) -> Option<f32> {
        self.nav.floor_near(p.to_array(), 1.7, 1.7)
    }
}

/// The middle of the grid's cell `v` lies in, along one axis.
fn middle(v: f32) -> f32 {
    ((v / CELL).floor() + 0.5) * CELL
}

/// The search [`Grid::way`] uses, kept from one to the next.
pub fn new_search() -> Search {
    let mut search = Search::new(SEARCH_NODES);
    search.walls = path::WALLS;
    search
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Level ground at 10 over 96 m from the origin, with a wall along x = 40 from z = 10 to z = 96.
    pub fn walled() -> Grid {
        let [a, b, c, d] = [[40.2, 9.0, 10.0], [40.2, 9.0, 96.0], [40.2, 14.0, 96.0], [40.2, 14.0, 10.0]];
        let tri = |a: [f32; 3], b: [f32; 3], c: [f32; 3]| [a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]];
        let (bytes, report) = bake::bake_synthetic(3, 10.0, &[tri(a, b, c), tri(a, c, d)]);
        Grid::new(bytes, report, [0.0, 0.0, 96.0, 96.0])
    }

    #[test]
    fn a_way_goes_round_the_wall_and_ends_by_its_goal() {
        let grid = walled();
        let (from, to) = (Vec3::new(30.0, 10.3, 50.0), Vec3::new(50.0, 9.8, 50.0));
        let way = grid.way(&mut new_search(), from, to).unwrap();
        assert!(way.iter().any(|c| c.z < 10.0), "round the wall's end: {way:?}");
        assert!(way.last().unwrap().distance(to) < 1.0, "{way:?}");
        assert_eq!(grid.way(&mut new_search(), from, Vec3::new(50.0, 40.0, 50.0)), Err(NoWay::NoGoal));
        assert!(grid.covers(from, 20.0) && !grid.covers(from, 40.0));
    }

    #[test]
    fn a_window_takes_in_the_tiles_it_lies_in() {
        let (window, tiles) = window_round(&[Vec3::new(10.0, 0.0, 10.0), Vec3::new(600.0, 0.0, 20.0)], 30.0);
        assert_eq!(window, [-20.0, -20.0, 630.0, 50.0]);
        let o = area::TILE_ORIGIN as u8;
        assert_eq!(tiles, [(o - 1, o - 1), (o, o - 1), (o + 1, o - 1), (o - 1, o), (o, o), (o + 1, o)]);
    }
}
