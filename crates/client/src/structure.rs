//! The buildings a map places: structures (`.i3`), alone or as a `.dgn` furnishes them (`spec/rules/structure-i3.md`,
//! `spec/rules/structure-dgn.md`). This is the CPU side, run on the world's loading threads ([`crate::world::Streamer`]).
//!
//! A placement's record says what it shows ([`BuildingRef`]): the building, one of its dressings, and the structure's
//! looks. [`load`] turns that into a [`Building`], the models it is made of and where each stands in the building's
//! frame: the structure's sectors, the props it brings itself, and the dressing's. The props are ordinary `.m3` models. A
//! sector is made into a [`Model`] too ([`sector_model`]), so the scene draws it as one, with what `InteriorPS` does
//! otherwise (`scene::LayeredMaterials::Structure`).
//!
//! **PROVISIONAL**: every sector is drawn, and every prop, where the client goes from sector to sector through the
//! portals. What lights each sector ([`Room`]) is gathered here and used by [`crate::rooms`].

use std::collections::HashMap;
use std::sync::Arc;

use glam::{Mat4, Quat, Vec3};
use openstar_vfs::area::{self, ModelType};
use openstar_vfs::dgn::{name_hash, Dgn, Dressing};
use openstar_vfs::i3::{self, Range, Sector, Structure, TriangleFlags, TriangleTree};
use openstar_vfs::m3::{Material, Model, Submesh, Vertex};
use openstar_vfs::FileSystem;

use crate::backdrop;
use crate::collision::Face;

/// What [`BuildingRef::key`] starts with.
const BUILDING_KEY_PREFIX: &str = "building:";
/// The detail that names the look of a sector, or of all of them with key 0 (`structure-dgn.md` §4.2).
const DETAIL_LOOK: u32 = 2;
/// The detail that names the `ModelSequence.tbl` row a prop's model plays (`FUN_1403773f0`): a gate placed open has
/// 1120, `AP_State1_Idle`.
const DETAIL_SEQUENCE: u32 = 5;
/// The detail that names the sky of a sector, over the dressing's.
const DETAIL_SKY: u32 = 1;
/// The detail that names the zone of a sector, over the sector's own.
const DETAIL_ZONE: u32 = 0;
/// The sky of a sector for which nothing names one (`Sky\Interoir_Test01.sky`, `FUN_1402d1280`).
pub const DEFAULT_SKY: u32 = 35;
/// A submesh's flags (`m3::Submesh::flags`): not in the colour pass, not in the shadow map.
const NOT_COLOURED: u8 = 0x02;
const NOT_SHADOWING: u8 = 0x08;
/// A structure material's flags that are read: `0x2` forward, `0x4` both sides (`structure-i3.md` §2.2). The others mean
/// something else in an `.m3`'s material. **PROVISIONAL**: `0x1`, on 4 of 4,409 materials, is left out: it changes a
/// device state taken to be the depth test.
const MATERIAL_FLAGS: u32 = 0x2 | 0x4;
/// The combine whose ranges can show one layer alone.
const COMBINE_BY_HEIGHT: u32 = 6;

/// A building as a map's record places it, without where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildingRef {
    /// The `.dgn` or `.i3`, as stored.
    path: String,
    model_type: ModelType,
    dressing: Option<u32>,
    /// The hashes of the names of a sector (0: all) and of its look.
    looks: Vec<(u32, u32)>,
    /// The hashes of the names of sectors and their `WorldSky.tbl` ids.
    skies: Vec<(u32, u32)>,
    /// The same of a sector (0: all) and its `WorldZone.tbl` id.
    zones: Vec<(u32, u32)>,
}

impl BuildingRef {
    /// The building `prop` places; `None` for any other prop.
    pub fn of(prop: &area::Prop) -> Option<BuildingRef> {
        if prop.path.is_empty() || !matches!(prop.model_type, ModelType::I3 | ModelType::Dgn) {
            return None;
        }
        let details = |kind| prop.details.iter().filter(move |d| d.kind == kind).map(|d| (d.key, d.value)).collect();
        let (looks, skies, zones) = (details(DETAIL_LOOK), details(DETAIL_SKY), details(DETAIL_ZONE));
        let (path, model_type, dressing) = (prop.path.clone(), prop.model_type, prop.dressing);
        Some(BuildingRef { path, model_type, dressing, looks, skies, zones })
    }

    /// What every placement that shows the same goes by.
    pub fn key(&self) -> String {
        let path = crate::world::texture_key(&self.path);
        format!("{BUILDING_KEY_PREFIX}{path}|{:?}|{:x?}|{:x?}|{:?}", self.dressing, self.looks, self.skies, self.zones)
    }

    /// The `WorldZone.tbl` id the record gives the sector of a name's hash: its own detail's, else the one for all.
    fn zone(&self, hash: u32) -> u32 {
        let named = |key: u32| self.zones.iter().find(|z| z.0 == key && z.1 != 0).map(|z| z.1);
        named(hash).or_else(|| named(0)).unwrap_or(0)
    }

    /// The hash of the name of the look sector `name` is to show: its own detail's, else the one for all sectors.
    fn look(&self, name: &str) -> Option<u32> {
        let named = |key: u32| self.looks.iter().find(|l| l.0 == key).map(|l| l.1);
        named(name_hash(name)).or_else(|| named(0))
    }
}

/// One model of a building.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    /// The key its model is delivered under: a prop's `.m3` path as stored, or a [`SectorRef`]'s key.
    pub model: Arc<str>,
    /// Its place in the building's frame.
    pub place: Mat4,
    /// Multiplies its colours.
    pub tint: Vec3,
    /// Whether its own flags let it cast a shadow.
    pub casts: bool,
    /// It is a sector of the structure, not a prop.
    pub sector: bool,
    /// A prop's flags, for the keyed parts of its model ([`crate::world::show_prop_parts`]). **PROVISIONAL**: a
    /// structure's own props have none here; how the client sets theirs was not read.
    pub flags: u32,
    /// The sector it is or stands in, into [`Building::rooms`]; `None` for a prop whose place has to tell. **PROVISIONAL**
    /// for a prop in several, a door between two rooms: it is lit as in the first alone.
    pub room: Option<usize>,
    /// The dressing's id of the prop, by which a unit can stand for it; 0 for any other part.
    pub id: u32,
}

/// A sector of a building as a place with a light of its own.
#[derive(Debug, Clone, PartialEq)]
pub struct Room {
    /// The key its model is delivered under.
    pub model: Arc<str>,
    /// It is the outside, lit as the open air is.
    pub exterior: bool,
    /// The `WorldSky.tbl` id the placement or the dressing gives it, 0 for what its own file says.
    pub sky: u32,
    /// The `WorldZone.tbl` id the placement gives it, 0 for what its own file says.
    pub zone: u32,
}

/// An opening between two rooms, as the sphere around it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gap {
    pub rooms: [usize; 2],
    pub centre: Vec3,
    pub radius: f32,
}

/// The parts of a building, shared by its placements.
#[derive(Debug, Clone, Default)]
pub struct Building {
    pub parts: Vec<Part>,
    pub rooms: Vec<Room>,
    pub gaps: Vec<Gap>,
    /// The structure's own lights.
    pub lights: Vec<i3::Light>,
}

/// A sector to read, in one of the looks of its structure.
#[derive(Clone)]
pub struct SectorRef {
    pub key: Arc<str>,
    pub path: String,
    structure: Arc<Structure>,
    look: usize,
}

/// A transform as the client composes it, scale, rotation, position, the quaternion taken as it is (`FUN_1401aff00`): some
/// props' are not of unit length, which skews them.
fn transform(scale: Vec3, rotation: [f32; 4], position: [f32; 3]) -> Mat4 {
    Mat4::from_scale_rotation_translation(scale, Quat::from_array(rotation), Vec3::from_array(position))
}

/// Where a building's record puts it in the world.
pub fn place(prop: &area::Prop) -> Mat4 {
    transform(Vec3::splat(prop.scale), prop.rotation, prop.position)
}

/// Read what `building` is made of, and the sectors its parts name. `structure` reads an index, or hands out one read
/// before. What is missing is logged and left out, as the client does with an empty file in its place.
pub fn load(
    fs: &FileSystem,
    building: &BuildingRef,
    structure: impl FnOnce(&str) -> Option<Arc<Structure>>,
) -> (Building, Vec<SectorRef>) {
    let (structure_path, dressing) = if building.model_type == ModelType::Dgn {
        let Some(dgn) = read(fs, &building.path, Dgn::parse) else { return Default::default() };
        let dressing = dgn.dressing(building.dressing).and_then(|d| read(fs, &d.path, Dressing::parse));
        (dgn.structure, dressing)
    } else {
        (building.path.clone(), None)
    };
    let (mut parts, mut sectors) = (Vec::new(), Vec::new());
    let (mut rooms, mut gaps, mut lights) = (Vec::new(), Vec::new(), Vec::new());
    if let Some(structure) = structure(&structure_path) {
        let given = |hash: u32| {
            let dressed = || Some(dressing.as_ref()?.sector_skies.iter().find(|s| s.sector == hash)?.sky);
            building.skies.iter().find(|s| s.0 == hash).map(|s| s.1).filter(|&s| s != 0).or_else(dressed)
        };
        gaps.extend(structure.portals.iter().filter_map(gap));
        lights.clone_from(&structure.lights);
        for (i, sector) in structure.sectors.iter().enumerate() {
            let hash = name_hash(&sector.name);
            let (exterior, sky, zone) = (sector.exterior, given(hash).unwrap_or(0), building.zone(hash));
            let Some(path) = structure.sector_path(&structure_path, i) else {
                rooms.push(Room { model: "".into(), exterior, sky, zone });
                continue;
            };
            let wanted = building.look(&sector.name);
            let look = structure.looks.iter().position(|l| Some(name_hash(&l.name)) == wanted).unwrap_or(0);
            let key: Arc<str> = format!("{}#{look}", crate::world::texture_key(&path)).into();
            rooms.push(Room { model: key.clone(), exterior, sky, zone });
            let (place, tint) = (Mat4::IDENTITY, Vec3::ONE);
            parts.push(Part { model: key.clone(), place, tint, casts: true, sector: true, flags: 0, room: Some(i), id: 0 });
            sectors.push(SectorRef { key, path, structure: structure.clone(), look });
        }
        // The structure's own come before the dressing's, whichever that is (`FUN_1402cd310`).
        for prop in &structure.props {
            let p = &prop.placement;
            let place = transform(Vec3::from_array(p.scale), p.rotation, p.position);
            let model = prop.path.as_str().into();
            parts.push(Part { model, place, tint: Vec3::ONE, casts: true, sector: false, flags: 0, room: None, id: 0 });
        }
    }
    for prop in dressing.iter().flat_map(|d| &d.props) {
        let [r, g, b, _] = prop.colour;
        let sequence = prop.details.iter().find(|d| d.kind == DETAIL_SEQUENCE && d.key == 0).map(|d| d.value);
        parts.push(Part {
            model: crate::world::prop_key(&prop.path, sequence).into(),
            place: transform(Vec3::splat(prop.scale), prop.rotation, prop.position),
            tint: Vec3::new(r, g, b),
            casts: prop.casts_shadow(),
            sector: false,
            flags: prop.flags,
            room: prop.sectors.iter().map(|&s| s as usize).find(|&s| s < rooms.len()),
            id: prop.id & 0xFF_FFFF,
        });
    }
    parts.retain(|p| !p.model.is_empty());
    (Building { parts, rooms, gaps, lights }, sectors)
}

/// The opening `portal` is; each way through has one, so half of them are left out.
fn gap(portal: &i3::Portal) -> Option<Gap> {
    let p = &portal.placement;
    let place = transform(Vec3::from_array(p.scale), p.rotation, p.position);
    let points = || portal.points.iter().map(|&c| place.transform_point3(Vec3::from_array(c)));
    let (low, high) = points().fold((Vec3::MAX, Vec3::MIN), |(low, high), c| (low.min(c), high.max(c)));
    (portal.from < portal.to && !portal.points.is_empty()).then(|| Gap {
        rooms: [portal.from, portal.to],
        centre: (low + high) * 0.5,
        radius: (high - low).length() * 0.5,
    })
}

/// Read a structure's index.
pub fn read_structure(fs: &FileSystem, path: &str) -> Option<Structure> {
    read(fs, path, Structure::parse)
}

/// What of a sector a mover collides with, its triangles with [`TriangleFlags::SOLID`], the walls that are never drawn
/// among them, what the camera is kept out of ([`TriangleFlags::blocks_view`]), and the shell that says what is inside
/// ([`Solid::holds`]), found through the sector's own tree.
#[derive(Debug, Clone)]
pub struct Solid {
    positions: Vec<[f32; 3]>,
    /// Three to a triangle, for every triangle of the sector, as the tree counts them.
    indices: Vec<u32>,
    /// Bit 0: a mover collides with it; bit 1: the camera does; bit 2: it is of the shell; bit 3: it is drawn.
    kinds: Vec<u8>,
    /// Each vertex's share of its material's layers, each triangle's material, and what the materials' layers are made of.
    weights: Vec<[u8; 4]>,
    materials: Vec<u8>,
    surfaces: Vec<[u32; 4]>,
    tree: TriangleTree,
    pub min: Vec3,
    pub max: Vec3,
}

impl Solid {
    /// `None` for a sector with nothing to collide with or to see. `materials` are those of the look shown.
    pub fn of(sector: &Sector, materials: &[Material]) -> Option<Solid> {
        let kind = |t: &TriangleFlags| {
            u8::from(t.collides())
                | u8::from(t.blocks_view()) << 1
                | u8::from(t.0 & TriangleFlags::SHELL != 0) << 2
                | u8::from(t.0 & TriangleFlags::DRAWN != 0) << 3
        };
        let kinds: Vec<u8> = sector.triangles.iter().map(kind).collect();
        let (mut min, mut max) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for (t, _) in kinds.iter().enumerate().filter(|(_, k)| **k != 0) {
            for corner in sector.triangle(t) {
                min = min.min(Vec3::from_array(corner));
                max = max.max(Vec3::from_array(corner));
            }
        }
        (min.cmple(max).all()).then(|| Solid {
            positions: sector.vertices.iter().map(|v| v.position).collect(),
            indices: sector.indices.clone(),
            kinds,
            weights: sector.vertices.iter().map(|v| v.blend_weights).collect(),
            materials: sector.triangles.iter().map(|t| t.material() as u8).collect(),
            surfaces: materials.iter().map(Material::surfaces).collect(),
            tree: sector.tree.clone(),
            min,
            max,
        })
    }

    /// Whether `p`, in the sector's frame, is inside it: the first triangle of its shell under `p` shows it its front
    /// (`FUN_1402d0e00`, `FUN_1402d4800`). The client's bounds are the sector's, here those of its solid triangles.
    /// **PROVISIONAL**: that the client looks straight down.
    pub fn holds(&self, p: Vec3) -> bool {
        if p.cmplt(self.min).any() || p.cmpge(self.max).any() {
            return false;
        }
        let mut under: Option<(f32, bool)> = None;
        self.tree.for_each_triangle_near([p.x, self.min.y, p.z], p.to_array(), |t| {
            if self.kinds[t] & 4 == 0 {
                return;
            }
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from_array(self.positions[self.indices[t * 3 + k] as usize]) - p);
            // Where the line down meets it, by the areas its corners leave seen from above.
            let area = |a: Vec3, b: Vec3| a.z * b.x - a.x * b.z;
            let (u, v, w) = (area(b, c), area(c, a), area(a, b));
            let whole = u + v + w;
            if whole == 0.0 || !(u.min(v).min(w) >= 0.0 || u.max(v).max(w) <= 0.0) {
                return;
            }
            let down = -(a.y * u + b.y * v + c.y * w) / whole;
            if down >= 0.0 && under.is_none_or(|(nearest, _)| down < nearest) {
                under = Some((down, whole > 0.0));
            }
        });
        under.is_some_and(|(_, front)| front)
    }

    /// Every triangle a mover collides with, in the sector's frame.
    pub fn solid_triangles(&self) -> impl Iterator<Item = [Vec3; 3]> + '_ {
        let corner = |t: usize, k: usize| Vec3::from_array(self.positions[self.indices[t * 3 + k] as usize]);
        (0..self.kinds.len()).filter(|&t| self.kinds[t] & 1 != 0).map(move |t| [corner(t, 0), corner(t, 1), corner(t, 2)])
    }

    /// Call `f` with every drawn triangle in the tree's leaves the box reaches, and what it is made of: a hit reports the
    /// material in the triangle's high byte (`FUN_1402d4020`, `FUN_1402d9040`), of the look shown. One in several leaves
    /// comes as often.
    pub fn for_each_face_near(&self, min: Vec3, max: Vec3, mut f: impl FnMut(Face)) {
        self.tree.for_each_triangle_near(min.to_array(), max.to_array(), |t| {
            if self.kinds[t] & 8 != 0 {
                let corners = [0, 1, 2].map(|k| self.indices[t * 3 + k] as usize);
                f(Face {
                    corners: corners.map(|v| Vec3::from_array(self.positions[v])),
                    weights: corners.map(|v| self.weights[v]),
                    surfaces: self.surfaces.get(self.materials[t] as usize).copied().unwrap_or_default(),
                });
            }
        });
    }

    /// Call `f` with the corners of every triangle in the tree's leaves the box reaches that a mover collides with, or
    /// with `view` the camera, in the sector's frame. One in several leaves comes as often.
    pub fn for_each_triangle_near(&self, min: Vec3, max: Vec3, view: bool, mut f: impl FnMut([Vec3; 3])) {
        let kind = if view { 2 } else { 1 };
        self.tree.for_each_triangle_near(min.to_array(), max.to_array(), |t| {
            if self.kinds[t] & kind != 0 {
                f([0, 1, 2].map(|k| Vec3::from_array(self.positions[self.indices[t * 3 + k] as usize])));
            }
        });
    }
}

/// Read `sector`: as a model, `None` when it shows nothing, what of it is solid, and the `WorldSky.tbl` and
/// `WorldZone.tbl` ids its file has, 0 for none. Nothing of it when it is missing.
pub fn read_sector(fs: &FileSystem, sector: &SectorRef) -> (Option<Model>, Option<Solid>, [u32; 2]) {
    let Some(geometry) = read(fs, &sector.path, Sector::parse) else { return (None, None, [0; 2]) };
    let model = sector.structure.looks.get(sector.look).zip(geometry.looks.get(sector.look)).and_then(|(look, shown)| {
        let model = sector_model(&geometry, shown, &look.materials);
        (!model.indices.is_empty()).then(|| Model { textures: look.textures.clone(), ..model })
    });
    let materials = sector.structure.looks.get(sector.look).map_or(&[][..], |l| &l.materials);
    (model, Solid::of(&geometry, materials), [geometry.world_sky, geometry.world_zone])
}

fn read<T, E: std::fmt::Display>(fs: &FileSystem, path: &str, parse: impl Fn(&[u8]) -> Result<T, E>) -> Option<T> {
    let qualified = backdrop::qualify(path);
    let parsed = fs.read(&qualified).map_err(|e| e.to_string()).and_then(|b| parse(&b).map_err(|e| e.to_string()));
    parsed.map_err(|e| log::warn!("world: structure {qualified}: {e}")).ok()
}

/// A run of `sector`'s ranges that are drawn alike.
struct Run {
    range: Range,
    indices: Vec<u32>,
}

/// Whether two ranges are drawn alike.
fn alike(a: &Range, b: &Range) -> bool {
    (a.flags, a.material, a.only_layer, a.layer_uses_uv1) == (b.flags, b.material, b.only_layer, b.layer_uses_uv1)
}

/// The ranges `shown` of `sector` with a look's `materials` as a model, without its textures. A submesh with
/// [`Submesh::group_id`] 1 is one that lies on another surface ([`is_decal`]).
///
/// Solid ranges that are alike are joined, wherever they are; the client joins neighbours only (`FUN_1402d9150`), which
/// the blended ones keep to, as they show in what order they are drawn. The vertices of the walls that are never drawn
/// are left out.
fn sector_model(sector: &Sector, shown: &[usize], materials: &[Material]) -> Model {
    let solid = |r: &Range| {
        r.material.and_then(|m| materials.get(m)).is_some_and(|m| m.blend <= 1 && m.flags & 0x2 == 0) && !r.is_decal()
    };
    let mut runs: Vec<Run> = Vec::new();
    for range in shown.iter().filter_map(|&i| sector.ranges.get(i)) {
        if !range.in_colour_pass() && !range.in_shadow_pass() || range.material.is_none_or(|m| m >= materials.len()) {
            continue;
        }
        let first = range.start_index as usize;
        let indices = &sector.indices[first..first + range.index_count as usize];
        let run = if solid(range) {
            runs.iter_mut().find(|r| alike(&r.range, range))
        } else {
            runs.last_mut().filter(|r| alike(&r.range, range))
        };
        match run {
            Some(run) => run.indices.extend_from_slice(indices),
            None => runs.push(Run { range: *range, indices: indices.to_vec() }),
        }
    }

    let mut model = Model::default();
    let mut moved: HashMap<u32, u32> = HashMap::new();
    for Run { range, indices } in runs {
        let start_index = model.indices.len() as u32;
        for i in indices {
            let at = *moved.entry(i).or_insert_with(|| {
                model.vertices.push(sector.vertices[i as usize]);
                model.vertices.len() as u32 - 1
            });
            model.indices.push(at);
        }
        let (material, layers) = range_material(&materials[range.material.unwrap_or_default()], &range);
        // Blends 2 and 7 go into the second queue as the ranges on other surfaces do, which the light's pass does not
        // draw, nor the forward one.
        let casts = range.in_shadow_pass() && material.blend <= 1 && material.flags & 0x2 == 0 && !range.is_decal();
        let flags = if range.in_colour_pass() { 0 } else { NOT_COLOURED } | if casts { 0 } else { NOT_SHADOWING };
        model.submeshes.push(Submesh {
            start_index,
            index_count: model.indices.len() as u32 - start_index,
            start_vertex: 0,
            vertex_count: 0,
            material: Some(model.materials.len()),
            group_id: i8::from(range.is_decal()),
            anatomy_id: 0,
            geoset_id: 0xFFFF,
            flags,
            queries: 0,
            uv_animations: [0xFFFF; 4],
            field_18: 0,
            layer_uv_sets: layers.map(|second| if second { 2 } else { 1 }),
            skin: None,
        });
        model.materials.push(material);
    }
    for s in &mut model.submeshes {
        s.vertex_count = model.vertices.len() as u32;
    }
    (model.aabb_min, model.aabb_max) = bounds(&model.vertices);
    model
}

/// Whether a submesh of a sector's model lies on another surface, so that it is drawn pulled forward over it.
pub fn is_decal(submesh: &Submesh) -> bool {
    submesh.group_id == 1
}

/// The material a range is drawn with, as an `.m3`'s, and which of its layers take the second texture coordinates.
/// The families of `InteriorPS` for combines 0 to 11 are `ModelPS`'s, and its other three show one layer alone
/// (`structure-i3.md` §2.2): those become a material of that layer.
fn range_material(material: &Material, range: &Range) -> (Material, [bool; 4]) {
    let mut m = material.clone();
    m.flags &= MATERIAL_FLAGS;
    // Queued with blend 2. **PROVISIONAL**: how it blends is not read.
    if m.blend == 7 {
        m.blend = 2;
    }
    let mut second = range.layer_uses_uv1;
    let alone = range.only_layer.filter(|&l| m.combine == COMBINE_BY_HEIGHT && l < m.layers.len());
    if let Some(layer) = alone {
        m.layers = vec![m.layers.swap_remove(layer)];
        m.combine = 0;
        second = [second.get(layer).copied().unwrap_or(false), false, false, false];
    }
    (m, second)
}

fn bounds(vertices: &[Vertex]) -> ([f32; 3], [f32; 3]) {
    let points = vertices.iter().map(|v| Vec3::from_array(v.position));
    let (min, max) = points.fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
    if vertices.is_empty() { Default::default() } else { (min.to_array(), max.to_array()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_vfs::area::Detail;
    use openstar_vfs::m3::MaterialLayer;

    fn record(model_type: ModelType, flags: u32, details: Vec<Detail>) -> area::Prop {
        area::Prop {
            unique_id: 1,
            guid: 0,
            parent: 0,
            model_type,
            path: r"Art\Foo.dgn".into(),
            scale: 2.0,
            rotation: [0.0, 0.0, 0.0, 1.0],
            position: [10.0, 0.0, 0.0],
            flags,
            sunlight: 1.0,
            colour: [1.0; 4],
            dressing: Some(3),
            details,
        }
    }

    #[test]
    fn placements_that_show_the_same_share_a_building() {
        let detail = |key, value| Detail { kind: DETAIL_LOOK, key, value };
        let of = |details| BuildingRef::of(&record(ModelType::Dgn, 0, details)).unwrap();
        assert_eq!(of(vec![detail(0, 5)]).key(), of(vec![detail(0, 5), Detail { kind: 5, key: 0, value: 9 }]).key());
        assert_ne!(of(vec![detail(0, 5)]).key(), of(vec![detail(0, 6)]).key());
        // A sector's own look goes before the one for all.
        let b = of(vec![detail(0, 5), detail(name_hash("Sector_Exterior"), 6)]);
        assert_eq!((b.look("Sector_Exterior"), b.look("Sector_01")), (Some(6), Some(5)));
        assert_eq!(of(vec![]).look("Sector_01"), None);
    }

    #[test]
    fn other_records_place_no_building() {
        assert!(BuildingRef::of(&record(ModelType::M3, 0, vec![])).is_none());
        // Flag 0x20 does not hide: the real client draws the map's props that have it.
        assert!(BuildingRef::of(&record(ModelType::I3, 0x20, vec![])).is_some());
        assert!(BuildingRef::of(&record(ModelType::I3, 0, vec![])).is_some());
    }

    #[test]
    fn a_prop_stands_in_the_buildings_frame() {
        let mut building = record(ModelType::Dgn, 0, vec![]);
        // A quarter turn about y.
        let half = std::f32::consts::FRAC_1_SQRT_2;
        building.rotation = [0.0, half, 0.0, half];
        let at = place(&building) * transform(Vec3::splat(3.0), [0.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        let p = at.transform_point3(Vec3::X);
        assert!((p - Vec3::new(10.0, 0.0, -8.0)).length() < 1e-4, "{p}");
    }

    fn sector(ranges: Vec<Range>) -> Sector {
        let vertex = Vertex {
            position: [0.0; 3],
            normal: [0.0, 1.0, 0.0],
            tangent: [0.0; 3],
            bitangent: [0.0; 3],
            uv0: [0.0; 2],
            uv1: [0.0; 2],
            bone_indices: [0; 4],
            bone_weights: [1.0, 0.0, 0.0, 0.0],
            colour: [128; 4],
            blend_weights: [0; 4],
            sway: 0,
        };
        let count = ranges.len() as u32 * 3;
        Sector {
            name: "Sector_01".into(),
            world_sky: 0,
            world_zone: 0,
            exterior: false,
            min: [0.0; 3],
            max: [0.0; 3],
            vertices: (0..count).map(|i| Vertex { position: [i as f32, 0.0, 0.0], ..vertex }).collect(),
            indices: (0..count).collect(),
            triangles: Vec::new(),
            looks: vec![(0..ranges.len()).collect()],
            ranges,
            portals_out: Vec::new(),
            portals_in: Vec::new(),
            attachments: Vec::new(),
            lights: Vec::new(),
            hooks: Vec::new(),
            prop_sets: Vec::new(),
            tree: Default::default(),
        }
    }

    #[test]
    fn a_shell_says_what_is_inside() {
        // A room 10 m wide and 4 high whose shell faces inward, with a table at 1 m that is solid and none of the shell.
        let quad = |y: f32, up: bool, half: f32| {
            let c = [[-half, y, -half], [-half, y, half], [half, y, half], [half, y, -half]];
            let order = if up { [0, 1, 2, 0, 2, 3] } else { [0, 2, 1, 0, 3, 2] };
            order.map(|i| c[i])
        };
        let corners = [quad(0.0, true, 5.0), quad(4.0, false, 5.0), quad(1.0, true, 1.0)].concat();
        let mut s = sector(Vec::new());
        let vertex = Vertex { colour: [128; 4], ..sector(vec![range(0, 0, None)]).vertices[0] };
        s.vertices = corners.iter().map(|&position| Vertex { position, ..vertex }).collect();
        s.indices = (0..18).collect();
        s.triangles = [0x08, 0x08, 0x08, 0x08, 0x02, 0x02].map(TriangleFlags).to_vec();
        s.tree = TriangleTree::flat(6);
        let solid = Solid::of(&s, &[]).unwrap();
        assert!(solid.holds(Vec3::new(0.5, 2.0, 0.5)) && solid.holds(Vec3::new(4.0, 0.5, -4.0)));
        // Under the floor, over the ceiling and beside it.
        assert!(![Vec3::Y * -1.0, Vec3::Y * 5.0, Vec3::new(6.0, 1.0, 0.0)].into_iter().any(|p| solid.holds(p)));
        // The table's top alone is no room.
        s.triangles = vec![TriangleFlags(0x02); 6];
        assert!(!Solid::of(&s, &[]).unwrap().holds(Vec3::new(0.5, 2.0, 0.5)));
    }

    #[test]
    fn a_record_can_name_its_sectors_skies() {
        let sky = |value| vec![Detail { kind: DETAIL_SKY, key: name_hash("Sector_01"), value }];
        let of = |details| BuildingRef::of(&record(ModelType::I3, 0, details)).unwrap();
        assert_eq!(of(sky(7)).skies, [(name_hash("Sector_01"), 7)]);
        assert_ne!(of(sky(7)).key(), of(sky(8)).key());
    }

    fn range(i: u32, flags: u32, material: Option<usize>) -> Range {
        Range {
            flags,
            start_index: i * 3,
            index_count: 3,
            start_vertex: i * 3,
            vertex_count: 3,
            material,
            only_layer: None,
            layer_uses_uv1: [false; 4],
        }
    }

    fn material(blend: u32) -> Material {
        Material { blend, layers: vec![MaterialLayer::default(); 2], ..Default::default() }
    }

    #[test]
    fn a_sectors_ranges_become_submeshes() {
        let both = Range::COLOUR | Range::SHADOW;
        let s = sector(vec![
            range(0, both, Some(0)),
            // An invisible wall, whose vertices go.
            range(1, 0, None),
            range(2, both, Some(1)),
            range(3, both, Some(0)),
            // A stand-in that only casts, and a surface on another.
            range(4, Range::SHADOW, Some(0)),
            range(5, both | Range::DECAL, Some(0)),
        ]);
        let m = sector_model(&s, &s.looks[0], &[material(0), material(2)]);
        assert_eq!(m.vertices.len(), 15);
        let of = |i: usize| (m.submeshes[i].index_count, m.submeshes[i].flags, is_decal(&m.submeshes[i]));
        assert_eq!(m.submeshes.len(), 4);
        // The two alike are one draw.
        assert_eq!(of(0), (6, 0, false));
        assert_eq!(of(1), (3, NOT_SHADOWING, false));
        assert_eq!(of(2), (3, NOT_COLOURED, false));
        assert_eq!(of(3), (3, NOT_SHADOWING, true));
        let first: Vec<f32> = m.indices[..6].iter().map(|&i| m.vertices[i as usize].position[0]).collect();
        assert_eq!(first, [0.0, 1.0, 2.0, 9.0, 10.0, 11.0]);
        assert_eq!((m.aabb_min[0], m.aabb_max[0]), (0.0, 17.0));
    }

    #[test]
    fn blended_ranges_keep_their_order() {
        let ranges = vec![range(0, 2, Some(0)), range(1, 2, Some(1)), range(2, 2, Some(0)), range(3, 2, Some(0))];
        let s = sector(ranges);
        let m = sector_model(&s, &s.looks[0], &[material(2), material(3)]);
        assert_eq!(m.submeshes.iter().map(|s| s.index_count).collect::<Vec<_>>(), [3, 3, 6]);
    }

    #[test]
    fn a_range_of_one_layer_is_drawn_with_it_alone() {
        let mut m = material(0);
        m.combine = COMBINE_BY_HEIGHT;
        m.flags = 0x6004;
        m.layers[1].uv_mode = 5;
        let r = Range { only_layer: Some(1), layer_uses_uv1: [false, true, false, false], ..range(0, 6, Some(0)) };
        let (one, second) = range_material(&m, &r);
        assert_eq!((one.layers.len(), one.layers[0].uv_mode, one.combine, one.flags), (1, 5, 0, 4));
        assert_eq!(second, [true, false, false, false]);
        // Only for that combine.
        m.combine = 10;
        assert_eq!(range_material(&m, &r).0.layers.len(), 2);
    }
}
