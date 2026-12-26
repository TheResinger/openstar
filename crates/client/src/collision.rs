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
//! What is ours (**PROVISIONAL**, not traced): the unit's box ([`Mover::new`]),
//! the terminal speed (gravity is the controller's, [`GRAVITY`]), the walkable slope, how the step's result
//! is accepted beyond the traced threshold, the skin distance, and the push out of triangles the shape
//! starts inside. Other units are not collided with.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use glam::{Mat4, Vec3};
use openstar_vfs::area::{self, Area, Prop};
use openstar_vfs::m3::{CollisionMesh, Model};

use crate::backdrop;
use crate::structure::{Building, BuildingRef, Solid};
use crate::world::{self, TileId};

/// A world-space triangle.
pub type Triangle = [Vec3; 3];

/// Anything that can list the triangles in an axis-aligned box.
pub trait TriangleSource {
    /// Append every triangle that may touch `[min, max]` (extra ones are
    /// fine: the mover tests them).
    fn triangles_in_box(&self, min: Vec3, max: Vec3, out: &mut Vec<Triangle>);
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

/// What a placed thing collides by, with its bounds: a model's collision mesh (its first record) or a structure's
/// sector.
struct PropMesh {
    /// What a mover collides with.
    mesh: Option<Shape>,
    /// What the camera is kept out of and what is stepped on: a model's drawn triangles ([`Drawn`]); a sector has all in
    /// one.
    drawn: Option<Arc<Drawn>>,
    min: Vec3,
    max: Vec3,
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

fn part_id(record: u32, part: usize) -> u64 {
    prop_id(record) | (part as u64 + 1).min(0xFF_FFFF)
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
    /// Whether a mover collides with it, and whether the camera is kept out of it.
    solid: bool,
    seen: bool,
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
    props: HashMap<u64, PlacedProp>,
    grid: HashMap<(i32, i32), Vec<u64>>,
    /// The buildings the loaded tiles place, by their record's id, and what each kind is made of once it is read.
    buildings: HashMap<u32, PlacedBuilding>,
    parts: HashMap<String, Arc<Building>>,
    /// The tiles found settled ([`CollisionWorld::tile_settled`]).
    settled: HashSet<TileId>,
    /// The records seen that a unit can name, by [`Prop::guid`].
    records: HashMap<u32, u32>,
    /// The props that are doors to units, and whether a mover collides with each ([`CollisionWorld::set_doors`]).
    doors: HashMap<u64, bool>,
}

impl CollisionWorld {
    /// Take a tile's prop placements.
    pub fn add_tile(&mut self, tile: TileId, area: &Area) {
        self.settled.remove(&tile);
        self.records.extend(area.props.iter().filter(|p| p.guid != 0).map(|p| (p.guid, p.unique_id)));
        for prop in area.props.iter().filter(|p| world::is_drawn_prop(p)) {
            let placed = self.props.entry(prop_id(prop.unique_id)).or_insert_with(|| placement(prop));
            placed.tiles.insert(tile);
            if placed.buckets.is_empty() {
                if let Some(Some(mesh)) = self.meshes.get(&placed.path) {
                    index(&mut self.grid, prop_id(prop.unique_id), placed, mesh);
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
            // Its parts are listed by the same tiles.
            let first = part_id(prop.unique_id, 0);
            for (_, part) in self.props.iter_mut().filter(|(id, _)| (first..first + 0xFF_FFFF).contains(*id)) {
                part.tiles.insert(tile);
            }
            self.build(prop.unique_id);
        }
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

    /// Say which props are doors to units and whether each is shut: that, not its placement, then says whether a mover
    /// collides with it (`FUN_14037a1d0`). **PROVISIONAL**: one no unit stands for any more goes by its placement again,
    /// where the client makes it solid whatever that says (`FUN_1403790a0`).
    pub fn set_doors(&mut self, doors: impl Iterator<Item = (u64, bool)>) {
        self.doors = doors.filter_map(|(guid, shut)| Some((self.placed_id(guid)?, shut))).collect();
    }

    /// Whether a mover collides with the placed thing `id`.
    fn is_solid(&self, id: u64, placed: &PlacedProp) -> bool {
        self.doors.get(&id).copied().unwrap_or(placed.solid)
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
                flags,
                tiles: placed.tiles.clone(),
                buckets: Vec::new(),
            };
            if let Some(Some(mesh)) = self.meshes.get(&prop.path) {
                index(&mut self.grid, id, &mut prop, mesh);
            }
            self.props.insert(id, prop);
        }
    }

    /// Drop a tile: the props no loaded tile lists any more go.
    pub fn remove_tile(&mut self, tile: TileId) {
        self.settled.remove(&tile);
        let grid = &mut self.grid;
        self.props.retain(|id, p| {
            p.tiles.remove(&tile);
            if !p.tiles.is_empty() {
                return true;
            }
            for b in &p.buckets {
                if let Some(ids) = grid.get_mut(b) {
                    ids.retain(|i| i != id);
                }
            }
            false
        });
        grid.retain(|_, ids| !ids.is_empty());
        self.buildings.retain(|_, b| {
            b.tiles.remove(&tile);
            !b.tiles.is_empty()
        });
    }

    /// Take a streamed model's collision mesh (`None`: missing model) and its drawn triangles.
    pub fn add_model(&mut self, path: &str, model: Option<&Model>, drawn: Option<Arc<Drawn>>) {
        let solid = model.and_then(|m| {
            let mesh = m.collision.first().filter(|c| !c.is_empty())?.clone();
            let (mut min, mut max) = (Vec3::from_array(m.collision_min), Vec3::from_array(m.collision_max));
            if min.cmpge(max).any() {
                // Bounds missing: take them from the vertices.
                min = Vec3::splat(f32::MAX);
                max = Vec3::splat(f32::MIN);
                for v in &mesh.vertices {
                    min = min.min(Vec3::from_array(*v));
                    max = max.max(Vec3::from_array(*v));
                }
            }
            Some((Shape::Model(mesh), min, max))
        });
        let bounds = [solid.as_ref().map(|s| (s.1, s.2)), drawn.as_ref().map(|d| (d.min, d.max))];
        let mesh = bounds.into_iter().flatten().reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).map(|(min, max)| {
            Arc::new(PropMesh { mesh: solid.map(|s| s.0), drawn, min, max })
        });
        self.add_mesh(path, mesh);
    }

    /// Take what of a structure's sector is solid, under the key its model is delivered by (`None`: nothing).
    pub fn add_sector(&mut self, key: &str, solid: Option<Arc<Solid>>) {
        let mesh = solid.map(|s| Arc::new(PropMesh { min: s.min, max: s.max, mesh: Some(Shape::Sector(s)), drawn: None }));
        self.add_mesh(key, mesh);
    }

    fn add_mesh(&mut self, path: &str, mesh: Option<Arc<PropMesh>>) {
        if let Some(mesh) = &mesh {
            for (id, placed) in self.props.iter_mut().filter(|(_, p)| p.path == path && p.buckets.is_empty()) {
                index(&mut self.grid, *id, placed, mesh);
            }
        }
        self.meshes.insert(path.to_string(), mesh);
    }

    /// Whether everything solid the tile lists has been read, so that a figure on it meets what is there. The client
    /// reads what a query of its scene reaches on the spot (the ray `FUN_14036bea0` waits for each object it meets).
    pub fn tile_settled(&mut self, tile: TileId) -> bool {
        if self.settled.contains(&tile) {
            return true;
        }
        let settled = self.buildings.values().all(|b| b.built || !b.tiles.contains(&tile))
            && self.props.values().all(|p| !p.solid || !p.tiles.contains(&tile) || self.meshes.contains_key(&p.path));
        if settled {
            self.settled.insert(tile);
        }
        settled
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
        let mut placed: std::collections::BTreeMap<&str, Vec<(u64, &Mat4)>> = Default::default();
        for (id, p) in self.props.iter().filter(|(id, p)| self.is_solid(**id, p)) {
            placed.entry(&p.path).or_default().push((*id, &p.world));
        }
        let mut solids = Vec::new();
        for (path, mut places) in placed {
            let Some(shape) = self.meshes.get(path).and_then(|m| m.as_ref()?.mesh.as_ref()) else { continue };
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
        let mut seen = HashSet::new();
        for bucket in buckets(min, max) {
            for id in self.grid.get(&bucket).into_iter().flatten() {
                if !seen.insert(*id) {
                    continue;
                }
                let Some(placed) = self.props.get(id).filter(|p| if view { p.seen } else { self.is_solid(*id, p) }) else { continue };
                let Some(Some(mesh)) = self.meshes.get(&placed.path) else { continue };
                // The query box in model space.
                let (lmin, lmax) = transform_box(&placed.inverse, min, max);
                if lmax.cmplt(mesh.min).any() || lmin.cmpgt(mesh.max).any() {
                    continue;
                }
                let mut take = |tri: [Vec3; 3]| {
                    let tri = tri.map(|v| placed.world.transform_point3(v));
                    if overlaps(&tri, min, max) {
                        out.push(tri);
                    }
                };
                match (&mesh.mesh, &mesh.drawn) {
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
        path: prop.path.clone(),
        world,
        inverse: world.inverse(),
        solid: prop.flags & PASSABLE == 0,
        seen: prop.flags & UNSEEN == 0,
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
}

/// The loaded world as the camera is kept out of it. Its query (`0x4011`, `FUN_1405d0300`) takes the terrain and, in
/// place of what a mover collides with, the props' drawn triangles: those of a model's submeshes marked for it, and a
/// structure's with their own bit, of the props whose placement lets them be asked (`FUN_140379200`). Units are not
/// taken here.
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
/// also uses (`play::jump_launch`), at gravity multipliers of 1. The fastest fall is **PROVISIONAL**: not traced.
pub const GRAVITY: f32 = 32.0;
const TERMINAL_SPEED: f32 = 60.0;
/// The steepest ground the shape stands on (cosine of 50°): the controller's static friction is `tan 50°`
/// (`+0x110`, `FUN_1403a25c0`), and ground whose pull along it is more than that times the push into it does not
/// hold (`FUN_1407ba940`), which is ground steeper than 50°.
const WALKABLE_COS: f32 = 0.6428;
/// The steepest ground a shape that is already sliding comes to rest on (cosine of 45°): while sliding the
/// controller uses its kinetic friction, `tan 45°` (`+0x114`), so it slides on until the ground is flatter than that.
const SLIDING_COS: f32 = std::f32::consts::FRAC_1_SQRT_2;
/// The static friction (`tan 50°`, `+0x110`): what holds on ground the shape stands on.
const STATIC_FRICTION: f32 = 1.191_753_6;
/// The kinetic friction itself (`tan 45°`): what holds a slide back.
const KINETIC_FRICTION: f32 = 1.0;
/// The steepest face a walk runs up as a slide rather than stops at as a wall (cosine of about 75°).
/// **PROVISIONAL**: the controller has no such limit; it keeps a walk into a near-upright face from flickering
/// between the two states here.
const RUN_UP_COS: f32 = 0.25;
/// The least speed up such a face (m/s, its rise) for the walk to go on up it. **PROVISIONAL**, as above.
const RUN_UP_SPEED: f32 = 1.0;

/// Whether ground with the normal's height `ny` holds the shape (`FUN_1407ba940`'s sliding test).
fn holds(ny: f32, sliding: bool) -> bool {
    ny >= if sliding { SLIDING_COS } else { WALKABLE_COS }
}

/// The controller's drag (`play::AIR_DRAG`) and the rate it closes on the wanted velocity (`DAT_140c54a08`).
const SLIDE_DRAG: f32 = 0.25;
const SLIDE_RATE: f32 = 10.0;

/// A floor under the step's threshold, so that a fully blocked slide does
/// not take a near-vertical climb. **PROVISIONAL**: the client bounds the
/// result with the mover's +0x110 / +0x114, whose values are not read.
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
    /// ([`SLIDING_COS`]). Cleared in the air and on landing.
    pub sliding: bool,
    /// The normal of the steep ground it slides on, zero with none.
    pub slope: Vec3,
    /// The normal of the ground it stands on, zero when not known (taken as level).
    pub ground: Vec3,
    /// While grounded, how much faster it rises than the ground under it does (units/s): what is left of the rise it
    /// had before a crest. The controller keeps one velocity and only takes from it what points into the ground
    /// (`FUN_1407b89b0`), so it carries over an edge and up off a ramp.
    pub lift: f32,
}

impl Mover {
    /// The mover for a unit whose box is `half_width` × `height` (both
    /// **PROVISIONAL** for the player: which box the client passes is not
    /// traced). The ellipsoid and step follow `FUN_1407b6330` /
    /// `FUN_1407ba0d0`.
    pub fn new(half_width: f32, height: f32) -> Mover {
        let ry = height * 0.5;
        Mover { radius: Vec3::new(half_width, ry, half_width), step: ry * 2.0 / 3.0, gravity: GRAVITY, pull: GRAVITY }
    }

    /// Move `body` by `wanted` (horizontal, this frame) and let it fall for
    /// `dt` seconds. The caller holds it while the ground under it is not
    /// loaded, or it falls through.
    pub fn advance(&self, body: &mut Body, wanted: Vec3, dt: f32, world: &impl TriangleSource) {
        let across = Vec3::new(wanted.x, 0.0, wanted.z);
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
        let wanted = if body.grounded { across + Vec3::Y * along(body.ground) } else { across };
        let fall = (body.fall_speed - self.gravity * dt).max(-TERMINAL_SPEED);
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
        let space = Space::new(self.radius, &tris);
        let start = space.to(centre);
        let start = space.push_out(start);

        // Across, sliding; when that is held up, try a step instead and keep
        // it if it gains as much (`FUN_1407ba940` passes the slide's share
        // of the wanted move as the step's threshold).
        let wanted_e = space.to_dir(wanted);
        let (mut at, blocked) = space.slide(start, wanted_e, true);
        let wanted_len = horizontal(wanted_e).length();
        if body.grounded && wanted_len > 1e-6 {
            let slid = horizontal(at - start).length() / wanted_len;
            if slid < 0.99 {
                if let Some(stepped) = self.try_step(&space, start, wanted_e, slid) {
                    at = stepped;
                } else if let Some(n) = blocked.filter(|n| self.runs_up(body, across, dt, *n)) {
                    // Ran into ground too steep to hold it: the controller does not stop it there, the ground
                    // under it is now that face and it slides (`FUN_1407ba940`), up it for as long as its speed
                    // lasts against the pull and with the kinetic friction on its side ([`Mover::slide`]).
                    (body.grounded, body.sliding, body.slope) = (false, true, n);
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
                    body.grounded = holds(n.y, false);
                    body.ground = if body.grounded { n } else { Vec3::ZERO };
                    // Walked onto ground too steep to hold it: it slides from here.
                    (body.sliding, body.slope) = (!body.grounded, if body.grounded { Vec3::ZERO } else { n });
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
            body.fall_speed = fall;
            let contact = hit.map(|n| space.support(landed, space.to_dir(Vec3::NEG_Y)).unwrap_or(n));
            let contact = contact.map(|n| if n.y > 0.0 { space.footing(landed, n, body.sliding) } else { n });
            if contact.is_none() {
                // In the air nothing is sliding (`+0xb4` is cleared off the ground).
                (body.sliding, body.slope) = (false, Vec3::ZERO);
            }
            if let Some(n) = contact {
                if holds(n.y, body.sliding) {
                    body.grounded = true;
                    body.ground = n;
                    body.fall_speed = 0.0;
                    (body.sliding, body.slope) = (false, Vec3::ZERO);
                } else if n.y > 0.0 {
                    // Ground, but too steep: from here it slides ([`Mover::slide`]).
                    (body.sliding, body.slope, body.ground) = (true, n, Vec3::ZERO);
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
        if dt <= 0.0 || n.y < RUN_UP_COS || n.y >= WALKABLE_COS || wanted.dot(n) >= 0.0 {
            return false;
        }
        let g = if body.ground.y > 1e-3 { body.ground } else { Vec3::Y };
        let had = Vec3::new(wanted.x, -(g.x * wanted.x + g.z * wanted.z) / g.y, wanted.z) / dt;
        (had - n * had.dot(n)).y >= RUN_UP_SPEED
    }

    /// One step of a slide down ground too steep to hold the shape (`body.sliding`), with `velocity` the slide's
    /// own, along the ground, and `target` the velocity the keys ask for.
    ///
    /// The controller's ground rule (`FUN_1407ba940`) with its kinetic friction: with `A` gravity and the drag,
    /// `P` the part of a vector along the ground and `N` the push into it, the velocity gains
    /// `P(A) + clamp(P(D) - P(A), tan 45° |N|)` where `D = (target - velocity) * 10`. So the slope pulls it down,
    /// the friction holds back `g cos` of that, and the keys only turn where the friction points.
    ///
    /// It ends on ground flat enough to stop a slide ([`SLIDING_COS`]; `body.grounded`), or in the air when the
    /// ground falls away, the caller then taking `velocity` on as its walk or its fall. **PROVISIONAL**: one step a
    /// frame where the client takes up to 64, and the shape is kept on the ground by a short sweep into it.
    pub fn slide(&self, body: &mut Body, velocity: &mut Vec3, target: Vec3, dt: f32, world: &impl TriangleSource) {
        let n = body.slope.normalize_or_zero();
        let along = |v: Vec3| v - n * v.dot(n);
        let pull = Vec3::NEG_Y * self.gravity - *velocity * SLIDE_DRAG;
        // The move is laid along the face at its full speed, as it is on ground that holds (`FUN_1407b8e80`): taken
        // level, a run up the face would ask to be slowed by its whole climb.
        let level = Vec3::new(target.x, 0.0, target.z);
        let laid = if n.y > 1e-3 {
            Vec3::new(level.x, -(n.x * level.x + n.z * level.z) / n.y, level.z).normalize_or_zero() * level.length()
        } else {
            along(level)
        };
        let (pull_along, wanted) = (along(pull), along((laid - *velocity) * SLIDE_RATE));
        // **PROVISIONAL**: a run up the face keeps the friction of ground that holds. By the code a sliding unit has
        // the kinetic one (`+0x114`), but the real client's unit, with its sliding state bit (0x10) on, lost 1.2 and
        // 2.0 m/s over the 3 m of a 54° face it ran up at 7.5 and 8.6 m/s (world 426, 4124 -720 -5409), where the
        // kinetic friction would have taken 5 m/s and stopped the slower run short of the top.
        let driven = velocity.y > 0.0 && laid.y > 0.0;
        let grip = if driven { STATIC_FRICTION } else { KINETIC_FRICTION } * (pull - pull_along).length();
        *velocity = along(*velocity) + (pull_along + (wanted - pull_along).clamp_length_max(grip)) * dt;

        let step = *velocity * dt;
        let probe = self.step * 0.5;
        let reach = self.radius + Vec3::splat(step.length() + probe + 0.5);
        let centre = body.position + Vec3::Y * self.radius.y;
        let mut tris = Vec::new();
        world.triangles_in_box(centre - reach, centre + reach, &mut tris);
        let space = Space::new(self.radius, &tris);
        let start = space.push_out(space.to(centre));
        let (mut at, _) = space.slide(start, space.to_dir(step), false);
        // Stay on the face over its bumps: a short sweep into it finds the ground under the shape.
        let (landed, hit) = space.sweep_move(at, space.to_dir(-n * probe));
        match hit {
            Some(m) if m.y > 0.0 => {
                at = landed;
                let m = space.footing(at, m, true);
                *velocity -= m * velocity.dot(m);
                if holds(m.y, true) {
                    (body.grounded, body.sliding, body.slope) = (true, false, Vec3::ZERO);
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
    }

    /// One step of a swim: move by `step` any way, sliding along what is there, which takes from `velocity` what points
    /// into it (`FUN_1407bb5f0` in the water, with neither steps nor ground to stand on). Returns whether something was in
    /// the way.
    pub fn swim(&self, body: &mut Body, velocity: &mut Vec3, step: Vec3, world: &impl TriangleSource) -> bool {
        let reach = self.radius + Vec3::splat(step.length() + 0.5);
        let centre = body.position + Vec3::Y * self.radius.y;
        let mut tris = Vec::new();
        world.triangles_in_box(centre - reach, centre + reach, &mut tris);
        let space = Space::new(self.radius, &tris);
        let start = space.push_out(space.to(centre));
        let (at, hit) = space.slide(start, space.to_dir(step), false);
        body.position = space.from(at) - Vec3::Y * self.radius.y;
        if let Some(n) = hit {
            *velocity -= n * velocity.dot(n).min(0.0);
        }
        hit.is_some()
    }

    /// Rise a step, move across, come back down, each a straight sweep to
    /// the first hit, as `FUN_1407ba0d0` does. Taken when the drop lands on
    /// something and the horizontal share of the whole movement reaches
    /// `threshold` (the share sliding got).
    fn try_step(&self, space: &Space, start: Vec3, wanted_e: Vec3, threshold: f32) -> Option<Vec3> {
        let (up, _) = space.sweep_move(start, space.to_dir(Vec3::Y * self.step));
        let (across, _) = space.sweep_move(up, wanted_e);
        let rise = space.from(up).y - space.from(start).y;
        let (down, hit) = space.sweep_move(across, space.to_dir(Vec3::Y * -rise));
        // Only onto ground it can stand on, or it climbs cliffs in steps.
        // **PROVISIONAL**: the client's test of the landing is not traced.
        hit.filter(|n| n.y >= WALKABLE_COS)?;
        let moved = space.from(down) - space.from(start);
        let gained = horizontal(moved).length();
        (gained > 1e-5 && gained / moved.length() >= threshold.max(STEP_MIN_RATIO)).then_some(down)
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
    /// Whether a triangle is met from both sides, as the camera's sweep has it here, or only from the side it faces.
    both_sides: bool,
}

impl Space {
    fn new(radius: Vec3, tris: &[Triangle]) -> Space {
        let scale = radius.recip();
        Space { scale, radius, tris: tris.iter().map(|t| t.map(|v| v * scale)).collect(), both_sides: false }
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
        if holds(n.y, sliding) {
            return n;
        }
        self.cradle(p).filter(|c| holds(c.y, sliding)).unwrap_or(n)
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
    /// **PROVISIONAL**: how the client keeps a walk off steep faces (its
    /// +0x110 / +0x114 limits) is not traced.
    fn slide_plane(&self, n: Vec3, walls: bool) -> Vec3 {
        let world = self.normal_from(n);
        if !walls || world.y >= WALKABLE_COS {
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
    use openstar_vfs::m3::{Material, MaterialLayer, Submesh, Vertex};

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
        let solid = |w: &CollisionWorld| w.props.iter().filter(|(id, p)| w.is_solid(**id, p)).count();
        assert_eq!(solid(&world), 2);
        world.set_doors([(6 << 32 | 900, false), (800, true)].into_iter());
        assert_eq!(solid(&world), 2, "the gate opens, the crate shuts");
        world.set_doors(std::iter::once((6 << 32 | 900, false)));
        assert_eq!(solid(&world), 1);
        world.remove_tile((1, 1));
        assert!(world.find(800).is_none() && world.find(6 << 32 | 900).is_none());
    }

    #[test]
    fn a_tile_is_settled_once_its_solid_props_are_read() {
        let area = Area { props: vec![test_prop(1, "a.m3", 0), test_prop(2, "b.m3", PASSABLE)], ..Default::default() };
        let mut world = CollisionWorld::default();
        // Nothing solid is waited for on a tile that lists nothing.
        assert!(world.tile_settled((9, 9)));
        world.add_tile((1, 1), &area);
        assert!(!world.tile_settled((1, 1)));
        // A model that could not be read is not waited for either; one nothing collides with never is.
        world.add_model("a.m3", None, None);
        assert!(world.tile_settled((1, 1)));
        // The tile read again lists what is known.
        world.remove_tile((1, 1));
        world.add_tile((1, 1), &area);
        assert!(world.tile_settled((1, 1)));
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

    /// Walk `body` at `speed` along +x for `frames` at 60 a second as the world session does: the walk's velocity
    /// while it stands or falls, the slide's own while it slides. Returns the highest it got.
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
                    velocity = target;
                }
                mover.advance(body, velocity * dt, dt, world);
            }
            top = top.max(body.position.y);
        }
        top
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
        // ran up it at 7.5 m/s along the ground and came over the top at 6.3.
        let (ramp, face) = (1.2 / 43f32.to_radians().tan(), 2.4 / 54f32.to_radians().tan());
        let mut tris = floor(0.0, 50.0);
        let xs = [(1.0, 0.0), (1.0 + ramp, 1.2), (1.0 + ramp + face, 3.6), (60.0, 3.6)];
        for w in xs.windows(2) {
            let (a, b) = (Vec3::new(w[0].0, w[0].1, -50.0), Vec3::new(w[1].0, w[1].1, -50.0));
            let (c, d) = (Vec3::new(w[1].0, w[1].1, 50.0), Vec3::new(w[0].0, w[0].1, 50.0));
            tris.extend([[a, c, b], [a, d, c]]);
        }
        let world = Tris(tris);
        let mover = Mover::new(0.4, 1.8);
        let mut body = standing(Vec3::ZERO);
        // 5.5 m/s across the map is 7.5 m/s up the ramp.
        drive(&mover, &world, &mut body, 5.5, 180);
        assert!(body.grounded && body.position.y > 3.5, "{body:?}");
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
        // ...but not one that comes sliding down the face above it (over 45), which 40 degrees stops.
        let above = Body { position: Vec3::new(-2.0, 2.0 * 60f32.to_radians().tan() + 0.3, 0.0), ..Default::default() };
        let mut still = above;
        slide_for(&mover, &world(47.0), &mut still, 120);
        assert!(still.position.x > 1.0 && still.sliding && !still.grounded, "{still:?}");
        let mut stopped = above;
        slide_for(&mover, &world(40.0), &mut stopped, 120);
        assert!(stopped.position.x > 0.0 && stopped.grounded && !stopped.sliding, "{stopped:?}");
    }

    #[test]
    fn a_walk_up_a_slope_covers_its_way_at_any_frame_rate() {
        // 40° up along +x: the horizontal move asked for is the horizontal move made, at 30 or 144 frames a second.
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
            let went = body.position.x - from;
            assert!((went - 6.0).abs() < 0.3, "{fps} fps: went {went} of 6");
        }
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
        assert!((grid::MAX_SLOPE_DEG.to_radians().cos() - WALKABLE_COS).abs() < 1e-3);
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
            cells: Vec::new(),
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
        };
        let areas = HashMap::from([((64u8, 64u8), Arc::new(Area { props: Vec::new(), cells: vec![cell] }))]);
        let mut out = Vec::new();
        terrain_triangles(&areas, Vec3::new(0.5, 0.0, 0.5), Vec3::new(3.5, 5.0, 1.5), &mut out);
        // Quads (0, 0) (a hole) and (1, 0): four triangles from the second.
        assert_eq!(out.len(), 4);
        assert!(out.iter().flatten().all(|v| (v.y - 3.0).abs() < 1e-4 && v.x >= 2.0 && v.x <= 4.0));
    }
}
