//! The baked nav grid and its in-place reader.
//!
//! A world is cut in **tiles** of 16 m, a quarter of the client's 32 m sub-cells (global index = floor(world / 16) + 2048),
//! each of 32 x 32 **cells** of 0.5 m. A cell's column holds one or more **floors**: the top of a solid span with the
//! open space above it up to the next solid (`ceil`; the sky for the top one). Floors are what bots and creatures stand
//! on (when walkable) and what line of sight passes through (the open space). A **terrain tile** has the terrain only:
//! its 9 x 9 height samples (2 m) and a class per cell. A **layered tile** has structure geometry too: the cells it
//! touches (its "complex" columns) carry their own floor lists (terrain included); the others are terrain cells.
//!
//! ```text
//! blob   0  "NAVG", version u32, x0 i32, z0 i32 (global tile of (0, 0)), w u32, h u32, tiles u32, regions u32,
//!        32  edges u32, step f32 (the highest ledge a step takes), index offset u64, data offset u64, region offset u64, edge offset u64, 72..96 reserved
//! index  w x h u32: 0 = no tile, else (tile offset from the data start) / 8 + 1
//! tile   0 kind u8 (0 terrain, 1 layered), hmode u8 (0 no terrain, 1 u8 eighths from hbase, 3 u8 quarters, 2 u16),
//!        2 regions u16, 4 first region u32, 8 hbase u16, 10 uniform class u8 (0xFF = class map follows), 11 region map
//!        bits u8 (0 none, 2, 4, 8; the top code = no region), 12 complex columns u16, 14 entries u16, 16 heights
//!        9 x 9, then [class map 256 B: 2 bits a cell; 3 = no terrain there] [region map: bits a cell]
//!        [complex (8-aligned): column bitmap 16 x u64 (bit c % 64 of word c / 64: cell c has floors of its own),
//!        rank 16 x u16 (complex columns before each word), first entry u16 x (n + 1), entries x 5 B: top u16 (bit 15:
//!        EDGE), ceil u8 (quarters above the top, 255 = sky), region u8 (0xFF not walkable, 0xFE walkable in no
//!        region, else its region: WALK), low u8 (eighths the walkable surface goes down below its top)]   (2-aligned parts; tiles 8-aligned)
//! region 16 B: y f32 (its representative's floor), tile u32 (index), first edge u32, edges u16, cell u16 (the
//!        representative cell: x and z are its centre)
//! edge   4 B: region u32 (the cost is the distance between the representatives, at least 1 m: [`edge_cost`])
//! ```
//! Heights are `q = (y + 2048) x 8` (0.125 m), as the client's samples (15 bits: a floor's top leaves bit 15 for EDGE);
//! a ceiling of `0xFFFF` is the sky.
//!
//! Version 3 keeps how far each floor's surface goes down in its cell, which tells a slope from a ledge ([`step_ok`]),
//! and marks the cells without terrain in the class map.

pub const MAGIC: &[u8; 4] = b"NAVG";
pub const VERSION: u32 = 3;
pub const HEADER_LEN: usize = 96;
pub const TILE: f32 = 16.0;
pub const CELLS: usize = 32;
/// A cell's side (m). The mover is 0.8 m across: at 1 m a doorway of 2 m can be missed, and a wall's cells taken up
/// much of the ground beside it.
pub const CELL: f32 = TILE / CELLS as f32;
/// The global index of the tile whose corner is the world's origin.
pub const ORIGIN: i32 = 2048;
pub const SAMPLES: usize = 9;
pub const TILE_HDR: usize = 16;
pub const REGION_LEN: usize = 16;
pub const EDGE_LEN: usize = 4;
/// The column bitmap and its rank table of a layered tile.
pub const BITMAP_LEN: usize = 128;
pub const RANK_LEN: usize = 32;
/// A floor entry's region byte: not walkable / walkable in no region (its tile's 254 regions were used up).
pub const REG_BLOCKED: u8 = 0xFF;
pub const REG_NONE: u8 = 0xFE;
/// A floor entry's top: bit 15 is the EDGE class.
pub const TOP_EDGE: u16 = 0x8000;
/// A ceiling of open sky.
pub const SKY: u16 = 0xFFFF;
/// No region (a cell that is not a walkable floor).
pub const NO_REGION: u8 = 0xFF;
/// The most floors a column keeps (the layer of a node is 5 bits).
pub const MAX_LAYERS: usize = 31;

/// Cell class bits.
pub const WALK: u8 = 1;
/// A walkable floor next to one that is not (paths keep off it when they can).
pub const EDGE: u8 = 2;
/// The class of a cell with no terrain (a hole, or none in the map).
pub const NO_GROUND: u8 = 3;

/// The agent's height: the box the client's mover is given for the player (`Mover::new` in the client's
/// `collision.rs`, whose numbers these are; a test there compares them).
pub const AGENT_H: f32 = 1.8;
/// The highest ledge the agent steps onto: a third of its height (`FUN_1407ba0d0`).
pub const STEP: f32 = AGENT_H / 3.0;
/// The highest ledge it steps onto at most angles: it slides along one it meets at an angle instead where that takes it
/// as far (tried with the client's mover at its run: 0.7 m head on, 0.42 at 30 degrees off, 0.13 at 60).
pub const EASY_STEP: f32 = 0.42;
/// The steepest walkable surface (the controller's static friction, `tan 50` degrees, `FUN_1403a25c0`), and the most
/// one step may climb: a cell of it, 0.6 m (0.84 to the cell across the corner), or a ledge, and the eighths.
pub const MAX_SLOPE_DEG: f32 = 50.0;
/// The steepest one it walks up without trouble: above it the controller's grip leaves a run up next to no speed, and
/// what it slides on it does not stop on (the kinetic friction, `tan 45` degrees).
pub const EASY_SLOPE_DEG: f32 = 45.0;
pub const CLIMB: f32 = 0.75;
pub const CLIMB_DIAG: f32 = 1.0;

/// How far the middle of the `k`th cell of a tile's row or column lies from the tile's corner.
#[inline]
pub fn mid(k: usize) -> f32 {
    (k as f32 + 0.5) * CELL
}

#[inline]
pub fn q_of(y: f32) -> u16 {
    ((y + 2048.0) * 8.0).round().clamp(0.0, 65534.0) as u16
}

#[inline]
pub fn y_of(q: u16) -> f32 {
    if q == SKY { f32::INFINITY } else { q as f32 / 8.0 - 2048.0 }
}

/// A ceiling stored as quarters above its floor (255 = the sky).
#[inline]
pub fn ceil_of(top: f32, d: u8) -> f32 {
    if d == 255 { f32::INFINITY } else { top + d as f32 * 0.25 }
}

/// The stored form of a ceiling over `top` (rounded down: never more room than there is; 63.5 m at most).
#[inline]
pub fn ceil_code(top: f32, ceil: f32) -> u8 {
    if ceil.is_infinite() { 255 } else { ((ceil - top) / 0.25).floor().clamp(0.0, 254.0) as u8 }
}

#[inline]
pub fn rd16(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}

#[inline]
pub fn rd32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

#[inline]
fn rdf(b: &[u8], o: usize) -> f32 {
    f32::from_bits(rd32(b, o))
}

#[inline]
fn rd64(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3], b[o + 4], b[o + 5], b[o + 6], b[o + 7]])
}

/// The height of the ledge between the surfaces of two floors next to each other, zero or less with none: a slope goes on
/// in the next cell where it ended in this one, a ledge leaves a gap.
#[inline]
pub fn ledge(f: &Floor, g: &Floor) -> f32 {
    f.low.max(g.low) - f.high.min(g.high)
}

/// Whether a step from floor `f` to a neighbour's `g` is walkable: no more climb than the steepest slope has, no ledge
/// between the two surfaces higher than `step` ([`STEP`] at most), and the agent's height free over both (the rule of the bake's regions
/// and of every search).
#[inline]
pub fn step_ok(f: &Floor, g: &Floor, diag: bool, step: f32) -> bool {
    let climb = if diag { CLIMB_DIAG } else { CLIMB };
    // (Heights are in eighths.)
    (g.top - f.top).abs() <= climb && ledge(f, g) <= step + 0.07 && f.ceil.min(g.ceil) - f.top.max(g.top) >= AGENT_H
}

/// The bilinear blend of four samples (i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1) at (u, v) in the square.
#[inline]
pub fn blend(q: [u16; 4], u: f32, v: f32) -> f32 {
    let h = |q: u16| q as f32 / 8.0 - 2048.0;
    let (a, b, c, d) = (h(q[0]), h(q[1]), h(q[2]), h(q[3]));
    (a + (b - a) * u) + ((c + (d - c) * u) - (a + (b - a) * u)) * v
}

/// How much the blend of four samples rises over half a cell along x and half along z from (u, v) of their 2 m square:
/// what a cell round that point reaches above and below it.
#[inline]
pub fn half_cell_rise(q: [u16; 4], u: f32, v: f32) -> f32 {
    let [a, b, c, d] = q.map(|q| q as f32 / 8.0);
    let (dx, dz) = ((b - a) * (1.0 - v) + (d - c) * v, (c - a) * (1.0 - u) + (d - b) * u);
    (dx.abs() + dz.abs()) * (CELL / 4.0)
}

/// One floor of a column.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Floor {
    pub top: f32,
    pub ceil: f32,
    /// How far down and up its surface goes in the cell (a terrain cell's `top` is its centre's height, a structure
    /// floor's the highest point).
    pub low: f32,
    pub high: f32,
    pub cls: u8,
    pub region: u8,
    pub layer: u8,
}

impl Floor {
    #[inline]
    pub fn walkable(&self) -> bool {
        self.cls & WALK != 0
    }
}

/// A node: a floor of a cell. `tile` is the tile's index in the grid (z * w + x).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Node {
    pub tile: u32,
    pub cell: u16,
    pub layer: u8,
}

impl Node {
    #[inline]
    pub fn key(self) -> u64 {
        (self.tile as u64) << 16 | (self.cell as u64) << 5 | self.layer as u64
    }

    #[inline]
    pub fn from_key(k: u64) -> Node {
        Node { tile: (k >> 16) as u32, cell: ((k >> 5) & 0x3FF) as u16, layer: (k & 31) as u8 }
    }
}

/// A region (the walkable cells of a tile connected inside it) and its representative.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Region {
    pub pos: [f32; 3],
    pub tile: u32,
    pub cell: u16,
    pub first_edge: u32,
    pub edges: u16,
}

/// Bytes per floor entry.
pub const ENTRY_LEN: usize = 5;

/// A region edge's cost: the distance between the two representatives, at least 1 m (the bake's rule, computed again
/// by the reader instead of stored).
#[inline]
pub fn edge_cost(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt().max(1.0)
}

/// A floor entry's class and region from its stored top and region byte.
#[inline]
pub fn entry_class(top_raw: u16, reg: u8) -> (u8, u8) {
    let edge = if top_raw & TOP_EDGE != 0 { EDGE } else { 0 };
    match reg {
        REG_BLOCKED => (0, NO_REGION),
        REG_NONE => (WALK | edge, NO_REGION),
        r => (WALK | edge, r),
    }
}

/// The nav grid of one world (shared bytes, read in place: a pack's own buffer or mapping, or a blob of its own).
#[derive(Clone)]
pub struct Nav {
    b: crate::Blob,
    base: usize,
    len: usize,
    pub x0: i32,
    pub z0: i32,
    pub w: u32,
    pub h: u32,
    pub tiles: u32,
    pub regions: u32,
    pub edges: u32,
    /// The highest ledge a step takes.
    pub step: f32,
    index: usize,
    data: usize,
    region: usize,
    edge: usize,
    /// The wall clearance field, filled a tile at a time (`crate::clear`), shared by the grid's clones.
    clear: std::sync::Arc<crate::clear::Clearance>,
    /// The boundary cells of the grid's parts, filled a tile at a time ([`Boundary`]), shared by the grid's clones.
    boundary: std::sync::Arc<Boundary>,
}

impl std::fmt::Debug for Nav {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Nav({} x {} tiles at ({}, {}), {} tiles, {} regions, {} edges, {} bytes)", self.w, self.h, self.x0, self.z0, self.tiles, self.regions, self.edges, self.b.len())
    }
}

/// A tile's header fields.
#[derive(Debug, Clone, Copy)]
pub struct TileRef {
    pub index: u32,
    pub tx: i32,
    pub tz: i32,
    off: usize,
    pub kind: u8,
    hmode: u8,
    pub nregions: u16,
    pub first_region: u32,
    hbase: u16,
    uniform: u8,
    rbits: u8,
    ncomplex: u16,
    cls_off: usize,
    reg_off: usize,
    bits_off: usize,
    rank_off: usize,
    starts_off: usize,
    ent_off: usize,
}

impl Nav {
    pub fn from_bytes(b: impl Into<crate::Blob>) -> Result<Nav, String> {
        let b: crate::Blob = b.into();
        let len = b.len();
        Nav::within(b, 0, len)
    }

    /// The grid at `base..base + len` of a shared buffer (a pack's section): no copy.
    pub fn within(b: crate::Blob, base: usize, len: usize) -> Result<Nav, String> {
        if base.checked_add(len).is_none_or(|e| e > b.len()) || len < HEADER_LEN || &b[base..base + 4] != MAGIC {
            return Err("not a nav grid".into());
        }
        if rd32(&b, base + 4) != VERSION {
            return Err(format!("nav grid version {} (want {VERSION})", rd32(&b, base + 4)));
        }
        let n = Nav {
            x0: rd32(&b, base + 8) as i32,
            z0: rd32(&b, base + 12) as i32,
            w: rd32(&b, base + 16),
            h: rd32(&b, base + 20),
            tiles: rd32(&b, base + 24),
            regions: rd32(&b, base + 28),
            edges: rd32(&b, base + 32),
            step: rdf(&b, base + 36),
            index: base + rd64(&b, base + 40) as usize,
            data: base + rd64(&b, base + 48) as usize,
            region: base + rd64(&b, base + 56) as usize,
            edge: base + rd64(&b, base + 64) as usize,
            clear: Default::default(),
            boundary: Default::default(),
            b,
            base,
            len,
        };
        let end = base + len;
        let need = [(n.index, n.w as usize * n.h as usize * 4), (n.region, n.regions as usize * REGION_LEN), (n.edge, n.edges as usize * EDGE_LEN)];
        if need.iter().any(|&(o, l)| o.checked_add(l).is_none_or(|e| e > end)) || n.data > end {
            return Err("nav grid truncated".into());
        }
        Ok(n)
    }

    /// The grid's own bytes.
    pub fn bytes(&self) -> &[u8] {
        &self.b[self.base..self.base + self.len]
    }

    pub fn byte_len(&self) -> usize {
        self.len
    }

    /// The tile holding world (x, z): its grid coordinates.
    #[inline]
    pub fn tile_xz(&self, x: f32, z: f32) -> (i32, i32) {
        ((x / TILE).floor() as i32 + ORIGIN - self.x0, (z / TILE).floor() as i32 + ORIGIN - self.z0)
    }

    /// World x, z of a tile's corner.
    #[inline]
    pub fn tile_corner(&self, tx: i32, tz: i32) -> (f32, f32) {
        ((tx + self.x0 - ORIGIN) as f32 * TILE, (tz + self.z0 - ORIGIN) as f32 * TILE)
    }

    #[inline]
    pub fn tile(&self, tx: i32, tz: i32) -> Option<TileRef> {
        if tx < 0 || tz < 0 || tx >= self.w as i32 || tz >= self.h as i32 {
            return None;
        }
        let index = tz as u32 * self.w + tx as u32;
        let v = rd32(&self.b, self.index + index as usize * 4);
        if v == 0 {
            return None;
        }
        let off = self.data + (v as usize - 1) * 8;
        let b = &self.b;
        let (kind, hmode, uniform, rbits) = (b[off], b[off + 1], b[off + 10], b[off + 11]);
        let ncomplex = rd16(b, off + 12);
        let hbytes = match hmode {
            0 => 0,
            1 | 3 => SAMPLES * SAMPLES,
            _ => SAMPLES * SAMPLES * 2,
        };
        let mut o = off + TILE_HDR + hbytes;
        o += o & 1;
        let cls_off = o;
        if uniform == 0xFF {
            o += 256;
        }
        let reg_off = o;
        o += CELLS * CELLS * rbits as usize / 8;
        let bits_off = (o + 7) & !7;
        let rank_off = bits_off + BITMAP_LEN;
        let starts_off = rank_off + RANK_LEN;
        let ent_off = starts_off + (ncomplex as usize + 1) * 2;
        Some(TileRef {
            index,
            tx,
            tz,
            off,
            kind,
            hmode,
            nregions: rd16(b, off + 2),
            first_region: rd32(b, off + 4),
            hbase: rd16(b, off + 8),
            uniform,
            rbits,
            ncomplex: if kind == 1 { ncomplex } else { 0 },
            cls_off,
            reg_off,
            bits_off,
            rank_off,
            starts_off,
            ent_off,
        })
    }

    #[inline]
    pub fn tile_at_index(&self, index: u32) -> Option<TileRef> {
        self.tile((index % self.w) as i32, (index / self.w) as i32)
    }

    /// The terrain height at world (x, z) (bilinear over the client's 2 m samples; `None`: a hole or no terrain).
    pub fn ground(&self, x: f32, z: f32) -> Option<f32> {
        let (t, cell) = self.cell_at(x, z)?;
        if self.terrain_class(&t, cell) == NO_GROUND {
            return None;
        }
        let (cx, cz) = self.tile_corner(t.tx, t.tz);
        self.tile_height(&t, x - cx, z - cz).map(|h| h.0)
    }

    /// The bilinear height over a tile's own samples (read with one look at the tile's height mode), and how much it
    /// rises or falls over half a cell each way.
    #[inline]
    fn tile_height(&self, t: &TileRef, lx: f32, lz: f32) -> Option<(f32, f32)> {
        const LAST: usize = SAMPLES - 2;
        let fx = (lx * 0.5).clamp(0.0, LAST as f32 + 1.0);
        let fz = (lz * 0.5).clamp(0.0, LAST as f32 + 1.0);
        let i = (fx as usize).min(LAST);
        let j = (fz as usize).min(LAST);
        let (u, v) = (fx - i as f32, fz - j as f32);
        let k = j * SAMPLES + i;
        let at = t.off + TILE_HDR;
        let q = match t.hmode {
            0 => return None,
            1 | 3 => {
                let h = &self.b[at..at + SAMPLES * SAMPLES];
                let m = if t.hmode == 1 { 1 } else { 2 };
                [h[k], h[k + 1], h[k + SAMPLES], h[k + SAMPLES + 1]].map(|d| t.hbase + m * d as u16)
            }
            _ => {
                let h = &self.b[at..at + SAMPLES * SAMPLES * 2];
                let r = |k: usize| u16::from_le_bytes([h[2 * k], h[2 * k + 1]]);
                [r(k), r(k + 1), r(k + SAMPLES), r(k + SAMPLES + 1)]
            }
        };
        Some((blend(q, u, v), half_cell_rise(q, u, v)))
    }

    /// The terrain at a cell's centre, as [`Nav::tile_height`] gives it; `None` where the cell has none.
    #[inline]
    fn cell_ground(&self, t: &TileRef, cell: usize) -> Option<(f32, f32)> {
        if self.terrain_class(t, cell) == NO_GROUND {
            return None;
        }
        let (x, z) = (cell % CELLS, cell / CELLS);
        self.tile_height(t, mid(x), mid(z))
    }

    #[inline]
    fn terrain_class(&self, t: &TileRef, cell: usize) -> u8 {
        if t.uniform != 0xFF {
            return t.uniform;
        }
        (self.b[t.cls_off + cell / 4] >> ((cell % 4) * 2)) & 3
    }

    #[inline]
    fn terrain_region(&self, t: &TileRef, cell: usize) -> u8 {
        match t.rbits {
            0 => {
                if t.nregions > 0 { 0 } else { NO_REGION }
            }
            8 => self.b[t.reg_off + cell],
            bits => {
                let per = 8 / bits as usize;
                let v = (self.b[t.reg_off + cell / per] >> ((cell % per) * bits as usize)) & ((1 << bits) - 1);
                if v == (1 << bits) - 1 { NO_REGION } else { v }
            }
        }
    }

    /// The complex column index of `cell`, if any (its bit in the tile's column bitmap; the rank of that bit).
    #[inline]
    fn complex(&self, t: &TileRef, cell: usize) -> Option<usize> {
        if t.ncomplex == 0 {
            return None;
        }
        let (w, bit) = (cell >> 6, cell & 63);
        let word = rd64(&self.b, t.bits_off + w * 8);
        if (word >> bit) & 1 == 0 {
            return None;
        }
        Some(rd16(&self.b, t.rank_off + w * 2) as usize + (word & ((1u64 << bit) - 1)).count_ones() as usize)
    }

    /// A floor's index in a tile's per-floor arrays: a terrain cell's own floor at its cell, a complex column's floors
    /// after the 1,024 cells at their entries' indices (the clearance field, `crate::clear`).
    #[inline]
    pub fn floor_slot(&self, t: &TileRef, cell: usize, layer: u8) -> usize {
        match self.complex(t, cell) {
            Some(k) => CELLS * CELLS + rd16(&self.b, t.starts_off + k * 2) as usize + layer as usize,
            None => cell,
        }
    }

    /// The floor entries of a layered tile (0 for a terrain tile).
    #[inline]
    pub fn tile_entries(&self, t: &TileRef) -> usize {
        if t.kind == 1 { rd16(&self.b, t.off + 14) as usize } else { 0 }
    }

    #[inline]
    pub(crate) fn clearance_field(&self) -> &crate::clear::Clearance {
        &self.clear
    }

    /// Whether a cell is a complex column (its floors are entries, not the terrain's).
    #[inline]
    pub fn is_complex(&self, t: &TileRef, cell: usize) -> bool {
        self.complex(t, cell).is_some()
    }

    /// The floors of a cell, bottom up.
    #[inline]
    pub fn floors(&self, t: &TileRef, cell: usize) -> Floors<'_> {
        if let Some(k) = self.complex(t, cell) {
            let s = rd16(&self.b, t.starts_off + k * 2) as usize;
            let e = rd16(&self.b, t.starts_off + k * 2 + 2) as usize;
            return Floors { nav: self, kind: FloorsKind::Entries { at: t.ent_off + s * ENTRY_LEN, n: e - s, i: 0 } };
        }
        match self.cell_ground(t, cell) {
            Some((top, rise)) => {
                let cls = match self.terrain_class(t, cell) {
                    1 => WALK,
                    2 => WALK | EDGE,
                    _ => 0,
                };
                Floors { nav: self, kind: FloorsKind::One(Some(Floor { top, ceil: f32::INFINITY, low: top - rise, high: top + rise, cls, region: self.terrain_region(t, cell), layer: 0 })) }
            }
            None => Floors { nav: self, kind: FloorsKind::One(None) },
        }
    }

    /// The floor of a node.
    #[inline]
    pub fn floor(&self, n: Node) -> Option<Floor> {
        let t = self.tile_at_index(n.tile)?;
        self.floors(&t, n.cell as usize).nth(n.layer as usize)
    }

    /// World centre of a node's cell, at its floor.
    #[inline]
    pub fn node_pos(&self, n: Node) -> Option<[f32; 3]> {
        let f = self.floor(n)?;
        let (tx, tz) = ((n.tile % self.w) as i32, (n.tile / self.w) as i32);
        let (cx, cz) = self.tile_corner(tx, tz);
        Some([cx + mid(n.cell as usize % CELLS), f.top, cz + mid(n.cell as usize / CELLS)])
    }

    /// The cell at world (x, z): (tile, cell).
    #[inline]
    pub fn cell_at(&self, x: f32, z: f32) -> Option<(TileRef, usize)> {
        let (tx, tz) = self.tile_xz(x, z);
        let t = self.tile(tx, tz)?;
        let (cx, cz) = self.tile_corner(tx, tz);
        let (lx, lz) = ((((x - cx) / CELL) as usize).min(CELLS - 1), (((z - cz) / CELL) as usize).min(CELLS - 1));
        Some((t, lz * CELLS + lx))
    }

    /// The cell next to (`t`, `cell`) by (`dx`, `dz`) in {-1, 0, 1}, across tiles.
    #[inline]
    pub fn neighbour(&self, t: &TileRef, cell: usize, dx: i32, dz: i32) -> Option<(TileRef, usize)> {
        let (x, z) = ((cell % CELLS) as i32 + dx, (cell / CELLS) as i32 + dz);
        if (0..CELLS as i32).contains(&x) && (0..CELLS as i32).contains(&z) {
            return Some((*t, z as usize * CELLS + x as usize));
        }
        let (ox, oz) = (x.div_euclid(CELLS as i32), z.div_euclid(CELLS as i32));
        let n = self.tile(t.tx + ox, t.tz + oz)?;
        Some((n, z.rem_euclid(CELLS as i32) as usize * CELLS + x.rem_euclid(CELLS as i32) as usize))
    }

    /// The walkable floor of a neighbour cell a step from `f` reaches (the nearest in height), with its layer.
    #[inline]
    pub fn step_to(&self, f: &Floor, t: &TileRef, cell: usize, diag: bool) -> Option<Floor> {
        let mut best: Option<Floor> = None;
        for g in self.floors(t, cell) {
            if g.walkable() && step_ok(f, &g, diag, self.step) && best.is_none_or(|b| (g.top - f.top).abs() < (b.top - f.top).abs()) {
                best = Some(g);
            }
        }
        best
    }

    /// The node standing at `p`: the walkable floor of its cell nearest `p.y` within `down` below and `up` above.
    pub fn node_at(&self, p: [f32; 3], up: f32, down: f32) -> Option<Node> {
        let (t, cell) = self.cell_at(p[0], p[2])?;
        let mut best: Option<(f32, u8)> = None;
        for f in self.floors(&t, cell) {
            let d = f.top - p[1];
            if f.walkable() && d <= up && -d <= down && best.is_none_or(|b| d.abs() < b.0) {
                best = Some((d.abs(), f.layer));
            }
        }
        best.map(|(_, layer)| Node { tile: t.index, cell: cell as u16, layer })
    }

    /// The nearest walkable node to `p` within `radius` metres sideways (a spiral over cells), its floor within
    /// `up` / `down` of `p.y`.
    pub fn nearest_node(&self, p: [f32; 3], radius: f32, up: f32, down: f32) -> Option<Node> {
        if let Some(n) = self.node_at(p, up, down) {
            return Some(n);
        }
        let r = (radius / CELL).ceil() as i32;
        let mut best: Option<(f32, Node)> = None;
        for dz in -r..=r {
            for dx in -r..=r {
                let d2 = (dx * dx + dz * dz) as f32 * (CELL * CELL);
                if d2 > radius * radius || best.is_some_and(|b| d2 >= b.0) {
                    continue;
                }
                if let Some(n) = self.node_at([p[0] + dx as f32 * CELL, p[1], p[2] + dz as f32 * CELL], up, down) {
                    best = Some((d2, n));
                }
            }
        }
        best.map(|b| b.1)
    }

    /// The walkable floor height under `p` nearest its height (within `up` above, `down` below).
    pub fn floor_near(&self, p: [f32; 3], up: f32, down: f32) -> Option<f32> {
        // one pass over the column (the tick path's height lookup)
        let (t, cell) = self.cell_at(p[0], p[2])?;
        let mut best: Option<f32> = None;
        for f in self.floors(&t, cell) {
            let d = f.top - p[1];
            if f.walkable() && d <= up && -d <= down && best.is_none_or(|b| d.abs() < (b - p[1]).abs()) {
                best = Some(f.top);
            }
        }
        best
    }

    /// The highest walkable floor height under `p` within `up` above and `down` below its height: the first floor a
    /// unit falling from `p.y + up` meets (a ballistic forced move's landing).
    pub fn floor_top_below(&self, p: [f32; 3], up: f32, down: f32) -> Option<f32> {
        let (t, cell) = self.cell_at(p[0], p[2])?;
        let mut best: Option<f32> = None;
        for f in self.floors(&t, cell) {
            let d = f.top - p[1];
            if f.walkable() && d <= up && -d <= down && best.is_none_or(|b| f.top > b) {
                best = Some(f.top);
            }
        }
        best
    }

    /// Every floor height (walkable or not) in the column at (x, z), bottom up (the content height rule's candidates).
    pub fn column(&self, x: f32, z: f32) -> Vec<Floor> {
        match self.cell_at(x, z) {
            Some((t, c)) => self.floors(&t, c).collect(),
            None => vec![],
        }
    }

    /// The open interval (bottom, top) holding `p`: above the terrain, or between a floor and its ceiling; `None`
    /// inside a solid. No tile: the whole column is open.
    #[inline]
    pub fn open_at(&self, p: [f32; 3]) -> Option<(f32, f32)> {
        let Some((t, cell)) = self.cell_at(p[0], p[2]) else { return Some((f32::NEG_INFINITY, f32::INFINITY)) };
        if self.complex(&t, cell).is_some() {
            return self.floors(&t, cell).find(|f| p[1] >= f.top - 0.1 && p[1] < f.ceil).map(|f| (f.top, f.ceil));
        }
        let (cx, cz) = self.tile_corner(t.tx, t.tz);
        let ground = if self.terrain_class(&t, cell) == NO_GROUND { None } else { self.tile_height(&t, p[0] - cx, p[2] - cz) };
        match ground {
            Some((h, _)) => (p[1] >= h - 0.1).then_some((h, f32::INFINITY)),
            None => Some((f32::NEG_INFINITY, f32::INFINITY)),
        }
    }

    /// Whether `p` is in open space.
    #[inline]
    pub fn open(&self, p: [f32; 3]) -> bool {
        self.open_at(p).is_some()
    }

    /// Line of sight from `a` to `b` (eye points): samples every 0.4 m are in open space, and each step stays in one
    /// open interval (a thin floor or ceiling between two samples blocks it).
    pub fn los(&self, a: [f32; 3], b: [f32; 3]) -> bool {
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        let n = ((len / 0.4) as usize).max(1);
        let mut prev: Option<([f32; 3], (f32, f32), Option<(u32, usize)>)> = None;
        for i in 1..n {
            let k = i as f32 / n as f32;
            let p = [a[0] + d[0] * k, a[1] + d[1] * k, a[2] + d[2] * k];
            let Some(iv) = self.open_at(p) else { return false };
            let col = self.cell_at(p[0], p[2]).map(|(t, c)| (t.index, c));
            if let Some((q, pv, pc)) = prev {
                if pc == col {
                    // the open interval is known by its ceiling (a terrain cell's bottom is the ground under each
                    // sample, which varies inside the cell)
                    if pv.1 != iv.1 {
                        return false; // through a floor or a ceiling of this column
                    }
                } else {
                    let (lo, hi) = (pv.0.max(iv.0) - 0.5, pv.1.min(iv.1) + 0.5);
                    if p[1].max(q[1]) < lo || p[1].min(q[1]) > hi {
                        return false;
                    }
                }
            }
            prev = Some((p, iv, col));
        }
        true
    }

    pub fn region(&self, i: u32) -> Region {
        let o = self.region + i as usize * REGION_LEN;
        let b = &self.b;
        let (tile, cell) = (rd32(b, o + 4), rd16(b, o + 14));
        let (cx, cz) = self.tile_corner((tile % self.w.max(1)) as i32, (tile / self.w.max(1)) as i32);
        let pos = [cx + mid(cell as usize % CELLS), rdf(b, o), cz + mid(cell as usize / CELLS)];
        Region { pos, tile, first_edge: rd32(b, o + 8), edges: rd16(b, o + 12), cell }
    }

    /// The region at the far end of edge `i`.
    #[inline]
    pub fn region_edge(&self, i: u32) -> u32 {
        rd32(&self.b, self.edge + i as usize * EDGE_LEN)
    }

    /// The edges of a region: (region, cost).
    pub fn region_edges(&self, i: u32) -> impl Iterator<Item = (u32, f32)> + '_ {
        let r = self.region(i);
        (0..r.edges as u32).map(move |k| {
            let to = self.region_edge(r.first_edge + k);
            (to, edge_cost(r.pos, self.region(to).pos))
        })
    }

    /// The global region of a node (`None`: not walkable).
    #[inline]
    pub fn region_of(&self, n: Node) -> Option<u32> {
        let t = self.tile_at_index(n.tile)?;
        let f = self.floors(&t, n.cell as usize).nth(n.layer as usize)?;
        (f.region != NO_REGION).then(|| t.first_region + f.region as u32)
    }

    /// Sizes for reports: (terrain tiles, layered tiles, complex columns, floor entries).
    pub fn counts(&self) -> (usize, usize, usize, usize) {
        let (mut t, mut l, mut c, mut e) = (0, 0, 0, 0);
        for tz in 0..self.h as i32 {
            for tx in 0..self.w as i32 {
                if let Some(tr) = self.tile(tx, tz) {
                    if tr.kind == 1 {
                        l += 1;
                        c += tr.ncomplex as usize;
                        e += rd16(&self.b, tr.off + 14) as usize;
                    } else {
                        t += 1;
                    }
                }
            }
        }
        (t, l, c, e)
    }
}

/// Where a grid's bytes go, and the shape of its columns.
#[derive(Debug, Clone, Default)]
pub struct Breakdown {
    pub header_index: usize,
    pub tile_headers: usize,
    pub heights: usize,
    pub class_maps: usize,
    pub region_maps: usize,
    pub complex_dirs: usize,
    pub entries: usize,
    pub padding: usize,
    pub regions: usize,
    pub edges: usize,
    pub terrain_tiles: usize,
    pub layered_tiles: usize,
    pub complex_columns: usize,
    pub floors: usize,
    /// Floors per complex column: histogram (index = count, the last bucket 16+).
    pub per_column: [usize; 17],
    pub walkable_floors: usize,
    /// Non-walkable floors whose open space is under 0.5 m / 2 m (a gap no agent fits).
    pub thin_gaps: usize,
    pub low_gaps: usize,
    /// The bottom floor of a complex column within 0.13 m of the terrain at the cell centre.
    pub terrain_floors: usize,
    /// Tiles with a uniform class / with no region map; tiles whose heights are u8 / u16.
    pub uniform_class: usize,
    pub no_region_map: usize,
    pub h8: usize,
    pub h16: usize,
    /// Maxima: regions in a tile, floor entries in a tile, a floor's stored top (q), complex columns in a tile.
    pub max_regions: usize,
    pub max_entries: usize,
    pub max_top_q: u16,
    pub max_complex: usize,
    /// Floors above another whose solid between (top - the lower floor's ceiling) is under 32 m (a u8 in eighths).
    pub thin_solids: usize,
    pub stacked: usize,
    /// Walkable floors with no region (a tile over its region cap).
    pub walk_no_region: usize,
}

impl Nav {
    /// The byte breakdown and column shapes of the grid (tools, not the tick).
    pub fn breakdown(&self) -> Breakdown {
        let mut r = Breakdown { header_index: HEADER_LEN + (self.w * self.h) as usize * 4, regions: self.regions as usize * REGION_LEN, edges: self.edges as usize * EDGE_LEN, ..Default::default() };
        for tz in 0..self.h as i32 {
            for tx in 0..self.w as i32 {
                let Some(t) = self.tile(tx, tz) else { continue };
                r.tile_headers += TILE_HDR;
                let hb = match t.hmode {
                    0 => 0,
                    1 | 3 => SAMPLES * SAMPLES,
                    _ => SAMPLES * SAMPLES * 2,
                };
                r.heights += hb;
                if t.hmode == 1 || t.hmode == 3 { r.h8 += 1 } else if t.hmode == 2 { r.h16 += 1 }
                if t.uniform == 0xFF { r.class_maps += 256 } else { r.uniform_class += 1 }
                if t.rbits == 0 { r.no_region_map += 1 }
                r.max_regions = r.max_regions.max(t.nregions as usize);
                r.region_maps += CELLS * CELLS * t.rbits as usize / 8;
                let n = rd16(&self.b, t.off + 14) as usize;
                let nc = rd16(&self.b, t.off + 12) as usize;
                if t.kind == 1 {
                    r.layered_tiles += 1;
                    r.complex_columns += nc;
                    r.complex_dirs += BITMAP_LEN + RANK_LEN + (nc + 1) * 2;
                    r.entries += n * ENTRY_LEN;
                    r.max_entries = r.max_entries.max(n);
                    r.max_complex = r.max_complex.max(nc);
                    for cell in (0..CELLS * CELLS).filter(|&c| self.complex(&t, c).is_some()) {
                        let fl: Vec<Floor> = self.floors(&t, cell).collect();
                        r.per_column[fl.len().min(16)] += 1;
                        r.floors += fl.len();
                        for (i, f) in fl.iter().enumerate() {
                            r.max_top_q = r.max_top_q.max(q_of(f.top));
                            if i > 0 {
                                r.stacked += 1;
                                if f.top - fl[i - 1].ceil < 31.9 {
                                    r.thin_solids += 1;
                                }
                            }
                            if f.walkable() && f.region == NO_REGION {
                                r.walk_no_region += 1;
                            }
                            if f.walkable() {
                                r.walkable_floors += 1;
                            } else if f.ceil - f.top < 0.5 {
                                r.thin_gaps += 1;
                            } else if f.ceil - f.top < AGENT_H {
                                r.low_gaps += 1;
                            }
                        }
                        if let (Some(f), Some(g)) = (fl.first(), self.cell_ground(&t, cell))
                            && (f.top - g.0).abs() <= 0.13
                        {
                            r.terrain_floors += 1;
                        }
                    }
                } else {
                    r.terrain_tiles += 1;
                }
            }
        }
        let used = r.header_index + r.tile_headers + r.heights + r.class_maps + r.region_maps + r.complex_dirs + r.entries + r.regions + r.edges;
        r.padding = self.len.saturating_sub(used);
        r
    }
}

pub struct Floors<'a> {
    nav: &'a Nav,
    kind: FloorsKind,
}

enum FloorsKind {
    One(Option<Floor>),
    Entries { at: usize, n: usize, i: usize },
}

impl Iterator for Floors<'_> {
    type Item = Floor;
    #[inline]
    fn next(&mut self) -> Option<Floor> {
        match &mut self.kind {
            FloorsKind::One(f) => f.take(),
            FloorsKind::Entries { at, n, i } => {
                if *i >= *n {
                    return None;
                }
                let o = *at + *i * ENTRY_LEN;
                let b = &self.nav.b;
                let raw = rd16(b, o);
                let top = y_of(raw & !TOP_EDGE);
                let (cls, region) = entry_class(raw, b[o + 3]);
                let f = Floor { top, ceil: ceil_of(top, b[o + 2]), low: top - b[o + 4] as f32 / 8.0, high: top, cls, region, layer: *i as u8 };
                *i += 1;
                Some(f)
            }
        }
    }
}

/// The eight steps of a search, (dx, dz, diagonal).
pub const MOVES: [(i32, i32, bool); 8] = [(1, 0, false), (-1, 0, false), (0, 1, false), (0, -1, false), (1, 1, true), (1, -1, true), (-1, 1, true), (-1, -1, true)];

impl Nav {
    /// Every step from floor `f` of (`t`, `cell`): `cb(tile, cell, floor, diagonal)`. A diagonal step needs both
    /// orthogonal steps beside it (no corner cutting through a wall). Allocation-free.
    #[inline]
    pub fn for_each_move(&self, t: &TileRef, cell: usize, f: &Floor, mut cb: impl FnMut(&TileRef, usize, Floor, bool)) {
        let mut ok = [false; 4];
        let (x, z) = ((cell % CELLS) as i32, (cell / CELLS) as i32);
        let inner = x > 0 && z > 0 && x < CELLS as i32 - 1 && z < CELLS as i32 - 1;
        for (k, &(dx, dz, diag)) in MOVES.iter().enumerate() {
            if diag {
                let ix = if dx > 0 { 0 } else { 1 };
                let iz = if dz > 0 { 2 } else { 3 };
                if !(ok[ix] && ok[iz]) {
                    continue;
                }
            }
            if inner {
                // a neighbour in the same tile (no tile lookup)
                let nc = ((z + dz) * CELLS as i32 + x + dx) as usize;
                if let Some(g) = self.step_to(f, t, nc, diag) {
                    if k < 4 {
                        ok[k] = true;
                    }
                    cb(t, nc, g, diag);
                }
                continue;
            }
            let Some((nt, nc)) = self.neighbour(t, cell, dx, dz) else { continue };
            if let Some(g) = self.step_to(f, &nt, nc, diag) {
                if k < 4 {
                    ok[k] = true;
                }
                cb(&nt, nc, g, diag);
            }
        }
    }
}

/// The boundary cells of the grid's connected parts, made a tile at a time on first use (as [`crate::clear`]): a
/// tile's cells are made the first time [`Nav::boundary_nearest`] reads it and kept for the grid's life. A search
/// pays for the tiles it reads (tens of microseconds each), never for the grid (a sweep of a continent's grid is
/// seconds, and it would land on the first plan that needs it).
#[derive(Default)]
struct Boundary {
    /// Each tile's cells ([`tile_cells`]), until the first read unset.
    tiles: std::sync::OnceLock<Box<[std::sync::OnceLock<Box<[BoundaryCell]>>]>>,
    /// So far: (tiles swept, cells kept).
    swept: (std::sync::atomic::AtomicUsize, std::sync::atomic::AtomicUsize),
}

/// A boundary cell: its centre and its floor's region's index in the grid's region table.
struct BoundaryCell {
    pos: [f32; 3],
    region: u32,
}

/// One tile's boundary cells: every walkable floor the bake classed [`EDGE`] (one with a step it cannot take: a ledge,
/// a drop, the grid's end), in cell order. The nearest point of a part to a place outside it is one of these to within
/// a step. The bake's own class stands for the step test (testing the steps here instead costs 22 s on a continent's
/// grid).
fn tile_cells(nav: &Nav, t: &TileRef) -> Box<[BoundaryCell]> {
    let (cx, cz) = nav.tile_corner(t.tx, t.tz);
    let mut cells = Vec::new();
    for c in 0..CELLS * CELLS {
        for f in nav.floors(t, c) {
            if f.walkable() && f.region != NO_REGION && f.cls & EDGE != 0 {
                cells.push(BoundaryCell { pos: [cx + mid(c % CELLS), f.top, cz + mid(c / CELLS)], region: t.first_region + f.region as u32 });
            }
        }
    }
    cells.into_boxed_slice()
}

impl Nav {
    /// The connected parts of the walkable grid (tools, not the tick): each region's component, and each component's
    /// walkable cells. Components are numbered by their first region.
    pub fn components(&self) -> (Vec<u32>, Vec<u64>) {
        let n = self.regions as usize;
        let comp = self.region_components();
        let mut cells = vec![0u64; n];
        for tz in 0..self.h as i32 {
            for tx in 0..self.w as i32 {
                let Some(t) = self.tile(tx, tz) else { continue };
                for c in 0..CELLS * CELLS {
                    for f in self.floors(&t, c) {
                        if f.walkable() && f.region != NO_REGION {
                            cells[comp[(t.first_region + f.region as u32) as usize] as usize] += 1;
                        }
                    }
                }
            }
        }
        (comp, cells)
    }

    /// Each region's connected part of the region graph: region -> component, numbered by the component's first
    /// region. Regions in two components have no walk between them on the grid, so a search from one to the other
    /// cannot succeed ([`crate::path::route`] between them spends its whole budget to find that out).
    pub fn region_components(&self) -> Vec<u32> {
        let n = self.regions as usize;
        let mut parent: Vec<u32> = (0..n as u32).collect();
        fn find(p: &mut [u32], mut x: u32) -> u32 {
            while p[x as usize] != x {
                p[x as usize] = p[p[x as usize] as usize];
                x = p[x as usize];
            }
            x
        }
        for r in 0..n as u32 {
            let reg = self.region(r);
            for k in 0..reg.edges as u32 {
                let to = self.region_edge(reg.first_edge + k);
                let (a, b) = (find(&mut parent, r), find(&mut parent, to));
                if a != b {
                    parent[a.max(b) as usize] = a.min(b);
                }
            }
        }
        (0..n as u32).map(|r| find(&mut parent, r)).collect()
    }

    /// The boundary cell of part `part` (a number of [`Nav::region_components`]) nearest to `goal`, in 3D: the tiles
    /// round the goal's, in rings, until the best so far is nearer than every cell of the tiles not yet read (once ring
    /// `k` is read those lie at least `k` tiles' worth of metres from the goal). A tile is read only when the part has
    /// a region in it (its header says so: no cell is touched otherwise), and its cells are made the first time, as a
    /// tile's clearance is ([`crate::clear`]).
    pub fn boundary_nearest(&self, comp: &[u32], part: u32, goal: [f32; 3]) -> Option<[f32; 3]> {
        fn read(nav: &Nav, comp: &[u32], part: u32, goal: [f32; 3], x: i32, z: i32, best: &mut (f32, Option<[f32; 3]>)) {
            let Some(t) = nav.tile(x, z) else { return };
            if !(0..t.nregions as u32).any(|r| comp.get((t.first_region + r) as usize) == Some(&part)) {
                return;
            }
            for c in nav.boundary_tile(&t) {
                if comp.get(c.region as usize) == Some(&part) {
                    let d = (c.pos[0] - goal[0]).powi(2) + (c.pos[1] - goal[1]).powi(2) + (c.pos[2] - goal[2]).powi(2);
                    if d < best.0 {
                        *best = (d, Some(c.pos));
                    }
                }
            }
        }
        let (w, h) = (self.w as i32, self.h as i32);
        let (tx, tz) = self.tile_xz(goal[0], goal[2]);
        let mut best = (f32::INFINITY, None);
        read(self, comp, part, goal, tx, tz, &mut best);
        // the farthest tile column and row (a goal off the grid needs the rings to reach in)
        let rings = tx.abs().max((tx - w + 1).abs()).max(tz.abs()).max((tz - h + 1).abs());
        for k in 1..=rings {
            for x in tx - k..=tx + k {
                for z in [tz - k, tz + k] {
                    read(self, comp, part, goal, x, z, &mut best);
                }
            }
            for z in tz - k + 1..=tz + k - 1 {
                for x in [tx - k, tx + k] {
                    read(self, comp, part, goal, x, z, &mut best);
                }
            }
            if best.0 <= (k as f32 * TILE).powi(2) {
                break;
            }
        }
        best.1
    }

    /// A tile's boundary cells, made on its first read.
    fn boundary_tile(&self, t: &TileRef) -> &[BoundaryCell] {
        let b = &self.boundary;
        let tiles = b.tiles.get_or_init(|| (0..self.w as usize * self.h as usize).map(|_| std::sync::OnceLock::new()).collect());
        let Some(slot) = tiles.get(t.index as usize) else { return &[] };
        slot.get_or_init(|| {
            let cells = tile_cells(self, t);
            b.swept.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            b.swept.1.fetch_add(cells.len(), std::sync::atomic::Ordering::Relaxed);
            cells
        })
    }

    /// The boundary cells made so far: (tiles swept, cells kept).
    pub fn boundary_stats(&self) -> (usize, usize) {
        (
            self.boundary.swept.0.load(std::sync::atomic::Ordering::Relaxed),
            self.boundary.swept.1.load(std::sync::atomic::Ordering::Relaxed),
        )
    }
}
