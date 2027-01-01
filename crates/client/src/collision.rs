//! Collision for walking in the world: the triangles near the player and a
//! swept ellipsoid that slides along them.
//!
//! What the client does (traced in `WildStar64.exe`, see docs/WORLD_LOADING.md,
//! "Collision (traced)"):
//!
//! - The land renderer answers "which triangles are in this box" (vtable
//!   slot 0x1A0, `FUN_14036b8d0`); movement asks with flags `0x4041`:
//!   terrain, the props' collision meshes (M3 header slot 0x490, walked by
//!   their kd-trees) and units that collide.
//! - Terrain triangles are each 2-unit quad fanned into four around a centre
//!   vertex (`TerrainCell::quad_triangles`); quads flagged as holes are left
//!   out (`FUN_140388e70`).
//! - The mover (`FUN_1407b6140`, one per world) sweeps an upright ellipsoid
//!   fitted in the unit's box: vertical radius half its height, horizontal
//!   radius the mean of its half widths (`FUN_1407b6330`). It turns the
//!   triangles around it into contact planes in the ellipsoid's unit space
//!   (`FUN_1407b74e0`; one it is behind is left out, `FUN_1407b6f20`), refuses motion into them (`FUN_1407b80b0`), moves to
//!   the first hit (`FUN_1407b93e0`) and slides, at most 64 times a move
//!   (`FUN_1407ba850`). Steps: rise by a third of the height (⅔ of the
//!   vertical radius), move, come back down (`FUN_1407ba0d0`).
//!
//! Gravity ([`GRAVITY`]) and the frictions that hold the shape on a slope ([`Friction`]: at gravity 32 up to 50°, and 45°
//! once sliding) are the controller's (`spec/rules/key-bindings.md` §6.7).
//!
//! What is ours (**PROVISIONAL**, not traced): how an edge holds the shape, with a floor under a step's threshold
//! ([`STEP_MIN_RATIO`]), the skin distance, and the push out of triangles the shape starts inside. Of the units only
//! platforms and `SimpleCollidable`s are collided with ([`CollisionWorld::set_units`]), as in the client.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use glam::{Mat4, Vec3};
use openstar_vfs::area::{self, Area, Prop};
use openstar_vfs::m3::{CollisionMesh, Model};

use crate::backdrop;
use crate::entities::SolidUnit;
use crate::structure::{Building, BuildingRef, Solid};
use crate::world::{self, TileId};

/// A world-space triangle.
pub type Triangle = [Vec3; 3];

/// Anything that can list the triangles in an axis-aligned box.
pub trait TriangleSource {
    /// Append every triangle that may touch `[min, max]` (extra ones are
    /// fine: the mover tests them).
    fn triangles_in_box(&self, min: Vec3, max: Vec3, out: &mut Vec<Triangle>);

    /// The flags of the ground under `at` (the terrain's zone map, unit `+0x1778`): a road, low gravity, ground to be slid
    /// off. None but on the world's own terrain.
    fn ground_flags(&self, _at: Vec3) -> u8 {
        0
    }
}

/// A drawn triangle with what it is made of.
#[derive(Debug, Clone, Copy)]
pub struct Face {
    pub corners: Triangle,
    /// Each corner's share of the material's layers, 0 to 255.
    pub weights: [[u8; 4]; 3],
    /// What those layers are made of ([`openstar_vfs::m3::MaterialLayer::surface`]).
    pub surfaces: [u32; 4],
}

/// The heaviest of the materials `surfaces` names by `weights`, the first of equals; none after the first 0 counts
/// (`FUN_140472cd0`).
pub fn heaviest(surfaces: [u32; 4], weights: [f32; 4]) -> u32 {
    let mut best = 0;
    for i in (1..4).take_while(|&i| surfaces[0] != 0 && surfaces[i] != 0) {
        if weights[best] < weights[i] {
            best = i;
        }
    }
    surfaces[best]
}

/// Side of the grid the placed props are bucketed on.
const GRID: f32 = 32.0;

/// What a placed thing collides by, with its bounds: a model's collision mesh (its first record, that of the state it is
/// placed in) or a structure's sector.
struct PropMesh {
    /// What a mover collides with.
    mesh: Option<Shape>,
    /// What it does with a shut door, where that is another: the mesh of `AP_State0_Idle`, of a model placed open.
    shut: Option<Shape>,
    /// What the camera is kept out of and what is stepped on: a model's drawn triangles ([`Drawn`]); a sector has all in
    /// one.
    drawn: Option<Arc<Drawn>>,
    min: Vec3,
    max: Vec3,
}

impl PropMesh {
    /// What a mover collides with, where a door unit that is shut or not (`door`) stands for the prop.
    fn shape(&self, door: Option<bool>) -> Option<&Shape> {
        self.shut.as_ref().filter(|_| door == Some(true)).or(self.mesh.as_ref())
    }
}

enum Shape {
    Model(CollisionMesh),
    Sector(Arc<Solid>),
}

/// A placement's flag: the camera's query does not get its drawn triangles. The prop answers that query by its vtable
/// `+0x110` (`FUN_14037a110`), which is this bit cleared (`FUN_140379200`): small plants and the like have it.
const UNSEEN: u32 = 0x20;

/// The drawn triangles of a model's submeshes that the camera is kept out of ([`Submesh::blocks_view`]) or that tell what
/// is stepped on ([`Submesh::stepped_on`]), in a grid over their bounds.
///
/// **PROVISIONAL**: skinned as the model's sequence starts, not as it plays; the client takes them as drawn
/// (`FUN_1402fd530`).
///
/// [`Submesh::blocks_view`]: openstar_vfs::m3::Submesh::blocks_view
/// [`Submesh::stepped_on`]: openstar_vfs::m3::Submesh::stepped_on
pub struct Drawn {
    positions: Vec<[f32; 3]>,
    /// Each position's share of its material's layers.
    weights: Vec<[u8; 4]>,
    triangles: Vec<[u32; 3]>,
    /// Each triangle's part of the model.
    part_of: Vec<u16>,
    parts: Vec<DrawnPart>,
    min: Vec3,
    max: Vec3,
    /// Cells along each axis, then for each cell where its triangles start in `members` (one more at the end).
    cells: [usize; 3],
    starts: Vec<u32>,
    members: Vec<u32>,
}

/// What a submesh gives to its triangles.
#[derive(Debug, Clone, Copy)]
struct DrawnPart {
    blocks_view: bool,
    stepped_on: bool,
    /// [`Face::surfaces`].
    surfaces: [u32; 4],
}

impl Drawn {
    pub fn of(model: &Model) -> Option<Drawn> {
        // Many props are shaped by their bones: a buttress is a stub until its bones stretch it.
        let skin = crate::scene::prop_rest_skin(model);
        let placed = |v: &openstar_vfs::m3::Vertex| {
            let p = Vec3::from_array(v.position);
            let Some(skin) = &skin else { return p };
            let mut sum = Vec3::ZERO;
            for (bone, weight) in v.bone_indices.iter().zip(v.bone_weights).filter(|(_, w)| *w > 0.0) {
                sum += skin.get(*bone as usize).map_or(p, |m| m.transform_point3(p)) * weight;
            }
            sum
        };
        let mut remap = vec![u32::MAX; model.vertices.len()];
        let (mut positions, mut weights, mut triangles) = (Vec::new(), Vec::new(), Vec::new());
        let (mut parts, mut part_of) = (Vec::new(), Vec::new());
        for s in model.submeshes.iter().filter(|s| s.blocks_view() || s.stepped_on()) {
            let surfaces = s.material.and_then(|m| model.materials.get(m)).map_or([0; 4], |m| m.surfaces());
            parts.push(DrawnPart { blocks_view: s.blocks_view(), stepped_on: s.stepped_on(), surfaces });
            let range = s.start_index as usize..(s.start_index + s.index_count) as usize;
            for tri in model.indices.get(range).unwrap_or_default().chunks_exact(3) {
                let mut corners = [0u32; 3];
                for (corner, &i) in corners.iter_mut().zip(tri) {
                    let v = (i + s.start_vertex) as usize;
                    let Some(slot) = remap.get_mut(v) else { return None };
                    if *slot == u32::MAX {
                        *slot = positions.len() as u32;
                        positions.push(placed(&model.vertices[v]).to_array());
                        weights.push(model.vertices[v].blend_weights);
                    }
                    *corner = *slot;
                }
                triangles.push(corners);
                part_of.push((parts.len() - 1) as u16);
            }
        }
        (!triangles.is_empty()).then(|| Drawn { weights, parts, part_of, ..Drawn::new(positions, triangles) })
    }

    /// The triangles in their grid, none with a part yet.
    fn new(positions: Vec<[f32; 3]>, triangles: Vec<[u32; 3]>) -> Drawn {
        let (mut min, mut max) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for p in &positions {
            min = min.min(Vec3::from_array(*p));
            max = max.max(Vec3::from_array(*p));
        }
        // About eight triangles to a cell, the cells near cubes.
        let size = (max - min).max(Vec3::splat(1e-3));
        let side = (size.x * size.y * size.z / (triangles.len() as f32 / 8.0).max(1.0)).cbrt().max(1e-3);
        let cells = (size / side).to_array().map(|n| (n.ceil() as usize).clamp(1, 32));
        let mut drawn = Drawn {
            positions,
            weights: Vec::new(),
            triangles,
            part_of: Vec::new(),
            parts: Vec::new(),
            min,
            max,
            cells,
            starts: Vec::new(),
            members: Vec::new(),
        };
        let mut lists: Vec<Vec<u32>> = vec![Vec::new(); cells[0] * cells[1] * cells[2]];
        for t in 0..drawn.triangles.len() {
            let tri = drawn.triangle(t);
            let (lo, hi) = (tri[0].min(tri[1]).min(tri[2]), tri[0].max(tri[1]).max(tri[2]));
            drawn.for_each_cell(lo, hi, |c| lists[c].push(t as u32));
        }
        drawn.starts.push(0);
        for list in &lists {
            drawn.members.extend(list);
            drawn.starts.push(drawn.members.len() as u32);
        }
        drawn
    }

    fn triangle(&self, t: usize) -> [Vec3; 3] {
        self.triangles[t].map(|i| Vec3::from_array(self.positions[i as usize]))
    }

    /// Call `f` with each cell the box reaches.
    fn for_each_cell(&self, min: Vec3, max: Vec3, mut f: impl FnMut(usize)) {
        let size = (self.max - self.min).max(Vec3::splat(1e-3));
        let cell = |v: Vec3| {
            let at = ((v - self.min) / size).to_array();
            [0, 1, 2].map(|k| ((at[k] * self.cells[k] as f32).floor().max(0.0) as usize).min(self.cells[k] - 1))
        };
        let (lo, hi) = (cell(min), cell(max));
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    f((x * self.cells[1] + y) * self.cells[2] + z);
                }
            }
        }
    }

    /// Call `f` with the triangles in the cells the box reaches. One in several cells comes as often.
    fn for_each_triangle_near(&self, min: Vec3, max: Vec3, mut f: impl FnMut(usize)) {
        if max.cmplt(self.min).any() || min.cmpgt(self.max).any() {
            return;
        }
        self.for_each_cell(min, max, |c| {
            for &t in &self.members[self.starts[c] as usize..self.starts[c + 1] as usize] {
                f(t as usize);
            }
        });
    }
}

/// The record of `model`'s collision it has while shut: `AP_State0_Idle`'s, where it is not the first.
fn shut_record(model: &Model) -> Option<usize> {
    model.collision_sequences.iter().find(|(s, r)| *s == 1118 && *r != 0).map(|r| r.1 as usize)
}

/// A placement's flag (`+0x44` of a map's record, a dressing prop's flags): nothing collides with it. The prop
/// answers the mover's query by its vtable `+0x120` (`FUN_14037a1c0`), which is this bit cleared (`FUN_140379200`).
const PASSABLE: u32 = 0x40;

/// A building as a tile places it.
struct PlacedBuilding {
    /// [`BuildingRef::key`].
    key: String,
    world: Mat4,
    /// The record's flags, which its sectors go by.
    flags: u32,
    tiles: HashSet<TileId>,
    /// Its parts are in [`CollisionWorld::props`].
    built: bool,
}

/// The id of a map's prop among the placed things, and of part `part` of a building it places.
fn prop_id(record: u32) -> u64 {
    (record as u64) << 24
}

/// The map's record a placed thing's id is of ([`prop_id`], [`part_id`]).
fn record_of(id: u64) -> u32 {
    (id >> 24) as u32
}

fn part_id(record: u32, part: usize) -> u64 {
    prop_id(record) | (part as u64 + 1).min(0xFF_FFFF)
}

/// Whether `id` is a building's part ([`part_id`]) and not a prop of the map itself.
#[cfg(test)]
fn is_part(id: u64) -> bool {
    id & 0xFF_FFFF != 0
}

/// A guid by which a unit names the prop it stands for, taken apart (`FUN_1403763a0`, `FUN_140376790`): the map's record
/// and, of a building it places, the id of one of the dressing's props, else 0.
pub(crate) fn guid_parts(guid: u64) -> (u32, u32) {
    (guid as u32, (guid >> 32) as u32 & 0xFF_FFFF)
}

/// A prop of the map as a unit finds it ([`CollisionWorld::find`]).
pub struct MapProp<'a> {
    /// The path its model is kept under.
    pub path: &'a str,
    pub world: Mat4,
    /// Its placement's flags.
    pub flags: u32,
}

/// One placed prop.
struct PlacedProp {
    path: String,
    world: Mat4,
    inverse: Mat4,
    /// Whether a mover collides with it, and whether the camera is kept out of it: at first as its placement's flags say,
    /// then as the unit that stands for it has it ([`CollisionWorld::set_bound`]).
    solid: bool,
    seen: bool,
    /// Whether the door unit that stands for it is shut; `None` without one.
    door: Option<bool>,
    flags: u32,
    /// The loaded tiles that list it (a prop spanning tiles is in each).
    tiles: HashSet<TileId>,
    /// Grid buckets it is in, once its mesh is known.
    buckets: Vec<(i32, i32)>,
}

/// The props' collision around the player: placements from the loaded
/// tiles, meshes from the streamed models.
#[derive(Default)]
pub struct CollisionWorld {
    /// By prop path as the `.area` stores it; `None` = no mesh.
    meshes: HashMap<String, Option<Arc<PropMesh>>>,
    /// Each in a box of its own: the table moves every entry when it grows, which with the props in it took 2 ms of
    /// the frame a tile came in.
    props: HashMap<u64, Box<PlacedProp>>,
    /// The placed things each loaded tile lists, so that a tile that goes is not looked for in all of them. One may be
    /// named twice, or be gone since.
    by_tile: HashMap<TileId, Vec<u64>>,
    grid: HashMap<(i32, i32), Vec<u64>>,
    /// The buildings the loaded tiles place, by their record's id, and what each kind is made of once it is read.
    buildings: HashMap<u32, PlacedBuilding>,
    parts: HashMap<String, Arc<Building>>,
    /// The tiles found settled ([`CollisionWorld::tile_settled`]).
    settled: HashSet<TileId>,
    /// The records seen that a unit can name, by [`Prop::guid`].
    records: HashMap<u32, u32>,
    /// The placed things that units stand for ([`CollisionWorld::set_bound`]).
    bound: HashSet<u64>,
    /// The placed things whose model had not come when they were placed, by its path: a model that arrives is given
    /// to these, where looking through every placement for its path took a fifth of a millisecond a model, and
    /// models come twenty to a frame. One may be named twice, or be gone since.
    waiting: HashMap<String, Vec<u64>>,
    /// The units that collide, where they are this frame ([`CollisionWorld::set_units`]).
    units: Vec<PlacedUnit>,
}

/// A unit that collides, as a mover meets it.
struct PlacedUnit {
    solid: SolidUnit,
    inverse: Mat4,
    /// Its bounds in the world, `None` while its model is not read or has nothing solid.
    bounds: Option<(Vec3, Vec3)>,
}

/// The id of a unit among the placed things.
const UNIT_ID: u64 = 1 << 63;

/// The props a tile places as the collision keeps them, worked out ahead of [`CollisionWorld::add_tile_placed`]: off
/// the main thread, where a town's tile of some thousands took 9 ms.
#[derive(Default)]
pub struct TilePlacements(Vec<(u64, Box<PlacedProp>)>);

impl TilePlacements {
    pub fn of(tile: TileId, area: &Area) -> TilePlacements {
        let placed = area.props.iter().filter(|p| world::is_drawn_prop(p)).map(|prop| {
            let mut placed = Box::new(placement(prop));
            placed.tiles.insert(tile);
            (prop_id(prop.unique_id), placed)
        });
        TilePlacements(placed.collect())
    }
}

impl CollisionWorld {
    /// Take a tile's prop placements.
    pub fn add_tile(&mut self, tile: TileId, area: &Area) {
        self.add_tile_placed(tile, area, TilePlacements::of(tile, area));
    }

    /// [`CollisionWorld::add_tile`] with the tile's props as `placements` has them.
    pub fn add_tile_placed(&mut self, tile: TileId, area: &Area, placements: TilePlacements) {
        self.settled.remove(&tile);
        self.records.extend(area.props.iter().filter(|p| p.guid != 0).map(|p| (p.guid, p.unique_id)));
        let mut listed: Vec<u64> = placements.0.iter().map(|(id, _)| *id).collect();
        for (id, new) in placements.0 {
            let placed = match self.props.entry(id) {
                // Another tile lists it too.
                std::collections::hash_map::Entry::Occupied(e) => {
                    let placed = e.into_mut();
                    placed.tiles.insert(tile);
                    placed
                }
                std::collections::hash_map::Entry::Vacant(e) => e.insert(new),
            };
            if placed.buckets.is_empty() {
                match self.meshes.get(&placed.path) {
                    Some(Some(mesh)) => index(&mut self.grid, id, placed, mesh),
                    Some(None) => {}
                    // The path is copied once a model, not once a prop.
                    None => match self.waiting.get_mut(&placed.path) {
                        Some(waiting) => waiting.push(id),
                        None => _ = self.waiting.insert(placed.path.clone(), vec![id]),
                    },
                }
            }
        }
        for prop in area.props.iter() {
            let Some(building) = BuildingRef::of(prop) else { continue };
            let placed = self.buildings.entry(prop.unique_id).or_insert_with(|| PlacedBuilding {
                key: building.key(),
                world: backdrop::prop_transform(prop),
                flags: prop.flags,
                tiles: HashSet::new(),
                built: false,
            });
            placed.tiles.insert(tile);
            // One another tile placed before, whose parts are there: they are listed by this tile too. They are known
            // by their numbers: looking through all that is placed for each building, forty to a tile over tens of
            // thousands of props, held the frame up for 10 ms and more.
            if placed.built {
                let parts = self.parts.get(&placed.key).map_or(0, |building| building.parts.len());
                for id in (0..parts).map(|part| part_id(prop.unique_id, part)) {
                    if let Some(part) = self.props.get_mut(&id) {
                        part.tiles.insert(tile);
                        listed.push(id);
                    }
                }
            }
            // One that is new has its parts made with its tiles, and listed by them.
            self.build(prop.unique_id);
        }
        self.by_tile.entry(tile).or_default().append(&mut listed);
    }

    /// The id among the placed things of the prop a unit names by `guid`, while a loaded tile places it.
    fn placed_id(&self, guid: u64) -> Option<u64> {
        let (record, child) = guid_parts(guid);
        let record = *self.records.get(&record)?;
        if child == 0 {
            return Some(prop_id(record));
        }
        let building = self.parts.get(&self.buildings.get(&record)?.key)?;
        Some(part_id(record, building.parts.iter().position(|p| p.id == child)?))
    }

    /// The prop a unit names by `guid`, while a loaded tile places it.
    pub fn find(&self, guid: u64) -> Option<MapProp<'_>> {
        let prop = self.props.get(&self.placed_id(guid)?)?;
        Some(MapProp { path: &prop.path, world: prop.world, flags: prop.flags })
    }

    /// Say which props units stand for and, of those that are doors, whether each is shut: a mover collides with a shut one
    /// and not with an open one, whatever its placement says (`FUN_14046cdc0`, `FUN_14037a1d0`). One no unit stands for any
    /// more is solid from then on, whatever its placement says and door or not (`FUN_1403790a0`), until its tile goes: it is
    /// made anew with the tile, by its placement.
    ///
    /// **PROVISIONAL**: an open door does not stop the camera either. The client's camera goes by the drawn triangles of a
    /// prop without the flag this sets (`spec/rules/camera.md` §7), so they might stop it; whether it finds them where the
    /// open leaves are drawn was not read, and ours are the shut ones.
    ///
    /// Returns whether that changed what a mover collides with.
    pub fn set_bound(&mut self, bound: impl Iterator<Item = (u64, Option<bool>)>) -> bool {
        let now: HashMap<u64, Option<bool>> = bound.filter_map(|(guid, shut)| Some((self.placed_id(guid)?, shut))).collect();
        let left = self.bound.iter().filter(|id| !now.contains_key(id)).map(|id| (*id, true));
        let mut changed = false;
        for (id, shut) in left.chain(now.iter().filter_map(|(id, shut)| Some((*id, (*shut)?)))) {
            if let Some(prop) = self.props.get_mut(&id) {
                changed |= prop.solid != shut;
                (prop.solid, prop.door) = (shut, now.get(&id).copied().flatten());
            }
        }
        self.bound = now.into_keys().collect();
        changed
    }

    /// Take what a kind of building is made of ([`BuildingRef::key`]).
    pub fn add_building(&mut self, key: &str, building: Arc<Building>) {
        self.parts.insert(key.to_string(), building);
        let waiting: Vec<u32> = self.buildings.iter().filter(|(_, b)| !b.built && b.key == key).map(|(id, _)| *id).collect();
        for record in waiting {
            self.build(record);
        }
    }

    /// Place the parts of the building record `record` places, once what it is made of is known: its sectors, and its
    /// props that collide, each in the building's frame.
    fn build(&mut self, record: u32) {
        let Some(placed) = self.buildings.get_mut(&record).filter(|b| !b.built) else { return };
        let Some(building) = self.parts.get(&placed.key) else { return };
        placed.built = true;
        for (i, part) in building.parts.iter().enumerate() {
            let world = placed.world * part.place;
            let id = part_id(record, i);
            // A sector goes by the building's record, a prop by its own flags.
            let flags = if part.sector { placed.flags } else { part.flags };
            let mut prop = PlacedProp {
                path: part.model.to_string(),
                world,
                inverse: world.inverse(),
                solid: flags & PASSABLE == 0,
                seen: flags & UNSEEN == 0,
                door: None,
                flags,
                tiles: placed.tiles.clone(),
                buckets: Vec::new(),
            };
            match self.meshes.get(&prop.path) {
                Some(Some(mesh)) => index(&mut self.grid, id, &mut prop, mesh),
                Some(None) => {}
                None => self.waiting.entry(prop.path.clone()).or_default().push(id),
            }
            for tile in &prop.tiles {
                self.by_tile.entry(*tile).or_default().push(id);
            }
            self.props.insert(id, Box::new(prop));
        }
    }

    /// Drop a tile: the props no loaded tile lists any more go.
    pub fn remove_tile(&mut self, tile: TileId) {
        self.remove_tiles(&[tile]);
    }

    /// Drop `tiles`: what each lists is looked up ([`CollisionWorld::by_tile`]), where a pass over all that is placed
    /// for each tile took 2 ms a tile. What goes is freed on another thread: freeing some 18,000 props here, each with
    /// its path, its tiles and its buckets, took 10 ms and more when the player went far at once.
    pub fn remove_tiles(&mut self, tiles: &[TileId]) {
        let mut gone: Vec<(u64, Box<PlacedProp>)> = Vec::new();
        for tile in tiles {
            self.settled.remove(tile);
            for id in self.by_tile.remove(tile).unwrap_or_default() {
                let Some(placed) = self.props.get_mut(&id) else { continue };
                placed.tiles.remove(tile);
                if placed.tiles.is_empty() {
                    gone.extend(self.props.remove_entry(&id));
                }
            }
        }
        if gone.is_empty() {
            return;
        }
        // Each bucket they were in is gone through once.
        let ids: HashSet<u64> = gone.iter().filter(|(_, p)| !p.buckets.is_empty()).map(|(id, _)| *id).collect();
        let buckets: HashSet<(i32, i32)> = gone.iter().flat_map(|(_, p)| p.buckets.iter().copied()).collect();
        for bucket in buckets {
            let Some(placed) = self.grid.get_mut(&bucket) else { continue };
            placed.retain(|id| !ids.contains(id));
            if placed.is_empty() {
                self.grid.remove(&bucket);
            }
        }
        self.buildings.retain(|_, b| {
            b.tiles.retain(|tile| !tiles.contains(tile));
            !b.tiles.is_empty()
        });
        crate::scene::drop_elsewhere(gone);
    }

    /// Take a streamed model's collision mesh (`None`: missing model) and its drawn triangles.
    pub fn add_model(&mut self, path: &str, model: Option<&Model>, drawn: Option<Arc<Drawn>>) {
        let meshes = model.map(|m| {
            let shut = shut_record(m).and_then(|i| m.collision.get(i)).cloned();
            (m.collision.first().cloned(), shut, m.collision_min, m.collision_max)
        });
        self.add_shapes(path, meshes, drawn);
    }

    /// As [`add_model`](Self::add_model), taking the collision meshes out of `model` in place of copying them: a
    /// building's are megabytes, and the copy held the frame it arrived in up for milliseconds. The model is left
    /// without them.
    pub fn take_model(&mut self, path: &str, model: Option<&mut Model>, drawn: Option<Arc<Drawn>>) {
        let meshes = model.map(|m| {
            let shut = shut_record(m).filter(|&i| i != 0).and_then(|i| m.collision.get_mut(i)).map(std::mem::take);
            (m.collision.first_mut().map(std::mem::take), shut, m.collision_min, m.collision_max)
        });
        self.add_shapes(path, meshes, drawn);
    }

    /// A model's first collision mesh, the one it has while shut, and the first's bounds.
    fn add_shapes(
        &mut self, path: &str, meshes: Option<(Option<CollisionMesh>, Option<CollisionMesh>, [f32; 3], [f32; 3])>,
        drawn: Option<Arc<Drawn>>,
    ) {
        let (first, shut, low, high) = meshes.unwrap_or((None, None, [0.0; 3], [0.0; 3]));
        let shut = shut.filter(|c| !c.is_empty()).map(Shape::Model);
        let solid = first.filter(|c| !c.is_empty()).map(|mesh| {
            let (mut min, mut max) = (Vec3::from_array(low), Vec3::from_array(high));
            if min.cmpge(max).any() {
                // Bounds missing: take them from the vertices.
                min = Vec3::splat(f32::MAX);
                max = Vec3::splat(f32::MIN);
                for v in &mesh.vertices {
                    min = min.min(Vec3::from_array(*v));
                    max = max.max(Vec3::from_array(*v));
                }
            }
            (Shape::Model(mesh), min, max)
        });
        let bounds = [solid.as_ref().map(|s| (s.1, s.2)), drawn.as_ref().map(|d| (d.min, d.max))];
        let mesh = bounds.into_iter().flatten().reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).map(|(min, max)| {
            Arc::new(PropMesh { mesh: solid.map(|s| s.0), shut, drawn, min, max })
        });
        self.add_mesh(path, mesh);
    }

    /// Take what of a structure's sector is solid, under the key its model is delivered by (`None`: nothing).
    pub fn add_sector(&mut self, key: &str, solid: Option<Arc<Solid>>) {
        let mesh = solid.map(|s| Arc::new(PropMesh { min: s.min, max: s.max, mesh: Some(Shape::Sector(s)), shut: None, drawn: None }));
        self.add_mesh(key, mesh);
    }

    fn add_mesh(&mut self, path: &str, mesh: Option<Arc<PropMesh>>) {
        let waiting = self.waiting.remove(path).unwrap_or_default();
        if let Some(mesh) = &mesh {
            for id in waiting {
                if let Some(placed) = self.props.get_mut(&id).filter(|p| p.path == path && p.buckets.is_empty()) {
                    index(&mut self.grid, id, placed, mesh);
                }
            }
        }
        self.meshes.insert(path.to_string(), mesh);
    }

    /// Whether everything solid the tile lists among the records `near` has been read, so that a figure on it meets what
    /// is there. `near` is what is read at all: the props of the cells within the view distance (`near.rs`). A prop of
    /// the tile farther off than that is never read, and waiting for it would hold the figure for good. The client
    /// reads what a query of its scene reaches on the spot (the ray `FUN_14036bea0` waits for each object it meets).
    pub fn tile_settled(&mut self, tile: TileId, near: &HashSet<u32>) -> bool {
        if self.settled.contains(&tile) {
            return true;
        }
        let settled = self.buildings.iter().all(|(id, b)| b.built || !b.tiles.contains(&tile) || !near.contains(id))
            && self.props.iter().all(|(&id, p)| {
                !p.solid || !p.tiles.contains(&tile) || !near.contains(&record_of(id)) || self.meshes.contains_key(&p.path)
            });
        if settled {
            self.settled.insert(tile);
        }
        settled
    }

    /// More records have come near: the tiles are looked at again.
    pub fn near_changed(&mut self) {
        self.settled.clear();
    }

    /// Props with a collision mesh in the world (a diagnostic).
    pub fn colliding_props(&self) -> usize {
        self.props.values().filter(|p| !p.buckets.is_empty()).count()
    }

    /// The models the placed things that collide wait for, by the key [`CollisionWorld::add_model`] or
    /// [`CollisionWorld::add_sector`] takes them under.
    pub fn missing_meshes(&self) -> HashSet<&str> {
        self.props.values().filter(|p| p.solid && !self.meshes.contains_key(&p.path)).map(|p| p.path.as_str()).collect()
    }

    /// Everything a mover collides with but the terrain, for a walkable grid: what [`WorldTriangles`] finds near a box,
    /// whole.
    pub fn solids(&self) -> Vec<openstar_nav::bake::Solid> {
        // In an order of its own, so that the same world makes the same grid.
        let mut placed: std::collections::BTreeMap<(&str, Option<bool>), Vec<(u64, &Mat4)>> = Default::default();
        for (id, p) in self.props.iter().filter(|(_, p)| p.solid) {
            placed.entry((&p.path, p.door)).or_default().push((*id, &p.world));
        }
        let mut solids = Vec::new();
        for ((path, door), mut places) in placed {
            let Some(shape) = self.meshes.get(path).and_then(|m| m.as_ref()?.shape(door)) else { continue };
            places.sort_by_key(|p| p.0);
            let tris: Vec<[Vec3; 3]> = match shape {
                Shape::Model(m) => (0..m.indices.len()).step_by(3).map(|i| m.triangle(i).map(Vec3::from_array)).collect(),
                Shape::Sector(s) => s.solid_triangles().collect(),
            };
            let flat = |[a, b, c]: &[Vec3; 3]| [a.x, a.y, a.z, b.x, b.y, b.z, c.x, c.y, c.z];
            let place = |m: &Mat4| {
                let [x, y, z, at] = [m.x_axis, m.y_axis, m.z_axis, m.w_axis].map(|c| c.truncate().to_array());
                openstar_nav::bake::Place([x[0], x[1], x[2], y[0], y[1], y[2], z[0], z[1], z[2], at[0], at[1], at[2]])
            };
            solids.push(openstar_nav::bake::Solid {
                tris: tris.iter().map(flat).collect(),
                prop: matches!(shape, Shape::Model(_)),
                places: places.iter().map(|(_, m)| place(m)).collect(),
            });
        }
        solids
    }

    /// Append the props' triangles that may touch `[min, max]`: those a mover collides with, or with `view` those the
    /// camera is kept out of.
    fn prop_triangles(&self, min: Vec3, max: Vec3, view: bool, out: &mut Vec<Triangle>) {
        self.each_triangle(min, max, view, |_, tri| out.push(tri));
    }

    /// Put the units that collide where they are this frame (an actor's `+0xe4`, `FUN_14036b8d0`). Their models come by
    /// [`add_model`](Self::add_model) under their keys; until one has, a unit of it stops nothing.
    ///
    /// **PROVISIONAL**: with the collision of the model's first state, whatever sequence the unit plays.
    pub fn set_units(&mut self, units: impl Iterator<Item = SolidUnit>) {
        self.units.clear();
        for solid in units {
            let mesh = self.meshes.get(&*solid.key).and_then(|m| m.as_ref()).filter(|m| m.mesh.is_some());
            let bounds = mesh.map(|m| transform_box(&solid.world, m.min, m.max));
            self.units.push(PlacedUnit { inverse: solid.world.inverse(), bounds, solid });
        }
    }

    /// Call `found` with the triangles in `[min, max]` of the units that collide, and with the unit.
    fn each_unit_triangle(&self, min: Vec3, max: Vec3, mut found: impl FnMut(&SolidUnit, Triangle)) {
        for u in &self.units {
            if u.bounds.is_none_or(|(lo, hi)| hi.cmplt(min).any() || lo.cmpgt(max).any()) {
                continue;
            }
            let Some(Some(mesh)) = self.meshes.get(&*u.solid.key) else { continue };
            let Some(Shape::Model(m)) = &mesh.mesh else { continue };
            let (lmin, lmax) = transform_box(&u.inverse, min, max);
            m.for_each_triangle_near(lmin.to_array(), lmax.to_array(), |_| true, |t| {
                let tri = m.triangle(t).map(|v| u.solid.world.transform_point3(Vec3::from_array(v)));
                if overlaps(&tri, min, max) {
                    found(&u.solid, tri);
                }
            });
        }
    }

    /// The platform a shape that stands at `at` stands on, `None` for the ground, a prop or a unit that carries nobody.
    ///
    /// **PROVISIONAL**: the nearest thing under the shape's middle; the client has the object of the contact its step
    /// ended on.
    pub fn platform_under(&self, areas: &HashMap<TileId, Arc<Area>>, mover: &Mover, at: Vec3) -> Option<u32> {
        /// How far off what it rests on is, in the shape's radii.
        const NEAR: f32 = 1.05;
        let reach = mover.radius * NEAR;
        let centre = at + Vec3::Y * mover.radius.y;
        let (min, max) = (centre - reach, centre + Vec3::new(reach.x, 0.0, reach.z));
        let space = Space::new(mover.radius, &[]);
        let p = space.to(centre);
        let mut best: Option<(f32, Option<u32>)> = None;
        let mut take = |tri: Triangle, unit: Option<u32>| {
            let tri = tri.map(|v| space.to(v));
            let to = closest_on_triangle(p, &tri) - p;
            let far = to.length();
            if space.meets(p, &tri) && to.y < -0.3 * far && far < best.map_or(NEAR, |b| b.0) {
                best = Some((far, unit));
            }
        };
        self.each_unit_triangle(min, max, |u, tri| take(tri, u.carries.then_some(u.unit)));
        // Most of the time there is none near.
        if !self.units.iter().any(|u| u.solid.carries && u.bounds.is_some_and(|(lo, hi)| !(hi.cmplt(min).any() || lo.cmpgt(max).any()))) {
            return None;
        }
        let mut ground = Vec::new();
        terrain_triangles(areas, min, max, &mut ground);
        self.each_prop_triangle(min, max, false, |_, tri| ground.push(tri));
        for tri in ground {
            take(tri, None);
        }
        best.and_then(|b| b.1)
    }

    /// What a mover meets in `[min, max]`, by name: the map's record, the prop's guid where a unit could stand for it, its
    /// flags and its model, each with how many of its triangles reach in (a diagnostic).
    pub fn things_in(&self, min: Vec3, max: Vec3) -> std::collections::BTreeMap<String, usize> {
        let mut found: std::collections::BTreeMap<u64, usize> = Default::default();
        self.each_triangle(min, max, false, |id, _| *found.entry(id).or_default() += 1);
        found.into_iter().map(|(id, n)| (self.name(id), n)).collect()
    }

    fn name(&self, id: u64) -> String {
        if id & UNIT_ID != 0 {
            let unit = (id & !UNIT_ID) as u32;
            let of = self.units.iter().find(|u| u.solid.unit == unit).map_or("", |u| &*u.solid.key);
            return format!("unit {unit} {of}");
        }
        let record = record_of(id);
        let part = (id & 0xFF_FFFF).checked_sub(1);
        let parts = self.buildings.get(&record).and_then(|b| self.parts.get(&b.key));
        let child = part.and_then(|i| Some(parts?.parts.get(i as usize)?.id)).unwrap_or(0);
        let guid = self.records.iter().find(|r| *r.1 == record).map_or(0, |r| u64::from(*r.0));
        let guid = if part.is_none() || child != 0 { u64::from(child) << 32 | guid } else { 0 };
        let p = &self.props[&id];
        let at = p.world.w_axis.truncate();
        format!("record {record:#x} guid {guid:#x} flags {:#x} at ({:.1}, {:.1}, {:.1}) {}", p.flags, at.x, at.y, at.z, p.path)
    }

    /// The triangles of everything but the terrain in `[min, max]`. The camera too meets the units by what a mover
    /// collides with (flags `0x4011` and `0x4041` have the same bit for them, `FUN_14036b8d0`).
    fn each_triangle(&self, min: Vec3, max: Vec3, view: bool, mut found: impl FnMut(u64, Triangle)) {
        self.each_prop_triangle(min, max, view, &mut found);
        self.each_unit_triangle(min, max, |u, tri| found(UNIT_ID | u64::from(u.unit), tri));
    }

    fn each_prop_triangle(&self, min: Vec3, max: Vec3, view: bool, mut found: impl FnMut(u64, Triangle)) {
        let mut seen = HashSet::new();
        for bucket in buckets(min, max) {
            for id in self.grid.get(&bucket).into_iter().flatten() {
                if !seen.insert(*id) {
                    continue;
                }
                let Some(placed) = self.props.get(id).filter(|p| if view { p.seen && p.door != Some(false) } else { p.solid }) else { continue };
                let Some(Some(mesh)) = self.meshes.get(&placed.path) else { continue };
                // The query box in model space.
                let (lmin, lmax) = transform_box(&placed.inverse, min, max);
                if lmax.cmplt(mesh.min).any() || lmin.cmpgt(mesh.max).any() {
                    continue;
                }
                let mut take = |tri: [Vec3; 3]| {
                    let tri = tri.map(|v| placed.world.transform_point3(v));
                    if overlaps(&tri, min, max) {
                        found(*id, tri);
                    }
                };
                match (mesh.shape(placed.door), &mesh.drawn) {
                    (Some(Shape::Sector(s)), _) => s.for_each_triangle_near(lmin, lmax, view, take),
                    (_, Some(drawn)) if view => drawn.for_each_triangle_near(lmin, lmax, |t| {
                        if drawn.parts[drawn.part_of[t] as usize].blocks_view {
                            take(drawn.triangle(t));
                        }
                    }),
                    // Every tree: props draw all their geosets.
                    (Some(Shape::Model(m)), _) if !view => {
                        m.for_each_triangle_near(lmin.to_array(), lmax.to_array(), |_| true, |t| {
                            take(m.triangle(t).map(Vec3::from_array))
                        })
                    }
                    _ => {}
                }
            }
        }
    }
}

impl CollisionWorld {
    /// What the props' drawn triangles under `from` are made of, down to `depth` below: how far down each shows it its
    /// front, with its material there, 0 for none.
    pub fn surfaces_under(&self, from: Vec3, depth: f32) -> Vec<(f32, u32)> {
        let (min, max) = (from - Vec3::Y * depth - Vec3::splat(0.01), from + Vec3::splat(0.01));
        let mut found = Vec::new();
        for id in buckets(min, max).filter_map(|b| self.grid.get(&b)).flatten() {
            let Some(placed) = self.props.get(id) else { continue };
            let Some(Some(mesh)) = self.meshes.get(&placed.path) else { continue };
            let (lmin, lmax) = transform_box(&placed.inverse, min, max);
            if lmax.cmplt(mesh.min).any() || lmin.cmpgt(mesh.max).any() {
                continue;
            }
            let mut take = |face: Face| {
                let Some((down, at)) = drop_onto(from, &face.corners.map(|v| placed.world.transform_point3(v))) else { return };
                if down <= depth {
                    let weight = |layer: usize| (0..3).map(|k| face.weights[k][layer] as f32 * at[k]).sum();
                    found.push((down, heaviest(face.surfaces, [weight(0), weight(1), weight(2), weight(3)])));
                }
            };
            match (&mesh.mesh, &mesh.drawn) {
                (Some(Shape::Sector(s)), _) => s.for_each_face_near(lmin, lmax, take),
                (_, Some(drawn)) => drawn.for_each_triangle_near(lmin, lmax, |t| {
                    let part = drawn.parts[drawn.part_of[t] as usize];
                    if part.stepped_on {
                        let weights = drawn.triangles[t].map(|v| drawn.weights[v as usize]);
                        take(Face { corners: drawn.triangle(t), weights, surfaces: part.surfaces });
                    }
                }),
                _ => {}
            }
        }
        found
    }
}

fn placement(prop: &Prop) -> PlacedProp {
    let world = backdrop::prop_transform(prop);
    PlacedProp {
        path: world::placed_key(prop),
        world,
        inverse: world.inverse(),
        solid: prop.flags & PASSABLE == 0,
        seen: prop.flags & UNSEEN == 0,
        door: None,
        flags: prop.flags,
        tiles: HashSet::new(),
        buckets: Vec::new(),
    }
}

/// Put a placed prop in the grid buckets its world bounds cover.
fn index(grid: &mut HashMap<(i32, i32), Vec<u64>>, id: u64, placed: &mut PlacedProp, mesh: &PropMesh) {
    let (min, max) = transform_box(&placed.world, mesh.min, mesh.max);
    placed.buckets = buckets(min, max).collect();
    for b in &placed.buckets {
        grid.entry(*b).or_default().push(id);
    }
}

/// The grid buckets `[min, max]` covers, in x and z.
fn buckets(min: Vec3, max: Vec3) -> impl Iterator<Item = (i32, i32)> {
    let (x0, x1) = ((min.x / GRID).floor() as i32, (max.x / GRID).floor() as i32);
    let (z0, z1) = ((min.z / GRID).floor() as i32, (max.z / GRID).floor() as i32);
    (x0..=x1).flat_map(move |x| (z0..=z1).map(move |z| (x, z)))
}

/// The axis-aligned bounds of a box after a transform.
fn transform_box(m: &Mat4, min: Vec3, max: Vec3) -> (Vec3, Vec3) {
    let mut lo = Vec3::splat(f32::MAX);
    let mut hi = Vec3::splat(f32::MIN);
    for i in 0..8 {
        let corner = Vec3::new(
            if i & 1 == 0 { min.x } else { max.x },
            if i & 2 == 0 { min.y } else { max.y },
            if i & 4 == 0 { min.z } else { max.z },
        );
        let p = m.transform_point3(corner);
        lo = lo.min(p);
        hi = hi.max(p);
    }
    (lo, hi)
}

/// Whether a triangle's bounds overlap the box (as `FUN_1401d7e20` tests).
fn overlaps(tri: &Triangle, min: Vec3, max: Vec3) -> bool {
    let lo = tri[0].min(tri[1]).min(tri[2]);
    let hi = tri[0].max(tri[1]).max(tri[2]);
    !(hi.cmplt(min).any() || lo.cmpgt(max).any())
}

/// The loaded tiles' terrain alone, without its holes.
pub struct LandTriangles<'a>(pub &'a HashMap<TileId, Arc<Area>>);

impl TriangleSource for LandTriangles<'_> {
    fn triangles_in_box(&self, min: Vec3, max: Vec3, out: &mut Vec<Triangle>) {
        terrain_triangles(self.0, min, max, out);
    }
}

/// The loaded world as a [`TriangleSource`]: terrain from the tiles' cells,
/// props from the [`CollisionWorld`].
pub struct WorldTriangles<'a> {
    pub areas: &'a HashMap<TileId, Arc<Area>>,
    pub props: &'a CollisionWorld,
}

impl TriangleSource for WorldTriangles<'_> {
    fn triangles_in_box(&self, min: Vec3, max: Vec3, out: &mut Vec<Triangle>) {
        terrain_triangles(self.areas, min, max, out);
        self.props.prop_triangles(min, max, false, out);
    }

    fn ground_flags(&self, at: Vec3) -> u8 {
        let Some((id, tile)) = area::tile_at(at.x, at.z).and_then(|id| Some((id, self.areas.get(&id)?))) else { return 0 };
        tile.ground_flags(at.x - area::tile_origin(id.0), at.z - area::tile_origin(id.1))
    }
}

/// The loaded world as the camera is kept out of it. Its query (`0x4011`, `FUN_1405d0300`) takes the terrain and, in
/// place of what a mover collides with, the props' drawn triangles: those of a model's submeshes marked for it, and a
/// structure's with their own bit, of the props whose placement lets them be asked (`FUN_140379200`). The units
/// that stop a mover stop it by the same triangles.
pub struct ViewTriangles<'a> {
    pub areas: &'a HashMap<TileId, Arc<Area>>,
    pub props: &'a CollisionWorld,
}

impl TriangleSource for ViewTriangles<'_> {
    fn triangles_in_box(&self, min: Vec3, max: Vec3, out: &mut Vec<Triangle>) {
        terrain_triangles(self.areas, min, max, out);
        self.props.prop_triangles(min, max, true, out);
    }
}

/// A loaded cell and its world corner.
type CellAt<'a> = (&'a area::TerrainCell, Vec3);

/// Append the terrain triangles of the quads under `[min, max]`.
fn terrain_triangles(areas: &HashMap<TileId, Arc<Area>>, min: Vec3, max: Vec3, out: &mut Vec<Triangle>) {
    let s = area::VERTEX_SPACING;
    let quads_per_cell = (area::CELL_VERTICES - 1) as i32;
    let (qx0, qx1) = ((min.x / s).floor() as i32, (max.x / s).floor() as i32);
    let (qz0, qz1) = ((min.z / s).floor() as i32, (max.z / s).floor() as i32);
    let mut cell_cache: Option<((i32, i32), Option<CellAt>)> = None;
    for qz in qz0..=qz1 {
        for qx in qx0..=qx1 {
            // World quad → cell (32 units) → tile.
            let (cx, cz) = (qx.div_euclid(quads_per_cell), qz.div_euclid(quads_per_cell));
            let cell = match &cell_cache {
                Some((key, cell)) if *key == (cx, cz) => *cell,
                _ => {
                    let cell = cell_at(areas, cx, cz);
                    cell_cache = Some(((cx, cz), cell));
                    cell
                }
            };
            let Some((cell, origin)) = cell else { continue };
            let (lx, lz) = (qx.rem_euclid(quads_per_cell), qz.rem_euclid(quads_per_cell));
            if cell.quad_is_hole(lx, lz) {
                continue;
            }
            let Some(tris) = cell.quad_triangles(lx, lz) else { continue };
            // Wound to face up, as the mover takes only what faces it ([`Space::meets`]).
            for [centre, a, b] in tris {
                let tri = [centre, b, a].map(|v| origin + Vec3::from_array(v));
                if overlaps(&tri, min, max) {
                    out.push(tri);
                }
            }
        }
    }
}

/// The loaded cell at world cell `(cx, cz)` (32-unit cells from the world
/// origin) and its world corner.
fn cell_at(areas: &HashMap<TileId, Arc<Area>>, cx: i32, cz: i32) -> Option<CellAt<'_>> {
    let cells = area::CELLS_PER_SIDE as i32;
    let tile = |c: i32| u8::try_from(c.div_euclid(cells) + area::TILE_ORIGIN).ok();
    let (tx, tz) = (tile(cx)?, tile(cz)?);
    let cell = areas.get(&(tx, tz))?.cell(cx.rem_euclid(cells) as usize, cz.rem_euclid(cells) as usize)?;
    cell.heights.as_ref()?;
    Some((cell, Vec3::new(cx as f32 * area::CELL_SIZE, 0.0, cz as f32 * area::CELL_SIZE)))
}

// --- the mover ---------------------------------------------------------------

/// Slide iterations a move may take (`FUN_1407ba850` stops at 64).
const MAX_SLIDES: usize = 64;
/// How far (in ellipsoid units) the shape stops short of what it hits, so it
/// does not start the next slide touching it. **PROVISIONAL**.
const SKIN: f32 = 0.005;
/// How far ahead (seconds) the controller looks along its acceleration, for the ground under it and for the way of a
/// step alike: `v + a * 0.05` (`FUN_1407ba940`, `FUN_1407bb5f0`).
const LEAD: f32 = 0.05;
/// How near the ground counts as touched (units): the gaps the skin leaves. Ours.
const TOUCH: f32 = 0.015;
/// Gravity (m/s²): the controller's default, `DAT_140c44ad0` (`spec/rules/forced-movement.md`), which the jump
/// also uses (`play::jump_launch`), at gravity multipliers of 1. Only the drag bounds a fall (`FUN_1407ba940`).
pub const GRAVITY: f32 = 32.0;
/// The static friction at a grip of 1 (`tan 50°`, `0x140c44760`): what holds on ground the shape stands on.
const STATIC_FRICTION: f32 = 1.191_753_6;
/// The kinetic friction at a grip of 1 (`tan 45°`, `0x140c447c0`): what holds a slide back.
const KINETIC_FRICTION: f32 = 1.0;
/// How far ahead of its velocity a climb's place runs, as a share of the push into the slope (s). **PROVISIONAL**: by the
/// reading it is the step's 0.05 ([`LEAD`]). `[measured]` 2026-12-27 on planar ramps of 48.4 to 54.0 degrees (world 1346)
/// the real client's place went 0.42 to 0.55 m/s faster across than its controller's velocity, which is 0.033 to 0.044 of
/// `gravity cos sin` (25.6 at a player's 0.8), 0.038 in the mean: the velocity read there already held a frame's share of it
/// (`spec/rules/key-bindings.md` §6.7, "The step in time"), so against the velocity kept here it is 0.05 less a frame.
const CLIMB_LEAD: f32 = 0.038;
/// The steepest face a walk runs up as a slide rather than stops at as a wall (cosine of about 75°).
/// **PROVISIONAL**: the controller has no such limit; it keeps a walk into a near-upright face from flickering
/// between the two states here.
const RUN_UP_COS: f32 = 0.25;
/// The least speed up such a face (m/s, its rise) for the walk to go on up it. **PROVISIONAL**, as above.
const RUN_UP_SPEED: f32 = 1.0;

/// The controller's frictions (`+0x110` and `+0x114`, `FUN_1403a25c0`): the tangents of 50° and 45° times the unit's own
/// and one over its normalised gravity ([`Mover::grip`]). A player of gravity 0.8 so stands on 56° and slides on until 51°.
#[derive(Debug, Clone, Copy)]
struct Friction {
    still: f32,
    /// While it slides: it then goes on until the ground is flatter than what it would stand on.
    sliding: f32,
}

impl Friction {
    fn of(grip: f32) -> Friction {
        Friction { still: STATIC_FRICTION * grip, sliding: KINETIC_FRICTION * grip }
    }

    /// Whether ground with the normal's height `ny` holds the shape: the pull along it is at most the friction times the
    /// push into it (`FUN_1407ba940`'s sliding test), and both are of the same gravity.
    fn holds(&self, ny: f32, sliding: bool) -> bool {
        let friction = if sliding { self.sliding } else { self.still };
        ny > 0.0 && (1.0 - ny * ny).max(0.0).sqrt() <= friction * ny
    }

    /// The same for a shape that moves at `velocity` along ground with the normal `n`, pulled down by `pull`. The
    /// controller tests the whole acceleration it has before the move (`FUN_1407ba940`: gravity, the push of its speed and
    /// the drag `(0 - v) * 0.25`), so the drag on a climb counts with the pull down the slope and a runner slides on ground
    /// that would hold it standing: at a player's gravity of 0.8 and 5.5 m/s on about 54.5° where it stands on 56°.
    /// `[measured]` 2026-12-27, world 22 at (-2711, -676, -4098): the real client's unit, climbing at 5.2 m/s, held on 54.3°
    /// ground and had its sliding flag (`+0xb4`) set on 55.2°, as this gives and the test without the drag does not.
    fn holds_moving(&self, n: Vec3, pull: f32, velocity: Vec3, sliding: bool) -> bool {
        let friction = if sliding { self.sliding } else { self.still };
        let a = Vec3::NEG_Y * pull - velocity * SLIDE_DRAG;
        let into = -a.dot(n);
        n.y > 0.0 && into > 0.0 && (a + n * into).length() <= friction * into
    }
}

/// The controller's drag (`play::AIR_DRAG`) and the rate it closes on the wanted velocity (`(m - v) * 10`, `DAT_140c54a08`).
const SLIDE_DRAG: f32 = 0.25;
const GROUND_RATE: f32 = 10.0;
/// What the controller adds to gravity, times the speed across, on the ground and for the first half second off it but
/// for a jump (`FUN_1407ba940`): it holds a fast unit to the ground. The ride of the real client bears it out: 60 m/s²
/// of grip at 12 m/s and 100 at 28, and 42 m/s² down off a ledge at 15 m/s.
pub const PUSH: f32 = 1.33;
/// How long a unit has been off the ground when its footing is loose (`+0xac`, `FUN_1407ba940`), seconds.
pub const LOOSE_AFTER: f32 = 0.1;

/// The controller's ground rule (`FUN_1407ba940`, `spec/rules/key-bindings.md` §6.7) on ground with one contact.
#[derive(Debug, Clone, Copy)]
pub struct GroundRule {
    /// The ground's normal, upward and of unit length.
    n: Vec3,
    /// The static friction, by which the wanted velocity is judged, and the one in force (`+0x110`, `+0x114`).
    still: f32,
    friction: f32,
    /// The way a step from here would go, if one lands ([`Mover::step_way`]).
    step: Option<Vec3>,
}

impl GroundRule {
    /// For a unit of `grip` ([`Mover::grip`]) whose footing is `loose` (`+0xb4`) or not.
    pub fn new(n: Vec3, grip: f32, loose: bool, step: Option<Vec3>) -> GroundRule {
        let of = Friction::of(grip);
        let n = if n.y > 1e-3 { n.normalize() } else { Vec3::Y };
        GroundRule { n, still: of.still, friction: if loose { of.sliding } else { of.still }, step }
    }

    /// `v` less what points into the ground (`FUN_1407b89b0`).
    fn part(&self, v: Vec3) -> Vec3 {
        v - self.n * v.dot(self.n).min(0.0)
    }

    /// The part of `m` along the line where the plane of `m` and `g` meets the ground (`FUN_1407b8e80`).
    fn in_plane(&self, m: Vec3, g: Vec3) -> Vec3 {
        let b = g.normalize_or_zero().cross(m).normalize_or_zero().cross(self.n).normalize_or_zero();
        b * m.dot(b)
    }

    /// The velocity the level move `m` asks for, `a` being the acceleration without it (gravity, the push, the drag).
    ///
    /// Uphill the move keeps its heading and loses what its climb takes, `|m| cos` of the climb's angle, down to the
    /// angle of the static friction; a climb steeper than that is only stripped of what points into the ground, and so turns
    /// aside along it. Downhill the move keeps its speed across the map, but for a way down steeper than that angle.
    ///
    /// **PROVISIONAL**, the plane: `FUN_1407b8e80`'s second vector was read as `-P(a)`, the pull along the ground, which
    /// makes the line the fall line. This takes `-a`. `[measured]` 2026-12-27, world 22: with the move 8 m/s due west on
    /// (0.667, 0.628, 0.401) the real client's velocity less its part into the ground is (-3.761, 3.994, 0.000); `-a` gives
    /// (-3.759, 3.993, 0.000) and `-P(a)` (-2.40, 3.41, -1.35). A run aslant down any gentle slope would turn with `-P(a)`
    /// down the fall line too. The same numbers say that the projections are the world's, not the ellipsoid's space's.
    fn wanted(&self, m: Vec3, a: Vec3) -> Vec3 {
        // `DAT_140c54b18` was not read: ground this level takes nothing off a move.
        const LEVEL: f32 = 1e-6;
        let (len, into) = (m.length(), m.dot(self.n));
        if len < 1e-5 {
            return Vec3::ZERO;
        }
        if (a - self.n * a.dot(self.n)).length_squared() < LEVEL {
            return self.part(m);
        }
        let limit = self.still.atan().cos();
        let laid = self.in_plane(m, -a);
        let share = laid.length() / len;
        if into < 0.0 {
            // A step that gets at least as far across for its length: the move's part along it, as the client's step gives
            // back (`FUN_1407ba0d0`).
            if let Some(way) = self.step.filter(|w| horizontal(*w).length() >= share.max(STEP_MIN_RATIO) * w.length()) {
                let way = way.normalize_or_zero();
                return way * m.dot(way);
            }
            if share <= limit { self.part(m) } else { laid }
        } else if into > 0.0 && share > limit {
            laid * (len * len / laid.length_squared())
        } else {
            m
        }
    }

    /// The velocity `v` along the ground after `dt` seconds of the level move `m`, under `weight` (m/s² down, without the
    /// push) and `drag` toward the velocity `current` of what it stands in.
    ///
    /// With `A` the acceleration without the move, `D` what the move asks and `P` a vector's part along the ground, the gain
    /// is `P(D) + N + T max(|T| - mu |N|, 0) / |T|`, `T` and `N` being the parts of `A - P(D)` along the ground and into it.
    /// **PROVISIONAL**: in steps of 4 ms, where the client's own (`FUN_1407ba850`, up to 64 a frame) were not read.
    pub fn go(&self, v: Vec3, m: Vec3, weight: f32, drag: f32, current: Vec3, dt: f32) -> Vec3 {
        const STEP: f32 = 0.004;
        let along = |a: Vec3| a - self.n * a.dot(self.n);
        let (mut v, mut left) = (along(v), dt.max(0.0));
        while left > 0.0 {
            let h = left.min(STEP);
            let a = Vec3::NEG_Y * (weight + PUSH * v.x.hypot(v.z)) + (current - v) * drag;
            let asked = self.part((self.wanted(m, a) - v) * GROUND_RATE);
            let rest = a - asked;
            let pull = self.part(rest);
            let grip = self.friction * (rest - pull).length();
            // What goes into the ground is the ground's; its part off it cancels with the same in `asked`.
            v += along(asked + pull - pull.clamp_length_max(grip)) * h;
            left -= h;
        }
        v
    }
}

/// A floor under the step's threshold: without it a walk that a face stops altogether, whose threshold is 0, takes any
/// climb the step reaches, 1.6 m and more for a player. Ours; the client has none (`0x1407ba3b9..0x1407ba456`). It
/// stands in for what was not read: whether the contact of the shape with an edge pushes along the line to its middle or
/// along the face behind. By the first, a high ledge's edge would be too steep to land on and no floor needed, but then
/// a run at 60 frames a second takes 0.25 m always, 0.5 m now and then and no more. **PROVISIONAL**: the second, as
/// [`Space::support`] has it.
const STEP_MIN_RATIO: f32 = 0.2;

/// The player's shape and how it moves.
#[derive(Debug, Clone, Copy)]
pub struct Mover {
    /// Ellipsoid radii (x and z equal).
    pub radius: Vec3,
    /// How high a ledge the shape steps onto.
    pub step: f32,
    /// The gravity it falls under ([`GRAVITY`] times what the properties of the unit say).
    pub gravity: f32,
    /// All that pulls it down, `gravity` and what the caller adds to it (the push of a fast unit, the drag).
    pub pull: f32,
    /// What its frictions are multiplied by: its own, over its normalised gravity (`Drive::grip`).
    pub grip: f32,
}

/// A walker's state between moves.
#[derive(Debug, Clone, Copy, Default)]
pub struct Body {
    /// Where its feet are (the bottom of the ellipsoid).
    pub position: Vec3,
    /// Vertical speed (units/s; negative falling).
    pub fall_speed: f32,
    pub grounded: bool,
    /// Sliding down ground too steep to hold it (the controller's `+0xb4`): it then needs flatter ground to stop
    /// ([`Friction`]). Cleared in the air and on landing.
    pub sliding: bool,
    /// The controller's `+0xb4` itself: while it slides, on into the air from there, and once it has been off the ground for
    /// [`LOOSE_AFTER`]. What it then comes down on has to be flat enough to stop a slide. A jump clears it.
    pub loose: bool,
    /// How long it has been off the ground (`+0xac`), seconds.
    pub air: f32,
    /// The normal of the steep ground it slides on, zero with none.
    pub slope: Vec3,
    /// The normal of the ground it stands on, zero when not known (taken as level).
    pub ground: Vec3,
    /// While grounded, how much faster it rises than the ground under it does (units/s): what is left of the rise it
    /// had before a crest. The controller keeps one velocity and only takes from it what points into the ground
    /// (`FUN_1407b89b0`), so it carries over an edge and up off a ramp.
    pub lift: f32,
    /// The vertical speed it had as it met something in the last [`Mover::advance`] off the ground, `None` when it met nothing.
    pub met: Option<f32>,
    /// Whether something that does not hold it, a wall, was in the way of the last [`Mover::advance`] across.
    pub walled: bool,
}

impl Body {
    /// What is left of the level velocity `v` of a shape that got on at `moved` in its last move: a wall takes the speed
    /// it stops, and nothing else does. The controller takes from its velocity only what points into a contact
    /// (`FUN_1407b89b0`), never what the place fell short by. On ground of many faces it does fall short here, by the skin
    /// it keeps off them, a few millimetres a move whatever the frame rate; taken for a wall, that cut one axis of the
    /// velocity and turned it, and strafing to and fro on a slope went up it, the more so the more frames a second.
    pub fn stopped(&self, v: Vec3, moved: Vec3) -> Vec3 {
        let left = |v: f32, m: f32| if v.abs() > m.abs() { m } else { v };
        if self.walled { Vec3::new(left(v.x, moved.x), v.y, left(v.z, moved.z)) } else { v }
    }
}

impl Mover {
    /// The mover for a unit whose box is `half_width` × `height` (`vehicle::player_box`). The ellipsoid and step
    /// follow `FUN_1407b6330` / `FUN_1407ba0d0`.
    pub fn new(half_width: f32, height: f32) -> Mover {
        let ry = height * 0.5;
        Mover { radius: Vec3::new(half_width, ry, half_width), step: ry * 2.0 / 3.0, gravity: GRAVITY, pull: GRAVITY, grip: 1.0 }
    }

    /// The triangles as the shape meets them.
    fn space(&self, tris: &[Triangle]) -> Space {
        Space { friction: Friction::of(self.grip), ..Space::new(self.radius, tris) }
    }

    /// Move `body` by `wanted` (horizontal, this frame) and let it fall for
    /// `dt` seconds. The caller holds it while the ground under it is not
    /// loaded, or it falls through.
    pub fn advance(&self, body: &mut Body, wanted: Vec3, dt: f32, world: &impl TriangleSource) {
        let mut across = Vec3::new(wanted.x, 0.0, wanted.z);
        // A climb goes by steps (`FUN_1407ba0d0`), and a step moves the lifted shape by `v + a * 0.05` as it is, not laid
        // along the ground (`FUN_1407bb5f0`, its branch for a step): what of the acceleration presses into the slope
        // carries it further across before it comes down again. So the place outruns the velocity on a climb.
        let g = body.ground;
        // It is the climb's, so never more than the move's own way up the slope: a figure that stands, or drifts by a
        // hair, on rising ground is not carried up it.
        let level = Vec3::new(g.x, 0.0, g.z);
        let up = -(across.x * g.x + across.z * g.z);
        if body.grounded && g.y > 1e-3 && up > 0.0 {
            let lead = CLIMB_LEAD * self.gravity * g.y * dt;
            across -= level * lead.min(up / level.length_squared());
        }
        // On the ground the move goes along it (`FUN_1407b8e80` lays the move along the ground): swept level into
        // rising ground it would slide up it and lose `1 - cos²` of its way across, more of it the more frames
        // a second.
        let along = |g: Vec3| if g.y > 1e-3 { -(g.x * across.x + g.z * across.z) / g.y } else { 0.0 };
        let rise = if dt > 0.0 { along(body.ground) / dt } else { 0.0 };
        // It is off the ground once its velocity, `LEAD` ahead, does not point into it any more (`FUN_1407b7fe0`).
        if body.grounded && body.lift >= LEAD * self.pull {
            (body.grounded, body.ground, body.fall_speed) = (false, Vec3::ZERO, rise + body.lift);
        }
        if !body.grounded {
            body.lift = 0.0;
        }
        (body.met, body.walled) = (None, false);
        let wanted = if body.grounded { across + Vec3::Y * along(body.ground) } else { across };
        let fall = body.fall_speed - self.gravity * dt;
        // A step goes by the velocity `LEAD` ahead, not by the one it ends with (`FUN_1407bb5f0`): a falling unit is
        // that much lower. The real client's 0x0637 show it: 1.17 m/s more than its velocities in the air, for the
        // 1.2 this gives at its frame rate.
        let lead = self.pull * (LEAD - dt).max(0.0) * dt;
        let drop = (lead - fall * dt).max(self.step);
        // One gather for the whole move, as the client caches its triangles.
        let reach = self.radius + Vec3::new(wanted.length(), self.step + drop, wanted.length()) + Vec3::splat(0.5);
        let centre = body.position + Vec3::Y * self.radius.y;
        let mut tris = Vec::new();
        world.triangles_in_box(centre - reach, centre + reach, &mut tris);
        let space = self.space(&tris);
        let start = space.to(centre);
        let start = space.push_out(start);

        // Across, sliding; when that is held up, try a step instead and keep
        // it if it gains as much (`FUN_1407ba940` passes the slide's share
        // of the wanted move as the step's threshold).
        let wanted_e = space.to_dir(wanted);
        let (mut at, blocked) = space.slide(start, wanted_e, true);
        let wanted_len = horizontal(wanted_e).length();
        body.walled = blocked.is_some_and(|n| !space.friction.holds(n.y, false));
        if body.grounded && wanted_len > 1e-6 {
            let slid = horizontal(at - start).length() / wanted_len;
            if slid < 0.99 {
                if let Some(stepped) = self.try_step(&space, start, wanted_e, slid) {
                    (at, body.walled) = (stepped, false);
                } else if let Some(n) = blocked.filter(|n| self.runs_up(body, across, dt, *n)) {
                    // Ran into ground too steep to hold it: the controller does not stop it there, the ground
                    // under it is now that face and it slides (`FUN_1407ba940`), up it for as long as its speed
                    // lasts against the pull and with the kinetic friction on its side ([`Mover::slide`]).
                    (body.grounded, body.sliding, body.loose, body.slope) = (false, true, true, n);
                    body.fall_speed = 0.0;
                    body.position = space.from(at) - Vec3::Y * self.radius.y;
                    return;
                }
            }
        }

        // Down: the client does not hold a unit to the ground. It has ground while what it touches is in the way of
        // its fall, so it stays on ground that falls away no faster than it would fall in this step, and flies off
        // any other with the speed it has.
        if body.grounded {
            let falls = (LEAD * self.pull - body.lift).max(0.0) * dt;
            let (landed, hit) = space.sweep_move(at, space.to_dir(Vec3::NEG_Y * (falls + TOUCH)));
            let speed = rise + body.lift - self.pull * dt;
            body.fall_speed = 0.0;
            match hit {
                Some(n) => {
                    at = landed;
                    let n = space.footing(at, n, false);
                    let velocity = if dt > 0.0 { (across + Vec3::Y * along(n)) / dt } else { Vec3::ZERO };
                    body.grounded = space.friction.holds_moving(n, self.pull, velocity, false);
                    // A walk that turns into a slide keeps the ground it came off, for the speed it had along it.
                    body.ground = if body.grounded { n } else { g };
                    // Walked onto ground too steep to hold it: it slides from here.
                    (body.sliding, body.slope) = (!body.grounded, if body.grounded { Vec3::ZERO } else { n });
                    body.loose = body.sliding;
                    let rises = if dt > 0.0 { along(body.ground) / dt } else { 0.0 };
                    body.lift = if body.grounded { (speed - rises).max(0.0) } else { 0.0 };
                }
                // Off an edge, or off a crest faster than it falls: it flies on from here.
                None => {
                    at += space.to_dir(Vec3::NEG_Y * falls);
                    (body.grounded, body.sliding, body.slope, body.ground) = (false, false, Vec3::ZERO, Vec3::ZERO);
                    (body.fall_speed, body.lift) = (speed, 0.0);
                }
            }
        } else {
            let wanted_fall = fall * dt - lead;
            let (landed, hit) = space.slide(at, space.to_dir(Vec3::Y * wanted_fall), false);
            let fell = space.from(landed).y - space.from(at).y;
            at = landed;
            if hit.is_some() {
                // Only the part of the step up to there has pulled on it, the caller's part of the pull with it.
                let part = if wanted_fall != 0.0 { (fell / wanted_fall).clamp(0.0, 1.0) } else { 1.0 };
                body.met = Some(body.fall_speed + (self.pull * (1.0 - part) - self.gravity) * dt);
            }
            body.fall_speed = fall;
            let contact = hit.map(|n| space.support(landed, space.to_dir(Vec3::NEG_Y)).unwrap_or(n));
            let contact = contact.map(|n| if n.y > 0.0 { space.footing(landed, n, body.loose) } else { n });
            if contact.is_none_or(|n| n.y <= 0.0) {
                body.air += dt;
                body.loose |= body.air >= LOOSE_AFTER;
            }
            if contact.is_none() {
                // In the air it slides on nothing; its footing stays as loose as it was.
                (body.sliding, body.slope) = (false, Vec3::ZERO);
            }
            if let Some(n) = contact {
                let had = if dt > 0.0 { across / dt } else { Vec3::ZERO } + Vec3::Y * fall;
                let velocity = had - n * had.dot(n).min(0.0);
                if space.friction.holds_moving(n, self.pull, velocity, body.loose) {
                    body.grounded = true;
                    body.ground = n;
                    body.fall_speed = 0.0;
                    (body.sliding, body.loose, body.slope, body.air) = (false, false, Vec3::ZERO, 0.0);
                } else if n.y > 0.0 {
                    // Ground, but too steep: from here it slides ([`Mover::slide`]).
                    (body.sliding, body.loose, body.slope, body.ground, body.air) = (true, true, n, Vec3::ZERO, 0.0);
                } else if n.y < -0.5 {
                    // A ceiling.
                    body.fall_speed = body.fall_speed.min(0.0);
                } else if wanted_fall < 0.0 && fell > wanted_fall * 0.1 {
                    // Wedged between steep faces: hardly sliding down (a
                    // jump up along a wall is not that), so
                    // rest rather than gather speed against them.
                    // **PROVISIONAL**: the client's wedge test
                    // (`FUN_1407bc630`, two contacts or more) is not ported.
                    body.fall_speed = 0.0;
                }
            }
        }
        body.position = space.from(at) - Vec3::Y * self.radius.y;
    }

    /// Whether a walk by `wanted` in `dt` that the face with the normal `n` stopped goes on up that face as a
    /// slide: ground too steep to hold it, met with some speed up it. **PROVISIONAL**: the controller has neither
    /// limit ([`RUN_UP_COS`], [`RUN_UP_SPEED`]); a walk leaning on such a face would otherwise change state every
    /// frame here.
    fn runs_up(&self, body: &Body, wanted: Vec3, dt: f32, n: Vec3) -> bool {
        if dt <= 0.0 || n.y < RUN_UP_COS || Friction::of(self.grip).holds(n.y, false) || wanted.dot(n) >= 0.0 {
            return false;
        }
        let g = if body.ground.y > 1e-3 { body.ground } else { Vec3::Y };
        let had = Vec3::new(wanted.x, -(g.x * wanted.x + g.z * wanted.z) / g.y, wanted.z) / dt;
        (had - n * had.dot(n)).y >= RUN_UP_SPEED
    }

    /// One step of a slide down ground too steep to hold the shape (`body.sliding`), with `velocity` the slide's
    /// own, along the ground, and `target` the velocity the keys ask for.
    ///
    /// The controller's ground rule with its kinetic friction ([`GroundRule`]): the slope pulls it down, the friction holds
    /// back `g cos` of that, and the keys only turn where the friction points.
    ///
    /// It ends on ground flat enough to stop a slide ([`Friction`]; `body.grounded`), or in the air when the
    /// ground falls away, the caller then taking `velocity` on as its walk or its fall. **PROVISIONAL**: one step a
    /// frame where the client takes up to 64, and the shape is kept on the ground by a short sweep into it.
    ///
    /// Returns how much speed (m/s) ground it came onto took off it at once.
    pub fn slide(&self, body: &mut Body, velocity: &mut Vec3, target: Vec3, dt: f32, world: &impl TriangleSource) -> f32 {
        let n = body.slope.normalize_or_zero();
        let level = Vec3::new(target.x, 0.0, target.z);
        // The kinetic friction, of the unit's own gravity: at a player's 0.8 it leaves a pull of 1.9 m/s² and the drag on
        // 54°. The real client's unit, with its sliding state bit (0x10) on, lost 1.2 and 2.0 m/s over the 3 m of such a
        // face it ran up at 7.5 and 8.6 m/s (world 426, 4124 -720 -5409), 2.8 and 5.1 m/s².
        let way = self.step_way(body, level, *velocity, dt, world);
        *velocity = GroundRule::new(n, self.grip, true, way).go(*velocity, level, self.gravity, SLIDE_DRAG, Vec3::ZERO, dt);

        let step = *velocity * dt;
        let probe = self.step * 0.5;
        let reach = self.radius + Vec3::splat(step.length() + probe + 0.5);
        let centre = body.position + Vec3::Y * self.radius.y;
        let mut tris = Vec::new();
        world.triangles_in_box(centre - reach, centre + reach, &mut tris);
        let space = self.space(&tris);
        let start = space.push_out(space.to(centre));
        let (mut at, _) = space.slide(start, space.to_dir(step), false);
        // Stay on the face over its bumps: a short sweep into it finds the ground under the shape.
        let (landed, hit) = space.sweep_move(at, space.to_dir(-n * probe));
        let mut lost = 0.0;
        match hit {
            Some(m) if m.y > 0.0 => {
                at = landed;
                let m = space.footing(at, m, true);
                lost = -velocity.dot(m).min(0.0);
                *velocity -= m * velocity.dot(m);
                let pull = self.gravity + PUSH * velocity.x.hypot(velocity.z);
                if space.friction.holds_moving(m, pull, *velocity, true) {
                    (body.grounded, body.sliding, body.loose, body.slope) = (true, false, false, Vec3::ZERO);
                    body.ground = m;
                    body.fall_speed = 0.0;
                } else {
                    body.slope = m;
                }
            }
            // The ground fell away, or only a wall is left: it is in the air with the speed it had.
            _ => {
                (body.grounded, body.sliding, body.slope) = (false, false, Vec3::ZERO);
                body.fall_speed = velocity.y;
            }
        }
        body.position = space.from(at) - Vec3::Y * self.radius.y;
        lost
    }

    /// One step of a swim: move by `step` any way, sliding along what is there, which takes from `velocity` what points
    /// into it (`FUN_1407bb5f0` in the water, with neither steps nor ground to stand on). Returns whether something was in
    /// the way.
    pub fn swim(&self, body: &mut Body, velocity: &mut Vec3, step: Vec3, world: &impl TriangleSource) -> bool {
        let reach = self.radius + Vec3::splat(step.length() + 0.5);
        let centre = body.position + Vec3::Y * self.radius.y;
        let mut tris = Vec::new();
        world.triangles_in_box(centre - reach, centre + reach, &mut tris);
        let space = self.space(&tris);
        let start = space.push_out(space.to(centre));
        let (at, hit) = space.slide(start, space.to_dir(step), false);
        body.position = space.from(at) - Vec3::Y * self.radius.y;
        if let Some(n) = hit {
            *velocity -= n * velocity.dot(n).min(0.0);
        }
        hit.is_some()
    }

    /// How far a spell's forced move from `from` to `to` (both the feet's) gets (`FUN_1407bbc40`,
    /// `spec/rules/forced-movement.md` §3.1): up by `clearance`, across as far as nothing is in the way, and down again
    /// onto what is there. `None` when it gets nowhere.
    ///
    /// **PROVISIONAL**: the spec has the three parts, and that the gravity and both frictions go into the sweep, but not
    /// what they do there. Here ground that would hold the unit does not stop the way across, which goes on up along it;
    /// anything steeper, and a wall higher than the clearance, does. The way down ends at the height the straight way has
    /// there, in the air where the ground is lower still, and on ground too steep to stand on it goes on to its foot.
    pub fn reach(&self, from: Vec3, to: Vec3, clearance: f32, world: &impl TriangleSource) -> Option<Vec3> {
        /// How long a piece of the way is looked at at a time (m): over the top of a climb it goes level again from the
        /// next one on.
        const PIECE: f32 = 1.0;
        /// How far under its feet the ground is that it stands on (m): 0.46 on the steepest that holds a player.
        const UNDER: f32 = 0.6;
        const DOWN: f32 = 0.2;
        let middle = Vec3::Y * self.radius.y;
        let space_round = |a: Vec3, b: Vec3, margin: f32| {
            let mut tris = Vec::new();
            let reach = self.radius + Vec3::splat(margin);
            world.triangles_in_box(a.min(b) - reach, a.max(b) + reach, &mut tris);
            self.space(&tris)
        };
        let way = to - from;
        let start = from + middle;
        let space = space_round(start, start + Vec3::Y * clearance, 0.1);
        let free = space.push_out(space.to(start));
        let mut at = space.from(space.sweep_move(free, space.to_dir(Vec3::Y * clearance)).0);
        let pieces = (way.length() / PIECE).ceil().max(1.0);
        let step = way / pieces;
        let mut share = 0.0;
        for _ in 0..pieces as u32 {
            // A climb as steep as any that holds rises less than twice its way across.
            let space = space_round(at, at + step, step.length() * 2.0);
            let (next, part) = self.climb(&space, space.to(at), step);
            at = space.from(next);
            share += part / pieces;
            if part < 1.0 {
                break;
            }
        }
        let drop = Vec3::Y * (at.y - (start.y + way.y * share)).max(0.0);
        let lowest = at.y - drop.y;
        // Down a steep face it goes across too.
        let space = space_round(at - drop, at, 0.1 + drop.y);
        let (mut landed, mut hit) = space.sweep_move(space.to(at), space.to_dir(-drop));
        // In short pieces: round an edge a long one would go off along its first tangent.
        for _ in 0..(drop.y / DOWN).ceil() as u32 + MAX_SLIDES as u32 {
            let p = space.from(landed);
            // One that hangs on the edge of a wall touches ground that would hold it, and has none under it.
            let stands = |n: Vec3| {
                space.friction.holds(space.footing(landed, n, false).y, false)
                    && floor_under(world, p, self.radius.y + UNDER).is_some()
            };
            if p.y - lowest < SKIN || hit.is_some_and(stands) {
                break;
            }
            let (next, met) = space.slide(landed, space.to_dir(Vec3::NEG_Y * (p.y - lowest).min(DOWN)), false);
            if p.y - space.from(next).y < SKIN {
                break;
            }
            (landed, hit) = (next, met);
        }
        let end = space.from(landed) - middle;
        ((end - from).length() >= way.length() * 1e-4 && end != from).then_some(end)
    }

    /// Go by `step` from `p`, on up along ground that holds the shape where that is in the way, with the same way across.
    /// Returns where it ends and how much of the step it made, 1 when nothing stopped it.
    fn climb(&self, space: &Space, mut p: Vec3, step: Vec3) -> (Vec3, f32) {
        const TURNS: u32 = 8;
        let across = horizontal(step).length();
        let (mut left, mut made) = (step, 0.0);
        for _ in 0..TURNS {
            let whole = left.length();
            let (at, hit) = space.sweep_move(p, space.to_dir(left));
            let went = (space.from(at) - space.from(p)).length();
            p = at;
            let part = if whole > 1e-6 { (went / whole).min(1.0) } else { 1.0 };
            made += (1.0 - made) * part;
            let Some(n) = hit else { return (p, 1.0) };
            let ground = space.footing(p, n, false);
            if across < 1e-6 || !space.friction.holds(ground.y, false) {
                return (p, made);
            }
            // Over a crest it goes round the edge it touches: laid along the face behind that, it would push into it.
            let n = space.touch(p, left).filter(|n| space.friction.holds(n.y, false)).unwrap_or(ground);
            let level = horizontal(step) * (1.0 - made);
            left = level - Vec3::Y * (n.x * level.x + n.z * level.z) / n.y;
        }
        (p, made)
    }

    /// Rise a step, move across, come back down, each a straight sweep to the first hit, as `FUN_1407ba0d0` does: where that
    /// ends and how far it is (m), if `holds` says that what the drop lands on, by its normal, holds the shape.
    fn step_from(&self, space: &Space, start: Vec3, wanted_e: Vec3, sliding: bool, holds: impl Fn(Vec3) -> bool) -> Option<(Vec3, Vec3)> {
        let (up, _) = space.sweep_move(start, space.to_dir(Vec3::Y * self.step));
        let (across, _) = space.sweep_move(up, wanted_e);
        let rise = space.from(up).y - space.from(start).y;
        let (down, hit) = space.sweep_move(across, space.to_dir(Vec3::Y * -rise));
        // Not where the shape would slide: the pull along what it touches there may be at most the static friction
        // times the push into it, the kinetic one for a shape that slides already (`0x1407ba3b9..0x1407ba456`).
        holds(space.footing(down, hit?, sliding)).then(|| (down, space.from(down) - space.from(start)))
    }

    /// The step of a walk. Taken when the horizontal share of the whole movement reaches `threshold` (the share sliding got).
    fn try_step(&self, space: &Space, start: Vec3, wanted_e: Vec3, threshold: f32) -> Option<Vec3> {
        let (down, moved) = self.step_from(space, start, wanted_e, false, |n| space.friction.holds(n.y, false))?;
        let gained = horizontal(moved).length();
        (gained > 1e-5 && gained / moved.length() >= threshold.max(STEP_MIN_RATIO)).then_some(down)
    }

    /// The way a step by the level move `m` would go from where `body` is on the ground at `velocity`, if it lands on what
    /// holds it, for the velocity that move asks for ([`GroundRule`]). None for a move that does not go up the ground.
    /// **PROVISIONAL**: as far across as the move gets in this frame, where the client tries one horizontal radius
    /// (`FUN_1407ba0d0`).
    pub fn step_way(&self, body: &Body, m: Vec3, velocity: Vec3, dt: f32, world: &impl TriangleSource) -> Option<Vec3> {
        let n = if body.sliding { body.slope } else { body.ground };
        if n.y <= 0.0 || m.dot(n) >= -1e-3 * m.length() {
            return None;
        }
        let across = m * dt;
        let reach = self.radius + Vec3::new(across.length(), self.step, across.length()) + Vec3::splat(0.5);
        let centre = body.position + Vec3::Y * self.radius.y;
        let mut tris = Vec::new();
        world.triangles_in_box(centre - reach, centre + reach, &mut tris);
        let space = self.space(&tris);
        let pull = self.gravity + PUSH * velocity.x.hypot(velocity.z);
        let holds = |n| space.friction.holds_moving(n, pull, velocity, body.sliding);
        let start = space.push_out(space.to(centre));
        let (_, moved) = self.step_from(&space, start, space.to_dir(across), body.sliding, holds)?;
        (horizontal(moved).length() > 1e-5).then_some(moved)
    }
}

fn horizontal(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

/// How far (0..1) a sphere gets from `from` to `to` before it touches the world, `None` when nothing is in the way.
/// What it already touches at the start does not stop it.
pub fn sweep_sphere(world: &impl TriangleSource, radius: f32, from: Vec3, to: Vec3) -> Option<f32> {
    // In pieces, so a long diagonal does not gather everything in its box.
    const PIECE: f32 = 8.0;
    let whole = to - from;
    let pieces = (whole.length() / PIECE).ceil().max(1.0);
    let step = whole / pieces;
    let mut tris = Vec::new();
    (0..pieces as u32).find_map(|i| {
        let (a, b) = (from + step * i as f32, from + step * (i + 1) as f32);
        tris.clear();
        world.triangles_in_box(a.min(b) - Vec3::splat(radius), a.max(b) + Vec3::splat(radius), &mut tris);
        let space = Space { both_sides: true, ..Space::new(Vec3::splat(radius), &tris) };
        space.sweep(space.to(a), space.to_dir(step)).map(|(t, _)| (i as f32 + t) / pieces)
    })
}

/// The height of the first triangle straight down from `at` that shows it its front, up to `depth` below.
///
/// So the client's scene finds the ground under a point (`CScene` vtable `+0x1b8`, `FUN_14036d040`, over
/// `FUN_140386280`): the terrain counts where the point is not below it (`0x1403866ca`) and the quad is no hole
/// (`0x14038658b`), then a ray goes down over the props that collide with a mover (`0x4041`, `0x1403869b6`), and the
/// nearest of all is the ground. What is above the point is never it.
pub fn floor_under(world: &impl TriangleSource, at: Vec3, depth: f32) -> Option<f32> {
    let mut tris = Vec::new();
    world.triangles_in_box(at - Vec3::Y * depth - Vec3::splat(0.01), at + Vec3::splat(0.01), &mut tris);
    tris.iter().filter_map(|t| drop_onto(at, t)).map(|(d, _)| d).filter(|d| *d <= depth).min_by(f32::total_cmp).map(|d| at.y - d)
}

/// How far straight below `p` the triangle is, when it shows `p` its front, and the share of each corner in that point.
fn drop_onto(p: Vec3, tri: &Triangle) -> Option<(f32, [f32; 3])> {
    let [a, b, c] = tri.map(|v| v - p);
    // By the areas its corners leave seen from above, all positive for a front that looks up.
    let area = |a: Vec3, b: Vec3| a.z * b.x - a.x * b.z;
    let (u, v, w) = (area(b, c), area(c, a), area(a, b));
    let whole = u + v + w;
    if whole <= 0.0 || u.min(v).min(w) < 0.0 {
        return None;
    }
    let down = -(a.y * u + b.y * v + c.y * w) / whole;
    (down >= 0.0).then_some((down, [u / whole, v / whole, w / whole]))
}

/// The triangles in the ellipsoid's unit space, where the shape is a sphere
/// of radius 1.
struct Space {
    scale: Vec3,
    radius: Vec3,
    tris: Vec<Triangle>,
    friction: Friction,
    /// Whether a triangle is met from both sides, as the camera's sweep has it here, or only from the side it faces.
    both_sides: bool,
}

impl Space {
    fn new(radius: Vec3, tris: &[Triangle]) -> Space {
        let scale = radius.recip();
        Space { scale, radius, tris: tris.iter().map(|t| t.map(|v| v * scale)).collect(), friction: Friction::of(1.0), both_sides: false }
    }

    /// Whether `tri` meets a sphere at `p`. The mover leaves a triangle out while the shape's centre is behind its
    /// plane, for its contacts and its sweep alike (`FUN_1407b6f20`, `0x1407b7053` to `0x1407b70c0`:
    /// `(centre - a) . ((b - a) x (c - a)) < 0`), asked anew wherever the shape has got to. The maps rely on it: their
    /// `Collision_Plane` props let through what comes from behind, so the one at the hoverboard course's finish lets
    /// the player down into the pit and not back up.
    fn meets(&self, p: Vec3, [a, b, c]: &Triangle) -> bool {
        self.both_sides || (*b - *a).cross(*c - *a).dot(p - *a) >= 0.0
    }
    fn to(&self, p: Vec3) -> Vec3 {
        p * self.scale
    }
    fn to_dir(&self, v: Vec3) -> Vec3 {
        v * self.scale
    }
    fn from(&self, p: Vec3) -> Vec3 {
        p * self.radius
    }
    /// A unit-space normal as a world-space one.
    fn normal_from(&self, n: Vec3) -> Vec3 {
        (n * self.scale).normalize_or_zero()
    }

    /// Move a sphere that starts inside triangles out along their normals.
    fn push_out(&self, mut p: Vec3) -> Vec3 {
        for _ in 0..4 {
            let mut moved = false;
            for tri in &self.tris {
                let q = closest_on_triangle(p, tri);
                let d = (p - q).length();
                if d < 1.0 - SKIN && d > 1e-6 && self.meets(p, tri) {
                    p += (p - q) / d * (1.0 - d);
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
        p
    }

    /// What holds a sphere at `p` up against moving by `v`: of the faces it
    /// touches that `v` pushes into, the world normal of the one facing
    /// most upward. At an edge this is the face's slope, not the edge's
    /// rounded contact, so a ledge's edge counts as its flat top.
    /// **PROVISIONAL**: how the client judges what it lands on is not traced.
    fn support(&self, p: Vec3, v: Vec3) -> Option<Vec3> {
        let dir = v.normalize_or_zero();
        let mut best: Option<Vec3> = None;
        for tri in self.tris.iter().filter(|t| self.meets(p, t)) {
            let q = closest_on_triangle(p, tri);
            let d = (p - q).length();
            if d >= 1.0 + 3.0 * SKIN || d < 1e-6 || dir.dot((p - q) / d) > -1e-3 {
                continue;
            }
            let [a, b, c] = tri.map(|v| self.from(v));
            let mut face = (b - a).cross(c - a).normalize_or_zero();
            if face.dot(self.from(p) - self.from(q)) < 0.0 {
                face = -face;
            }
            if best.is_none_or(|n| face.y > n.y) {
                best = Some(face);
            }
        }
        best
    }

    /// The world normal of the contact a sphere at `p` pushes into the most by moving by `v`: at an edge the rounded one.
    fn touch(&self, p: Vec3, v: Vec3) -> Option<Vec3> {
        let dir = self.to_dir(v).normalize_or_zero();
        let contacts = self.tris.iter().filter(|t| self.meets(p, t)).filter_map(|tri| {
            let q = closest_on_triangle(p, tri);
            let d = (p - q).length();
            (d < 1.0 + 3.0 * SKIN && d > 1e-6).then(|| (p - q) / d)
        });
        let most = contacts.min_by(|a, b| dir.dot(*a).total_cmp(&dir.dot(*b)));
        most.filter(|n| dir.dot(*n) < 0.0).map(|n| self.normal_from(n))
    }

    /// The normal of the ground that all the faces a sphere at `p` touches make together, for one that none of them
    /// holds by itself: gravity less what is left of it along them, turned round. For one face that is its normal; for
    /// two that lean together it is as steep as the crease between them. The controller measures its pull and its push
    /// so (`FUN_1407ba940` with `FUN_1407b89b0`, which takes a vector along every contact), and so it stands in a
    /// notch whose sides are both too steep to stand on. `None` for less than two faces.
    fn cradle(&self, p: Vec3) -> Option<Vec3> {
        let touched = |tri: &&Triangle| self.meets(p, tri);
        let contacts: Vec<Vec3> = self.tris.iter().filter(touched).filter_map(|tri| {
            let q = closest_on_triangle(p, tri);
            let d = (p - q).length();
            (d < 1.0 + 3.0 * SKIN && d > 1e-6).then(|| self.normal_from((p - q) / d))
        }).collect();
        let several = contacts.iter().skip(1).any(|n| n.dot(contacts[0]) < 0.999);
        several.then(|| (clip(Vec3::NEG_Y, &contacts) + Vec3::Y).normalize_or_zero())
    }

    /// The normal of what holds a sphere at `p` that rests on a face with the normal `n`: that, or what it makes with
    /// the other faces it touches when they hold it and that does not.
    fn footing(&self, p: Vec3, n: Vec3, sliding: bool) -> Vec3 {
        if self.friction.holds(n.y, sliding) {
            return n;
        }
        self.cradle(p).filter(|c| self.friction.holds(c.y, sliding)).unwrap_or(n)
    }

    /// Move from `p` by `v` in a straight line up to the first hit (none at
    /// all when `v` goes into a contact it starts against, as
    /// `FUN_1407b80b0` refuses). Returns where it stops and, if something
    /// stopped it, the [`Space::support`] there.
    fn sweep_move(&self, p: Vec3, v: Vec3) -> (Vec3, Option<Vec3>) {
        let len = v.length();
        if len < 1e-7 {
            return (p, None);
        }
        let dir = v / len;
        let mut blocking: Option<Vec3> = None;
        for tri in self.tris.iter().filter(|t| self.meets(p, t)) {
            let q = closest_on_triangle(p, tri);
            let d = (p - q).length();
            if d < 1.0 + 2.0 * SKIN && d > 1e-6 {
                let n = (p - q) / d;
                if dir.dot(n) < -1e-3 && blocking.is_none_or(|b| dir.dot(n) < dir.dot(b)) {
                    blocking = Some(n);
                }
            }
        }
        if let Some(n) = blocking {
            return (p, self.support(p, v).or(Some(self.normal_from(n))));
        }
        match self.sweep(p, v) {
            None => (p + v, None),
            Some((t, point)) => {
                let at = p + dir * (t * len - SKIN).max(0.0);
                (at, self.support(at, v).or(Some(self.normal_from((at - point).normalize_or_zero()))))
            }
        }
    }

    /// The plane to slide along for a unit-space contact normal `n`. With
    /// `walls`, ground too steep to stand on slides as if it were upright,
    /// so walking into it does not climb it.
    /// The client has no such walls: it lays the move along the face, and
    /// the friction (+0x110 / +0x114) then does not hold the shape there
    /// (`spec/rules/key-bindings.md` §6.7, "Steep ground").
    fn slide_plane(&self, n: Vec3, walls: bool) -> Vec3 {
        let world = self.normal_from(n);
        if !walls || self.friction.holds(world.y, false) {
            return n;
        }
        let flat = horizontal(world);
        if flat.length_squared() < 1e-8 {
            return n;
        }
        // A world plane's normal in unit space scales by the radii.
        (flat * self.radius).normalize()
    }

    /// Collide and slide: move from `p` by `v`, sliding along what it hits
    /// (`walls`: see [`Space::slide_plane`]). Returns where it ends and the
    /// world normal of the last hit.
    fn slide(&self, mut p: Vec3, mut v: Vec3, walls: bool) -> (Vec3, Option<Vec3>) {
        let mut planes: Vec<Vec3> = Vec::new();
        // Contacts it starts against, each with the face's own direction: a steep face slides as an upright wall
        // (`slide_plane`), but what is told of the hit is the face, so that the caller can tell steep ground from
        // a wall when the move begins already against it.
        let mut faces: Vec<Vec3> = Vec::new();
        for tri in self.tris.iter().filter(|t| self.meets(p, t)) {
            let q = closest_on_triangle(p, tri);
            let d = (p - q).length();
            if d < 1.0 + 2.0 * SKIN && d > 1e-6 {
                planes.push(self.slide_plane((p - q) / d, walls));
                faces.push((p - q) / d);
            }
        }
        // A contact the move pushes into counts as hit (standing on the
        // ground, the probe down is stopped by it before any sweep).
        let dir = v.normalize_or_zero();
        let mut last = planes
            .iter()
            .zip(&faces)
            .filter(|(n, _)| dir.dot(**n) < -1e-3)
            .min_by(|a, b| dir.dot(*a.0).total_cmp(&dir.dot(*b.0)))
            .map(|(_, face)| self.normal_from(*face));
        for _ in 0..MAX_SLIDES {
            v = clip(v, &planes);
            let len = v.length();
            if len < 1e-6 {
                break;
            }
            match self.sweep(p, v) {
                None => {
                    p += v;
                    break;
                }
                Some((t, point)) => {
                    let travel = (t * len - SKIN).max(0.0);
                    p += v / len * travel;
                    let n = (p - point).normalize_or_zero();
                    last = Some(self.normal_from(n));
                    planes.push(self.slide_plane(n, walls));
                    v *= 1.0 - travel / len;
                }
            }
        }
        (p, last)
    }

    /// The earliest hit of a unit sphere moving from `p` by `v`: the fraction
    /// of `v` and the point touched.
    fn sweep(&self, p: Vec3, v: Vec3) -> Option<(f32, Vec3)> {
        let mut best: Option<(f32, Vec3)> = None;
        for tri in self.tris.iter().filter(|t| self.meets(p, t)) {
            if let Some(hit) = sweep_sphere_triangle(p, v, tri) {
                if best.is_none_or(|b| hit.0 < b.0) {
                    best = Some(hit);
                }
            }
        }
        best
    }
}

/// Remove from `v` what moves into the contact planes (each `n` points away
/// from what was touched). Two planes leave their crease; three or more stop it.
fn clip(v: Vec3, planes: &[Vec3]) -> Vec3 {
    // Along two walls that face each other the least error in a normal counts as into one, and would stop it.
    let slack = 1e-6f32.max(v.length() * 1e-4);
    let violates = |v: Vec3| planes.iter().any(|n| v.dot(*n) < -slack);
    if !violates(v) {
        return v;
    }
    for n in planes {
        if v.dot(*n) < 0.0 {
            let c = v - *n * v.dot(*n);
            if !violates(c) {
                return c;
            }
        }
    }
    for (i, a) in planes.iter().enumerate() {
        for b in &planes[i + 1..] {
            let crease = a.cross(*b).normalize_or_zero();
            let c = crease * crease.dot(v);
            if c.length_squared() > 0.0 && !violates(c) {
                return c;
            }
        }
    }
    Vec3::ZERO
}

/// A unit sphere at `p` moving by `v` against a triangle (either side):
/// the first fraction of `v` in `[0, 1]` it touches at, and where.
fn sweep_sphere_triangle(p: Vec3, v: Vec3, [a, b, c]: &Triangle) -> Option<(f32, Vec3)> {
    let mut n = (*b - *a).cross(*c - *a);
    if n.length_squared() < 1e-12 {
        return None;
    }
    n = n.normalize();
    let mut d = n.dot(p - *a);
    if d < 0.0 {
        n = -n;
        d = -d;
    }
    let nv = n.dot(v);
    // When the sphere is within 1 of the plane: [t0, t1].
    let (t0, t1) = if nv.abs() < 1e-8 {
        if d >= 1.0 {
            return None;
        }
        (0.0, 1.0)
    } else {
        let (x, y) = ((1.0 - d) / nv, (-1.0 - d) / nv);
        (x.min(y), x.max(y))
    };
    if t0 > 1.0 || t1 < 0.0 {
        return None;
    }
    // Against the face, when it does not start touching the plane.
    if t0 >= 0.0 {
        let q = p - n + v * t0;
        if inside_triangle(q, *a, *b, *c) {
            return Some((t0, q));
        }
    }
    // Against the corners and edges.
    let mut best: Option<(f32, Vec3)> = None;
    let mut take = |t: f32, q: Vec3| {
        if (0.0..=1.0).contains(&t) && best.is_none_or(|b| t < b.0) {
            best = Some((t, q));
        }
    };
    let vv = v.length_squared();
    for corner in [*a, *b, *c] {
        let qa = vv;
        let qb = 2.0 * v.dot(p - corner);
        let qc = (corner - p).length_squared() - 1.0;
        if let Some(t) = lowest_root(qa, qb, qc) {
            take(t, corner);
        }
    }
    for (e0, e1) in [(*a, *b), (*b, *c), (*c, *a)] {
        let edge = e1 - e0;
        let base = e0 - p;
        let ee = edge.length_squared();
        let ev = edge.dot(v);
        let eb = edge.dot(base);
        let qa = ee * -vv + ev * ev;
        let qb = ee * (2.0 * v.dot(base)) - 2.0 * ev * eb;
        let qc = ee * (1.0 - base.length_squared()) + eb * eb;
        if let Some(t) = lowest_root(qa, qb, qc) {
            let f = (ev * t - eb) / ee;
            if (0.0..=1.0).contains(&f) {
                take(t, e0 + edge * f);
            }
        }
    }
    best
}

/// The first time `a t² + b t + c = 0` is entered, if not before 0 (a sphere
/// already overlapping is left to the contact planes and the push out).
fn lowest_root(a: f32, b: f32, c: f32) -> Option<f32> {
    if a.abs() < 1e-12 {
        return None;
    }
    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 {
        return None;
    }
    let s = disc.sqrt();
    let lo = ((-b - s) / (2.0 * a)).min((-b + s) / (2.0 * a));
    (lo >= 0.0).then_some(lo)
}

/// Whether `q`, on the triangle's plane, is inside it.
fn inside_triangle(q: Vec3, a: Vec3, b: Vec3, c: Vec3) -> bool {
    let n = (b - a).cross(c - a);
    let s0 = (b - a).cross(q - a).dot(n);
    let s1 = (c - b).cross(q - b).dot(n);
    let s2 = (a - c).cross(q - c).dot(n);
    s0 >= 0.0 && s1 >= 0.0 && s2 >= 0.0
}

/// The point of a triangle closest to `p`.
fn closest_on_triangle(p: Vec3, [a, b, c]: &Triangle) -> Vec3 {
    let (a, b, c) = (*a, *b, *c);
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let denom = 1.0 / (va + vb + vc);
    a + ab * (vb * denom) + ac * (vc * denom)
}

/// A model a tile places at the origin.
#[cfg(test)]
pub(crate) fn test_prop(unique_id: u32, path: &str, flags: u32) -> Prop {
    Prop {
        unique_id,
        guid: 0,
        parent: 0,
        model_type: openstar_vfs::area::ModelType::M3,
        path: path.into(),
        scale: 1.0,
        rotation: [0.0, 0.0, 0.0, 1.0],
        position: [0.0; 3],
        flags,
        sunlight: 1.0,
        colour: [1.0; 4],
        dressing: None,
        details: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use openstar_vfs::m3::{self, Material, MaterialLayer, Submesh, Vertex};

    use super::*;

    /// Triangles listed directly, each met from the side it faces.
    struct Tris(Vec<Triangle>);
    impl TriangleSource for Tris {
        fn triangles_in_box(&self, min: Vec3, max: Vec3, out: &mut Vec<Triangle>) {
            out.extend(self.0.iter().filter(|t| overlaps(t, min, max)));
        }
    }

    #[test]
    fn a_plane_stops_what_comes_from_its_front_only() {
        // A floor facing up, and across it a wall at x = 0 that faces +x.
        let (o, r) = (Vec3::ZERO, 20.0);
        let mut world = vec![[o + Vec3::new(-r, 0.0, -r), Vec3::new(0.0, 0.0, 2.0 * r), Vec3::new(3.0 * r, 0.0, -r)]];
        let wall = |y: f32, z: f32| Vec3::new(0.0, y, z);
        world.extend([[wall(0.0, -r), wall(4.0, -r), wall(4.0, r)], [wall(0.0, -r), wall(4.0, r), wall(0.0, r)]]);
        let world = Tris(world);
        let mover = Mover::new(0.4, 1.8);
        let walk = |from: f32, step: f32| {
            let mut body = Body { position: Vec3::new(from, 0.05, 0.0), grounded: true, ..Default::default() };
            for _ in 0..60 {
                mover.advance(&mut body, Vec3::X * step, 1.0 / 60.0, &world);
            }
            assert!(body.grounded, "{body:?}");
            body.position.x
        };
        let (through, back) = (walk(-3.0, 0.1), walk(3.0, -0.1));
        // Once its middle is through, the wall pushes it out ahead.
        assert!((2.95..3.45).contains(&through) && (back - 0.4).abs() < 0.05, "{through} {back}");
    }

    /// A square of floor at height `y` (two triangles) spanning ±`r`.
    #[test]
    fn the_drawn_triangles_near_a_box_are_found() {
        // A wall of 10 by 10 quads in the plane z = 0, and one triangle far off.
        let (mut positions, mut triangles) = (Vec::new(), Vec::new());
        for y in 0..=10 {
            for x in 0..=10 {
                positions.push([x as f32, y as f32, 0.0]);
            }
        }
        for y in 0..10u32 {
            for x in 0..10u32 {
                let at = y * 11 + x;
                triangles.extend([[at, at + 1, at + 12], [at, at + 12, at + 11]]);
            }
        }
        positions.extend([[100.0, 0.0, 0.0], [101.0, 0.0, 0.0], [100.0, 1.0, 0.0]]);
        triangles.push([121, 122, 123]);
        let drawn = Drawn::new(positions, triangles);
        let found = |min: Vec3, max: Vec3| {
            let mut found = Vec::new();
            drawn.for_each_triangle_near(min, max, |t| found.push(drawn.triangle(t)));
            found
        };
        // Every triangle the box touches is among those found, and far fewer than all of them are.
        let near = found(Vec3::new(4.2, 4.2, -1.0), Vec3::new(4.8, 4.8, 1.0));
        let touches = |t: &[Vec3; 3]| overlaps(t, Vec3::new(4.2, 4.2, -1.0), Vec3::new(4.8, 4.8, 1.0));
        // (One in several cells comes as often, and a neighbour's bounds may touch too.)
        assert!(near.iter().filter(|t| touches(t)).count() >= 2);
        assert!(near.len() < 60, "{} found", near.len());
        assert!(!found(Vec3::new(100.0, 0.0, -1.0), Vec3::new(100.5, 0.5, 1.0)).is_empty());
        assert!(found(Vec3::new(40.0, 40.0, -1.0), Vec3::new(41.0, 41.0, 1.0)).is_empty());
        assert!(found(Vec3::new(0.0, 0.0, 5.0), Vec3::new(1.0, 1.0, 6.0)).is_empty());
    }

    fn vertex_at_origin() -> Vertex {
        Vertex {
            position: [0.0; 3],
            normal: [0.0, 1.0, 0.0],
            tangent: [0.0; 3],
            bitangent: [0.0; 3],
            uv0: [0.0; 2],
            uv1: [0.0; 2],
            bone_indices: [0; 4],
            bone_weights: [1.0, 0.0, 0.0, 0.0],
            colour: [128; 4],
            blend_weights: [255, 0, 0, 0],
            sway: 0,
        }
    }

    fn submesh() -> Submesh {
        Submesh {
            start_index: 0,
            index_count: 0,
            start_vertex: 0,
            vertex_count: 0,
            material: None,
            group_id: -1,
            anatomy_id: 0,
            over_part: false,
            part_rank: 0,
            geoset_id: 0xFFFF,
            flags: 0,
            queries: 0,
            uv_animations: [0xFFFF; 4],
            field_18: 0,
            layer_uv_sets: [3; 4],
            skin: None,
        }
    }

    #[test]
    fn a_step_finds_what_the_drawn_floor_is_made_of() {
        // A floor 2 m up, of two layers whose shares go over from one to the other along x, and a face looking down.
        let layer = |surface| MaterialLayer { surface, ..Default::default() };
        let vertex = |x: f32, y: f32, z: f32, w: [u8; 4]| Vertex { position: [x, y, z], blend_weights: w, ..vertex_at_origin() };
        let (a, b) = ([255, 0, 0, 0], [0, 255, 0, 0]);
        let part = |start_index, queries| Submesh { start_index, index_count: 3, material: Some(0), queries, ..submesh() };
        let model = Model {
            vertices: vec![vertex(0.0, 2.0, 0.0, a), vertex(0.0, 2.0, 9.0, a), vertex(9.0, 2.0, 0.0, b)],
            indices: vec![0, 1, 2, 0, 2, 1],
            submeshes: vec![part(0, 1), part(3, 1)],
            materials: vec![Material { layers: vec![layer(14), layer(4)], ..Default::default() }],
            ..Default::default()
        };
        let mut world = CollisionWorld::default();
        let area = Area { props: vec![test_prop(1, "a.m3", PASSABLE)], ..Default::default() };
        world.add_tile((64, 64), &area);
        world.add_model("a.m3", Some(&model), Drawn::of(&model).map(Arc::new));
        let materials = |x: f32, y: f32| {
            let mut found = world.surfaces_under(Vec3::new(x, y, 1.0), 1.0);
            found.dedup();
            found
        };
        assert_eq!(materials(1.0, 2.5), [(0.5, 14)]);
        assert_eq!(materials(7.0, 2.5), [(0.5, 4)]);
        assert!(materials(1.0, 1.5).is_empty() && materials(1.0, 4.0).is_empty());
    }

    #[test]
    fn the_heaviest_layer_names_the_surface() {
        assert_eq!(heaviest([3, 8, 4, 0], [0.2, 0.5, 0.3, 0.9]), 8);
        assert_eq!(heaviest([3, 8, 0, 0], [0.5, 0.5, 0.0, 0.0]), 3);
        assert_eq!(heaviest([0, 8, 0, 0], [0.1, 0.9, 0.0, 0.0]), 0);
    }

    /// A crate to stand on, 4 m across with its top at its origin: a mover stands on it where its unit is, goes past where it was,
    /// and is taken along only by one that carries.
    #[test]
    fn a_mover_stands_on_a_unit_where_it_is() {
        let top = CollisionMesh {
            vertices: vec![[-2.0, 0.0, -2.0], [-2.0, 0.0, 2.0], [2.0, 0.0, 2.0], [2.0, 0.0, -2.0]],
            indices: vec![0, 1, 2, 0, 2, 3],
            trees: vec![m3::CollisionTree { first_node: 0, first_index: 0, index_count: 6, geoset_id: 0xFFFF, kind: 0 }],
            nodes: vec![m3::CollisionNode { split: 0.0, first_index: 0, index_count: 6, left: 0, right: 0 }],
        };
        let model = Model { collision: vec![top], ..Default::default() };
        let unit = |x: f32, carries| SolidUnit { unit: 7, key: "display:1".into(), world: Mat4::from_translation(Vec3::new(x, 3.0, 0.0)), carries };
        let (mut world, areas) = (CollisionWorld::default(), HashMap::new());
        let mover = Mover::new(0.4, 1.8);
        let falls_to = |world: &CollisionWorld, x: f32| {
            let mut body = Body { position: Vec3::new(x, 4.0, 0.0), ..Default::default() };
            for _ in 0..60 {
                mover.advance(&mut body, Vec3::ZERO, 1.0 / 60.0, &WorldTriangles { areas: &areas, props: world });
            }
            body
        };
        world.set_units([unit(0.0, true)].into_iter());
        assert!(!falls_to(&world, 0.0).grounded, "its model is not read");
        world.add_model("display:1", Some(&model), None);
        world.set_units([unit(0.0, true)].into_iter());
        let body = falls_to(&world, 1.0);
        assert!(body.grounded && (body.position.y - 3.0).abs() < 0.02, "{body:?}");
        assert_eq!(world.platform_under(&areas, &mover, body.position), Some(7));
        assert_eq!(world.platform_under(&areas, &mover, body.position + Vec3::Y), None);
        // The camera meets it too.
        let mut seen = Vec::new();
        ViewTriangles { areas: &areas, props: &world }.triangles_in_box(Vec3::new(0.0, 2.0, 0.0), Vec3::new(1.0, 4.0, 1.0), &mut seen);
        assert!(!seen.is_empty());
        world.set_units([unit(40.0, false)].into_iter());
        assert!(!falls_to(&world, 1.0).grounded);
        let body = falls_to(&world, 41.0);
        assert!(body.grounded);
        assert_eq!(world.platform_under(&areas, &mover, body.position), None);
    }

    #[test]
    fn a_unit_finds_its_prop_while_the_tile_is_there() {
        let mut dungeon = test_prop(4, "hall.dgn", 0);
        (dungeon.guid, dungeon.model_type, dungeon.position) = (900, openstar_vfs::area::ModelType::Dgn, [10.0, 0.0, 0.0]);
        let key = BuildingRef::of(&dungeon).unwrap().key();
        let mut crate_ = test_prop(1, "crate.m3", PASSABLE);
        crate_.guid = 800;
        let area = Area { props: vec![crate_, dungeon], ..Default::default() };
        let part = |id, model: &str| crate::structure::Part {
            model: model.into(), place: Mat4::from_translation(Vec3::X), tint: Vec3::ONE, casts: true, sector: false,
            flags: 0, room: None, id,
        };
        let parts = vec![part(5, "bench.m3"), part(6, "gate.m3")];
        let mut world = CollisionWorld::default();
        assert!(world.find(800).is_none());
        world.add_tile((1, 1), &area);
        world.add_building(&key, Arc::new(Building { parts, ..Default::default() }));
        assert_eq!(world.find(800).unwrap().path, "crate.m3", "by its guid, not by its record's id");
        assert!(world.find(1).is_none());
        let gate = world.find(6 << 32 | 900).unwrap();
        assert_eq!((gate.path, gate.world.w_axis.truncate()), ("gate.m3", Vec3::new(11.0, 0.0, 0.0)));
        const GATE: u64 = 6 << 32 | 900;
        let solid = |w: &CollisionWorld| [800, GATE].map(|guid| w.props[&w.placed_id(guid).unwrap()].solid);
        assert_eq!(solid(&world), [false, true], "by the placements");
        world.set_bound([(GATE, Some(false)), (800, None)].into_iter());
        assert_eq!(solid(&world), [false, false], "the gate opens, a unit that is no door leaves the crate as it is");
        world.set_bound([(GATE, Some(true)), (800, Some(true))].into_iter());
        assert_eq!(solid(&world), [true, true]);
        world.set_bound([(GATE, Some(false)), (800, Some(false))].into_iter());
        assert_eq!(solid(&world), [false, false]);
        world.set_bound(std::iter::once((GATE, Some(false))));
        assert_eq!(solid(&world), [true, false], "with its unit gone it is solid, though its placement says it is not");
        world.set_bound(std::iter::empty());
        assert_eq!(solid(&world), [true, true], "the gate snaps shut");
        world.remove_tile((1, 1));
        assert!(world.find(800).is_none() && world.find(GATE).is_none());
        world.add_tile((1, 1), &area);
        assert_eq!(solid(&world)[0], false, "made anew it goes by its placement");
    }

    #[test]
    fn a_door_stops_the_mover_and_the_camera_only_while_shut() {
        // Shut it is a wall at x = 1, open one at x = 5; the wall is drawn at 1. Placed open, as `parse_model` leaves it.
        let wall = |x: f32| [[x, 0.0, 0.0], [x, 3.0, 0.0], [x, 0.0, 3.0]];
        let mesh = |x| {
            let tree = m3::CollisionTree { first_node: 0, first_index: 0, index_count: 3, geoset_id: 0xFFFF, kind: 0 };
            let node = m3::CollisionNode { split: 0.0, first_index: 0, index_count: 3, left: 0, right: 0 };
            m3::CollisionMesh { vertices: wall(x).to_vec(), indices: vec![0, 1, 2], trees: vec![tree], nodes: vec![node] }
        };
        let corner = |position| Vertex { position, ..vertex_at_origin() };
        let model = Model {
            vertices: wall(1.0).map(corner).to_vec(),
            indices: vec![0, 1, 2],
            submeshes: vec![Submesh { index_count: 3, material: Some(0), queries: 2, ..submesh() }],
            materials: vec![Material::default()],
            collision: vec![mesh(5.0), mesh(1.0)],
            collision_sequences: vec![(1118, 1)],
            collision_min: [1.0, 0.0, 0.0],
            collision_max: [5.0, 3.0, 3.0],
            ..Default::default()
        };
        let mut gate = test_prop(1, "gate.m3", 0);
        gate.guid = 55;
        gate.details = vec![openstar_vfs::area::Detail { kind: 5, key: 0, value: 1120 }];
        let mut world = CollisionWorld::default();
        world.add_tile((64, 64), &Area { props: vec![gate], ..Default::default() });
        assert_eq!(world.missing_meshes(), HashSet::from(["gate.m3|1120"]), "read as it is placed");
        world.add_model("gate.m3|1120", Some(&model), Drawn::of(&model).map(Arc::new));
        let met = |world: &CollisionWorld, view| {
            let mut out = Vec::new();
            world.prop_triangles(Vec3::ZERO, Vec3::splat(6.0), view, &mut out);
            // The drawn ones come once a cell.
            let mut at: Vec<f32> = out.iter().map(|t| t[0].x).collect();
            at.dedup();
            at
        };
        assert_eq!((met(&world, false), met(&world, true)), (vec![5.0], vec![1.0]), "with no unit it is as placed");
        assert!(world.set_bound(std::iter::once((55, Some(false)))));
        assert_eq!((met(&world, false), met(&world, true)), (vec![], vec![]));
        assert!(world.solids().is_empty());
        assert!(world.set_bound(std::iter::once((55, Some(true)))));
        assert_eq!((met(&world, false), met(&world, true)), (vec![1.0], vec![1.0]));
        assert_eq!(world.solids()[0].tris[0][0], 1.0);
        assert!(!world.set_bound(std::iter::once((55, Some(true)))));
        world.set_bound(std::iter::empty());
        assert_eq!(met(&world, false), [5.0], "its unit gone, it is back in the state it was placed in");
    }

    #[test]
    fn a_tile_is_settled_once_its_solid_props_are_read() {
        let area = Area { props: vec![test_prop(1, "a.m3", 0), test_prop(2, "b.m3", PASSABLE)], ..Default::default() };
        let near = HashSet::from([1, 2]);
        let mut world = CollisionWorld::default();
        // Nothing solid is waited for on a tile that lists nothing.
        assert!(world.tile_settled((9, 9), &near));
        world.add_tile((1, 1), &area);
        assert!(!world.tile_settled((1, 1), &near));
        // A model that could not be read is not waited for either; one nothing collides with never is.
        world.add_model("a.m3", None, None);
        assert!(world.tile_settled((1, 1), &near));
        // The tile read again lists what is known.
        world.remove_tile((1, 1));
        world.add_tile((1, 1), &area);
        assert!(world.tile_settled((1, 1), &near));
    }

    #[test]
    fn a_tile_does_not_wait_for_props_too_far_to_be_read() {
        let area = Area { props: vec![test_prop(1, "a.m3", 0), test_prop(2, "b.m3", 0)], ..Default::default() };
        let mut world = CollisionWorld::default();
        world.add_tile((1, 1), &area);
        // Prop 2 is past the view distance: nobody reads it.
        world.add_model("a.m3", None, None);
        assert!(world.tile_settled((1, 1), &HashSet::from([1])));
        // It comes near: the tile waits for it.
        world.near_changed();
        assert!(!world.tile_settled((1, 1), &HashSet::from([1, 2])));
        world.add_model("b.m3", None, None);
        assert!(world.tile_settled((1, 1), &HashSet::from([1, 2])));
    }

    fn floor(y: f32, r: f32) -> Vec<Triangle> {
        let (a, b, c, d) = (Vec3::new(-r, y, -r), Vec3::new(r, y, -r), Vec3::new(r, y, r), Vec3::new(-r, y, r));
        vec![[a, c, b], [a, d, c]]
    }

    /// A wall across x = `x`, from the floor up to `top`, facing -x.
    fn wall(x: f32, top: f32) -> Vec<Triangle> {
        let (a, b, c, d) = (Vec3::new(x, -1.0, -50.0), Vec3::new(x, -1.0, 50.0), Vec3::new(x, top, 50.0), Vec3::new(x, top, -50.0));
        vec![[a, b, c], [a, c, d]]
    }

    fn standing(at: Vec3) -> Body {
        Body { position: at, grounded: true, ..Default::default() }
    }

    #[test]
    fn a_swept_sphere_stops_at_a_wall() {
        let world = Tris(wall(20.0, 10.0));
        let from = Vec3::new(0.0, 2.0, 0.0);
        let t = sweep_sphere(&world, 0.5, from, from + Vec3::X * 40.0).unwrap();
        assert!((t * 40.0 - 19.5).abs() < 1e-3, "{t}");
        assert_eq!(sweep_sphere(&world, 0.5, from, from + Vec3::X * 19.0), None);
    }

    #[test]
    fn the_floor_under_a_point_is_the_nearest_below_it() {
        let world = Tris([floor(0.0, 5.0), floor(3.0, 5.0), floor(100.0, 5.0)].concat());
        assert_eq!(floor_under(&world, Vec3::new(1.0, 3.5, 1.5), 1.0), Some(3.0));
        // What is overhead does not count, nor what is further down than asked.
        assert_eq!(floor_under(&world, Vec3::new(1.0, 2.0, 1.5), 1.0), None);
        assert_eq!(floor_under(&world, Vec3::new(1.0, 2.0, 1.5), 8.0), Some(0.0));
        // Seen from behind it is none.
        let turned = Tris(floor(0.0, 5.0).into_iter().map(|[a, b, c]| [a, c, b]).collect());
        assert_eq!(floor_under(&turned, Vec3::new(1.0, 2.0, 1.5), 8.0), None);
    }

    #[test]
    fn falls_to_the_floor_and_stays() {
        let world = Tris(floor(0.0, 50.0));
        let mover = Mover::new(0.4, 1.8);
        let mut body = Body { position: Vec3::new(0.0, 5.0, 0.0), ..Default::default() };
        for _ in 0..120 {
            mover.advance(&mut body, Vec3::ZERO, 1.0 / 30.0, &world);
        }
        assert!(body.grounded);
        assert!(body.position.y.abs() < 0.02, "{}", body.position.y);
    }

    /// A board at 30 m/s, with the pull of one (`play::PUSH` on top of the gravity), over `ground`, given as the points
    /// (x, y) of its side: each step's place, and whether it was on the ground.
    fn ride(ground: &[(f32, f32)], from: Vec3, seconds: f32) -> Vec<(Vec3, bool)> {
        const SPEED: f32 = 30.0;
        const PUSH: f32 = 1.33 * SPEED;
        let quad = |p: &[(f32, f32)]| {
            let at = |i: usize, z: f32| Vec3::new(p[i].0, p[i].1, z);
            vec![[at(0, -9.0), at(0, 9.0), at(1, 9.0)], [at(0, -9.0), at(1, 9.0), at(1, -9.0)]]
        };
        let world = Tris(ground.windows(2).filter(|p| p[1].0 - p[0].0 > 0.01).flat_map(quad).collect());
        let mover = Mover { gravity: 25.6, pull: 25.6 + PUSH, ..Mover::new(0.4, 1.8) };
        let (mut body, dt) = (standing(from), 1.0 / 60.0);
        (0..(seconds / dt) as u32)
            .map(|_| {
                if !body.grounded {
                    body.fall_speed -= PUSH * dt;
                }
                mover.advance(&mut body, Vec3::X * SPEED * dt, dt, &world);
                (body.position, body.grounded)
            })
            .collect()
    }

    #[test]
    fn a_board_flies_off_the_lip_of_a_ramp() {
        // Up 3 on 10, then level ground 3 below the lip.
        let path = ride(&[(0.0, 0.0), (10.0, 0.0), (20.0, 3.0), (20.0, 0.0), (90.0, 0.0)], Vec3::X, 1.5);
        assert!(path.iter().filter(|(p, _)| p.x > 1.5 && p.x < 19.5).all(|(_, on)| *on), "{path:?}");
        let top = path.iter().map(|(p, _)| p.y).fold(0.0, f32::max);
        let landed = path.iter().find(|(p, on)| p.x > 21.0 && *on).unwrap().0;
        // It leaves at 9 m/s up against 65 m/s²: 0.4 higher than the lip, and down again 13 m and more on.
        assert!(top > 3.25 && top < 3.7, "{top}");
        assert!(landed.x > 32.0 && landed.x < 40.0, "{landed}");
    }

    #[test]
    fn a_board_crosses_a_small_gap_and_a_dip() {
        // A gap a metre wide, two deep; then a lip of 0.3 down, less than a step.
        let ground = [(0.0, 0.0), (10.0, 0.0), (10.0, -2.0), (11.0, -2.0), (11.0, 0.0), (20.0, 0.0), (20.0, -0.3), (60.0, -0.3)];
        let path = ride(&ground, Vec3::X, 1.2);
        assert!(path.iter().all(|(p, _)| p.y > -0.35), "{path:?}");
        let over = |a: f32, b: f32| path.iter().filter(move |(p, _)| p.x > a && p.x < b);
        assert!(over(10.0, 11.5).all(|(p, _)| p.y > -0.15), "{path:?}");
        assert!(over(20.0, 21.5).any(|(p, on)| !on && p.y > -0.25), "{path:?}");
    }

    #[test]
    fn a_board_keeps_to_ground_that_falls_away_gently() {
        // 3 degrees down: 1.6 m/s at this speed, for the 3.3 it looks ahead.
        let path = ride(&[(0.0, 0.0), (10.0, 0.0), (60.0, -2.6)], Vec3::X, 1.5);
        assert!(path.iter().skip(2).all(|(_, on)| *on), "{path:?}");
    }

    #[test]
    fn a_wall_stops_it_and_it_slides_along() {
        let mut tris = floor(0.0, 50.0);
        tris.extend(wall(2.0, 10.0));
        let world = Tris(tris);
        let mover = Mover::new(0.4, 1.8);
        let mut body = standing(Vec3::ZERO);
        // Straight at the wall: stops a radius short of it.
        for _ in 0..60 {
            mover.advance(&mut body, Vec3::new(0.2, 0.0, 0.0), 1.0 / 30.0, &world);
        }
        assert!((body.position.x - 1.6).abs() < 0.02, "{}", body.position.x);
        // Diagonally into it: keeps the part along the wall.
        let z = body.position.z;
        mover.advance(&mut body, Vec3::new(0.2, 0.0, 0.2), 1.0 / 30.0, &world);
        assert!((body.position.z - z - 0.2).abs() < 0.01, "{}", body.position.z - z);
        assert!(body.position.x < 1.61);
    }

    #[test]
    fn a_jump_against_a_wall_leaning_over_goes_on() {
        let mut tris = floor(0.0, 50.0);
        // From x = 2.1 at the floor to 1.9 at a height of 2, a little over the figure pressed against it, up to 4.
        let (a, b, c, d) = (Vec3::new(2.1, 0.0, -50.0), Vec3::new(2.1, 0.0, 50.0), Vec3::new(1.7, 4.0, 50.0), Vec3::new(1.7, 4.0, -50.0));
        tris.extend([[a, b, c], [a, c, d]]);
        let world = Tris(tris);
        let mover = Mover::new(0.4, 1.8);
        let mut body = standing(Vec3::ZERO);
        let ahead = Vec3::new(0.05, 0.0, 0.0);
        for _ in 0..120 {
            mover.advance(&mut body, ahead, 1.0 / 120.0, &world);
        }
        assert!(body.grounded && body.position.x > 1.4, "{:?}", body.position);
        (body.grounded, body.fall_speed) = (false, 12.0);
        let mut top = 0.0f32;
        for _ in 0..120 {
            mover.advance(&mut body, ahead, 1.0 / 120.0, &world);
            top = top.max(body.position.y);
        }
        // 12 m/s against 32 m/s² is 2.25 m in the open, less the 0.6 the look ahead takes.
        assert!(top > 1.55, "{top}");
        assert!(body.grounded && body.position.y.abs() < 0.02, "{:?}", body.position);
    }

    #[test]
    fn steps_onto_a_low_ledge_but_not_a_high_one() {
        let mover = Mover::new(0.4, 1.8); // step 0.6
        let ledge = |h: f32| {
            let mut tris: Vec<Triangle> = floor(0.0, 50.0).into_iter().filter(|_| true).collect();
            // A block from x = 1 on, `h` high.
            let top = [Vec3::new(1.0, h, -50.0), Vec3::new(50.0, h, -50.0), Vec3::new(50.0, h, 50.0), Vec3::new(1.0, h, 50.0)];
            tris.push([top[0], top[2], top[1]]);
            tris.push([top[0], top[3], top[2]]);
            tris.extend(wall(1.0, h));
            Tris(tris)
        };
        for (h, climbs) in [(0.4, true), (1.0, false)] {
            let world = ledge(h);
            let mut body = standing(Vec3::ZERO);
            for _ in 0..60 {
                mover.advance(&mut body, Vec3::new(0.1, 0.0, 0.0), 1.0 / 30.0, &world);
            }
            assert_eq!(body.position.x > 1.5, climbs, "ledge {h}: x {}", body.position.x);
            if climbs {
                assert!((body.position.y - h).abs() < 0.05, "ledge {h}: y {}", body.position.y);
            }
        }
    }

    /// Walk `body` by a move of `speed` along +x for `frames` at 60 a second as the world session does, from that speed: by
    /// the ground rule while it stands, with the speed it has in the air, the slide's own while it slides. Returns the
    /// highest it got.
    fn drive(mover: &Mover, world: &Tris, body: &mut Body, speed: f32, frames: usize) -> f32 {
        let (dt, target) = (1.0 / 60.0, Vec3::new(speed, 0.0, 0.0));
        let (mut velocity, mut slide, mut top) = (target, None::<Vec3>, body.position.y);
        for _ in 0..frames {
            if body.sliding {
                let g = if body.ground.y > 1e-3 { body.ground } else { Vec3::Y };
                let had = velocity + Vec3::Y * (body.fall_speed - (g.x * velocity.x + g.z * velocity.z) / g.y);
                let mut v = slide.unwrap_or(had - body.slope * had.dot(body.slope));
                mover.slide(body, &mut v, target, dt, world);
                velocity = Vec3::new(v.x, 0.0, v.z);
                slide = body.sliding.then_some(v);
            } else {
                slide = None;
                if body.grounded {
                    let g = if body.ground.y > 1e-3 { body.ground } else { Vec3::Y };
                    let had = velocity - Vec3::Y * ((g.x * velocity.x + g.z * velocity.z) / g.y);
                    let way = mover.step_way(body, target, had, dt, world);
                    velocity = horizontal(GroundRule::new(g, mover.grip, false, way).go(had, target, mover.gravity, SLIDE_DRAG, Vec3::ZERO, dt));
                }
                mover.advance(body, velocity * dt, dt, world);
            }
            top = top.max(body.position.y);
        }
        top
    }

    /// Uneven ground of 2 m quads, four faces to each, that rises a fifth toward -x, its heights in eighths of a metre as the
    /// maps' are.
    fn uneven() -> Tris {
        let height = |i: i32, j: i32| {
            let (x, z) = (i as f32, j as f32);
            ((-0.4 * x + 0.15 * (x * 1.3).sin() + 0.2 * (z * 0.9 + x * 0.5).sin()) * 8.0).round() / 8.0
        };
        let at = |i: i32, j: i32| Vec3::new(i as f32 * 2.0, height(i, j), j as f32 * 2.0);
        let quads = (-10..10).flat_map(|i| (-10..10).map(move |j| (i, j)));
        Tris(quads.flat_map(|(i, j)| {
            let [a, b, c, d] = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let m = (a + b + c + d) / 4.0;
            [[m, b, a], [m, c, b], [m, d, c], [m, a, d]]
        }).collect())
    }

    /// Strafe to and fro along z at 8 m/s, each way for `period` seconds, for 6 seconds at `rate` frames a second from the
    /// origin of `world`, as the world session does on foot. Returns how far it got.
    fn strafe(world: &Tris, period: f32, rate: f32) -> Vec3 {
        let dt = 1.0 / rate;
        let mut mover = Mover { gravity: 25.6, pull: 25.6, grip: 1.0 / 0.8, ..Mover::new(0.8, 2.6) };
        let mut body = Body { position: Vec3::Y, ..Default::default() };
        (0..120).for_each(|_| mover.advance(&mut body, Vec3::ZERO, 1.0 / 60.0, world));
        let (from, mut velocity) = (body.position, Vec3::ZERO);
        let rises = |v: Vec3, n: Vec3| -(n.x * v.x + n.z * v.z) / n.y;
        for frame in 0..(6.0 * rate) as u32 {
            assert!(body.grounded, "{body:?}");
            let way = if ((frame as f32 * dt + 1e-4) / period) as u32 % 2 == 0 { -1.0 } else { 1.0 };
            let target = Vec3::Z * 8.0 * way;
            mover.pull = mover.gravity + PUSH * velocity.length();
            let had = velocity + Vec3::Y * rises(velocity, body.ground);
            let step = mover.step_way(&body, target, had, dt, world);
            velocity = horizontal(GroundRule::new(body.ground, mover.grip, false, step).go(had, target, mover.gravity, SLIDE_DRAG, Vec3::ZERO, dt));
            let (at, had) = (body.position, velocity + Vec3::Y * rises(velocity, body.ground));
            mover.advance(&mut body, velocity * dt, dt, world);
            velocity = horizontal(had - body.ground * had.dot(body.ground).min(0.0));
            velocity = body.stopped(velocity, (body.position - at) / dt);
        }
        body.position - from
    }

    #[test]
    fn strafing_to_and_fro_on_a_slope_does_not_climb_it() {
        // The real client's unit slips down the slope, by as much at 30 steps a second as at 144 (`spec/rules/key-bindings.md`
        // section 6.7, "Swapping strafes on a slope").
        let world = uneven();
        for period in [0.1, 0.25, 0.5] {
            let down = [60.0, 144.0, 240.0].map(|rate| strafe(&world, period, rate).x);
            assert!(down.iter().all(|&x| x > 0.4), "every {period} s: {down:?}");
            assert!(down.iter().all(|x| (x - down[0]).abs() < 0.1), "every {period} s: {down:?}");
        }
    }

    #[test]
    fn only_a_wall_takes_the_speed_it_stops() {
        let (v, moved) = (Vec3::new(3.0, 0.0, -4.0), Vec3::new(2.8, 0.1, -3.9));
        assert_eq!(Body::default().stopped(v, moved), v, "short of its way by the skin alone");
        // Along a wall it keeps the part that goes along.
        let mover = Mover::new(0.4, 1.8);
        let mut tris = floor(0.0, 50.0);
        tris.extend(wall(1.0, 4.0));
        let (world, mut body) = (Tris(tris), standing(Vec3::ZERO));
        let (dt, mut last) = (1.0 / 60.0, Vec3::ZERO);
        for _ in 0..60 {
            let at = body.position;
            mover.advance(&mut body, v * dt, dt, &world);
            last = body.stopped(v, (body.position - at) / dt);
        }
        assert!(body.walled && last.x.abs() < 0.1 && (last.z + 4.0).abs() < 0.01, "{last} {body:?}");
    }

    /// Floor up to x = 1, a face of `degrees` rising `rise` from there, then floor again at that height.
    fn bank(degrees: f32, rise: f32) -> Tris {
        let run = rise / degrees.to_radians().tan();
        let mut tris = floor(0.0, 50.0);
        let (a, b) = (Vec3::new(1.0, 0.0, -50.0), Vec3::new(1.0 + run, rise, -50.0));
        let (c, d) = (Vec3::new(1.0 + run, rise, 50.0), Vec3::new(1.0, 0.0, 50.0));
        let (e, f) = (Vec3::new(60.0, rise, -50.0), Vec3::new(60.0, rise, 50.0));
        tris.extend([[a, c, b], [a, d, c], [b, f, e], [b, c, f]]);
        Tris(tris)
    }

    #[test]
    fn does_not_climb_a_steep_slope() {
        // A long 60° face: a walk at 7.5 m/s runs half a metre up it and slides back, again and again.
        let mover = Mover::new(0.4, 1.8);
        let mut body = standing(Vec3::ZERO);
        let top = drive(&mover, &bank(60.0, 50.0), &mut body, 7.5, 360);
        assert!(top > 0.2 && top < 0.9, "climbed to {top}");
        assert!(body.position.y < 0.9, "{body:?}");
    }

    #[test]
    fn a_run_carries_it_up_a_short_steep_bank() {
        // On 55° the pull beats the kinetic friction by 7.8 m/s², and running into the face keeps 57% of the
        // speed along it: a sprint at 12 m/s has about 3 m of slope in it, a jog at 7 m/s about 1.
        let mover = Mover::new(0.4, 1.8);
        let world = bank(55.0, 1.8);
        let mut sprint = standing(Vec3::ZERO);
        drive(&mover, &world, &mut sprint, 12.0, 120);
        assert!(sprint.grounded && sprint.position.y > 1.7, "{sprint:?}");
        let mut jog = standing(Vec3::ZERO);
        let top = drive(&mover, &world, &mut jog, 7.0, 120);
        assert!(top < 1.5 && jog.position.y < 1.5, "a jog got to {top}: {jog:?}");
    }

    #[test]
    fn a_run_up_a_ramp_goes_on_over_a_steeper_face() {
        // As by the spawn in world 426: a 43° ramp, then 3 m of a 54° face, then flat. The real client's unit
        // ran up it at 7.5 m/s along the ground and came over the top at 6.3. A move of 10.3 m/s is what asks for 7.5 there
        // (**PROVISIONAL**: that it sprinted; its move was not noted), and its gravity was 0.8.
        let (ramp, face) = (1.2 / 43f32.to_radians().tan(), 2.4 / 54f32.to_radians().tan());
        let mut tris = floor(0.0, 50.0);
        let xs = [(1.0, 0.0), (1.0 + ramp, 1.2), (1.0 + ramp + face, 3.6), (60.0, 3.6)];
        for w in xs.windows(2) {
            let (a, b) = (Vec3::new(w[0].0, w[0].1, -50.0), Vec3::new(w[1].0, w[1].1, -50.0));
            let (c, d) = (Vec3::new(w[1].0, w[1].1, 50.0), Vec3::new(w[0].0, w[0].1, 50.0));
            tris.extend([[a, c, b], [a, d, c]]);
        }
        let world = Tris(tris);
        let mover = Mover { gravity: 25.6, pull: 25.6, grip: 1.0 / 0.8, ..Mover::new(0.4, 1.8) };
        let mut body = standing(Vec3::ZERO);
        drive(&mover, &world, &mut body, 10.3, 180);
        assert!(body.grounded && body.position.y > 3.5, "{body:?}");
    }

    #[test]
    fn a_climb_slides_on_ground_that_holds_a_stand() {
        // The real client's unit at gravity 0.8, world 22: at 5.2 m/s up ground of 54.3 degrees it held, and on 55.2
        // degrees its sliding flag came on. Both hold a unit that stands (56.1 degrees).
        let f = Friction::of(1.0 / 0.8);
        let pull = |v: Vec3| 25.6 + 1.33 * v.x.hypot(v.z);
        let (held, v) = (Vec3::new(0.684, 0.583, 0.437).normalize(), Vec3::new(-3.37, 3.98, 0.14));
        assert!(f.holds_moving(held, pull(v), v, false));
        let (slid, v) = (Vec3::new(0.678, 0.571, 0.464).normalize(), Vec3::new(-3.93, 2.86, -0.58));
        assert!(!f.holds_moving(slid, pull(v), v, false));
        assert!(f.holds(slid.y, false) && f.holds_moving(slid, 25.6, Vec3::ZERO, false));
    }

    /// The acceleration the ground rule starts from, for a unit of gravity 0.8 at `v`.
    fn before_the_move(v: Vec3) -> Vec3 {
        Vec3::NEG_Y * (25.6 + PUSH * v.x.hypot(v.z)) - v * SLIDE_DRAG
    }

    #[test]
    fn a_climb_keeps_its_heading_as_the_real_clients_does() {
        // World 22, 2026-12-27: running due west at 8 m/s up this ground the real client's velocity was steady at `seen`,
        // which still has in it what a step's gravity put into the ground; the next step takes that off.
        let n = Vec3::new(0.667, 0.628, 0.401).normalize();
        let seen = Vec3::new(-4.36, 3.43, -0.36);
        let seen = seen - n * seen.dot(n);
        let rule = GroundRule::new(n, 1.0 / 0.8, false, None);
        let wanted = rule.wanted(Vec3::NEG_X * 8.0, before_the_move(seen));
        assert!((wanted - seen).length() < 0.02, "{wanted} not {seen}");
        // It holds there, so from any start it comes to that.
        for from in [Vec3::ZERO, Vec3::NEG_X * 8.0, Vec3::Z * 4.0] {
            let v = rule.go(from, Vec3::NEG_X * 8.0, 25.6, SLIDE_DRAG, Vec3::ZERO, 3.0);
            assert!((v - seen).length() < 0.05, "from {from}: {v} not {seen}");
        }
    }

    #[test]
    fn the_move_asks_for_less_up_a_slope_and_for_its_own_speed_down() {
        let wanted = |degrees: f32, m: Vec3| {
            // Rising along +x.
            let (s, c) = degrees.to_radians().sin_cos();
            GroundRule::new(Vec3::new(-s, c, 0.0), 1.0 / 0.8, false, None).wanted(m, before_the_move(Vec3::ZERO))
        };
        let near = |a: Vec3, b: Vec3| assert!((a - b).length() < 1e-3, "{a} not {b}");
        near(wanted(0.0, Vec3::X * 8.0), Vec3::X * 8.0);
        // Up: the cosine of the climb once along the ground, and so its square across the map.
        near(wanted(30.0, Vec3::X * 8.0), Vec3::new(6.0, 12f32.sqrt(), 0.0));
        // Down: all of it across the map, aslant too.
        near(wanted(30.0, Vec3::NEG_X * 8.0), Vec3::new(-8.0, -8.0 / 3f32.sqrt(), 0.0));
        let aslant = wanted(5.0, Vec3::new(-6.13, 0.0, 5.14));
        near(horizontal(aslant), Vec3::new(-6.13, 0.0, 5.14));
        // Down a way steeper than the friction's angle it is the move as it is.
        near(wanted(60.0, Vec3::NEG_X * 8.0), Vec3::NEG_X * 8.0);
        // Up one it loses what points into the face, and aslant is turned aside along it.
        let m = Vec3::new(8.0, 0.0, 1.0);
        let n = Vec3::new(-(60f32.to_radians().sin()), 0.5, 0.0);
        near(wanted(60.0, m), m - n * m.dot(n));
        near(wanted(60.0, Vec3::ZERO), Vec3::ZERO);
    }

    #[test]
    fn a_step_that_lands_gives_the_move_its_way() {
        // 60 degrees is over the friction's angle; a step onto something that holds, as far up as across, is taken.
        let (s, c) = 60f32.to_radians().sin_cos();
        let up = |way| GroundRule::new(Vec3::new(-s, c, 0.0), 1.0 / 0.8, false, way).wanted(Vec3::X * 8.0, before_the_move(Vec3::ZERO));
        assert!((up(Some(Vec3::new(0.2, 0.2, 0.0))) - Vec3::new(4.0, 4.0, 0.0)).length() < 1e-3);
        // Not one that gets less far across for its length than the slope does.
        assert_eq!(up(Some(Vec3::new(0.1, 0.3, 0.0))), up(None));
        // The mover's own: none on ground too steep to land on nor down a slope, the ground's way up one that holds.
        let mover = Mover { gravity: 25.6, grip: 1.0 / 0.8, ..Mover::new(0.8, 2.6) };
        let way = |degrees: f32, m: Vec3| {
            let world = slope(degrees);
            let n = Vec3::new(degrees.to_radians().sin(), degrees.to_radians().cos(), 0.0);
            let mut body = Body { position: Vec3::Y * 0.1, ..Default::default() };
            mover.advance(&mut body, Vec3::ZERO, 1.0 / 60.0, &world);
            (0..20).for_each(|_| mover.advance(&mut body, Vec3::ZERO, 1.0 / 60.0, &world));
            (body.grounded, body.ground, body.slope) = (true, n, n);
            mover.step_way(&body, m, Vec3::ZERO, 1.0 / 60.0, &world)
        };
        let climbs = way(40.0, Vec3::NEG_X * 8.0).unwrap().normalize();
        assert!((climbs.y - 40f32.to_radians().sin()).abs() < 0.03, "{climbs}");
        assert_eq!(way(60.0, Vec3::NEG_X * 8.0), None);
        assert_eq!(way(40.0, Vec3::X * 8.0), None);
    }

    #[test]
    fn a_fall_needs_flatter_ground_to_land_on_than_a_short_drop() {
        // The footing is loose once it has been off the ground for a tenth of a second: 47 degrees then slides, 44 holds.
        let mover = Mover::new(0.4, 1.8);
        let land = |degrees: f32, height: f32| {
            let mut body = Body { position: Vec3::Y * height, ..Default::default() };
            while !body.grounded && !body.sliding {
                mover.advance(&mut body, Vec3::ZERO, 1.0 / 60.0, &slope(degrees));
            }
            assert_eq!(body.loose, body.sliding);
            body.grounded
        };
        assert!(land(47.0, 0.05) && !land(47.0, 1.5) && land(44.0, 1.5));
    }

    #[test]
    fn a_light_unit_stands_on_steeper_ground() {
        // The frictions are over the normalised gravity: 56 and 51 degrees at 0.8, 50 and 45 at 1.
        let (own, light) = (Friction::of(1.0), Friction::of(1.0 / 0.8));
        let holds = |f: Friction, degrees: f32, sliding: bool| f.holds(degrees.to_radians().cos(), sliding);
        assert!(holds(own, 49.9, false) && !holds(own, 50.1, false) && holds(own, 44.9, true) && !holds(own, 45.1, true));
        assert!(holds(light, 56.0, false) && !holds(light, 56.3, false) && holds(light, 51.2, true) && !holds(light, 51.5, true));
        // And so it is set down on 54 degrees, from less than the tenth of a second's fall that makes its footing loose.
        for (grip, stands) in [(1.0, false), (1.25, true)] {
            let mover = Mover { grip, ..Mover::new(0.8, 2.6) };
            let mut body = Body { position: Vec3::new(0.0, 0.45, 0.0), ..Default::default() };
            assert_eq!(slide_for(&mover, &slope(54.0), &mut body, 10).is_empty(), stands, "{body:?}");
            assert_eq!(body.grounded, stands);
        }
    }

    #[test]
    fn it_rests_on_a_slope_by_its_lowest_point() {
        // The lowest point of an ellipsoid on a slope lies over the ground under its middle: 5 cm at 25 degrees.
        let mover = Mover::new(0.8, 2.6);
        for degrees in [0.0f32, 12.0, 25.0, 40.0] {
            let mut body = Body { position: Vec3::new(0.0, 0.6, 0.0), ..Default::default() };
            for _ in 0..60 {
                mover.advance(&mut body, Vec3::ZERO, 1.0 / 60.0, &slope(degrees));
            }
            let over = (1.69 + 0.64 * degrees.to_radians().tan().powi(2)).sqrt() - 1.3;
            let ground = -body.position.x * degrees.to_radians().tan();
            assert!(body.grounded && (body.position.y - ground - over).abs() < 0.02, "{degrees}: {body:?}, {over} over");
        }
    }

    /// A slope of `degrees` down along +x through the origin.
    fn slope(degrees: f32) -> Tris {
        let k = degrees.to_radians().tan();
        let (a, b) = (Vec3::new(-200.0, 200.0 * k, -50.0), Vec3::new(200.0, -200.0 * k, -50.0));
        let (c, d) = (Vec3::new(200.0, -200.0 * k, 50.0), Vec3::new(-200.0, 200.0 * k, 50.0));
        Tris(vec![[a, c, b], [a, d, c]])
    }

    /// Drop `body` onto `world` and slide until it stops sliding or `frames` have passed; the speeds along the way.
    fn slide_for(mover: &Mover, world: &Tris, body: &mut Body, frames: usize) -> Vec<f32> {
        for _ in 0..30 {
            if body.sliding || body.grounded {
                break;
            }
            mover.advance(body, Vec3::ZERO, 1.0 / 60.0, world);
        }
        let (mut v, mut speeds) = (Vec3::ZERO, Vec::new());
        for _ in 0..frames {
            if !body.sliding {
                break;
            }
            mover.slide(body, &mut v, Vec3::ZERO, 1.0 / 60.0, world);
            speeds.push(v.length());
        }
        speeds
    }

    #[test]
    fn steep_ground_slides_slower_than_a_free_fall() {
        // On 60 degrees the controller leaves g (sin - cos) = 11.7 m/s² along the slope, less the drag, not the
        // 27.7 of a slide with no friction.
        let mover = Mover::new(0.4, 1.8);
        let mut body = Body { position: Vec3::new(0.0, 0.3, 0.0), ..Default::default() };
        let speeds = slide_for(&mover, &slope(60.0), &mut body, 60);
        assert_eq!(speeds.len(), 60, "{body:?}");
        assert!(speeds[59] > 9.5 && speeds[59] < 11.8, "{} m/s after a second", speeds[59]);
        // It follows the face down.
        assert!((body.position.y + body.position.x * 60f32.to_radians().tan()).abs() < 0.5, "{body:?}");
    }

    /// A notch along z between two faces of `degrees` that meet in a crease falling at `crease` degrees toward +z.
    fn notch(degrees: f32, crease: f32) -> Tris {
        let (k, c) = (degrees.to_radians().tan(), crease.to_radians().tan());
        let at = |x: f32, z: f32| Vec3::new(x, x.abs() * k - z * c, z);
        let side = |x: f32| {
            let (a, b, c, d) = (at(0.0, -50.0), at(0.0, 50.0), at(x, 50.0), at(x, -50.0));
            if x > 0.0 { [[a, b, c], [a, c, d]] } else { [[a, c, b], [a, d, c]] }
        };
        Tris([side(20.0), side(-20.0)].concat())
    }

    #[test]
    fn a_notch_between_steep_faces_holds() {
        // Neither side holds it, but there is nowhere to slide to: it stands, and walks along the crease.
        let mover = Mover::new(0.4, 1.8);
        let drop = |world: &Tris| {
            let mut body = Body { position: Vec3::new(0.3, 3.0, 0.0), ..Default::default() };
            let mut v = Vec3::ZERO;
            for _ in 0..180 {
                if body.sliding {
                    mover.slide(&mut body, &mut v, Vec3::ZERO, 1.0 / 60.0, world);
                } else {
                    v = Vec3::ZERO;
                    mover.advance(&mut body, Vec3::ZERO, 1.0 / 60.0, world);
                }
            }
            body
        };
        let level = notch(60.0, 0.0);
        let mut body = drop(&level);
        assert!(body.grounded && !body.sliding, "{body:?}");
        let from = body.position;
        for _ in 0..60 {
            mover.advance(&mut body, Vec3::Z * 0.1, 1.0 / 60.0, &level);
        }
        assert!(body.grounded && body.position.z - from.z > 4.0, "{body:?}");
        // Down a crease steeper than either rule allows it goes on sliding.
        assert!(!drop(&notch(60.0, 58.0)).grounded);
    }

    #[test]
    fn a_slide_needs_flatter_ground_to_stop_than_a_walk_needs_to_hold() {
        // A 60 degree face down to x = 0, then ground of `degrees` on from there.
        let world = |degrees: f32| {
            let (steep, k) = (60f32.to_radians().tan(), degrees.to_radians().tan());
            let (a, b) = (Vec3::new(-20.0, 20.0 * steep, -50.0), Vec3::new(0.0, 0.0, -50.0));
            let (c, d) = (Vec3::new(0.0, 0.0, 50.0), Vec3::new(-20.0, 20.0 * steep, 50.0));
            let (e, f) = (Vec3::new(200.0, -200.0 * k, -50.0), Vec3::new(200.0, -200.0 * k, 50.0));
            Tris(vec![[a, c, b], [a, d, c], [b, f, e], [b, c, f]])
        };
        let mover = Mover::new(0.4, 1.8);
        // 47 degrees holds a walker set down on it (under 50)...
        let mut set_down = Body { position: Vec3::new(5.0, -5.0 * 47f32.to_radians().tan() + 0.2, 0.0), ..Default::default() };
        slide_for(&mover, &world(47.0), &mut set_down, 0);
        assert!(set_down.grounded);
        // ...but not one that comes sliding down the face above it (over 45, and a little more for the drag that holds a
        // fast one back), which 40 degrees stops.
        let above = Body { position: Vec3::new(-2.0, 2.0 * 60f32.to_radians().tan() + 0.3, 0.0), ..Default::default() };
        let mut still = above;
        slide_for(&mover, &world(48.5), &mut still, 120);
        assert!(still.position.x > 1.0 && still.sliding && !still.grounded, "{still:?}");
        let mut stopped = above;
        slide_for(&mover, &world(40.0), &mut stopped, 120);
        assert!(stopped.position.x > 0.0 && stopped.grounded && !stopped.sliding, "{stopped:?}");
    }

    #[test]
    fn a_walk_that_turns_into_a_slide_keeps_the_ground_it_came_off() {
        // 45 degrees up along +x to x = 0, then 60 degrees: the walk's grip goes at the bend, and the slide that follows
        // needs the ground the walk had for the speed it brings along (the world session lays its velocity on it).
        let (k, steep) = (1.0f32, 60f32.to_radians().tan());
        let (a, b) = (Vec3::new(-20.0, -20.0 * k, -50.0), Vec3::new(0.0, 0.0, -50.0));
        let (c, d) = (Vec3::new(0.0, 0.0, 50.0), Vec3::new(-20.0, -20.0 * k, 50.0));
        let (e, f) = (Vec3::new(20.0, 20.0 * steep, -50.0), Vec3::new(20.0, 20.0 * steep, 50.0));
        let world = Tris(vec![[a, c, b], [a, d, c], [b, f, e], [b, c, f]]);
        let mover = Mover::new(0.8, 2.6);
        let mut body = Body { position: Vec3::new(-3.0, -3.0 + 0.3, 0.0), ..Default::default() };
        for _ in 0..60 {
            mover.advance(&mut body, Vec3::ZERO, 1.0 / 60.0, &world);
        }
        assert!(body.grounded, "{body:?}");
        let had = body.ground;
        for _ in 0..120 {
            if body.sliding {
                break;
            }
            mover.advance(&mut body, Vec3::new(4.0 / 60.0, 0.0, 0.0), 1.0 / 60.0, &world);
        }
        assert!(body.sliding && !body.grounded, "{body:?}");
        assert!(body.slope.y < 0.6 && (body.ground - had).length() < 0.05, "{body:?}");
    }

    #[test]
    fn a_walk_up_a_slope_covers_its_way_at_any_frame_rate() {
        // 40° up along +x: the horizontal move made is the one asked for, at 30 or 144 frames a second...
        let k = 40f32.to_radians().tan();
        let (a, b) = (Vec3::new(-50.0, -50.0 * k, -50.0), Vec3::new(50.0, 50.0 * k, -50.0));
        let (c, d) = (Vec3::new(50.0, 50.0 * k, 50.0), Vec3::new(-50.0, -50.0 * k, 50.0));
        let world = Tris(vec![[a, c, b], [a, d, c]]);
        let mover = Mover::new(0.4, 1.8);
        for fps in [30.0f32, 144.0] {
            let mut body = Body { position: Vec3::new(0.0, 0.3, 0.0), ..Default::default() };
            for _ in 0..(fps as usize) {
                mover.advance(&mut body, Vec3::ZERO, 1.0 / fps, &world);
            }
            assert!(body.grounded, "{body:?}");
            let from = body.position.x;
            for _ in 0..(fps as usize) {
                mover.advance(&mut body, Vec3::new(6.0 / fps, 0.0, 0.0), 1.0 / fps, &world);
            }
            // ...and what a climb's step adds to it ([`CLIMB_LEAD`]), the same at either rate.
            let ahead = CLIMB_LEAD * mover.gravity * 40f32.to_radians().cos() * 40f32.to_radians().sin();
            let went = body.position.x - from;
            assert!((went - 6.0 - ahead).abs() < 0.3, "{fps} fps: went {went} of {}", 6.0 + ahead);
        }
    }

    #[test]
    fn a_hair_of_a_move_up_a_slope_is_not_carried_further() {
        // Rising toward +x at 30 degrees: a move of a tenth of a millimetre a frame must not become a creep.
        let k = 30f32.to_radians().tan();
        let (a, b) = (Vec3::new(-50.0, -50.0 * k, -50.0), Vec3::new(50.0, 50.0 * k, -50.0));
        let (c, d) = (Vec3::new(50.0, 50.0 * k, 50.0), Vec3::new(-50.0, -50.0 * k, 50.0));
        let world = Tris(vec![[a, c, b], [a, d, c]]);
        let mover = Mover::new(0.4, 1.8);
        let mut body = Body { position: Vec3::new(0.0, 0.3, 0.0), ..Default::default() };
        for _ in 0..60 {
            mover.advance(&mut body, Vec3::ZERO, 1.0 / 60.0, &world);
        }
        assert!(body.grounded, "{body:?}");
        let from = body.position.x;
        for _ in 0..120 {
            mover.advance(&mut body, Vec3::new(1e-4, 0.0, 0.0), 1.0 / 60.0, &world);
        }
        let went = body.position.x - from;
        assert!(went < 0.05, "crept {went} m in two seconds");
    }

    #[test]
    fn a_swimmer_goes_any_way_and_slides_along_the_bottom() {
        let mover = Mover::new(0.4, 1.8);
        let world = Tris(floor(0.0, 20.0));
        let (mut body, mut v) = (standing(Vec3::new(0.0, 2.0, 0.0)), Vec3::new(3.0, 3.0, 0.0));
        let step = v * 0.1;
        assert!(!mover.swim(&mut body, &mut v, step, &world));
        assert!((body.position - Vec3::new(0.3, 2.3, 0.0)).length() < 1e-4);
        // Down onto the bottom and on along it.
        v = Vec3::new(3.0, -3.0, 0.0);
        let mut touched = false;
        for _ in 0..20 {
            let step = Vec3::new(3.0, -3.0, 0.0) * 0.1;
            touched |= mover.swim(&mut body, &mut v, step, &world);
        }
        assert!(touched && body.position.y.abs() < 0.02 && body.position.x > 5.0, "{:?}", body.position);
        assert!((v - Vec3::X * 3.0).length() < 0.05, "{v:?}");
    }

    #[test]
    fn follows_a_walkable_slope_down() {
        // 20° down along +x.
        let k = 20f32.to_radians().tan();
        let (a, b, c, d) = (Vec3::new(-50.0, 50.0 * k, -50.0), Vec3::new(50.0, -50.0 * k, -50.0), Vec3::new(50.0, -50.0 * k, 50.0), Vec3::new(-50.0, 50.0 * k, 50.0));
        let world = Tris(vec![[a, c, b], [a, d, c]]);
        let mover = Mover::new(0.4, 1.8);
        let mut body = standing(Vec3::ZERO);
        mover.advance(&mut body, Vec3::ZERO, 1.0 / 30.0, &world);
        for _ in 0..30 {
            mover.advance(&mut body, Vec3::new(0.2, 0.0, 0.0), 1.0 / 30.0, &world);
            assert!(body.grounded);
        }
        // The ellipsoid's lowest point touches the slope a little uphill of
        // the feet, so the feet stand slightly above the surface.
        let ground = -body.position.x * k;
        assert!(body.position.y >= ground - 0.01 && body.position.y < ground + 0.2, "{} vs {ground}", body.position.y);
    }

    #[test]
    fn sweeps_hit_faces_edges_and_corners() {
        let tri = [Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0)];
        // Face: from 3 above straight down by 4 → touches at 2/4.
        let (t, q) = sweep_sphere_triangle(Vec3::new(0.0, 3.0, 0.0), Vec3::new(0.0, -4.0, 0.0), &tri).unwrap();
        assert!((t - 0.5).abs() < 1e-5 && q.y.abs() < 1e-5);
        // Missing to the side.
        assert!(sweep_sphere_triangle(Vec3::new(5.0, 3.0, 0.0), Vec3::new(0.0, -4.0, 0.0), &tri).is_none());
        // Corner (0, 0, 1) approached along +z at its height.
        let (t, q) = sweep_sphere_triangle(Vec3::new(0.0, 0.0, 3.0), Vec3::new(0.0, 0.0, -4.0), &tri).unwrap();
        assert!((t - 0.25).abs() < 1e-4, "{t}");
        assert!((q - Vec3::new(0.0, 0.0, 1.0)).length() < 1e-4);
    }

    #[test]
    fn a_walkable_grid_is_made_for_this_mover() {
        // `openstar-nav` depends on nothing, so its agent's numbers are written down there again.
        use openstar_nav::grid;
        let mover = Mover::new(crate::play::PLAYER_HALF_WIDTH, crate::play::PLAYER_HEIGHT);
        assert_eq!(grid::AGENT_H, crate::play::PLAYER_HEIGHT);
        assert!((grid::STEP - mover.step).abs() < 1e-6);
        assert!((grid::MAX_SLOPE_DEG.to_radians().tan() - STATIC_FRICTION).abs() < 1e-3);
        assert!(openstar_nav::path::AGENT_R >= mover.radius.x);
    }

    #[test]
    fn the_solids_of_a_grid_are_what_the_mover_meets() {
        let prop = |id: u32, path: &str, flags: u32, at: [f32; 3]| Prop {
            unique_id: id,
            guid: 0,
            parent: 0,
            model_type: area::ModelType::M3,
            path: path.into(),
            scale: 2.0,
            rotation: [0.0, 0.0, 0.0, 1.0],
            position: at,
            flags,
            sunlight: 1.0,
            colour: [1.0; 4],
            dressing: None,
            details: Vec::new(),
        };
        let area = Area {
            props: vec![prop(1, "a.m3", 0, [10.0, 0.0, 0.0]), prop(2, "a.m3", PASSABLE, [20.0, 0.0, 0.0]), prop(3, "b.m3", PASSABLE, [0.0; 3])],
            ..Default::default()
        };
        let mut world = CollisionWorld::default();
        world.add_tile((64, 64), &area);
        assert_eq!(world.missing_meshes(), HashSet::from(["a.m3"]), "what is passed through is not waited for");
        let mesh = CollisionMesh {
            trees: Vec::new(),
            vertices: vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 1.0]],
            indices: vec![0, 1, 2, 1, 3, 2],
            nodes: Vec::new(),
        };
        world.add_model("a.m3", Some(&Model { collision: vec![mesh], ..Default::default() }), None);
        let solids = world.solids();
        assert_eq!((solids.len(), solids[0].places.len(), solids[0].tris.len()), (1, 1, 2));
        assert_eq!(solids[0].tris[1], [1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 1.0]);
        assert_eq!(solids[0].places[0].apply([1.0, 0.0, 0.0]), [12.0, 0.0, 0.0]);
    }

    #[test]
    fn a_building_two_tiles_place_stays_while_either_does() {
        use crate::structure::{Building, Part};
        let building = Prop {
            unique_id: 7,
            guid: 0,
            parent: 0,
            model_type: area::ModelType::I3,
            path: "house.i3".into(),
            scale: 1.0,
            rotation: [0.0, 0.0, 0.0, 1.0],
            position: [0.0; 3],
            flags: 0,
            sunlight: 1.0,
            colour: [1.0; 4],
            dressing: None,
            details: Vec::new(),
        };
        let key = BuildingRef::of(&building).expect("a building").key();
        let area = Area { props: vec![building], ..Default::default() };
        let part = Part {
            model: "wall.m3".into(),
            place: Mat4::IDENTITY,
            tint: Vec3::ONE,
            sector: false,
            flags: 0,
            casts: true,
            room: None,
            id: 0,
        };
        let mut world = CollisionWorld::default();
        world.add_tile((1, 1), &area);
        world.add_building(&key, Arc::new(Building { parts: vec![part.clone(), part], ..Default::default() }));
        // The second tile finds the parts made, and lists them too.
        world.add_tile((1, 2), &area);
        let parts = |world: &CollisionWorld| world.props.keys().filter(|id| is_part(**id)).count();
        assert_eq!(parts(&world), 2);
        world.remove_tile((1, 1));
        assert_eq!(parts(&world), 2, "the other tile still places it");
        world.remove_tile((1, 2));
        assert_eq!(parts(&world), 0);
    }

    #[test]
    fn terrain_triangles_follow_the_cell_fan() {
        // One flat cell at height 3 in tile (64, 64), the world origin.
        let mut raw = vec![((3.0f32 + 2048.0) * 8.0) as u16; 19 * 19];
        // Make quad (0, 0) a hole.
        raw[20] |= 0x8000;
        let cell = area::TerrainCell {
            x: 0,
            z: 0,
            flags: 1,
            heights: Some(raw.into_boxed_slice()),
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
            props: Vec::new(),
            water: Vec::new(),
            sea: None,
        };
        let areas = HashMap::from([((64u8, 64u8), Arc::new(Area { cells: vec![cell], ..Area::default() }))]);
        let mut out = Vec::new();
        terrain_triangles(&areas, Vec3::new(0.5, 0.0, 0.5), Vec3::new(3.5, 5.0, 1.5), &mut out);
        // Quads (0, 0) (a hole) and (1, 0): four triangles from the second.
        assert_eq!(out.len(), 4);
        assert!(out.iter().flatten().all(|v| (v.y - 3.0).abs() < 1e-4 && v.x >= 2.0 && v.x <= 4.0));
    }
}
