//! Ground clutter: the grass, plants and stones the client strews over the terrain near the camera
//! (`spec/rules/clutter.md`). A cell's clutter is worked out from its number alone ([`place`]), so it stands in the same
//! place every time the cell comes into reach. [`Field`] keeps the cells around the camera, placed on a thread of its
//! own; `scene/clutter_pass.rs` draws them.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;

use glam::{Mat3, Mat4, Quat, Vec3, Vec4};
use openstar_vfs::area::{self, Area, TerrainCell};
use openstar_vfs::m3::{Bone, Model};
use openstar_vfs::tbl::Tbl;
use openstar_vfs::FileSystem;

use crate::backdrop;
use crate::scene::Scene;
use crate::world::{mip_chain, texture_key, TileId};

const CLUTTER_TABLE: &str = "ClientData://DB/WorldClutter.tbl";
const LAYER_TABLE: &str = "ClientData://DB/WorldLayer.tbl";
/// The columns' endings of `WorldClutter.tbl`'s six models: `assetPath0`, `assetPath01`, ...
const KINDS: [&str; 6] = ["0", "01", "02", "03", "04", "05"];
/// A cell's clutter holds at most this many vertices and indices (`FUN_140381970`).
const MAX_VERTICES: usize = 0x4000;
const MAX_INDICES: usize = 0x1_0000;
/// A cell is tried at most this many times.
const MAX_TRIES: u32 = 8000;
/// A layer grows nothing where it covers less of the ground than this.
const LEAST_COVER: f32 = 0.25;
/// Bit of the zone map's bytes that keeps the clutter off.
const BARE: u8 = 0x20;

/// `lod.clutterDensity` (0..2, 1 by default) and `lod.clutterDistance` (32..128 m, 64 by default).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClutterSettings {
    pub density: u32,
    pub distance: f32,
}

impl Default for ClutterSettings {
    fn default() -> ClutterSettings {
        ClutterSettings { density: 1, distance: 64.0 }
    }
}

/// The scale and offset of the clutter's opacity by its distance from the eye (`ClutterVS` cb0[7].xy,
/// `FUN_1403621e0`): 1 to three quarters of `distance`, 0 from there on.
pub fn fade_constants(distance: f32) -> [f32; 2] {
    let scale = -1.0 / (distance - 0.75 * distance).max(1e-3);
    [scale, -scale * distance]
}

/// The client's random numbers (`0x1401ae3a0`), begun from the cell's place in the map.
struct Random(u32);

impl Random {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(0x19660D).wrapping_add(0x3C6EF35F);
        self.0
    }

    /// 0 to 1, 1 among them (vtable `+0x38`).
    fn unit(&mut self) -> f32 {
        (f64::from(self.next()) / f64::from(u32::MAX)) as f32
    }

    /// 0 to 1, but for 1 (vtable `+0x48`).
    fn below_one(&mut self) -> f32 {
        (f64::from(self.next()) / 4_294_967_296.0) as f32
    }
}

/// One of a clutter's models: `WorldClutter.tbl`'s columns ending alike.
#[derive(Debug, Clone, PartialEq)]
pub struct Kind {
    pub path: String,
    pub weight: f32,
    /// `flag` 0x2: stands square to the ground instead of upright.
    pub leans: bool,
    /// `flag` 0x4: takes the ground's colour where layers mix.
    pub takes_ground: bool,
    pub min_scale: f32,
    /// Radians.
    pub rotation: [f32; 2],
    /// `0xAARRGGBB`.
    pub glow: u32,
}

/// A `WorldClutter.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Clutter {
    pub density: f32,
    /// `clutterFlags` 0x2: its models are seen from both sides.
    pub two_sided: bool,
    /// Those of its six that have a path and a weight.
    pub kinds: Vec<Kind>,
}

/// What a `WorldLayer.tbl` row says of the clutter on it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayerInfo {
    /// `worldClutterId00..03`: the cell's map says which of them grows where.
    pub clutter: [u32; 4],
    /// `AverageColor`, 0 to 1.
    pub average: Vec3,
    /// How strongly it pushes the layers beside it back: the average colour's alpha × `HeightScale` + `HeightOffset`.
    pub height: f32,
}

/// The two tables, by row id.
#[derive(Debug, Default)]
pub struct ClutterTables {
    pub clutter: HashMap<u32, Clutter>,
    pub layers: HashMap<u32, LayerInfo>,
}

impl ClutterTables {
    fn load(fs: &FileSystem) -> ClutterTables {
        let table = |path: &str| {
            let bytes = fs.read(path).map_err(anyhow::Error::from);
            bytes.and_then(|b| Ok(Tbl::parse(&b)?)).map_err(|e| log::warn!("{path}: {e:#}")).ok()
        };
        let mut tables = ClutterTables::default();
        if let Some(t) = table(CLUTTER_TABLE) {
            tables.read_clutter(&t).unwrap_or_else(|| log::warn!("{CLUTTER_TABLE} lacks its expected fields"));
        }
        if let Some(t) = table(LAYER_TABLE) {
            tables.read_layers(&t).unwrap_or_else(|| log::warn!("{LAYER_TABLE} lacks its expected fields"));
        }
        tables
    }

    fn read_clutter(&mut self, t: &Tbl) -> Option<()> {
        let (id, density, flags) = (t.field_index("ID")?, t.field_index("density")?, t.field_index("clutterFlags")?);
        let mut columns = Vec::new();
        for (i, end) in KINDS.iter().enumerate() {
            let of = |name: &str| t.field_index(&format!("{name}{end}"));
            columns.push((
                of("assetPath")?, of("assetWeight")?, of("flag")?, of("minScale")?, of("rotationMin")?, of("rotationMax")?,
                t.field_index(&format!("emissiveGlow0{i}"))?,
            ));
        }
        for r in 0..t.record_count() {
            let kinds = columns.iter().map(|&(path, weight, flag, scale, from, to, glow)| Kind {
                path: t.get_string(r, path),
                weight: t.get_single(r, weight),
                leans: t.get_uint(r, flag) & 2 != 0,
                takes_ground: t.get_uint(r, flag) & 4 != 0,
                min_scale: t.get_single(r, scale),
                rotation: [t.get_single(r, from), t.get_single(r, to)],
                glow: t.get_uint(r, glow),
            });
            let clutter = Clutter {
                density: t.get_single(r, density),
                two_sided: t.get_uint(r, flags) & 2 != 0,
                kinds: kinds.filter(|k| !k.path.is_empty() && k.weight != 0.0).collect(),
            };
            self.clutter.insert(t.get_uint(r, id), clutter);
        }
        Some(())
    }

    fn read_layers(&mut self, t: &Tbl) -> Option<()> {
        let id = t.field_index("ID")?;
        let (scale, offset) = (t.field_index("HeightScale")?, t.field_index("HeightOffset")?);
        let average = t.field_index("AverageColor")?;
        let mut clutter = [0; 4];
        for (i, c) in clutter.iter_mut().enumerate() {
            *c = t.field_index(&format!("worldClutterId0{i}"))?;
        }
        for r in 0..t.record_count() {
            let [b, g, red, a] = t.get_uint(r, average).to_le_bytes().map(|c| f32::from(c) / 255.0);
            let info = LayerInfo {
                clutter: clutter.map(|c| t.get_uint(r, c)),
                average: Vec3::new(red, g, b),
                height: a * t.get_single(r, scale).max(0.0) + t.get_single(r, offset),
            };
            self.layers.insert(t.get_uint(r, id), info);
        }
        Some(())
    }

    /// The clutters of each of a cell's four layers.
    fn of_cell(&self, layers: [u32; 4]) -> [[Option<&Clutter>; 4]; 4] {
        layers.map(|layer| {
            let ids = self.layers.get(&layer).map_or([0; 4], |l| l.clutter);
            ids.map(|id| self.clutter.get(&id).filter(|_| id != 0))
        })
    }
}

/// A cell's maps, decoded: [`area::CELL_MAP_SIDE`]² RGBA texels, one every half unit.
struct CellMaps {
    blend: Option<Vec<u8>>,
    detail: Option<Vec<u8>>,
    colour: Option<Vec<u8>>,
}

impl CellMaps {
    fn new(cell: &TerrainCell) -> CellMaps {
        let side = area::CELL_MAP_SIDE;
        let decode = |raw: &Option<Box<[u8]>>, format| {
            raw.as_ref().map(|raw| openstar_vfs::tex::decode_blocks(raw, side, side, format))
        };
        CellMaps {
            blend: decode(&cell.blend_map, 13),
            detail: decode(&cell.blend_detail, 13),
            colour: decode(&cell.colour_map, 15),
        }
    }

    /// `map` between its texels at `(u, v)`, 0 to 1 across the cell.
    fn sample(map: &[u8], u: f32, v: f32) -> Vec4 {
        let side = area::CELL_MAP_SIDE;
        let (x, y) = (u * 64.0, v * 64.0);
        let (x0, y0) = (x as usize, y as usize);
        let texel = |x: usize, y: usize| {
            let at = (y.min(side - 1) * side + x.min(side - 1)) * 4;
            Vec4::from_array(std::array::from_fn(|i| f32::from(map[at + i]) / 255.0))
        };
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        texel(x0, y0).lerp(texel(x0 + 1, y0), fx).lerp(texel(x0, y0 + 1).lerp(texel(x0 + 1, y0 + 1), fx), fy)
    }

    /// How much of the ground each layer covers there (`FUN_1402da040`, flag 0x10). **PROVISIONAL**: a cell without
    /// a blend map is all its first layer.
    fn cover(&self, u: f32, v: f32) -> Vec4 {
        let Some(blend) = &self.blend else { return Vec4::X };
        let blend = CellMaps::sample(blend, u, v);
        if blend.w < 0.5 {
            return Vec4::ZERO;
        }
        // The detail's neutral grey, 15 of 31 and 31 of 63, comes to 1.
        let detail = self.detail.as_ref().map_or(Vec3::ZERO, |d| {
            CellMaps::sample(d, u, v).truncate() * Vec3::new(31.0 / 15.0, 63.0 / 31.0, 31.0 / 15.0) - Vec3::ONE
        });
        let w = blend.truncate() + detail;
        w.extend(1.0 - w.x - w.y - w.z).clamp(Vec4::ZERO, Vec4::ONE)
    }

    /// The ground's tint there, half neutral, and the sunlight the baked shadows leave it.
    fn colour(&self, u: f32, v: f32) -> Vec4 {
        let neutral = Vec4::new(0.5, 0.5, 0.5, 1.0);
        self.colour.as_ref().map_or(neutral, |c| CellMaps::sample(c, u, v))
    }
}

/// The covers as the clutter weighs them: each by its layer's height, squared, their sum left as it was.
fn weigh(cover: Vec4, heights: Vec4) -> Vec4 {
    let pushed = cover * heights;
    let squares = pushed * pushed;
    let sum = squares.element_sum();
    if sum > 0.0 { squares * (cover.element_sum() / sum) } else { Vec4::ZERO }
}

/// `at` (0 to 1 across the quad both ways) between its corners' values and its centre's, on the fan the ground is drawn
/// as (`FUN_140387000`).
fn on_fan(fx: f32, fz: f32, [v00, v10, v01, v11]: [Vec4; 4], centre: Vec4) -> Vec4 {
    let (a, b) = (fx + fz - 1.0, fz - fx);
    let along = if a < 0.0 { (centre - v00) * a } else { (v11 - centre) * a };
    let across = if b < 0.0 { (centre - v10) * b } else { (v01 - centre) * b };
    centre + along + across
}

/// The ground's normal and height at `(u, v)` of the cell.
fn ground(cell: &TerrainCell, u: f32, v: f32) -> Option<(Vec3, f32)> {
    let quads = area::CELL_VERTICES as i32 - 1;
    let (x, z) = (u * quads as f32, v * quads as f32);
    let (qx, qz) = ((x as i32).min(quads - 1), (z as i32).min(quads - 1));
    let h = |x: i32, z: i32| cell.vertex_height(x, z).unwrap_or(0.0);
    let corner = |x: i32, z: i32| {
        let n = Vec3::new(h(x - 1, z) - h(x + 1, z), 2.0 * area::VERTEX_SPACING, h(x, z - 1) - h(x, z + 1));
        n.normalize().extend(h(x, z))
    };
    let corners = [corner(qx, qz), corner(qx + 1, qz), corner(qx, qz + 1), corner(qx + 1, qz + 1)];
    let wa = 1.0 / ((corners[0].w - corners[3].w).powi(2) + 1.0);
    let wb = 1.0 / ((corners[1].w - corners[2].w).powi(2) + 1.0);
    let n = (corners[0] + corners[3]) * wa + (corners[1] + corners[2]) * wb;
    let centre = n.truncate().normalize().extend(cell.quad_centre_height(qx, qz)?);
    let at = on_fan(x - qx as f32, z - qz as f32, corners, centre);
    Some((at.truncate().normalize(), at.w))
}

/// One piece of clutter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    /// Which of the cell's layers it grows on, which of that layer's clutters it is, and which of its [`Clutter::kinds`].
    pub layer: usize,
    pub clutter: usize,
    pub kind: usize,
    /// Model to world.
    pub axes: Mat3,
    pub position: Vec3,
    /// The ground's, which lights it.
    pub normal: Vec3,
    /// What its colour is multiplied by (half neutral) and what is added to that, as `ClutterVS` takes them.
    pub tint: Vec3,
    pub added: Vec3,
    /// The sunlight the baked shadows leave the ground there.
    pub sunlight: f32,
    pub glow: u32,
}

/// How many times a cell is tried whose densest clutter is `density`, at `lod.clutterDensity` `setting`.
fn tries(density: f32, setting: u32) -> u32 {
    // The shifts at `0x140b65cc8`.
    ((density.max(0.0) as u32).saturating_mul(16)).min(MAX_TRIES) >> 2u32.saturating_sub(setting)
}

/// The clutter of `cell`, which is cell `(x, z)` of the map in 32-unit cells from the grid's corner (`FUN_140381970`).
/// `size` gives a model's vertices and indices, `None` for one that could not be read.
pub fn place(
    cell: &TerrainCell,
    (x, z): (u32, u32),
    tables: &ClutterTables,
    setting: u32,
    size: &mut dyn FnMut(&str) -> Option<(usize, usize)>,
) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let Some(layers) = cell.layers.filter(|_| cell.heights.is_some()) else { return pieces };
    let clutters = tables.of_cell(layers);
    let info = layers.map(|l| tables.layers.get(&l).copied());
    // An empty slot weighs next to nothing.
    let heights = Vec4::from_array(info.map(|l| l.map_or(0.001, |l| l.height)));
    let average = info.map(|l| l.map_or(Vec3::ZERO, |l| l.average));
    let densest = clutters.iter().flatten().flatten().map(|c| c.density).fold(0.0, f32::max);
    let tries = tries(densest, setting);
    if tries == 0 {
        return pieces;
    }
    let maps = CellMaps::new(cell);
    let mut random = Random((z << 11).wrapping_add(x));
    let origin = Vec3::new(
        (x as f32 - 1024.0) * area::CELL_SIZE,
        0.0,
        (z as f32 - 1024.0) * area::CELL_SIZE,
    );
    let (mut vertices, mut indices) = (0, 0);
    for _ in 0..tries {
        // Every try takes the same numbers, whatever comes of it.
        let (v, u) = (random.below_one(), random.below_one());
        let [layer_pick, thin, kind_pick, scale_pick, turn_pick] = std::array::from_fn(|_| random.unit());
        let quad = |c: f32| ((c * 16.0) as i32).min(15);
        let half = |c: f32| ((c * 64.0) as usize).min(area::ZONE_MAP_SIDE - 1);
        let texel = half(v) * area::ZONE_MAP_SIDE + half(u);
        let bare = cell.zone_map.as_ref().is_some_and(|m| m[texel] & BARE != 0);
        if bare || cell.quad_is_hole(quad(u), quad(v)) {
            continue;
        }
        let cover = weigh(maps.cover(u, v), heights);
        let mut left = layer_pick;
        let Some(layer) = (0..4).find(|&i| {
            left -= cover[i];
            left <= 0.0
        }) else {
            continue;
        };
        if cover[layer] < LEAST_COVER {
            continue;
        }
        let slot = cell.clutter_map.as_ref().map_or(0, |m| usize::from(m[texel] >> (2 * layer) & 3));
        let Some(clutter) = clutters[layer][slot] else { continue };
        let total: f32 = clutter.kinds.iter().map(|k| k.weight).sum();
        if total == 0.0 || thin * densest > clutter.density {
            continue;
        }
        let mut left = kind_pick * total;
        let kind = clutter.kinds.iter().position(|k| {
            left -= k.weight;
            left <= 0.0
        });
        let kind = kind.unwrap_or(clutter.kinds.len() - 1);
        let k = &clutter.kinds[kind];
        let Some((v_count, i_count)) = size(&k.path) else { continue };
        if vertices + v_count > MAX_VERTICES || indices + i_count > MAX_INDICES {
            break;
        }
        let Some((normal, height)) = ground(cell, u, v) else { continue };
        (vertices, indices) = (vertices + v_count, indices + i_count);
        let colour = maps.colour(u, v);
        let (tint, added) = if k.takes_ground {
            // The layers' colours mixed as they cover the ground, against its own layer's: multiplied where the ground is
            // darker, added where it is brighter.
            let mixed: Vec3 = (0..4).map(|i| average[i] * cover[i]).sum();
            let ground = (mixed + Vec3::splat((1.0 - cover.element_sum()) * 0.5)) * colour.truncate();
            let own = average[layer];
            let part = |i: usize| if ground[i] < own[i] { (ground[i] / own[i], 0.0) } else { (1.0, ground[i] - own[i]) };
            let parts = [part(0), part(1), part(2)];
            (Vec3::from_array(parts.map(|p| p.0)), Vec3::from_array(parts.map(|p| p.1)))
        } else {
            (colour.truncate(), Vec3::ZERO)
        };
        let scale = k.min_scale + (1.0 - k.min_scale) * scale_pick;
        let turn = k.rotation[0] + (k.rotation[1] - k.rotation[0]) * turn_pick;
        let turned = Mat3::from_rotation_y(turn);
        let axes = if k.leans {
            let across = turned.x_axis.cross(normal).normalize_or_zero();
            Mat3::from_cols(normal.cross(across), normal, across)
        } else {
            turned
        };
        pieces.push(Piece {
            layer,
            clutter: slot,
            kind,
            axes: axes * scale,
            position: origin + Vec3::new(u * area::CELL_SIZE, height, v * area::CELL_SIZE),
            normal,
            tint,
            added: added.clamp(Vec3::ZERO, Vec3::ONE),
            sunlight: colour.w,
            glow: k.glow,
        });
    }
    pieces
}

/// A vertex of a clutter model, as `clutter.wgsl` takes it.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClutterVertex {
    pub position: [f32; 3],
    pub tangent: [f32; 3],
    pub bitangent: [f32; 3],
    pub uv: [f32; 2],
    pub colour: [u8; 4],
    /// How far the wind moves it, 0 to 1.
    pub sway: f32,
}

/// A piece as `clutter.wgsl` takes it.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClutterInstance {
    /// Model to world, by rows.
    pub rows: [[f32; 4]; 3],
    /// The ground's normal, and the sunlight the baked shadows leave there.
    pub normal: [f32; 4],
    /// `ClutterVS`'s COLOR0.
    pub tint: [u16; 4],
    /// Its COLOR1.
    pub added: [u8; 4],
    /// Its TEXCOORD1: what glows and how much of the texture's own mask does.
    pub glow: [u8; 4],
}

impl ClutterInstance {
    fn new(p: &Piece) -> ClutterInstance {
        let m = Mat4::from_translation(p.position) * Mat4::from_mat3(p.axes);
        let [b, g, r, a] = p.glow.to_le_bytes();
        ClutterInstance {
            rows: [m.row(0), m.row(1), m.row(2)].map(|r| r.to_array()),
            normal: p.normal.extend(p.sunlight).to_array(),
            tint: p.tint.extend(1.0).to_array().map(|c| (c.clamp(0.0, 1.0) * 65535.0 + 0.5) as u16),
            added: p.added.extend(0.0).to_array().map(|c| (c * 255.0 + 0.5) as u8),
            glow: [r, g, b, a],
        }
    }
}

/// A clutter model, read once.
pub struct ClutterModel {
    pub key: String,
    pub vertices: Vec<ClutterVertex>,
    pub indices: Vec<u32>,
    /// The texture files of its first material's first layer: the colours, and the normals with the masks.
    textures: [Option<String>; 2],
    /// How far it reaches from its origin.
    pub radius: f32,
}

/// The bones' matrices for a mesh that stands still: each at its first keys (`FUN_140373540`).
fn standing(bones: &[Bone]) -> Vec<Mat4> {
    let mut world: Vec<Mat4> = Vec::with_capacity(bones.len());
    for b in bones {
        let first = |keys: &[(u32, [f32; 3])], or: Vec3| keys.first().map_or(or, |k| Vec3::from_array(k.1));
        let divisor = first(&b.scale_divisor, Vec3::ONE);
        let divisor = Vec3::select(divisor.abs().cmpgt(Vec3::splat(1e-5)), divisor, Vec3::ONE);
        let scale = first(&b.scale, Vec3::ONE) / divisor;
        let turn = b.rotation.first().map_or(Quat::IDENTITY, |k| Quat::from_array(k.1).normalize());
        let own = Mat4::from_scale_rotation_translation(scale, turn, first(&b.translation, Vec3::ZERO));
        world.push(b.parent.and_then(|p| world.get(p)).map_or(own, |p| *p * own));
    }
    world.iter().zip(bones).map(|(w, b)| *w * Mat4::from_cols_array(&b.inverse_bind)).collect()
}

impl ClutterModel {
    pub fn new(key: String, model: &Model) -> ClutterModel {
        let skin = standing(&model.bones);
        let vertices: Vec<ClutterVertex> = model
            .vertices
            .iter()
            .map(|v| {
                let bones = v.bone_indices.iter().zip(v.bone_weights).filter(|(_, w)| *w > 0.0);
                let m = bones.filter_map(|(&b, w)| skin.get(usize::from(b)).map(|m| *m * w)).fold(Mat4::ZERO, |a, b| a + b);
                let m = if m == Mat4::ZERO { Mat4::IDENTITY } else { m };
                let turned = |d: [f32; 3]| m.transform_vector3(Vec3::from_array(d)).normalize_or_zero().to_array();
                ClutterVertex {
                    position: m.transform_point3(Vec3::from_array(v.position)).to_array(),
                    tangent: turned(v.tangent),
                    bitangent: turned(v.bitangent),
                    uv: v.uv0,
                    colour: v.colour,
                    sway: f32::from(v.sway) / 255.0,
                }
            })
            .collect();
        let layer = model.materials.first().and_then(|m| m.layers.first());
        let file = |slot: Option<usize>| {
            slot.and_then(|t| model.textures.get(t)).map(|t| t.path.clone()).filter(|p| !p.is_empty())
        };
        let textures = layer.map_or([None, None], |l| [file(l.texture_a), file(l.texture_b)]);
        let radius = vertices.iter().map(|v| Vec3::from_array(v.position).length()).fold(0.0, f32::max);
        ClutterModel { key, vertices, indices: model.indices.clone(), textures, radius }
    }
}

/// A texture of the clutter with its mips.
pub struct ClutterTexture {
    pub key: String,
    pub width: u32,
    pub height: u32,
    pub mips: Vec<Vec<u8>>,
}

/// Pieces of one model in a [`PlacedCell`].
pub struct ClutterDraw {
    pub model: Arc<ClutterModel>,
    /// The colours and the normals, `None` where the layer's clutter names none.
    pub textures: [Option<Arc<ClutterTexture>>; 2],
    pub two_sided: bool,
    pub first: u32,
    pub count: u32,
}

/// A cell of the map, in 32-unit cells from the grid's corner.
pub type CellId = (u32, u32);

/// A cell's clutter, ready to upload.
pub struct PlacedCell {
    pub id: CellId,
    pub instances: Vec<ClutterInstance>,
    pub draws: Vec<ClutterDraw>,
    /// A sphere around it all.
    pub sphere: (Vec3, f32),
}

/// What the thread has read so far.
struct Library {
    fs: Arc<FileSystem>,
    tables: ClutterTables,
    models: HashMap<String, Option<Arc<ClutterModel>>>,
    textures: HashMap<String, Option<Arc<ClutterTexture>>>,
}

impl Library {
    fn model(&mut self, path: &str) -> Option<Arc<ClutterModel>> {
        let key = texture_key(path);
        if let Some(model) = self.models.get(&key) {
            return model.clone();
        }
        let read = self.fs.read(&backdrop::qualify(path)).map_err(anyhow::Error::from).and_then(|b| Ok(Model::parse(&b)?));
        // The tables name some that were never shipped.
        let model = read.map_err(|e| log::debug!("clutter: {path}: {e:#}")).ok().filter(|m| !m.indices.is_empty());
        let model = model.map(|m| Arc::new(ClutterModel::new(key.clone(), &m)));
        self.models.insert(key, model.clone());
        model
    }

    fn texture(&mut self, path: &str) -> Option<Arc<ClutterTexture>> {
        let key = texture_key(path);
        if let Some(texture) = self.textures.get(&key) {
            return texture.clone();
        }
        let read = self.fs.read(&backdrop::qualify(path)).map_err(anyhow::Error::from);
        let read = read.and_then(|b| Ok(openstar_vfs::tex::decode(&b)?));
        let texture = read.map_err(|e| log::warn!("clutter: {path}: {e:#}")).ok().map(|t| {
            let mips = mip_chain(t.width, t.height, t.rgba);
            Arc::new(ClutterTexture { key: key.clone(), width: t.width, height: t.height, mips })
        });
        self.textures.insert(key, texture.clone());
        texture
    }

    fn place(&mut self, cell: &TerrainCell, id: CellId, setting: u32) -> PlacedCell {
        let tables = std::mem::take(&mut self.tables);
        let pieces = place(cell, id, &tables, setting, &mut |path| {
            self.model(path).map(|m| (m.vertices.len(), m.indices.len()))
        });
        let placed = self.gather(cell, id, &tables, pieces);
        self.tables = tables;
        placed
    }

    /// Group the pieces by layer and model. All of a layer's clutter is drawn with one pair of textures: those of its
    /// last clutter's first model that was read and has a material (`FUN_140381180`, `FUN_1403748e0`).
    fn gather(&mut self, cell: &TerrainCell, id: CellId, tables: &ClutterTables, mut pieces: Vec<Piece>) -> PlacedCell {
        let mut placed = PlacedCell { id, instances: Vec::new(), draws: Vec::new(), sphere: (Vec3::ZERO, 0.0) };
        if pieces.is_empty() {
            return placed;
        }
        let clutters = tables.of_cell(cell.layers.unwrap_or_default());
        let textures: Vec<_> = clutters
            .iter()
            .map(|layer| {
                let last = layer.iter().flatten().next_back();
                let kinds = last.map_or(&[][..], |c| &c.kinds);
                let named = kinds.iter().filter_map(|k| self.model(&k.path)).find(|m| m.textures.iter().any(Option::is_some));
                let files = named.map_or([None, None], |m| m.textures.clone());
                files.map(|f| f.and_then(|f| self.texture(&f)))
            })
            .collect();
        pieces.sort_by_key(|p| (p.layer, p.clutter, p.kind));
        let (mut min, mut max, mut reach) = (Vec3::MAX, Vec3::MIN, 0.0f32);
        for group in pieces.chunk_by(|a, b| (a.layer, a.clutter, a.kind) == (b.layer, b.clutter, b.kind)) {
            let p = &group[0];
            let Some(model) = clutters[p.layer][p.clutter].and_then(|c| self.model(&c.kinds[p.kind].path)) else { continue };
            for p in group {
                (min, max) = (min.min(p.position), max.max(p.position));
                reach = reach.max(p.axes.y_axis.length() * model.radius);
            }
            placed.draws.push(ClutterDraw {
                model,
                textures: textures[p.layer].clone(),
                two_sided: clutters[p.layer].iter().flatten().any(|c| c.two_sided),
                first: placed.instances.len() as u32,
                count: group.len() as u32,
            });
            placed.instances.extend(group.iter().map(ClutterInstance::new));
        }
        placed.sphere = ((min + max) * 0.5, (max - min).length() * 0.5 + reach);
        placed
    }
}

struct Job {
    id: CellId,
    area: Arc<Area>,
    setting: u32,
    generation: u32,
}

struct Shared {
    /// `None` once the field is gone.
    queue: Mutex<Option<VecDeque<Job>>>,
    wake: Condvar,
}

/// The clutter around the camera: which cells have theirs, and the thread that places it.
pub struct Field {
    shared: Arc<Shared>,
    rx: Receiver<(u32, PlacedCell)>,
    thread: Option<JoinHandle<()>>,
    /// Cells asked for, and those of them not back yet.
    held: HashSet<CellId>,
    waiting: HashSet<CellId>,
    settings: ClutterSettings,
    /// Counts the changes of density: what was placed before the last is thrown away.
    generation: u32,
}

/// How much further than it is drawn the clutter is placed, so that it is there when it comes into reach, and how much
/// further still it is kept.
const PLACE_AHEAD: f32 = 24.0;
const KEEP_BEHIND: f32 = 32.0;

impl Field {
    /// `None` with `OPENSTAR_NO_CLUTTER` set, to compare captures.
    pub fn new(fs: Arc<FileSystem>) -> Option<Field> {
        if std::env::var_os("OPENSTAR_NO_CLUTTER").is_some() {
            return None;
        }
        let shared = Arc::new(Shared { queue: Mutex::new(Some(VecDeque::new())), wake: Condvar::new() });
        let (tx, rx) = mpsc::channel();
        let queue = shared.clone();
        let thread = std::thread::Builder::new().name("clutter".into()).spawn(move || work(fs, &queue, &tx));
        let thread = thread.map_err(|e| log::warn!("clutter: {e}")).ok()?;
        Some(Field {
            shared,
            rx,
            thread: Some(thread),
            held: HashSet::new(),
            waiting: HashSet::new(),
            settings: ClutterSettings::default(),
            generation: 0,
        })
    }

    /// Whether everything asked for is placed.
    pub fn settled(&self) -> bool {
        self.waiting.is_empty()
    }

    /// Keep the clutter of the cells around `eye`, of the loaded tiles `areas`.
    pub fn tick(&mut self, eye: Vec3, areas: &HashMap<TileId, Arc<Area>>, scene: &mut Scene) {
        let settings = scene.clutter_settings();
        if settings.density != self.settings.density {
            self.generation += 1;
            self.held.clear();
            self.waiting.clear();
            if let Some(queue) = self.shared.queue.lock().unwrap().as_mut() {
                queue.clear();
            }
            scene.clear_clutter();
        }
        self.settings = settings;
        let reach = settings.distance + PLACE_AHEAD;
        self.held.retain(|&id| {
            let keep = cell_distance(id, eye) <= reach + KEEP_BEHIND && areas.contains_key(&tile_of(id));
            if !keep {
                self.waiting.remove(&id);
                scene.drop_clutter(id);
            }
            keep
        });
        let mut wanted: Vec<CellId> = cells_within(eye, reach).filter(|id| !self.held.contains(id)).collect();
        wanted.sort_by(|a, b| cell_distance(*a, eye).total_cmp(&cell_distance(*b, eye)));
        let jobs: Vec<Job> = wanted
            .into_iter()
            .filter_map(|id| {
                let area = areas.get(&tile_of(id))?.clone();
                Some(Job { id, area, setting: settings.density, generation: self.generation })
            })
            .collect();
        if let (false, Some(queue)) = (jobs.is_empty(), self.shared.queue.lock().unwrap().as_mut()) {
            self.held.extend(jobs.iter().map(|j| j.id));
            self.waiting.extend(jobs.iter().map(|j| j.id));
            queue.extend(jobs);
            self.shared.wake.notify_one();
        }
        for (generation, placed) in self.rx.try_iter() {
            if generation == self.generation && self.waiting.remove(&placed.id) && !placed.draws.is_empty() {
                scene.add_clutter(&placed);
            }
        }
    }
}

impl Drop for Field {
    fn drop(&mut self) {
        *self.shared.queue.lock().unwrap() = None;
        self.shared.wake.notify_all();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn work(fs: Arc<FileSystem>, shared: &Shared, tx: &Sender<(u32, PlacedCell)>) {
    let tables = ClutterTables::load(&fs);
    let mut library = Library { fs, tables, models: HashMap::new(), textures: HashMap::new() };
    loop {
        let job = {
            let mut queue = shared.queue.lock().unwrap();
            loop {
                match queue.as_mut().map(VecDeque::pop_front) {
                    None => return,
                    Some(Some(job)) => break job,
                    Some(None) => queue = shared.wake.wait(queue).unwrap(),
                }
            }
        };
        let side = area::CELLS_PER_SIDE as u32;
        let cell = job.area.cell((job.id.0 % side) as usize, (job.id.1 % side) as usize);
        let nothing = || PlacedCell { id: job.id, instances: Vec::new(), draws: Vec::new(), sphere: (Vec3::ZERO, 0.0) };
        let start = std::time::Instant::now();
        let placed = cell.map_or_else(nothing, |c| library.place(c, job.id, job.setting));
        log::debug!("clutter: cell {:?}: {} pieces in {:.1?}", job.id, placed.instances.len(), start.elapsed());
        if tx.send((job.generation, placed)).is_err() {
            return;
        }
    }
}

fn tile_of((x, z): CellId) -> TileId {
    let side = area::CELLS_PER_SIDE as u32;
    ((x / side) as u8, (z / side) as u8)
}

/// How far `at` is from the cell's square, along the ground.
fn cell_distance((x, z): CellId, at: Vec3) -> f32 {
    let axis = |index: u32, c: f32| {
        let low = (index as f32 - 1024.0) * area::CELL_SIZE;
        (low - c).max(c - low - area::CELL_SIZE).max(0.0)
    };
    axis(x, at.x).hypot(axis(z, at.z))
}

fn cells_within(at: Vec3, radius: f32) -> impl Iterator<Item = CellId> {
    let range = |c: f32| {
        let cell = |c: f32| (c / area::CELL_SIZE + 1024.0).floor().clamp(0.0, 2047.0) as u32;
        cell(c - radius)..=cell(c + radius)
    };
    let along = range(at.x);
    range(at.z).flat_map(move |z| along.clone().map(move |x| (x, z))).filter(move |&id| cell_distance(id, at) <= radius)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A flat cell at height 10 whose first layer is 1 and whose second is 2.
    fn cell() -> TerrainCell {
        let side = area::CELL_VERTICES + 2;
        TerrainCell {
            x: 3,
            z: 2,
            flags: 0,
            heights: Some(vec![(2058 * 8) as u16; side * side].into()),
            low_heights: None,
            layers: Some([1, 2, 0, 0]),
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

    fn kind(path: &str, weight: f32) -> Kind {
        Kind {
            path: path.into(), weight, leans: false, takes_ground: false, min_scale: 1.0, rotation: [0.0; 2], glow: 0,
        }
    }

    fn tables(clutter: Vec<(u32, Clutter)>, layers: Vec<(u32, LayerInfo)>) -> ClutterTables {
        ClutterTables { clutter: clutter.into_iter().collect(), layers: layers.into_iter().collect() }
    }

    fn layer(clutter: [u32; 4]) -> LayerInfo {
        LayerInfo { clutter, average: Vec3::splat(0.5), height: 1.0 }
    }

    fn grass() -> ClutterTables {
        let clutter = Clutter { density: 100.0, two_sided: false, kinds: vec![kind("a", 3.0), kind("b", 1.0)] };
        tables(vec![(7, clutter)], vec![(1, layer([7, 0, 0, 0])), (2, layer([0; 4]))])
    }

    const CELL: CellId = (1027, 1026);

    fn small(_: &str) -> Option<(usize, usize)> {
        Some((1, 3))
    }

    #[test]
    fn the_numbers_are_the_clients() {
        let mut r = Random(0);
        assert_eq!((r.next(), r.next()), (0x3C6E_F35F, 0x4750_2932));
        let mut r = Random(0);
        assert!((r.below_one() - 0.236_067_97).abs() < 1e-6);
    }

    #[test]
    fn a_cell_grows_the_same_each_time() {
        let (cell, tables) = (cell(), grass());
        let pieces = place(&cell, CELL, &tables, 2, &mut small);
        assert_eq!(pieces, place(&cell, CELL, &tables, 2, &mut small));
        assert_ne!(pieces, place(&cell, (1028, 1026), &tables, 2, &mut small));
        // All its one layer: every try stands, 16 for each unit of density.
        assert_eq!(pieces.len(), 1600);
        let a = pieces.iter().filter(|p| p.kind == 0).count();
        assert!((1100..1300).contains(&a), "{a} of the kind three quarters are");
        for p in &pieces {
            assert!((96.0..128.0).contains(&p.position.x) && (64.0..96.0).contains(&p.position.z), "{p:?}");
            assert_eq!((p.position.y, p.normal, p.tint, p.sunlight), (10.0, Vec3::Y, Vec3::splat(0.5), 1.0));
        }
        // The first two numbers are where the first stands, its z before its x.
        let mut r = Random((1026 << 11) + 1027);
        let (z, x) = (r.below_one(), r.below_one());
        assert_eq!(pieces[0].position, Vec3::new(96.0 + x * 32.0, 10.0, 64.0 + z * 32.0));
    }

    #[test]
    fn the_density_setting_halves_the_tries() {
        assert_eq!([0, 1, 2, 3].map(|s| tries(100.0, s)), [400, 800, 1600, 1600]);
        assert_eq!(tries(600.0, 2), 8000);
        // The thinner setting's pieces are the first of the denser's.
        let (cell, tables) = (cell(), grass());
        let (thin, dense) = (place(&cell, CELL, &tables, 0, &mut small), place(&cell, CELL, &tables, 2, &mut small));
        assert_eq!(thin[..], dense[..thin.len()]);
    }

    #[test]
    fn holes_bare_ground_and_full_cells_grow_nothing_more() {
        let tables = grass();
        let mut c = cell();
        c.zone_map = Some(vec![BARE; area::ZONE_MAP_SIDE * area::ZONE_MAP_SIDE].into());
        assert!(place(&c, CELL, &tables, 2, &mut small).is_empty());
        let mut c = cell();
        c.heights = Some(c.heights.unwrap().iter().map(|h| h | 0x8000).collect());
        assert!(place(&c, CELL, &tables, 2, &mut small).is_empty());
        let mut big = |_: &str| Some((0x400, 3));
        assert_eq!(place(&cell(), CELL, &tables, 2, &mut big).len(), 16);
        assert!(place(&cell(), CELL, &tables, 2, &mut |_| None).is_empty());
    }

    #[test]
    fn the_map_picks_a_layers_clutter() {
        let sparse = Clutter { density: 25.0, two_sided: true, kinds: vec![kind("c", 1.0)] };
        let mut tables = grass();
        tables.clutter.insert(8, sparse);
        tables.layers.insert(1, layer([7, 8, 0, 0]));
        let mut c = cell();
        // The first row's half is the second clutter, everything else the first; other layers' bits do not matter.
        let side = area::ZONE_MAP_SIDE;
        c.clutter_map = Some((0..side * side).map(|i| if i % side < side / 2 { 0b1111_1101 } else { 0b1111_1100 }).collect());
        let pieces = place(&c, CELL, &tables, 2, &mut small);
        assert!(pieces.iter().all(|p| (p.clutter == 1) == (p.position.x < 112.0)));
        // A quarter as dense as the densest.
        let sparse = pieces.iter().filter(|p| p.clutter == 1).count();
        assert!((150..250).contains(&sparse), "{sparse}");
    }

    #[test]
    fn heavier_layers_push_the_others_back() {
        let w = weigh(Vec4::new(0.5, 0.5, 0.0, 0.0), Vec4::new(1.0, 2.0, 1.0, 1.0));
        assert!((w - Vec4::new(0.2, 0.8, 0.0, 0.0)).abs().max_element() < 1e-6, "{w}");
        assert_eq!(weigh(Vec4::ZERO, Vec4::ONE), Vec4::ZERO);
    }

    #[test]
    fn clutter_takes_the_mixed_grounds_colour() {
        // Half its own green, half a brown: DXT1 blocks of one colour, red 16 of 31 then the detail left out.
        let mut tables = grass();
        let clutter = tables.clutter.get_mut(&7).unwrap();
        clutter.kinds[0].takes_ground = true;
        clutter.kinds.truncate(1);
        tables.layers.get_mut(&1).unwrap().average = Vec3::new(0.2, 0.4, 0.2);
        tables.layers.get_mut(&2).unwrap().average = Vec3::new(0.6, 0.4, 0.0);
        let mut c = cell();
        let red = (16u16 << 11).to_le_bytes();
        let green = (32u16 << 5).to_le_bytes();
        let both = (u16::from_le_bytes(red) | u16::from_le_bytes(green)).to_le_bytes();
        let block = [both[0], both[1], both[0], both[1], 0, 0, 0, 0];
        c.blend_map = Some(block.repeat(17 * 17).into());
        let p = place(&c, CELL, &tables, 2, &mut small)[0];
        // Red 0.4 × 0.5 is the layer's own; green 0.4 × 0.5 half of it; blue 0.1 × 0.5 a quarter.
        assert!((p.tint - Vec3::new(1.0, 0.5, 0.25)).abs().max_element() < 0.03, "{p:?}");
        assert!(p.added.max_element() < 0.02);
    }

    #[test]
    fn a_leaning_model_stands_on_the_slope() {
        let mut tables = grass();
        for k in &mut tables.clutter.get_mut(&7).unwrap().kinds {
            (k.leans, k.min_scale, k.rotation) = (true, 3.0, [0.5, 1.5]);
        }
        let mut c = cell();
        let side = area::CELL_VERTICES + 2;
        c.heights = Some((0..side * side).map(|i| (2058 * 8 + (i % side) * 8) as u16).collect());
        let up = Vec3::new(-0.5, 1.0, 0.0).normalize();
        for p in place(&c, CELL, &tables, 0, &mut small) {
            let scale = p.axes.y_axis.length();
            assert!((1.0..=3.0).contains(&scale));
            assert!((p.axes.y_axis / scale - up).length() < 1e-4 && (p.normal - up).length() < 1e-4);
            assert!((p.axes.determinant() / scale.powi(3) - 1.0).abs() < 1e-3);
        }
    }

    #[test]
    fn clutter_fades_over_its_last_quarter() {
        for distance in [32.0, 64.0, 128.0] {
            let [scale, offset] = fade_constants(distance);
            let at = |d: f32| (d * scale + offset).clamp(0.0, 1.0);
            assert_eq!((at(0.0), at(0.74 * distance), at(distance)), (1.0, 1.0, 0.0));
            assert!((at(0.875 * distance) - 0.5).abs() < 1e-5);
        }
    }

    #[test]
    fn the_cells_around_a_point_are_those_in_reach() {
        let at = Vec3::new(100.0, 0.0, 70.0);
        let cells: Vec<CellId> = cells_within(at, 10.0).collect();
        assert_eq!(cells, [(1027, 1025), (1027, 1026), (1026, 1025), (1026, 1026)].into_iter().fold(Vec::new(), |mut v, c| {
            v.push(c);
            v.sort_by_key(|c: &CellId| (c.1, c.0));
            v
        }));
        assert_eq!((cell_distance((1027, 1026), at), cell_distance((1029, 1026), at)), (0.0, 60.0));
        assert_eq!((tile_of((1027, 1026)), tile_of((1023, 1040))), ((64, 64), (63, 65)));
    }
}
