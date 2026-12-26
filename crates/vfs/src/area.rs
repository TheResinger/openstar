//! Loader for WildStar map tiles (`.area`): the **props** placed in a map and
//! its **terrain** (heights, texture layers, sky layers).
//!
//! A map (`World.tbl` `assetPath`, e.g. `Map\CharacterSelectionLighting`) is a
//! 128 × 128 grid of 512-unit tiles. Each tile that has content is a file
//! `<Map>/<Stem>.<zz><xx>.area`: two lowercase hex bytes, the Z tile first, then
//! the X tile, where tile = `floor(coord / 512) + 64` (see [`tile_index`]).
//!
//! An `.area` file is the magic `aera` (`0x61726561` LE), a version `u32`, then
//! blocks `[tag u32][size u32][data]`. Tags read as four characters with the
//! bytes reversed (`CHNK`, `PROp`, `CURT`). This module reads `PROp` (props)
//! and `CHNK` (terrain cells); other blocks are skipped.
//!
//! ## `PROp`
//!
//! `count u32`, then `count` records of 104 bytes, then a UTF-16 string
//! heap. Offsets into the heap are relative to the start of the block (the
//! `count` field). The record layout was reconstructed from the shipped data and
//! checked on 2 654 props across 74 tiles of several maps (every path offset
//! lands in the heap). The login map's placements also fall inside their own
//! tiles, which is how the tile naming was confirmed:
//!
//! | Offset | Type | Field |
//! |---|---|---|
//! | 0x00 | u32 | unique id (a prop spanning tiles is repeated in each with the same id) |
//! | 0x04, 0x08, 0x0C | u32 | ids of other props (**PROVISIONAL**: links/groups; not read) |
//! | 0x10 | u32 | model type: 0 `.m3`, 1 `.i3`, 3 `.dgn`, 4 no model |
//! | 0x14 | u32 | model path offset (0 = none) |
//! | 0x18 | u32 | details offset (0 = none): `count u32`, then [`Detail`]s; read for structures |
//! | 0x1C | f32 | uniform scale |
//! | 0x20 | f32×4 | rotation quaternion (x, y, z, w) |
//! | 0x30 | f32×3 | world position |
//! | 0x3C | u16×4 | bounds in 32-unit chunks (**PROVISIONAL**; not read) |
//! | 0x44 | u32 | flags (`FUN_1402e3b00`): 0x80 casts no shadow ([`Prop::casts_shadow`]); 0x800 shows every keyed part of the model that is on by default (`spec/rules/structure-dgn.md` §2.1); 0x40 nothing collides with it, 0x20 the camera is not kept out of it (`spec/rules/camera.md` §7), 0x80 to 0x400 pick what else asks it |
//! | 0x50 | u32 | colour and opacity, `0xAARRGGBB`, `7f` neutral ([`Prop::colour`]); `ff7f7f7f` on 95 % of props |
//! | 0x54 | u16 | how much of the sun the shadows baked into the map leave it, over 65535 (`FUN_1402e3b50`, [`Prop::sunlight`]) |
//! | 0x56 | u16 | over 65535 (`FUN_1402e3b70`); 65535 on every prop checked; not read |
//! | 0x5C | u32 | the id the server names the prop by, where a unit stands for it ([`Prop::guid`], `0x1402e3b10`) |
//! | 0x60 | u32 | of a `.dgn`: the dressing it shows, 0xFFFFFFFF for none named (`FUN_1402e3ba0`, `spec/rules/structure-dgn.md` §4) |
//!
//! ## `CHNK`
//!
//! A tile is 16 × 16 **cells** of 32 units. The block is a run of cells, each
//! `[u32 info][size bytes]`: `info >> 24` is how many cell indices to skip
//! after the previous cell (cells without data are left out), `info & 0xFFFFFF`
//! the cell's size. A cell's index is `z * 16 + x`. Its data starts with a
//! `u32` flags word, then one field per set flag, in bit order. Fields whose
//! size is known (offsets checked on the data as noted; sizes not checked are
//! **PROVISIONAL**):
//!
//! | Bit | Size | Field |
//! |---|---|---|
//! | 0 | 722 | heightmap, 19 × 19 `u16`, z rows outer. The 17 × 17 vertices 2 units apart plus a border that repeats the neighbours' (seams match exactly across all 240 cell pairs of Eastern `3c46`). Height = `(raw & 0x7FFF) / 8 − 2048`; bit 15 marks a hole. |
//! | 1 | 16 | four `WorldLayer.tbl` ids, the cell's texture layers (Eastern `3c46`: 138 `Celestion_MossCoveredStone`, …) |
//! | 2, 3, 4 | 8450 each | (not seen in the shipped maps) |
//! | 5 | 4 | (not seen) |
//! | 6 | 64 | 16 `WorldSky.tbl` ids |
//! | 7 | 16 | 16 `u8` weights for those skies (Eastern `3c46` → 375 `Celestion_Main_LessFog_003.sky`) |
//!
//! Of the later fields, bits 13 (colour map) and 17 (blend map) are read
//! (kept as their DXT blocks), and bits 28 (four `WorldZone` ids) and 16 (a
//! 64 × 64 byte map choosing among them, `(byte >> 3) & 3`, for
//! [`TerrainCell::zone_at`]); the rest are not. The client parses a cell in
//! `FUN_1402e4ec0` from a per-bit size table (`DAT_140c4134c`); with it the
//! fields of bits 0..31 plus a trailing list of tagged sub-chunks (`PROP`,
//! `WAtG`, `curD`, `wbsP`) add up to each cell's size exactly (33 479 cells
//! of 153 tiles checked). The ones the land renderer uses, from that trace
//! (layouts in docs/WORLD_LOADING.md): 9 the `_Low` tiles' 33 × 33 heightmap,
//! 13 the colour map (DXT5), 17 the blend map of the four layers (DXT1),
//! 18 what the blend map's DXT1 rounded off ([`TerrainCell::blend_detail`]), 27 which clutter each layer grows
//! ([`TerrainCell::clutter_map`]), 19/20/31 the like for the sea, 22 its four
//! `WorldWaterLayer` ids, 28 four zone ids. The cell's own size is what steps
//! to the next one. Of the sub-chunks `PROP`, the ids of what
//! stands in the cell ([`TerrainCell::props`]), and `WAtG`, the water ([`water`]), are read.
//!
//! Which axis is which was checked against the props: with column = X and
//! row = Z, 248 of the 694 props of Eastern `3c46` sit within 1 unit of the
//! nearest height vertex, against 14 with the axes swapped.

use std::collections::HashSet;
use std::convert::TryInto;

use crate::FileSystem;

pub mod water;

pub use water::{WaterMesh, WaterPoint, WaterVertex};

/// Size of one map tile in world units.
pub const TILE_SIZE: f32 = 512.0;
/// Tile index of the world origin: tiles run `0..128`, centred on 64.
pub const TILE_ORIGIN: i32 = 64;

const MAGIC: u32 = 0x6172_6561; // "aera"
const HEADER_SIZE: usize = 8;
const TAG_PROP: u32 = 0x5052_4F70; // "PROp"
const TAG_CHUNK: u32 = 0x4348_4E4B; // "CHNK"
/// "PROP" and "WAtG", among the chunks after a cell's fields.
const TAG_CELL_PROPS: u32 = 0x5052_4F50;
const TAG_WATER: u32 = 0x5741_7447;
const PROP_RECORD_SIZE: usize = 104;

/// Cells along each side of a tile.
pub const CELLS_PER_SIDE: usize = 16;
/// Size of one terrain cell in world units.
pub const CELL_SIZE: f32 = 32.0;
/// Height vertices along each side of a cell (16 quads of 2 units).
pub const CELL_VERTICES: usize = 17;
/// Distance between height vertices.
pub const VERTEX_SPACING: f32 = 2.0;
/// Side of the stored heightmap: the cell's vertices plus a one-vertex border.
const HEIGHTMAP_SIDE: usize = CELL_VERTICES + 2;

const FLAG_HEIGHTMAP: u32 = 1 << 0;
const FLAG_LAYERS: u32 = 1 << 1;
const FLAG_SKY_IDS: u32 = 1 << 6;
const FLAG_SKY_WEIGHTS: u32 = 1 << 7;
const FLAG_LOW_HEIGHTMAP: u32 = 1 << 9;
const FLAG_COLOUR_MAP: u32 = 1 << 13;
const FLAG_BLEND_MAP: u32 = 1 << 17;
const FLAG_BLEND_DETAIL: u32 = 1 << 18;
const FLAG_CLUTTER_MAP: u32 = 1 << 27;
const FLAG_ZONE_MAP: u32 = 1 << 16;
const FLAG_ZONES: u32 = 1 << 28;
/// Samples along each side of a cell's zone map (bit 16): one every half unit.
pub const ZONE_MAP_SIDE: usize = 64;
/// Sizes of the fields of flags 0..31, from the client's per-bit table
/// (`DAT_140c4134c`, read by `FUN_1402e4ec0`). A field's offset is the sum of
/// the sizes of the set flags below it.
const FIELD_SIZES: [usize; 32] = [
    HEIGHTMAP_SIDE * HEIGHTMAP_SIDE * 2, 16, 8450, 8450, 8450, 4, 64, 16,
    4225, 2178, 4, 578, 1, 4624, 2312, 8450,
    4096, 2312, 2312, 2312, 2312, 1, 16, 16900,
    8, 8450, 21316, 4096, 16, 8450, 8450, 2312,
];

/// Side of a cell's blend and colour maps in texels: 17 × 17 DXT blocks, of
/// which the first 65 texels are used (one every half unit, on the vertices
/// and between them).
pub const CELL_MAP_SIDE: usize = 68;
/// Texels of a cell map used along each side.
pub const CELL_MAP_USED: usize = 65;

/// Side of a `_Low` tile's cell in world units: a `_Low` tile covers 8 × 8 ordinary ones, of which it holds only the
/// ground's shape, for the land past the view distance (`FUN_140362750`, `spec/rules/fog.md` §5).
pub const LOW_CELL_SIZE: f32 = 256.0;
/// Vertices per side of a `_Low` cell, 8 units apart.
pub const LOW_CELL_VERTICES: usize = 33;
/// Ordinary tiles along the side of a `_Low` one.
pub const LOW_TILE_SPAN: u8 = 8;

/// What kind of model a prop places.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelType {
    /// An animated/skinned model (`.m3`).
    M3,
    /// A static structure model (`.i3`).
    I3,
    /// A building with its dressings (`.dgn`, [`crate::dgn`]).
    Dgn,
    /// No model: the record only groups or links other props (**PROVISIONAL**).
    None,
    /// A value not seen in the data yet.
    Other(u32),
}

impl ModelType {
    fn from_u32(value: u32) -> Self {
        match value {
            0 => ModelType::M3,
            1 => ModelType::I3,
            3 => ModelType::Dgn,
            4 => ModelType::None,
            other => ModelType::Other(other),
        }
    }
}

/// One of the values a prop's record adds to what its model says, looked up by kind and key. What the kinds mean is in
/// `spec/rules/structure-dgn.md` §4.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Detail {
    pub kind: u32,
    /// What in the model it is about, 0 for the whole.
    pub key: u32,
    pub value: u32,
}

/// One prop placed in a map tile.
#[derive(Debug, Clone, PartialEq)]
pub struct Prop {
    /// Map-wide unique id. The same prop appears in every tile it overlaps.
    pub unique_id: u32,
    /// The id a unit that stands for the prop names it by (record `+0x5C`, the prop's `+0x58`), or for a structure the low
    /// half of the ones of its props (`spec/rules/doors-and-barriers.md` §2.3); 0 for none.
    pub guid: u32,
    /// The group this one belongs to (record `+0x04`), 0 for none: a record of type 4 with no model. A member's
    /// scale, rotation and position are stored in its group's frame; they are given here in the world's.
    pub parent: u32,
    pub model_type: ModelType,
    /// Model path as stored (`Art\Prop\...\Foo.m3`: backslashes, no archive
    /// prefix). Empty when the record has no model.
    pub path: String,
    /// Uniform scale.
    pub scale: f32,
    /// Rotation quaternion `(x, y, z, w)`.
    pub rotation: [f32; 4],
    /// World-space position.
    pub position: [f32; 3],
    pub flags: u32,
    /// How much of the sun reaches it past the shadows baked into the map, 0..1: what lights it where the shadow map
    /// does not.
    pub sunlight: f32,
    /// The colour its model's own are multiplied by, red first, 1 neutral, and how opaque it is
    /// (`FUN_1402e3a90`, `FUN_1402e3ae0`). Those of its groups are in it (`FUN_140378cc0`, `FUN_140378b40`). A light the
    /// model carries has it too.
    pub colour: [f32; 4],
    /// The dressing a `.dgn`'s record names; `None` when it names none, which shows the default
    /// ([`Dgn::dressing`](crate::dgn::Dgn::dressing)), and for other models.
    pub dressing: Option<u32>,
    /// The details of a structure's record (`.i3` or `.dgn`); not read for other models.
    pub details: Vec<Detail>,
}

impl Prop {
    /// Whether it is drawn into the sun's shadow map (`FUN_1403640d0`): not one flagged out of it, nor one wholly in
    /// baked shadow, whose own shadow something larger covers.
    pub fn casts_shadow(&self) -> bool {
        self.flags & 0x80 == 0 && self.sunlight > 0.0
    }

    /// The model path as an archive-qualified path
    /// (`ClientData://Art/Prop/.../Foo.m3`), or `None` if the prop has no model.
    pub fn qualified_path(&self) -> Option<String> {
        if self.path.is_empty() {
            return None;
        }
        Some(format!("ClientData://{}", self.path.replace('\\', "/")))
    }
}

/// Raw height value to world Y: the low 15 bits / 8 − 2048
/// (`FUN_14037d790` masks with `0x7FFF` before scaling).
pub fn decode_height(raw: u16) -> f32 {
    (raw & 0x7FFF) as f32 / 8.0 - 2048.0
}

/// Bit 15 of a raw height: the quad whose first corner it is has no ground
/// (a hole), the corner being the one at its lowest row and column: the land
/// renderer puts no triangles there (`FUN_14037e410`), and the collision
/// gatherer `FUN_140388e70` skips such quads unless asked for them. The mouths
/// of caves are cut so.
pub fn is_hole(raw: u16) -> bool {
    raw & 0x8000 != 0
}

/// One 32 × 32-unit terrain cell of a tile (`CHNK`).
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainCell {
    /// Cell column (X) and row (Z) within the tile, `0..16`.
    pub x: u8,
    pub z: u8,
    /// The cell's flags word; see the module docs for the fields read.
    pub flags: u32,
    /// 19 × 19 raw heights, rows along Z, border included ([`decode_height`]).
    pub heights: Option<Box<[u16]>>,
    /// Bit 9, in the `_Low` tiles: [`LOW_CELL_VERTICES`]² raw heights, rows along Z.
    pub low_heights: Option<Box<[u16]>>,
    /// The four `WorldLayer.tbl` ids the cell's terrain textures blend.
    pub layers: Option<[u32; 4]>,
    /// `WorldSky.tbl` ids and their weights: four for each corner of the cell, corner `x + 2z`, out of 255 each
    /// (`spec/rules/weather.md` §4).
    pub sky_ids: Option<[u32; 16]>,
    pub sky_weights: Option<[u8; 16]>,
    /// Bit 17: how the four layers blend, a DXT1 [`CELL_MAP_SIDE`]² image as
    /// stored (decode with [`crate::tex::decode_blocks`] format 13). The
    /// land renderer binds it as slot 3 (`FUN_14037eab0`).
    pub blend_map: Option<Box<[u8]>>,
    /// Bit 13: a colour tint over the layers, DXT5 (format 15), ~0x80 grey
    /// neutral; land renderer slot 5.
    pub colour_map: Option<Box<[u8]>>,
    /// Bit 28: four `WorldZone.tbl` ids (unused slots 0).
    pub zone_ids: Option<[u32; 4]>,
    /// Bit 16: [`ZONE_MAP_SIDE`]² bytes, rows along Z, one sample every half unit; `(byte >> 3) & 3` picks the
    /// [`zone_ids`](Self::zone_ids) slot there, and bit 5 keeps the clutter off (`spec/rules/clutter.md` §3).
    pub zone_map: Option<Box<[u8]>>,
    /// Bit 18: a DXT1 image like [`blend_map`](Self::blend_map), added to it to give back what its 5 and 6 bits a
    /// channel lost: grey 15/31 (31/63 for green) is nothing (`FUN_1402da040`).
    pub blend_detail: Option<Box<[u8]>>,
    /// Bit 27: [`ZONE_MAP_SIDE`]² bytes as the zone map's: two bits a layer, layer 0's the lowest, saying which of the
    /// layer's four `worldClutterId00..03` grows there (`FUN_1402da040`, flag 0x1000).
    pub clutter_map: Option<Box<[u8]>>,
    /// The [`Prop::unique_id`]s of what stands in the cell, from the `PROP` chunk after its fields: the client has a prop
    /// while a cell that names it is loaded (`FUN_14037f4a0`).
    pub props: Vec<u32>,
    /// The water over the cell, from the `WAtG` chunk.
    pub water: Vec<WaterMesh>,
}

impl TerrainCell {
    /// Height of vertex `(vx, vz)`, where `0..=16` are the cell's own vertices
    /// and `-1` / `17` the border repeated from the neighbours.
    pub fn vertex_height(&self, vx: i32, vz: i32) -> Option<f32> {
        let heights = self.heights.as_ref()?;
        let range = -1..=CELL_VERTICES as i32;
        if !range.contains(&vx) || !range.contains(&vz) {
            return None;
        }
        let i = (vz + 1) as usize * HEIGHTMAP_SIDE + (vx + 1) as usize;
        Some(decode_height(heights[i]))
    }

    /// Height of the centre of quad `(qx, qz)` (its corner vertices
    /// `(qx..=qx+1, qz..=qz+1)`), as the land renderer builds it
    /// (`FUN_14037d790`): the mean of the two diagonals' midpoints, each
    /// weighted by `1 / (Δh² + 1)` of its own ends, so the flatter diagonal
    /// counts more.
    pub fn quad_centre_height(&self, qx: i32, qz: i32) -> Option<f32> {
        let h00 = self.vertex_height(qx, qz)?;
        let h10 = self.vertex_height(qx + 1, qz)?;
        let h01 = self.vertex_height(qx, qz + 1)?;
        let h11 = self.vertex_height(qx + 1, qz + 1)?;
        let wa = 1.0 / ((h00 - h11) * (h00 - h11) + 1.0);
        let wb = 1.0 / ((h10 - h01) * (h10 - h01) + 1.0);
        Some((wa * (h00 + h11) + wb * (h10 + h01)) * 0.5 / (wa + wb))
    }

    /// Whether quad `(qx, qz)` is a hole ([`is_hole`] on its first corner).
    pub fn quad_is_hole(&self, qx: i32, qz: i32) -> bool {
        let Some(heights) = self.heights.as_ref() else { return false };
        let range = -1..=CELL_VERTICES as i32;
        if !range.contains(&qx) || !range.contains(&qz) {
            return false;
        }
        is_hole(heights[(qz + 1) as usize * HEIGHTMAP_SIDE + (qx + 1) as usize])
    }

    /// Quad `(qx, qz)` (`0..16`) as the client triangulates it, in
    /// cell-local units: four triangles fanned around the centre
    /// ([`quad_centre_height`](Self::quad_centre_height)), as the collision
    /// gatherer `FUN_140388e70` emits them from the land renderer's
    /// 17 × 17 corner + 16 × 16 centre vertices. Each is `[centre, a, b]`
    /// with `a`, `b` going round the quad: −z side, +x, +z, −x.
    pub fn quad_triangles(&self, qx: i32, qz: i32) -> Option<[[[f32; 3]; 3]; 4]> {
        let s = VERTEX_SPACING;
        let corner = |x: i32, z: i32| -> Option<[f32; 3]> {
            Some([x as f32 * s, self.vertex_height(x, z)?, z as f32 * s])
        };
        let (c00, c10) = (corner(qx, qz)?, corner(qx + 1, qz)?);
        let (c01, c11) = (corner(qx, qz + 1)?, corner(qx + 1, qz + 1)?);
        let centre = [(qx as f32 + 0.5) * s, self.quad_centre_height(qx, qz)?, (qz as f32 + 0.5) * s];
        Some([[centre, c00, c10], [centre, c10, c11], [centre, c11, c01], [centre, c01, c00]])
    }

    /// The `WorldZone.tbl` id at cell-local `(lx, lz)` in units (`0..32`), 0 for none: the slot the zone map
    /// names at the half-unit sample the point falls in, or slot 0 without a map. The tile query behind the
    /// unit's zone (`FUN_140388a30` flag 0x2000, the tile's own query with flag 0x80) samples at
    /// `floor(frac * 64)` of the 32-unit cell, clamped to 63. **PROVISIONAL**: the tile's sampling function
    /// itself (a virtual call) is not traced; the flooring is taken from the same query's water-map path
    /// (`FUN_140387910`).
    pub fn zone_at(&self, lx: f32, lz: f32) -> u32 {
        let Some(ids) = self.zone_ids else { return 0 };
        let Some(map) = self.zone_map.as_ref() else { return ids[0] };
        let sample = |c: f32| ((c / CELL_SIZE * ZONE_MAP_SIDE as f32).floor().max(0.0) as usize).min(ZONE_MAP_SIDE - 1);
        let b = map[sample(lz) * ZONE_MAP_SIDE + sample(lx)];
        ids[((b >> 3) & 3) as usize]
    }

    /// The height of the water at world `(x, z)`, the highest sheet of it; `None` where there is none
    /// (`FUN_140387910` with 0x40).
    pub fn water_height(&self, x: f32, z: f32) -> Option<f32> {
        self.water.iter().filter_map(|w| w.height_at(x, z)).reduce(f32::max)
    }

    /// Height at cell-local `(lx, lz)` in units (`0..=32`), on the quad's
    /// four fanned triangles ([`quad_triangles`](Self::quad_triangles)).
    pub fn height_at(&self, lx: f32, lz: f32) -> Option<f32> {
        let max = (CELL_VERTICES - 1) as f32;
        let fx = (lx / VERTEX_SPACING).clamp(0.0, max);
        let fz = (lz / VERTEX_SPACING).clamp(0.0, max);
        let qx = (fx.floor() as i32).min(CELL_VERTICES as i32 - 2);
        let qz = (fz.floor() as i32).min(CELL_VERTICES as i32 - 2);
        let (dx, dz) = (fx - qx as f32 - 0.5, fz - qz as f32 - 0.5);
        // The triangle on the side of the quad the point is nearest.
        let side = if dz.abs() >= dx.abs() {
            if dz < 0.0 { 0 } else { 2 }
        } else if dx > 0.0 {
            1
        } else {
            3
        };
        let [p0, p1, p2] = self.quad_triangles(qx, qz)?[side];
        let (x, z) = (fx * VERTEX_SPACING, fz * VERTEX_SPACING);
        let det = (p1[0] - p0[0]) * (p2[2] - p0[2]) - (p2[0] - p0[0]) * (p1[2] - p0[2]);
        let l1 = ((x - p0[0]) * (p2[2] - p0[2]) - (p2[0] - p0[0]) * (z - p0[2])) / det;
        let l2 = ((p1[0] - p0[0]) * (z - p0[2]) - (x - p0[0]) * (p1[2] - p0[2])) / det;
        Some(p0[1] + l1 * (p1[1] - p0[1]) + l2 * (p2[1] - p0[1]))
    }
}

/// The parsed parts of an `.area` file this module understands.
#[derive(Debug, Clone, Default)]
pub struct Area {
    pub props: Vec<Prop>,
    /// Terrain cells, in file order (ascending index).
    pub cells: Vec<TerrainCell>,
}

impl Area {
    /// The cell at column `x`, row `z`.
    pub fn cell(&self, x: usize, z: usize) -> Option<&TerrainCell> {
        self.cells.iter().find(|c| c.x as usize == x && c.z as usize == z)
    }

    /// Terrain height at tile-local `(lx, lz)` in units (`0..512`).
    pub fn height_at(&self, lx: f32, lz: f32) -> Option<f32> {
        let tile = CELL_SIZE * CELLS_PER_SIDE as f32;
        if !(0.0..tile).contains(&lx) || !(0.0..tile).contains(&lz) {
            return None;
        }
        let (cx, cz) = ((lx / CELL_SIZE) as usize, (lz / CELL_SIZE) as usize);
        self.cell(cx, cz)?
            .height_at(lx - cx as f32 * CELL_SIZE, lz - cz as f32 * CELL_SIZE)
    }

    /// The `WorldZone.tbl` id at tile-local `(lx, lz)` ([`TerrainCell::zone_at`]); 0 outside the tile or where no
    /// cell names one.
    pub fn zone_at(&self, lx: f32, lz: f32) -> u32 {
        let tile = CELL_SIZE * CELLS_PER_SIDE as f32;
        if !(0.0..tile).contains(&lx) || !(0.0..tile).contains(&lz) {
            return 0;
        }
        let (cx, cz) = ((lx / CELL_SIZE) as usize, (lz / CELL_SIZE) as usize);
        self.cell(cx, cz).map_or(0, |c| c.zone_at(lx - cx as f32 * CELL_SIZE, lz - cz as f32 * CELL_SIZE))
    }
}

/// Errors produced while parsing an `.area` file.
#[derive(Debug, thiserror::Error)]
pub enum AreaError {
    #[error("too short to be an area file ({0} bytes)")]
    TooShort(usize),
    #[error("not an area file (missing aera signature)")]
    BadSignature,
    #[error("{0}")]
    Malformed(String),
}

type Result<T> = std::result::Result<T, AreaError>;

impl Area {
    /// Parse an `.area` file's bytes. Every `PROp` and `CHNK` block is read;
    /// other blocks are skipped.
    pub fn parse(bytes: &[u8]) -> Result<Area> {
        if bytes.len() < HEADER_SIZE {
            return Err(AreaError::TooShort(bytes.len()));
        }
        if u32_at(bytes, 0)? != MAGIC {
            return Err(AreaError::BadSignature);
        }

        let mut props = Vec::new();
        let mut cells = Vec::new();
        let mut at = HEADER_SIZE;
        while at < bytes.len() {
            let tag = u32_at(bytes, at)?;
            let size = u32_at(bytes, at + 4)? as usize;
            let start = at + 8;
            let end = start
                .checked_add(size)
                .filter(|&end| end <= bytes.len())
                .ok_or_else(|| {
                    AreaError::Malformed(format!("block at 0x{at:X} runs past the end"))
                })?;
            match tag {
                TAG_PROP => read_props(&bytes[start..end], &mut props)?,
                TAG_CHUNK => read_cells(&bytes[start..end], &mut cells)?,
                _ => {}
            }
            at = end;
        }
        Ok(Area { props, cells })
    }
}

fn read_props(block: &[u8], out: &mut Vec<Prop>) -> Result<()> {
    let count = u32_at(block, 0)? as usize;
    let table_end = count
        .checked_mul(PROP_RECORD_SIZE)
        .and_then(|len| len.checked_add(4))
        .filter(|&end| end <= block.len())
        .ok_or_else(|| AreaError::Malformed(format!("{count} props overrun the block")))?;
    out.reserve(count);
    let first = out.len();
    for i in 0..count {
        let r = 4 + i * PROP_RECORD_SIZE;
        let path_offset = u32_at(block, r + 0x14)? as usize;
        let path = if path_offset == 0 {
            String::new()
        } else if path_offset < table_end {
            return Err(AreaError::Malformed(format!(
                "prop {i}: path offset 0x{path_offset:X} points into the record table"
            )));
        } else {
            read_utf16z(block, path_offset)?
        };
        let model_type = ModelType::from_u32(u32_at(block, r + 0x10)?);
        let details = match (model_type, u32_at(block, r + 0x18)? as usize) {
            (_, 0) => Vec::new(),
            (ModelType::I3 | ModelType::Dgn, at) => read_details(block, at)?,
            _ => Vec::new(),
        };
        let dressing = u32_at(block, r + 0x60)?;
        out.push(Prop {
            unique_id: u32_at(block, r)?,
            guid: u32_at(block, r + 0x5C)?,
            parent: u32_at(block, r + 0x04)?,
            model_type,
            path,
            scale: f32_at(block, r + 0x1C)?,
            rotation: [
                f32_at(block, r + 0x20)?,
                f32_at(block, r + 0x24)?,
                f32_at(block, r + 0x28)?,
                f32_at(block, r + 0x2C)?,
            ],
            position: [
                f32_at(block, r + 0x30)?,
                f32_at(block, r + 0x34)?,
                f32_at(block, r + 0x38)?,
            ],
            flags: u32_at(block, r + 0x44)?,
            sunlight: (u32_at(block, r + 0x54)? & 0xFFFF) as f32 / 65535.0,
            colour: {
                let [b, g, r, a] = u32_at(block, r + 0x50)?.to_le_bytes().map(|c| f32::from(c) / 255.0);
                [2.0 * r, 2.0 * g, 2.0 * b, a]
            },
            dressing: (model_type == ModelType::Dgn && dressing != u32::MAX).then_some(dressing),
            details,
        });
    }
    place_members(&mut out[first..]);
    Ok(())
}

/// The details at `at` of the block.
fn read_details(block: &[u8], at: usize) -> Result<Vec<Detail>> {
    let count = u32_at(block, at)? as usize;
    // Bounded by the block: a wild count fails at the first record past its end.
    (0..count)
        .map(|i| {
            let d = at + 4 + i * 12;
            Ok(Detail { kind: u32_at(block, d)?, key: u32_at(block, d + 4)?, value: u32_at(block, d + 8)? })
        })
        .collect()
}

/// A record's scale, rotation, position and colour.
type Placing = (f32, [f32; 4], [f32; 3], [f32; 4]);

/// Put the members of groups into the world's frame: `position = group.position + group.rotation * (group.scale *
/// position)`, the rotations multiplied and the scales too, up the whole chain of groups, as the client walks it
/// (`FUN_1402e3710`). In the maps a group is in the same block as its members, and a group may itself be a member:
/// 19,304 records of the shipped maps sit in a group inside a group, and fall within their own bounds only with the
/// whole chain.
///
/// **PROVISIONAL**: the order of scale and rotation is taken from the data, where every group seen has scale 1.
fn place_members(props: &mut [Prop]) {
    let index: std::collections::HashMap<u32, usize> = props.iter().enumerate().map(|(i, p)| (p.unique_id, i)).collect();
    // Each record's frame in the world, groups first resolved through their own groups.
    let mut placed: Vec<Option<Placing>> = vec![None; props.len()];
    for i in 0..props.len() {
        // The chain from this record up to one already placed or with no group; a loop or a missing group ends it.
        let mut chain = vec![i];
        while let Some(&at) = chain.last() {
            let parent = match index.get(&props[at].parent) {
                Some(&g) if props[at].parent != 0 && props[g].model_type == ModelType::None => g,
                _ => break,
            };
            if placed[parent].is_some() || chain.contains(&parent) || chain.len() > 32 {
                break;
            }
            chain.push(parent);
        }
        for &at in chain.iter().rev() {
            if placed[at].is_some() {
                continue;
            }
            let own = (props[at].scale, props[at].rotation, props[at].position, props[at].colour);
            let group = index.get(&props[at].parent).filter(|_| props[at].parent != 0).and_then(|&g| placed[g]);
            placed[at] = Some(match group {
                Some((scale, rotation, position, colour)) => {
                    let turned = rotate(rotation, own.2.map(|c| c * scale));
                    let at_world = [position[0] + turned[0], position[1] + turned[1], position[2] + turned[2]];
                    (own.0 * scale, multiply(rotation, own.1), at_world, std::array::from_fn(|c| own.3[c] * colour[c]))
                }
                None => own,
            });
        }
    }
    for (p, world) in props.iter_mut().zip(placed) {
        if let Some((scale, rotation, position, colour)) = world {
            (p.scale, p.rotation, p.position, p.colour) = (scale, rotation, position, colour);
        }
    }
}

/// `v` turned by the quaternion `q` (x, y, z, w).
pub(crate) fn rotate(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let [x, y, z, w] = q;
    let c = [y * v[2] - z * v[1] + w * v[0], z * v[0] - x * v[2] + w * v[1], x * v[1] - y * v[0] + w * v[2]];
    [v[0] + 2.0 * (y * c[2] - z * c[1]), v[1] + 2.0 * (z * c[0] - x * c[2]), v[2] + 2.0 * (x * c[1] - y * c[0])]
}

/// The quaternion that turns by `b`, then by `a`.
pub(crate) fn multiply(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let ([ax, ay, az, aw], [bx, by, bz, bw]) = (a, b);
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

fn read_cells(block: &[u8], out: &mut Vec<TerrainCell>) -> Result<()> {
    let mut at = 0;
    let mut next_index = 0usize;
    while at < block.len() {
        let info = u32_at(block, at)?;
        let index = next_index + (info >> 24) as usize;
        let size = (info & 0x00FF_FFFF) as usize;
        let start = at + 4;
        let end = start
            .checked_add(size)
            .filter(|&end| end <= block.len())
            .ok_or_else(|| AreaError::Malformed(format!("cell {index} runs past its block")))?;
        if index >= CELLS_PER_SIDE * CELLS_PER_SIDE {
            return Err(AreaError::Malformed(format!("cell index {index} out of range")));
        }
        if size > 0 {
            out.push(read_cell(&block[start..end], index)?);
        }
        next_index = index + 1;
        at = end;
    }
    Ok(())
}

fn read_cell(data: &[u8], index: usize) -> Result<TerrainCell> {
    let flags = u32_at(data, 0)?;
    // Offset of `flag`'s field, or None if it is clear.
    let field = |flag: u32| -> Option<usize> {
        let bit = flag.trailing_zeros() as usize;
        (flags & flag != 0).then(|| {
            4 + (0..bit).filter(|&b| flags & (1 << b) != 0).map(|b| FIELD_SIZES[b]).sum::<usize>()
        })
    };
    let slice = |at: usize, len: usize| -> Result<&[u8]> {
        data.get(at..at + len).ok_or_else(|| {
            AreaError::Malformed(format!("cell {index}: field at 0x{at:X} runs past the cell"))
        })
    };

    let heightmap = |flag: u32| -> Result<Option<Box<[u16]>>> {
        let Some(at) = field(flag) else { return Ok(None) };
        let raw = slice(at, FIELD_SIZES[flag.trailing_zeros() as usize])?;
        Ok(Some(raw.as_chunks::<2>().0.iter().map(|&b| u16::from_le_bytes(b)).collect()))
    };
    let heights = heightmap(FLAG_HEIGHTMAP)?;
    let low_heights = heightmap(FLAG_LOW_HEIGHTMAP)?;
    let u32s = |at: usize, out: &mut [u32]| -> Result<()> {
        for (i, v) in out.iter_mut().enumerate() {
            *v = u32_at(data, at + i * 4)?;
        }
        Ok(())
    };
    let layers = match field(FLAG_LAYERS) {
        Some(at) => {
            let mut ids = [0; 4];
            u32s(at, &mut ids)?;
            Some(ids)
        }
        None => None,
    };
    let sky_ids = match field(FLAG_SKY_IDS) {
        Some(at) => {
            let mut ids = [0; 16];
            u32s(at, &mut ids)?;
            Some(ids)
        }
        None => None,
    };
    let sky_weights = match field(FLAG_SKY_WEIGHTS) {
        Some(at) => Some(slice(at, 16)?.try_into().unwrap()),
        None => None,
    };
    let raw = |flag: u32| -> Result<Option<Box<[u8]>>> {
        match field(flag) {
            Some(at) => Ok(Some(slice(at, FIELD_SIZES[flag.trailing_zeros() as usize])?.into())),
            None => Ok(None),
        }
    };
    let blend_map = raw(FLAG_BLEND_MAP)?;
    let colour_map = raw(FLAG_COLOUR_MAP)?;
    let zone_map = raw(FLAG_ZONE_MAP)?;
    let blend_detail = raw(FLAG_BLEND_DETAIL)?;
    let clutter_map = raw(FLAG_CLUTTER_MAP)?;
    let zone_ids = match field(FLAG_ZONES) {
        Some(at) => {
            let mut ids = [0; 4];
            u32s(at, &mut ids)?;
            Some(ids)
        }
        None => None,
    };
    let fields = (0..32).filter(|b| flags & (1 << b) != 0).map(|b| FIELD_SIZES[b]).sum::<usize>();
    let chunk = |tag| find_chunk(data.get(4 + fields..).unwrap_or(&[]), tag, index);
    let water = chunk(TAG_WATER)?.map_or(Ok(Vec::new()), water::read)?;
    let props = chunk(TAG_CELL_PROPS)?.unwrap_or(&[]).as_chunks::<4>().0.iter().map(|&b| u32::from_le_bytes(b)).collect();
    Ok(TerrainCell {
        x: (index % CELLS_PER_SIDE) as u8,
        z: (index / CELLS_PER_SIDE) as u8,
        flags,
        heights,
        low_heights,
        layers,
        sky_ids,
        sky_weights,
        blend_map,
        colour_map,
        zone_ids,
        zone_map,
        blend_detail,
        clutter_map,
        props,
        water,
    })
}

/// The data of the first of the chunks after a cell's fields that is a `wanted`, each `[tag u32][size u32][data]`.
fn find_chunk(chunks: &[u8], wanted: u32, index: usize) -> Result<Option<&[u8]>> {
    let mut at = 0;
    while at + 8 <= chunks.len() {
        let (tag, size) = (u32_at(chunks, at)?, u32_at(chunks, at + 4)? as usize);
        let data = chunks.get(at + 8..).and_then(|rest| rest.get(..size));
        match data {
            Some(data) if tag == wanted => return Ok(Some(data)),
            None if tag == wanted => return Err(AreaError::Malformed(format!("cell {index}: a chunk runs past the cell"))),
            Some(_) => at += 8 + size,
            None => break,
        }
    }
    Ok(None)
}

/// The tile index that contains world coordinate `coord` (X or Z).
pub fn tile_index(coord: f32) -> i32 {
    (coord / TILE_SIZE).floor() as i32 + TILE_ORIGIN
}

/// The `.area` file name for tile `(tile_x, tile_z)` of a map whose files are
/// named `stem` (e.g. `CharacterSelectionLighting.3a37.area`).
pub fn tile_file_name(stem: &str, tile_x: u8, tile_z: u8) -> String {
    format!("{stem}.{tile_z:02x}{tile_x:02x}.area")
}

/// Parse a tile file name (`<stem>.<zz><xx>.area`, case-insensitive) back into
/// `(tile_x, tile_z)`. Returns `None` for other files, including the
/// low-detail `<stem>_Low.*.area` tiles.
pub fn parse_tile_file_name(stem: &str, name: &str) -> Option<(u8, u8)> {
    let lower = name.to_ascii_lowercase();
    let rest = lower.strip_prefix(&stem.to_ascii_lowercase())?;
    let hex = rest.strip_prefix('.')?.strip_suffix(".area")?;
    if hex.len() != 4 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let tile_z = u8::from_str_radix(&hex[..2], 16).ok()?;
    let tile_x = u8::from_str_radix(&hex[2..], 16).ok()?;
    Some((tile_x, tile_z))
}

/// Every prop placed in a map, read from all of its tiles in `ClientData`.
///
/// `map_asset` is the `World.tbl` `assetPath` (`Map\CharacterSelectionLighting`,
/// either slash). Props repeated across tiles are kept once, in tile order. A
/// tile that fails to read or parse is skipped with a warning, so one bad
/// tile does not hide the rest of the map. Returns an empty list if the map's
/// directory does not exist.
pub fn load_map_props(fs: &FileSystem, map_asset: &str) -> Vec<Prop> {
    let (dir, stem) = map_dir_and_stem(map_asset);
    let (dir, stem) = (dir.as_str(), stem.as_str());
    let Some(archive) = fs.archive("ClientData") else {
        log::warn!("area: no ClientData archive mounted");
        return Vec::new();
    };
    let Some(files) = archive.list_dir(dir) else {
        log::warn!("area: map directory {dir} not found");
        return Vec::new();
    };

    let mut tiles: Vec<_> = files
        .into_iter()
        .filter_map(|f| parse_tile_file_name(stem, &f.name).map(|tile| (tile, f)))
        .collect();
    tiles.sort_by_key(|&((x, z), _)| (z, x));

    let mut seen = HashSet::new();
    let mut props = Vec::new();
    for (_, file) in tiles {
        let area = match archive.read(&file).map_err(|e| e.to_string()).and_then(|bytes| {
            Area::parse(&bytes).map_err(|e| e.to_string())
        }) {
            Ok(area) => area,
            Err(e) => {
                log::warn!("area: {dir}/{}: {e}", file.name);
                continue;
            }
        };
        props.extend(area.props.into_iter().filter(|p| seen.insert(p.unique_id)));
    }
    props
}

/// A map's directory (`Map/Eastern`) and file stem (`Eastern`) from its
/// `World.tbl` `assetPath`, either slash.
pub fn map_dir_and_stem(map_asset: &str) -> (String, String) {
    let dir = map_asset.replace('\\', "/").trim_matches('/').to_string();
    let stem = dir.rsplit('/').next().unwrap_or(&dir).to_string();
    (dir, stem)
}

/// The tile `(x, z)` that contains world position `(x, z)`, or `None` outside
/// the 128 × 128 grid.
pub fn tile_at(x: f32, z: f32) -> Option<(u8, u8)> {
    let (tx, tz) = (tile_index(x), tile_index(z));
    let grid = 0..2 * TILE_ORIGIN;
    (grid.contains(&tx) && grid.contains(&tz)).then_some((tx as u8, tz as u8))
}

/// World X/Z of the corner of tile `index` (its smallest coordinate).
pub fn tile_origin(index: u8) -> f32 {
    (index as i32 - TILE_ORIGIN) as f32 * TILE_SIZE
}

/// One tile of a map, or `None` if the map has no file for it or it fails to
/// parse (logged).
pub fn load_tile(fs: &FileSystem, map_asset: &str, tile_x: u8, tile_z: u8) -> Option<Area> {
    let (dir, stem) = map_dir_and_stem(map_asset);
    let path = format!("ClientData://{dir}/{}", tile_file_name(&stem, tile_x, tile_z));
    let (archive, file) = fs.find(&path)?;
    match archive.read(&file).map_err(|e| e.to_string()).and_then(|b| Area::parse(&b).map_err(|e| e.to_string())) {
        Ok(area) => Some(area),
        Err(e) => {
            log::warn!("area: {path}: {e}");
            None
        }
    }
}

/// The `_Low` tile over ordinary tile `(tile_x, tile_z)` of a map, or `None` where the map has none: its file is named
/// by an eighth of the tile's numbers (`Eastern_Low.0607.area`).
pub fn load_low_tile(fs: &FileSystem, map_asset: &str, tile_x: u8, tile_z: u8) -> Option<Area> {
    let (dir, stem) = map_dir_and_stem(map_asset);
    let name = tile_file_name(&format!("{stem}_Low"), tile_x / LOW_TILE_SPAN, tile_z / LOW_TILE_SPAN);
    let path = format!("ClientData://{dir}/{name}");
    let (archive, file) = fs.find(&path)?;
    let area = archive.read(&file).map_err(|e| e.to_string()).and_then(|b| Area::parse(&b).map_err(|e| e.to_string()));
    area.map_err(|e| log::warn!("area: {path}: {e}")).ok()
}

/// Terrain height of a map at world `(x, z)`, or `None` where the map has no
/// tile or no heightmap.
pub fn terrain_height(fs: &FileSystem, map_asset: &str, x: f32, z: f32) -> Option<f32> {
    let (tx, tz) = tile_at(x, z)?;
    load_tile(fs, map_asset, tx, tz)?.height_at(x - tile_origin(tx), z - tile_origin(tz))
}

/// The terrain's `WorldZone.tbl` id at world `(x, z)` ([`Area::zone_at`]), loading the tile; 0 where none.
pub fn terrain_zone(fs: &FileSystem, map_asset: &str, x: f32, z: f32) -> u32 {
    tile_at(x, z)
        .and_then(|(tx, tz)| load_tile(fs, map_asset, tx, tz).map(|a| a.zone_at(x - tile_origin(tx), z - tile_origin(tz))))
        .unwrap_or(0)
}

/// Read a NUL-terminated UTF-16LE string starting at `at`.
fn read_utf16z(b: &[u8], at: usize) -> Result<String> {
    let mut units = Vec::new();
    let mut i = at;
    loop {
        let u = u16_at(b, i)?;
        if u == 0 {
            break;
        }
        units.push(u);
        i += 2;
    }
    Ok(String::from_utf16_lossy(&units))
}

fn u16_at(b: &[u8], at: usize) -> Result<u16> {
    b.get(at..at + 2)
        .map(|s| u16::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| AreaError::Malformed(format!("read past end at 0x{at:X}")))
}

fn u32_at(b: &[u8], at: usize) -> Result<u32> {
    b.get(at..at + 4)
        .map(|s| u32::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| AreaError::Malformed(format!("read past end at 0x{at:X}")))
}

fn f32_at(b: &[u8], at: usize) -> Result<f32> {
    u32_at(b, at).map(f32::from_bits)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A prop record's fields for building a synthetic `PROp` block.
    struct Rec {
        id: u32,
        model_type: u32,
        path: &'static str,
        scale: f32,
        rotation: [f32; 4],
        position: [f32; 3],
    }

    fn prop_block(recs: &[Rec]) -> Vec<u8> {
        let mut heap = Vec::new();
        let heap_start = 4 + recs.len() * PROP_RECORD_SIZE;
        let mut block = (recs.len() as u32).to_le_bytes().to_vec();
        for rec in recs {
            let mut r = vec![0u8; PROP_RECORD_SIZE];
            let path_offset = if rec.path.is_empty() {
                0
            } else {
                let offset = heap_start + heap.len();
                for unit in rec.path.encode_utf16().chain([0]) {
                    heap.extend_from_slice(&unit.to_le_bytes());
                }
                offset as u32
            };
            r[0..4].copy_from_slice(&rec.id.to_le_bytes());
            r[0x10..0x14].copy_from_slice(&rec.model_type.to_le_bytes());
            r[0x14..0x18].copy_from_slice(&path_offset.to_le_bytes());
            r[0x1C..0x20].copy_from_slice(&rec.scale.to_le_bytes());
            for (i, v) in rec.rotation.iter().enumerate() {
                r[0x20 + i * 4..0x24 + i * 4].copy_from_slice(&v.to_le_bytes());
            }
            for (i, v) in rec.position.iter().enumerate() {
                r[0x30 + i * 4..0x34 + i * 4].copy_from_slice(&v.to_le_bytes());
            }
            r[0x50..0x54].copy_from_slice(&0xFF7F_7F7Fu32.to_le_bytes());
            r[0x54..0x58].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
            block.extend_from_slice(&r);
        }
        block.extend_from_slice(&heap);
        block
    }

    fn area_file(blocks: &[(u32, Vec<u8>)]) -> Vec<u8> {
        let mut out = MAGIC.to_le_bytes().to_vec();
        out.extend_from_slice(&0u32.to_le_bytes());
        for (tag, data) in blocks {
            out.extend_from_slice(&tag.to_le_bytes());
            out.extend_from_slice(&(data.len() as u32).to_le_bytes());
            out.extend_from_slice(data);
        }
        out
    }

    const TAG_CURT: u32 = 0x4355_5254; // "CURT"

    /// One `CHNK` cell entry: `skip` indices after the previous cell, `data`
    /// starting with the flags word.
    fn cell_entry(skip: u8, data: &[u8]) -> Vec<u8> {
        let mut out = ((skip as u32) << 24 | data.len() as u32).to_le_bytes().to_vec();
        out.extend_from_slice(data);
        out
    }

    /// Raw heights where vertex `(vx, vz)` (border at -1 / 17) is `f(vx, vz)`.
    fn heightmap(f: impl Fn(i32, i32) -> f32) -> Vec<u8> {
        let mut out = Vec::new();
        for vz in -1..18 {
            for vx in -1..18 {
                let raw = ((f(vx, vz) + 2048.0) * 8.0).round() as u16;
                out.extend_from_slice(&raw.to_le_bytes());
            }
        }
        out
    }

    #[test]
    fn rejects_short_and_bad_signature() {
        assert!(matches!(Area::parse(&[0u8; 4]), Err(AreaError::TooShort(4))));
        assert!(matches!(Area::parse(&[0u8; 8]), Err(AreaError::BadSignature)));
    }

    #[test]
    fn a_prop_has_a_guid_beside_its_records_id() {
        let rec = Rec { id: 4, model_type: 0, path: "a.m3", scale: 1.0, rotation: [0.0, 0.0, 0.0, 1.0], position: [0.0; 3] };
        let mut block = prop_block(&[rec]);
        block[4 + 0x5C..4 + 0x60].copy_from_slice(&7_150_774u32.to_le_bytes());
        let prop = Area::parse(&area_file(&[(TAG_PROP, block)])).unwrap().props.remove(0);
        assert_eq!((prop.unique_id, prop.guid), (4, 7_150_774));
    }

    #[test]
    fn a_prop_flagged_out_or_wholly_shaded_casts_no_shadow() {
        let read = |flags: u32, sunlight: u16| {
            let rec =
                Rec { id: 1, model_type: 0, path: "a.m3", scale: 1.0, rotation: [0.0; 4], position: [0.0; 3] };
            let mut block = prop_block(&[rec]);
            block[4 + 0x44..4 + 0x48].copy_from_slice(&flags.to_le_bytes());
            block[4 + 0x54..4 + 0x56].copy_from_slice(&sunlight.to_le_bytes());
            Area::parse(&area_file(&[(TAG_PROP, block)])).unwrap().props.remove(0)
        };
        assert_eq!(read(0x24, 65535).sunlight, 1.0);
        assert!(read(0x24, 65535).casts_shadow());
        assert!(read(0, 1).casts_shadow());
        assert!(!read(0, 0).casts_shadow());
        assert!(!read(0x80, 65535).casts_shadow());
    }

    #[test]
    fn a_props_colour_has_its_groups_in_it() {
        let rec = |id, model_type, path| Rec { id, model_type, path, scale: 1.0, rotation: [0.0, 0.0, 0.0, 1.0], position: [0.0; 3] };
        let mut block = prop_block(&[rec(1, 0, "lamp.m3"), rec(2, 4, "")]);
        // The lamp, of group 2, in the colour of one over the tutorial's platform; its group half as bright and as opaque.
        for (record, parent, colour) in [(0, 2u32, 0xFF15_202Bu32), (1, 0, 0x7F40_4040)] {
            let at = 4 + record * PROP_RECORD_SIZE;
            block[at + 4..at + 8].copy_from_slice(&parent.to_le_bytes());
            block[at + 0x50..at + 0x54].copy_from_slice(&u32::to_le_bytes(colour));
        }
        let lamp = Area::parse(&area_file(&[(TAG_PROP, block)])).unwrap().props.remove(0);
        for (have, want) in lamp.colour.iter().zip([0.083, 0.126, 0.169, 0.498]) {
            assert!((have - want).abs() < 1e-3, "{:?}", lamp.colour);
        }
    }

    #[test]
    fn reads_props_and_skips_other_blocks() {
        // Mirrors the login planet tile (CharacterSelectionLighting.3a37.area).
        let props = prop_block(&[
            Rec {
                id: 0xDD37,
                model_type: 0,
                path: r"Art\Sky\NightSky\Sky_Night_StarBase_000.m3",
                scale: 4.809,
                rotation: [0.0, 0.0, 0.0, 1.0],
                position: [-4369.383, -879.691, -2812.369],
            },
            Rec {
                id: 0x1_5D37,
                model_type: 0,
                path: r"Art\Prop\Natural\Planet\PRP_Planet_All_000.m3",
                scale: 1.0,
                rotation: [0.0, 0.0, -0.1175, 0.993],
                position: [-4369.481, -879.248, -2812.365],
            },
            Rec {
                id: 7,
                model_type: 4,
                path: "",
                scale: 1.0,
                rotation: [0.0, 0.0, 0.0, 1.0],
                position: [0.0; 3],
            },
        ]);
        let bytes = area_file(&[(TAG_CURT, vec![1, 2, 3]), (TAG_PROP, props)]);
        let area = Area::parse(&bytes).expect("parses");
        assert_eq!(area.props.len(), 3);

        let planet = &area.props[1];
        assert_eq!(planet.unique_id, 0x1_5D37);
        assert_eq!(planet.model_type, ModelType::M3);
        assert_eq!(planet.path, r"Art\Prop\Natural\Planet\PRP_Planet_All_000.m3");
        assert_eq!(
            planet.qualified_path().as_deref(),
            Some("ClientData://Art/Prop/Natural/Planet/PRP_Planet_All_000.m3")
        );
        assert_eq!(planet.rotation, [0.0, 0.0, -0.1175, 0.993]);
        assert_eq!(planet.position, [-4369.481, -879.248, -2812.365]);
        assert_eq!(area.props[0].scale, 4.809);

        let group = &area.props[2];
        assert_eq!(group.model_type, ModelType::None);
        assert!(group.path.is_empty());
        assert_eq!(group.qualified_path(), None);
    }

    #[test]
    fn a_group_s_members_are_put_into_the_world() {
        // A group and one of its hedges, as in `Map\Western`'s tile 3e39.
        let mut props = prop_block(&[
            Rec {
                id: 0x041F_5F39,
                model_type: 4,
                path: "",
                scale: 1.0,
                rotation: [0.0, -0.0423, 0.0, 0.9991],
                position: [-3344.436, -892.826, -783.129],
            },
            Rec {
                id: 0x041F_9F39,
                model_type: 0,
                path: r"Art\Prop\Hedge.m3",
                scale: 1.0,
                rotation: [0.0, -0.712, 0.0, 0.702],
                position: [0.111, 0.332, 1.932],
            },
        ]);
        // The member's `+0x04` names its group.
        let member = 4 + PROP_RECORD_SIZE;
        props[member + 4..member + 8].copy_from_slice(&0x041F_5F39u32.to_le_bytes());
        let area = Area::parse(&area_file(&[(TAG_PROP, props)])).expect("parses");
        let (group, hedge) = (&area.props[0], &area.props[1]);
        assert_eq!((group.parent, hedge.parent), (0, 0x041F_5F39));
        // Two metres along the group's Z, which is turned a little about Y.
        for (got, want) in hedge.position.iter().zip([-3344.49, -892.49, -781.19]) {
            assert!((got - want).abs() < 0.02, "{:?}", hedge.position);
        }
        // Both turns add up: about -90.8 and -4.8 degrees about Y.
        let angle = 2.0 * hedge.rotation[1].atan2(hedge.rotation[3]).to_degrees();
        assert!((angle + 95.6).abs() < 0.5, "{angle}");
        assert_eq!(group.position, [-3344.436, -892.826, -783.129]);
    }

    #[test]
    fn a_group_inside_a_group_goes_through_both() {
        let rec = |id, model_type, path, position| Rec { id, model_type, path, scale: 1.0, rotation: [0.0, 0.0, 0.0, 1.0], position };
        // The member comes first in the block, its group next and the outer group last.
        let mut props = prop_block(&[
            rec(3, 0, r"Art\Prop\Bench.m3", [1.0, 0.0, 0.0]),
            rec(2, 4, "", [0.0, 5.0, 0.0]),
            rec(1, 4, "", [100.0, 0.0, 200.0]),
        ]);
        for (record, parent) in [(0usize, 2u32), (1, 1)] {
            let at = 4 + record * PROP_RECORD_SIZE + 4;
            props[at..at + 4].copy_from_slice(&parent.to_le_bytes());
        }
        let area = Area::parse(&area_file(&[(TAG_PROP, props)])).expect("parses");
        assert_eq!(area.props[1].position, [100.0, 5.0, 200.0]);
        assert_eq!(area.props[0].position, [101.0, 5.0, 200.0]);
    }

    #[test]
    fn rejects_overrunning_blocks_and_tables() {
        let mut bytes = area_file(&[(TAG_PROP, vec![0; 8])]);
        bytes[12..16].copy_from_slice(&100u32.to_le_bytes()); // block size past the end
        assert!(matches!(Area::parse(&bytes), Err(AreaError::Malformed(_))));

        let mut block = 5u32.to_le_bytes().to_vec(); // 5 records claimed, none present
        block.extend_from_slice(&[0; 16]);
        let bytes = area_file(&[(TAG_PROP, block)]);
        assert!(matches!(Area::parse(&bytes), Err(AreaError::Malformed(_))));
    }

    #[test]
    fn a_structure_s_record_carries_its_dressing_and_details() {
        let read = |model_type: u32, dressing: u32| {
            let rec =
                Rec { id: 1, model_type, path: "a", scale: 1.0, rotation: [0.0, 0.0, 0.0, 1.0], position: [0.0; 3] };
            let mut block = prop_block(&[rec]);
            let at = block.len() as u32;
            block[4 + 0x18..4 + 0x1C].copy_from_slice(&at.to_le_bytes());
            block[4 + 0x60..4 + 0x64].copy_from_slice(&dressing.to_le_bytes());
            for v in [2u32, 2, 0, 0x3B55_F8A9, 0, 0x04EC_49A9, 2280] {
                block.extend_from_slice(&v.to_le_bytes());
            }
            Area::parse(&area_file(&[(TAG_PROP, block)])).unwrap().props.remove(0)
        };
        let building = read(3, 1);
        assert_eq!((building.model_type, building.dressing), (ModelType::Dgn, Some(1)));
        let details =
            [Detail { kind: 2, key: 0, value: 0x3B55_F8A9 }, Detail { kind: 0, key: 0x04EC_49A9, value: 2280 }];
        assert_eq!(building.details, details);
        assert_eq!(read(3, u32::MAX).dressing, None);
        let structure = read(1, 0);
        assert_eq!((structure.dressing, structure.details.len()), (None, 2));
        let model = read(0, 0);
        assert_eq!((model.dressing, model.details.len()), (None, 0));
    }

    #[test]
    fn rejects_path_offset_inside_the_table() {
        let mut block = prop_block(&[Rec {
            id: 1,
            model_type: 0,
            path: "a.m3",
            scale: 1.0,
            rotation: [0.0, 0.0, 0.0, 1.0],
            position: [0.0; 3],
        }]);
        block[4 + 0x14..4 + 0x18].copy_from_slice(&8u32.to_le_bytes());
        let bytes = area_file(&[(TAG_PROP, block)]);
        assert!(matches!(Area::parse(&bytes), Err(AreaError::Malformed(_))));
    }

    #[test]
    fn tile_indices_match_the_login_map() {
        // Login.lua's tPlanetPosition lies in tile file 3a37 (Z 0x3a, X 0x37).
        assert_eq!(tile_index(-4369.47), 0x37);
        assert_eq!(tile_index(-2812.23), 0x3A);
        // The origin sits on the corner of tiles 0x3f and 0x40.
        assert_eq!(tile_index(0.0), 0x40);
        assert_eq!(tile_index(-0.1), 0x3F);
        assert_eq!(
            tile_file_name("CharacterSelectionLighting", 0x37, 0x3A),
            "CharacterSelectionLighting.3a37.area"
        );
    }

    #[test]
    fn parses_tile_file_names() {
        let stem = "CharacterSelectionLighting";
        assert_eq!(
            parse_tile_file_name(stem, "CharacterSelectionLighting.3a37.area"),
            Some((0x37, 0x3A))
        );
        assert_eq!(parse_tile_file_name("Western", "western.2443.area"), Some((0x43, 0x24)));
        assert_eq!(
            parse_tile_file_name(stem, "CharacterSelectionLighting_Low.0606.area"),
            None
        );
        assert_eq!(parse_tile_file_name(stem, "CharacterSelectionLighting.3a37.tex"), None);
        assert_eq!(parse_tile_file_name(stem, "CharacterSelectionLighting.3g37.area"), None);
    }

    #[test]
    fn reads_terrain_cells() {
        // Cell 0: heights rising 1 unit per vertex along X, then layers, then
        // (after an unread 4-byte field 5) sky ids and weights, plus 12 trailing
        // bytes as the real cells have. Cell 18 (x 2, z 1): sky only.
        let mut c0 = (0b1110_0011u32).to_le_bytes().to_vec();
        c0.extend(heightmap(|vx, _| vx as f32));
        for id in [138u32, 540, 0, 0] {
            c0.extend_from_slice(&id.to_le_bytes());
        }
        c0.extend_from_slice(&[0; 4]);
        for i in 0..16u32 {
            c0.extend_from_slice(&(if i == 0 { 375u32 } else { 0 }).to_le_bytes());
        }
        c0.extend_from_slice(&[255; 16]);
        c0.extend_from_slice(&[0xAA; 12]);

        let mut c18 = (0xC0u32).to_le_bytes().to_vec();
        c18.extend_from_slice(&[0; 64]);
        c18.extend_from_slice(&[7; 16]);

        let mut block = cell_entry(0, &c0);
        block.extend(cell_entry(17, &c18));
        let area = Area::parse(&area_file(&[(TAG_CHUNK, block)])).expect("parses");

        assert_eq!(area.cells.len(), 2);
        let cell = &area.cells[0];
        assert_eq!((cell.x, cell.z), (0, 0));
        assert_eq!(cell.layers, Some([138, 540, 0, 0]));
        assert_eq!(cell.sky_ids.unwrap()[0], 375);
        assert_eq!(cell.sky_weights, Some([255; 16]));
        assert_eq!(cell.vertex_height(-1, 5), Some(-1.0));
        assert_eq!(cell.vertex_height(16, 0), Some(16.0));
        assert_eq!(cell.vertex_height(18, 0), None);

        let sky = area.cell(2, 1).expect("cell 18");
        assert_eq!(sky.heights, None);
        assert_eq!(sky.layers, None);
        assert_eq!(sky.sky_weights, Some([7; 16]));

        // Tile-local lookups land in cell 0; 2 units per vertex.
        assert_eq!(area.height_at(5.0, 9.0), Some(2.5));
        assert_eq!(area.height_at(32.0, 0.0), None); // cell (1, 0) has no data
        assert_eq!(area.height_at(-1.0, 0.0), None);
    }

    #[test]
    fn interpolates_on_the_quad_triangles() {
        let cell = TerrainCell {
            x: 0,
            z: 0,
            flags: 1,
            // Only vertex (1, 1) is raised: the far corner of quad (0, 0).
            heights: Some(
                heightmap(|vx, vz| if (vx, vz) == (1, 1) { 4.0 } else { 0.0 })
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|&b| u16::from_le_bytes(b))
                    .collect(),
            ),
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
        // The centre weighs the flat diagonal (0 → 0) at 1 and the steep one
        // (0 → 4) at 1/17: (4/17 · 1/2) / (18/17) = 1/9.
        let close = |a: Option<f32>, b: f32| (a.unwrap() - b).abs() < 1e-5;
        assert!(close(cell.quad_centre_height(0, 0), 1.0 / 9.0));
        assert!(close(cell.height_at(1.0, 1.0), 1.0 / 9.0));
        // Corners are the vertices; the middle of the −z edge stays on the
        // flat corners (0, 0) and (1, 0).
        assert!(close(cell.height_at(2.0, 2.0), 4.0));
        assert!(close(cell.height_at(0.0, 0.0), 0.0));
        assert!(close(cell.height_at(1.0, 0.0), 0.0));
        // Halfway from the centre to the raised corner, on a fan edge.
        assert!(close(cell.height_at(1.5, 1.5), (1.0 / 9.0 + 4.0) / 2.0));
        // The far edge of the cell is its own last vertex row, not the border.
        assert_eq!(cell.height_at(32.0, 32.0), Some(0.0));
        assert!(!cell.quad_is_hole(0, 0));
    }

    #[test]
    fn masks_the_hole_bit() {
        assert_eq!(decode_height(0x8000 | 16_384), decode_height(16_384));
        assert_eq!(decode_height(16_384), 0.0);
        assert!(is_hole(0x8000) && !is_hole(0x7FFF));
    }

    #[test]
    fn locates_the_colour_and_blend_maps_past_other_fields() {
        // Bits 1 (layers), 9 (2178), 13 (colour), 16 (4096) and 17 (blend):
        // each field filled with its bit number.
        let flags: u32 = (1 << 1) | (1 << 9) | (1 << 13) | (1 << 16) | (1 << 17);
        let mut c = flags.to_le_bytes().to_vec();
        for bit in [1usize, 9, 13, 16, 17] {
            c.extend(std::iter::repeat_n(bit as u8, FIELD_SIZES[bit]));
        }
        c.extend_from_slice(&[0xEE; 8]); // trailing sub-chunks, not read
        let area = Area::parse(&area_file(&[(TAG_CHUNK, cell_entry(0, &c))])).expect("parses");
        let cell = &area.cells[0];
        let colour = cell.colour_map.as_deref().expect("colour map");
        let blend = cell.blend_map.as_deref().expect("blend map");
        assert_eq!((colour.len(), blend.len()), (4624, 2312));
        assert!(colour.iter().all(|&b| b == 13));
        assert!(blend.iter().all(|&b| b == 17));
        // 17 × 17 blocks of 16 and 8 bytes: 68 texels a side.
        assert_eq!(colour.len(), (CELL_MAP_SIDE / 4).pow(2) * 16);
        assert_eq!(blend.len(), (CELL_MAP_SIDE / 4).pow(2) * 8);
    }

    #[test]
    fn finds_the_props_and_the_water_past_a_cells_fields() {
        // One 16-byte field (bit 1), then the chunks: the ids of its props, the water.
        let mut c = (1u32 << 1).to_le_bytes().to_vec();
        c.extend([0; 16]);
        let sheet = water::tests::square(64.0, -5.0, 32.0);
        for (tag, data) in [(TAG_CELL_PROPS, vec![1; 12]), (TAG_WATER, sheet.clone())] {
            c.extend(tag.to_le_bytes());
            c.extend((data.len() as u32).to_le_bytes());
            c.extend(data);
        }
        let read = |c: &[u8]| Area::parse(&area_file(&[(TAG_CHUNK, cell_entry(33, c))]));
        let area = read(&c).expect("parses");
        let cell = &area.cells[0];
        assert_eq!((cell.x, cell.z, cell.water.len()), (1, 2, 1));
        assert_eq!(cell.props, [0x0101_0101; 3]);
        assert_eq!(cell.water_height(68.0, 36.0), Some(-5.0));
        assert_eq!(cell.water_height(63.0, 36.0), None);
        // Cut short, it is not the cell the file promises.
        assert!(read(&c[..c.len() - 4]).is_err());
    }

    #[test]
    fn rejects_overrunning_cells() {
        let mut block = cell_entry(0, &1u32.to_le_bytes()); // heightmap flag, no data
        assert!(matches!(
            Area::parse(&area_file(&[(TAG_CHUNK, block.clone())])),
            Err(AreaError::Malformed(_))
        ));
        block = (100u32).to_le_bytes().to_vec(); // claims 100 bytes, has none
        assert!(matches!(Area::parse(&area_file(&[(TAG_CHUNK, block)])), Err(AreaError::Malformed(_))));
        block = cell_entry(255, &0u32.to_le_bytes());
        block.extend(cell_entry(5, &0u32.to_le_bytes())); // index 261
        assert!(matches!(Area::parse(&area_file(&[(TAG_CHUNK, block)])), Err(AreaError::Malformed(_))));
    }

    #[test]
    fn tiles_and_origins() {
        assert_eq!(tile_at(-4369.47, -2812.23), Some((0x37, 0x3A)));
        assert_eq!(tile_at(0.0, -32768.0), Some((0x40, 0)));
        assert_eq!(tile_at(32768.0, 0.0), None);
        assert_eq!(tile_origin(0x40), 0.0);
        assert_eq!(tile_origin(0x37), -4608.0);
    }

    #[test]
    fn zone_map_picks_the_slot_under_the_point() {
        let mut map = vec![0u8; ZONE_MAP_SIDE * ZONE_MAP_SIDE];
        // Sample (x 40, z 3) names slot 2; bits other than 3..4 are ignored.
        map[3 * ZONE_MAP_SIDE + 40] = (2 << 3) | 0x87;
        let mut cell = TerrainCell {
            x: 1,
            z: 0,
            flags: FLAG_ZONES | FLAG_ZONE_MAP,
            heights: None,
            layers: None,
            low_heights: None,
            sky_ids: None,
            sky_weights: None,
            blend_map: None,
            colour_map: None,
            zone_ids: Some([11, 22, 33, 0]),
            zone_map: Some(map.into_boxed_slice()),
            blend_detail: None,
            clutter_map: None,
            props: Vec::new(),
            water: Vec::new(),
        };
        assert_eq!(cell.zone_at(20.2, 1.7), 33);
        assert_eq!(cell.zone_at(19.9, 1.7), 11);
        assert_eq!(cell.zone_at(32.0, 32.0), 11, "the far edge clamps to the last sample");
        let area = Area { props: Vec::new(), cells: vec![cell.clone()] };
        assert_eq!(area.zone_at(32.0 + 20.2, 1.7), 33);
        assert_eq!(area.zone_at(1.0, 1.0), 0, "no cell there");
        cell.zone_map = None;
        assert_eq!(cell.zone_at(20.2, 1.7), 11, "without a map, slot 0");
        cell.zone_ids = None;
        assert_eq!(cell.zone_at(20.2, 1.7), 0);
    }
}
