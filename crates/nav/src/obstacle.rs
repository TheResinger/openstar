//! The obstacle layer: the collision triangles of the props a dungeon kit's dressing places, in world space
//! (the bake does not read `.dgn` interior props). Collision only:
//! nothing here is a floor, so the grid, its rules and its cache key are not touched, and spawn heights and routes stay
//! as they were. A unit's own moves read it ([`crate::grid::Nav::obstacles`]).
//!
//! **What goes in**: for every `.dgn` a map's cells place with a dressing number, the records of `<stem>.<N>.dgn`
//! beside it whose flag 0x40 is clear ([`crate::dressing`]), each placed through the kit and carrying every
//! collision set of its model ([`crate::m3::collision_sets`]; a record whose model is missing, unreadable or without
//! triangles gives nothing). One record is one **piece**: a caller can leave out the pieces a unit is already in.
//!
//! **The blob** (`NAVO`, version 2; offsets from its start): a header of 80 bytes; the index blocks (`BLOCK` x
//! `BLOCK` cells of [`CELL`] m over the world's window; `(first u32, count u32)` each, into the cell list); the cell
//! list (`(cx u16, cz u16, first u32, count u32)`: a block's cells one run, in it ascending, the blocks in the order
//! the reader numbers them, into the triangle list); the triangle list (u32 ids, a triangle in every cell its x-z box
//! covers; id = the piece's first id + its place in the piece; its length is the header's word at +44); then, 8-byte
//! aligned, the pieces (`(triangles u32, vertices u32, box 6 x f32, offset u64)` each, the vertices word's top bit
//! saying whether the piece's mesh is closed) and at each offset the piece's world-space vertices (f32 x 3) followed
//! by its triangles (u32 x 3, into the piece's vertices).
//!
//! **Closed or open**: a piece whose every edge is shared by exactly two of its triangles is closed (a wall, a floor
//! plate, a rock), and has an inside ([`Obstacles::holds`]); the rest (leaves, wires, a wall without a back) is open
//! and has none. On world 990's Exo-Lab 71, 83 of the layer's 477 pieces are closed.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use crate::area::{self, Xform};
use crate::blob::Blob;
use crate::dressing::{self, COLLISION_OFF, DressRec};
use crate::m3::CollisionSet;
use crate::model;

pub const MAGIC: &[u8; 4] = b"NAVO";
/// 2: a piece says whether its mesh is closed (1: it did not).
pub const VERSION: u32 = 2;
/// The top bit of a piece's vertices word: its mesh is closed.
const CLOSED: u32 = 1 << 31;
const HEADER_LEN: usize = 80;
/// An index cell's side, metres.
pub const CELL: f32 = 4.0;
/// The cells of an index block's side.
const BLOCK: u32 = 16;
const CELL_LEN: usize = 12;
const PIECE_LEN: usize = 40;
/// A box is shrunk by this on every side before a triangle is tested against it, so a face the box only touches
/// does not count (ESTIMATE: a centimetre).
const TOUCH: f32 = 0.01;
/// The directions of the three rays [`Obstacles::holds`] casts from a point, no two parts of one a multiple of another's:
/// an axis is none of them, nor is the diagonal of an upright box's face, which two faces share (a ray along it would
/// meet both, and count neither).
const INSIDE_RAYS: [[f64; 3]; 3] = [[1.0, 0.0173, 0.0071], [-0.713, 1.0, 0.293], [0.137, -0.371, -1.0]];

/// One colliding dressing record: the vertices of its model's collision sets, placed, and its triangles.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Piece {
    pub verts: Vec<[f32; 3]>,
    pub tris: Vec<[u32; 3]>,
}

impl Piece {
    /// Appends a collision set placed by `x`.
    pub fn place(&mut self, set: &CollisionSet, x: &Xform) {
        let base = self.verts.len() as u32;
        self.verts.extend(set.verts.iter().map(|v| x.apply(*v)));
        self.tris.extend(set.idx.chunks_exact(3).map(|t| [base + t[0], base + t[1], base + t[2]]));
    }
}

/// What [`build`] wrote.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Built {
    pub pieces: usize,
    pub triangles: usize,
    pub vertices: usize,
    /// Triangles with a vertex that is not finite or without area.
    pub flat: usize,
    /// Triangles whose x-z box lies outside the window.
    pub outside: usize,
    pub bytes: usize,
}

/// The layer of `pieces` over `window` (x0, z0, x1, z1: the world's). A triangle with a vertex that is not finite
/// or without area is left out, and one outside the window; a piece left without a triangle is left out too.
pub fn build(pieces: &[Piece], window: [f32; 4]) -> (Vec<u8>, Built) {
    let mut b = Built::default();
    let (bx, bz, cw, ch) = grid_of(window);
    // the triangles kept, in the order given (their ids are their place here); (piece, first kept triangle) per piece kept
    let mut kept: Vec<Kept> = Vec::new();
    let mut starts: Vec<(usize, usize)> = Vec::new();
    for (p, piece) in pieces.iter().enumerate() {
        for t in &piece.tris {
            let Some(v) = t.iter().map(|&i| piece.verts.get(i as usize).copied()).collect::<Option<Vec<_>>>() else {
                b.flat += 1;
                continue;
            };
            let (a, c, d) = (v[0], v[1], v[2]);
            let (e, f) = ([c[0] - a[0], c[1] - a[1], c[2] - a[2]], [d[0] - a[0], d[1] - a[1], d[2] - a[2]]);
            let n = [e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0]];
            if ![a, c, d, n].iter().all(|v| v.iter().all(|c| c.is_finite())) || n == [0.0; 3] {
                b.flat += 1;
                continue;
            }
            let k = [a[0].min(c[0]).min(d[0]), a[1].min(c[1]).min(d[1]), a[2].min(c[2]).min(d[2]), a[0].max(c[0]).max(d[0]), a[1].max(c[1]).max(d[1]), a[2].max(c[2]).max(d[2])];
            if k[3] < window[0] || k[0] >= window[2] || k[5] < window[1] || k[2] >= window[3] {
                b.outside += 1;
                continue;
            }
            if starts.last().is_none_or(|s| s.0 != p) {
                starts.push((p, kept.len()));
            }
            kept.push(Kept { tri: *t, bb: k });
        }
    }
    b.pieces = starts.len();
    b.triangles = kept.len();
    // the index entries (cell, triangle id); per piece kept its vertices as written and its box
    let mut entries: Vec<(u32, u32)> = Vec::with_capacity(kept.len());
    let mut written: Vec<(u32, [f32; 6], Vec<[f32; 3]>)> = Vec::with_capacity(starts.len());
    let mut first: Vec<u32> = Vec::with_capacity(starts.len() + 1);
    for (n, &(p, s)) in starts.iter().enumerate() {
        let e = starts.get(n + 1).map_or(kept.len(), |x| x.1);
        first.push(s as u32);
        let mut used: Vec<u32> = kept[s..e].iter().flat_map(|k| k.tri).collect();
        used.sort_unstable();
        used.dedup();
        for k in &mut kept[s..e] {
            k.tri = k.tri.map(|v| used.binary_search(&v).unwrap() as u32);
        }
        let mut k = [f32::INFINITY, f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
        for t in &kept[s..e] {
            for a in 0..3 {
                k[a] = k[a].min(t.bb[a]);
                k[a + 3] = k[a + 3].max(t.bb[a + 3]);
            }
        }
        written.push((used.len() as u32, k, used.iter().map(|&v| pieces[p].verts[v as usize]).collect()));
        b.vertices += used.len();
        if cw > 0 && ch > 0 {
            for (i, t) in kept[s..e].iter().enumerate() {
                for cz in cell(t.bb[2], window[1], ch)..=cell(t.bb[5], window[1], ch) {
                    for cx in cell(t.bb[0], window[0], cw)..=cell(t.bb[3], window[0], cw) {
                        entries.push((cz * cw + cx, (s + i) as u32));
                    }
                }
            }
        }
    }
    first.push(kept.len() as u32);
    // a cell's entries are one run (its triangles ascending), a block's cells one run (in it z, then x) and the
    // blocks in the order the reader numbers them. Sorted by a cell's own number, a row of cells runs out of one
    // block into the next, and the run a block is given holds the first cells met with its number, not its cells:
    // on world 990 (58 blocks across) the reader then found no piece of the Exo-Lab ring for a box of a metre and
    // every piece for one of thirty-two.
    let block = |c: u32| ((c / cw.max(1)) / BLOCK * bx + (c % cw.max(1)) / BLOCK, c);
    entries.sort_unstable_by(|a, b| block(a.0).cmp(&block(b.0)).then(a.1.cmp(&b.1)));
    let mut cells: Vec<(u32, u32, u32, u32)> = Vec::new();
    let mut at = 0u32;
    for g in entries.chunk_by(|a, b| a.0 == b.0) {
        cells.push(((g[0].0 / cw) / BLOCK * bx + (g[0].0 % cw) / BLOCK, g[0].0, at, g.len() as u32));
        at += g.len() as u32;
    }
    let mut blocks: Vec<(u32, u32)> = vec![(0, 0); bx as usize * bz as usize];
    for (i, c) in cells.iter().enumerate() {
        let blk = &mut blocks[c.0 as usize];
        if blk.1 == 0 {
            *blk = (i as u32, 1);
        } else {
            blk.1 += 1;
        }
    }
    let mut out = Out(vec![0u8; HEADER_LEN]);
    for (f, n) in &blocks {
        out.u32(*f);
        out.u32(*n);
    }
    let cells_at = out.0.len();
    for (_, c, f, n) in &cells {
        out.u16((c % cw) as u16);
        out.u16((c / cw) as u16);
        out.u32(*f);
        out.u32(*n);
    }
    let refs_at = out.0.len();
    for (_, id) in &entries {
        out.u32(*id);
    }
    out.align(8);
    let geo_at = out.0.len();
    let mut off = geo_at as u64 + written.len() as u64 * PIECE_LEN as u64;
    let ends = first.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>();
    for (n, ((verts, k, vs), tris)) in written.iter().zip(&ends).enumerate() {
        let closed = is_closed(vs, (0..*tris).map(|i| kept[first[n] as usize + i as usize].tri));
        out.u32(*tris);
        out.u32(*verts | if closed { CLOSED } else { 0 });
        for v in k {
            out.f32(*v);
        }
        out.u64(off);
        off += (verts + tris) as u64 * 12;
    }
    // each piece's vertices, then its triangles right after them (what the reader's `triangle` reads)
    let mut tris = kept.iter();
    for ((_, _, vs), n) in written.iter().zip(&ends) {
        for v in vs {
            out.f32(v[0]);
            out.f32(v[1]);
            out.f32(v[2]);
        }
        for k in tris.by_ref().take(*n as usize) {
            out.u32(k.tri[0]);
            out.u32(k.tri[1]);
            out.u32(k.tri[2]);
        }
    }
    debug_assert!(tris.next().is_none());
    let h = &mut out.0;
    h[0..4].copy_from_slice(MAGIC);
    for (o, v) in [(4, VERSION), (20, BLOCK), (24, bx), (28, bz), (32, b.pieces as u32), (36, b.triangles as u32), (40, b.vertices as u32), (44, entries.len() as u32)] {
        h[o..o + 4].copy_from_slice(&v.to_le_bytes());
    }
    for (o, v) in [(8, window[0]), (12, window[1]), (16, CELL)] {
        h[o..o + 4].copy_from_slice(&v.to_le_bytes());
    }
    for (o, v) in [(48, HEADER_LEN), (56, cells_at), (64, refs_at), (72, geo_at)] {
        h[o..o + 8].copy_from_slice(&(v as u64).to_le_bytes());
    }
    b.bytes = out.0.len();
    (out.0, b)
}

/// Whether a piece's mesh is closed: every edge of its triangles is shared by exactly two of them, its corners told
/// apart by where they are (to a millimetre: a model may hold one position under several indices).
fn is_closed(verts: &[[f32; 3]], tris: impl Iterator<Item = [u32; 3]>) -> bool {
    let (mut ids, mut edges, mut any): (BTreeMap<[i64; 3], u32>, BTreeMap<(u32, u32), u32>, bool) = (BTreeMap::new(), BTreeMap::new(), false);
    for t in tris {
        any = true;
        let mut a = [0u32; 3];
        for (i, &v) in t.iter().enumerate() {
            let q = verts[v as usize];
            let n = ids.len() as u32;
            a[i] = *ids.entry([(q[0] * 1000.0).round() as i64, (q[1] * 1000.0).round() as i64, (q[2] * 1000.0).round() as i64]).or_insert(n);
        }
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            *edges.entry((a[i].min(a[j]), a[i].max(a[j]))).or_default() += 1;
        }
    }
    any && edges.values().all(|&n| n == 2)
}

/// A kept triangle: its corners (of its piece as given, then of the piece as written) and its bounds.
struct Kept {
    tri: [u32; 3],
    bb: [f32; 6],
}

struct Out(Vec<u8>);

impl Out {
    fn u16(&mut self, v: u16) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn u64(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn f32(&mut self, v: f32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn align(&mut self, a: usize) {
        while self.0.len() % a != 0 {
            self.0.push(0);
        }
    }
}

/// The index over `window`: (blocks across, blocks down, cells across, cells down); all zero for an empty or a
/// window too large for its cell coordinates (u16).
fn grid_of(window: [f32; 4]) -> (u32, u32, u32, u32) {
    let (w, h) = (window[2] - window[0], window[3] - window[1]);
    if !(w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite()) {
        return (0, 0, 0, 0);
    }
    let side = BLOCK as f32 * CELL;
    let bx = (w / side).ceil().max(1.0) as u32;
    let bz = (h / side).ceil().max(1.0) as u32;
    if bx > 1 << 12 || bz > 1 << 12 {
        return (0, 0, 0, 0);
    }
    (bx, bz, bx * BLOCK, bz * BLOCK)
}

/// The index cell of world `v` along an axis whose window starts at `o` of `n` cells, clamped into the window.
fn cell(v: f32, o: f32, n: u32) -> u32 {
    ((v - o) / CELL).floor().clamp(0.0, n as f32 - 1.0) as u32
}

/// A model's collision sets and their box, in the model's frame.
struct Shape {
    sets: Vec<CollisionSet>,
    lo: [f32; 3],
    hi: [f32; 3],
}

fn shape(art: &Path, path: &str) -> Option<Shape> {
    let d = model::read_art(art, path)?;
    let mut s = Shape { sets: Vec::new(), lo: [f32::INFINITY; 3], hi: [f32::NEG_INFINITY; 3] };
    for set in crate::m3::collision_sets(&d)?.into_iter().filter(|s| !s.is_empty()) {
        for v in &set.verts {
            for k in 0..3 {
                s.lo[k] = s.lo[k].min(v[k]);
                s.hi[k] = s.hi[k].max(v[k]);
            }
        }
        s.sets.push(set);
    }
    Some(s)
}

/// A model-space box's corners placed by `x`: their x-z range.
fn placed(lo: [f32; 3], hi: [f32; 3], x: &Xform) -> [f32; 4] {
    let mut b = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
    for k in 0..8 {
        let c = [if k & 1 == 0 { lo[0] } else { hi[0] }, if k & 2 == 0 { lo[1] } else { hi[1] }, if k & 4 == 0 { lo[2] } else { hi[2] }];
        let w = x.apply(c);
        b = [b[0].min(w[0]), b[1].min(w[2]), b[2].max(w[0]), b[3].max(w[2])];
    }
    b
}

/// What [`bake`] counted. A layer loaded from a cache (crate `pack`, module `obstacles`) reports only what its bytes
/// hold (the pieces and their triangles, vertices and bytes): the counts of the bake that wrote it are not kept.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Report {
    /// The dressings the map's cells place.
    pub dressings: usize,
    /// Of those: their kit's origin outside the window (with the grid bake's 256 m margin).
    pub dressings_out: usize,
    /// Without a readable file under the art tree.
    pub dressings_missing: usize,
    /// The records of the files read.
    pub records: usize,
    /// Records whose flag 0x40 switches their collision off.
    pub records_off: usize,
    /// Records that do not place an `.m3` model.
    pub records_other: usize,
    /// Records whose model is not under the art tree or has no readable collision-set table.
    pub models_missing: usize,
    /// Records whose model's sets hold no triangle.
    pub records_empty: usize,
    /// Records whose model lies outside the window.
    pub records_out: usize,
    pub pieces: usize,
    pub triangles: usize,
    pub vertices: usize,
    pub flat: usize,
    pub outside: usize,
    pub bytes: usize,
    pub seconds: f32,
}

/// The layer of the dressings `dressings` ([`area::dressings`]), their records' models read under `art` (`None`: no
/// layer), over `window`.
pub fn bake(art: Option<&Path>, dressings: &[area::Dressing], window: [f32; 4]) -> (Vec<u8>, Report) {
    let t0 = std::time::Instant::now();
    let mut rep = Report { dressings: dressings.len(), ..Default::default() };
    let finish = |mut rep: Report, pieces: &[Piece]| {
        let (blob, b) = build(pieces, window);
        (rep.pieces, rep.triangles, rep.vertices, rep.flat, rep.outside, rep.bytes) = (b.pieces, b.triangles, b.vertices, b.flat, b.outside, b.bytes);
        rep.seconds = t0.elapsed().as_secs_f32();
        (blob, rep)
    };
    let Some(art) = art else {
        rep.dressings_missing = dressings.len();
        return finish(rep, &[]);
    };
    let (wx0, wz0, wx1, wz1) = (window[0] - MARGIN, window[1] - MARGIN, window[2] + MARGIN, window[3] + MARGIN);
    let mut files: BTreeMap<String, Option<Arc<Vec<DressRec>>>> = BTreeMap::new();
    let mut shapes: BTreeMap<String, Option<Arc<Shape>>> = BTreeMap::new();
    let mut pieces: Vec<Piece> = Vec::new();
    for d in dressings {
        if !(wx0..wx1).contains(&d.x.pos[0]) || !(wz0..wz1).contains(&d.x.pos[2]) {
            rep.dressings_out += 1;
            continue;
        }
        // the kit's path without its extension
        let stem = if d.path.to_ascii_lowercase().ends_with(".dgn") { &d.path[..d.path.len() - 4] } else { &d.path[..] };
        let f = files.entry(format!("{}\x1f{}", d.path.to_ascii_lowercase(), d.n)).or_insert_with(|| {
            let b = model::read_art(art, &format!("{stem}.{}.dgn", d.n))?;
            dressing::read(&b).map(Arc::new)
        });
        let Some(recs) = f else {
            rep.dressings_missing += 1;
            continue;
        };
        for rec in recs.iter() {
            rep.records += 1;
            if rec.flags & COLLISION_OFF != 0 {
                rep.records_off += 1;
                continue;
            }
            if !rec.path.to_ascii_lowercase().ends_with(".m3") {
                rep.records_other += 1;
                continue;
            }
            let s = shapes.entry(rec.path.to_ascii_lowercase()).or_insert_with(|| shape(art, &rec.path).map(Arc::new));
            let Some(s) = s else {
                rep.models_missing += 1;
                continue;
            };
            if s.sets.is_empty() {
                rep.records_empty += 1;
                continue;
            }
            let x = d.x.then(&rec.x);
            let w = placed(s.lo, s.hi, &x);
            if w[2] < window[0] || w[0] >= window[2] || w[3] < window[1] || w[1] >= window[3] {
                rep.records_out += 1;
                continue;
            }
            let mut piece = Piece::default();
            for set in &s.sets {
                piece.place(set, &x);
            }
            pieces.push(piece);
        }
    }
    rep.pieces = pieces.len();
    finish(rep, &pieces)
}

/// How far outside the window a kit's origin may lie for its dressings to be read (as the grid bake's structures).
const MARGIN: f32 = 256.0;

/// One world's layer from the client's files: the dressings its map's cells place in `bounds` (`World.chunkBounds`,
/// sub-cell units + 1024, as [`crate::bake::read_inputs`]), their records' models read under `art`.
pub fn bake_world(maps: &Path, art: Option<&Path>, map: &str, bounds: [i32; 4]) -> Result<(Vec<u8>, Report), String> {
    let recs = crate::bake::read_props(maps, map, bounds)?;
    Ok(bake(art, &area::dressings(&recs), crate::bake::window(bounds)))
}

// ---------------------------------------------------------------------------------------------
// The layer read in place

/// The obstacle layer of a blob ([`build`]), read in place: a pack's section or a cache file's bytes.
#[derive(Clone)]
pub struct Obstacles {
    b: Blob,
    base: usize,
    len: usize,
    x0: f32,
    z0: f32,
    bx: u32,
    cw: u32,
    ch: u32,
    blocks: usize,
    cells: usize,
    refs: usize,
    table: usize,
    tris: u32,
    /// The first triangle id of each piece, and one past the last one's.
    first: Arc<[u32]>,
}

impl std::fmt::Debug for Obstacles {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Obstacles({} pieces, {} triangles, {} bytes)", self.first.len() - 1, self.tris, self.len)
    }
}

fn rd32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

fn rd64(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3], b[o + 4], b[o + 5], b[o + 6], b[o + 7]])
}

fn rdf32(b: &[u8], o: usize) -> f32 {
    f32::from_bits(rd32(b, o))
}

/// Whether the boxes (x0, y0, z0, x1, y1, z1) share a point.
fn overlaps(a: [f64; 6], b: [f64; 6]) -> bool {
    (0..3).all(|k| a[k] <= b[k + 3] && b[k] <= a[k + 3])
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Whether the triangle `t` (nine f32: a, b, c) and the box `k` (x0, y0, z0, x1, y1, z1) share a point: the
/// separating axes of a box and a triangle (its three, the triangle's normal, its edges by the box's axes).
fn touches(t: &[f32; 9], k: &[f64; 6]) -> bool {
    let (c, h) = (
        [(k[0] + k[3]) / 2.0, (k[1] + k[4]) / 2.0, (k[2] + k[5]) / 2.0],
        [(k[3] - k[0]) / 2.0, (k[4] - k[1]) / 2.0, (k[5] - k[2]) / 2.0],
    );
    let v = [
        [t[0] as f64 - c[0], t[1] as f64 - c[1], t[2] as f64 - c[2]],
        [t[3] as f64 - c[0], t[4] as f64 - c[1], t[5] as f64 - c[2]],
        [t[6] as f64 - c[0], t[7] as f64 - c[1], t[8] as f64 - c[2]],
    ];
    let span = |ax: [f64; 3]| {
        let d = [dot(ax, v[0]), dot(ax, v[1]), dot(ax, v[2])];
        (d[0].min(d[1]).min(d[2]), d[0].max(d[1]).max(d[2]))
    };
    for a in 0..3 {
        let (lo, hi) = span([if a == 0 { 1.0 } else { 0.0 }, if a == 1 { 1.0 } else { 0.0 }, if a == 2 { 1.0 } else { 0.0 }]);
        if lo > h[a] || hi < -h[a] {
            return false;
        }
    }
    let e = [sub(v[1], v[0]), sub(v[2], v[1]), sub(v[0], v[2])];
    let n = cross(e[0], e[1]);
    let r = h[0] * n[0].abs() + h[1] * n[1].abs() + h[2] * n[2].abs();
    if dot(n, v[0]).abs() > r {
        return false;
    }
    for a in e {
        for k in 0..3 {
            let ax = cross(a, [if k == 0 { 1.0 } else { 0.0 }, if k == 1 { 1.0 } else { 0.0 }, if k == 2 { 1.0 } else { 0.0 }]);
            let r = h[0] * ax[0].abs() + h[1] * ax[1].abs() + h[2] * ax[2].abs();
            let (lo, hi) = span(ax);
            if lo > r || hi < -r {
                return false;
            }
        }
    }
    true
}

/// Where the segment `a`-`b` crosses the triangle (nine f32: p0, p1, p2), as its fraction from `a` (in the segment's
/// inside); `None` when it does not.
fn crossing(t: &[f32; 9], a: [f64; 3], b: [f64; 3]) -> Option<f64> {
    let p = [[t[0] as f64, t[1] as f64, t[2] as f64], [t[3] as f64, t[4] as f64, t[5] as f64], [t[6] as f64, t[7] as f64, t[8] as f64]];
    let (d, e1, e2) = (sub(b, a), sub(p[1], p[0]), sub(p[2], p[0]));
    let q = cross(d, e2);
    let det = dot(e1, q);
    if det.abs() < 1e-12 {
        return None; // parallel, or a triangle without area
    }
    let inv = 1.0 / det;
    let tv = sub(a, p[0]);
    let u = dot(tv, q) * inv;
    if !(-1e-9..=1.0 + 1e-9).contains(&u) {
        return None;
    }
    let w = cross(tv, e1);
    let v = dot(d, w) * inv;
    if !(-1e-9..=1.0 + 1e-9).contains(&(u + v)) {
        return None;
    }
    let s = dot(e2, w) * inv;
    (1e-4..1.0 - 1e-4).contains(&s).then_some(s)
}

impl Obstacles {
    pub fn from_bytes(b: impl Into<Blob>) -> Result<Obstacles, String> {
        let b: Blob = b.into();
        let len = b.len();
        Obstacles::within(b, 0, len)
    }

    /// The layer at `base..base + len` of a shared buffer (a pack's section): no copy.
    pub fn within(b: Blob, base: usize, len: usize) -> Result<Obstacles, String> {
        let bad = |what: &str| format!("obstacle layer {what}");
        let end = base.checked_add(len).filter(|e| *e <= b.len()).ok_or_else(|| bad("outside its buffer"))?;
        if len < HEADER_LEN || &b[base..base + 4] != MAGIC {
            return Err("not an obstacle layer".into());
        }
        if rd32(&b, base + 4) != VERSION {
            return Err(format!("obstacle layer version {} (want {VERSION})", rd32(&b, base + 4)));
        }
        let at = |o: usize| base.checked_add(rd64(&b, base + o) as usize).filter(|a| *a <= end).ok_or_else(|| bad("truncated"));
        let (blocks, cells, refs, table) = (at(48)?, at(56)?, at(64)?, at(72)?);
        let (bx, bz, np, nt, entries) = (rd32(&b, base + 24), rd32(&b, base + 28), rd32(&b, base + 32) as usize, rd32(&b, base + 36) as usize, rd32(&b, base + 44) as usize);
        // a table's place and length, inside the blob
        let inside = |a: usize, l: usize| a >= base + HEADER_LEN && a.checked_add(l).is_some_and(|e| e <= end);
        if rdf32(&b, base + 16) != CELL || rd32(&b, base + 20) != BLOCK || bx > (1 << 12) || bz > (1 << 12) {
            return Err(bad("with another index"));
        }
        let nblocks = bx as usize * bz as usize;
        if !inside(blocks, nblocks * 8) || !inside(refs, entries * 4) || !inside(table, np * PIECE_LEN) {
            return Err(bad("truncated"));
        }
        // the tables one after another, each list inside the one it indexes
        if blocks + nblocks * 8 > cells || cells > refs || refs + entries * 4 > table {
            return Err(bad("whose tables are out of order"));
        }
        let ncells = (refs - cells) / CELL_LEN;
        // every block's cells and every cell's triangles inside their lists
        let list = |first: u32, count: u32, len: usize| first as usize + count as usize <= len;
        if (0..nblocks).any(|k| !list(rd32(&b, blocks + k * 8), rd32(&b, blocks + k * 8 + 4), ncells))
            || (0..ncells).any(|k| !list(rd32(&b, cells + k * CELL_LEN + 4), rd32(&b, cells + k * CELL_LEN + 8), entries))
        {
            return Err(bad("whose lists run past their ends"));
        }
        // a block's run holds the cells of that block, no other, ascending: what the reader's search in it assumes
        let word = |k: u32| rd32(&b, cells + k as usize * CELL_LEN);
        let of_block = |k: u32, blk: usize| ((word(k) >> 16) / BLOCK) as usize * bx as usize + ((word(k) & 0xffff) / BLOCK) as usize == blk;
        if (0..nblocks).any(|blk| {
            let (first, count) = (rd32(&b, blocks + blk * 8), rd32(&b, blocks + blk * 8 + 4));
            (first..first + count).any(|k| !of_block(k, blk)) || (first + 1..first + count).any(|k| word(k - 1) >= word(k))
        }) {
            return Err(bad("whose cells are not in their blocks"));
        }
        let (x0, z0) = (rdf32(&b, base + 8), rdf32(&b, base + 12));
        let o = Obstacles {
            b,
            base,
            len,
            x0,
            z0,
            bx,
            cw: bx * BLOCK,
            ch: bz * BLOCK,
            blocks,
            cells,
            refs,
            table,
            tris: nt as u32,
            first: Default::default(),
        };
        let geo0 = table + np * PIECE_LEN;
        let mut first = vec![0u32];
        for p in 0..np {
            let t = table + p * PIECE_LEN;
            // a piece's offset is from the layer's start, as every offset in it (the layer itself may lie anywhere)
            let (tris, verts, rel) = (rd32(&o.b, t) as usize, o.verts_of(p as u32), rd64(&o.b, t + 32) as usize);
            let off = base + rel;
            if rel % 4 != 0 || off < geo0 || !inside(off, (verts + tris) * 12) {
                return Err(bad("with a piece outside it"));
            }
            first.push(first.last().copied().unwrap_or(0) + tris as u32);
        }
        if first.last().copied().unwrap_or(0) != o.tris {
            return Err(bad("whose pieces do not hold its triangles"));
        }
        Ok(Obstacles { first: first.into(), ..o })
    }

    /// The layer's own bytes.
    pub fn bytes(&self) -> &[u8] {
        &self.b[self.base..self.base + self.len]
    }

    pub fn byte_len(&self) -> usize {
        self.len
    }

    /// (pieces, triangles).
    pub fn counts(&self) -> (usize, usize) {
        (self.first.len() - 1, self.tris as usize)
    }

    /// The vertices the pieces hold.
    pub fn vertices(&self) -> usize {
        (0..self.first.len() - 1).map(|p| self.verts_of(p as u32)).sum()
    }

    /// A piece's vertices word without its closed bit.
    fn verts_of(&self, p: u32) -> usize {
        (rd32(&self.b, self.table + p as usize * PIECE_LEN + 4) & !CLOSED) as usize
    }

    /// Whether the piece's mesh is closed (every edge of its triangles shared by exactly two): it has an inside, and
    /// a unit can be in it ([`Self::holds`]).
    pub fn is_closed(&self, p: u32) -> bool {
        rd32(&self.b, self.table + p as usize * PIECE_LEN + 4) & CLOSED != 0
    }

    /// How many of the pieces are closed.
    pub fn closed(&self) -> usize {
        (0..self.first.len() - 1).filter(|&p| self.is_closed(p as u32)).count()
    }

    /// Whether the point `at` (world) is in the solid of the closed piece `p`, or on its faces: when two of three rays
    /// from it ([`INSIDE_RAYS`]) meet an odd number of the piece's faces, or one of them starts on a face. An open piece
    /// has no inside: false.
    pub fn holds(&self, p: u32, at: [f32; 3]) -> bool {
        if !self.is_closed(p) {
            return false;
        }
        let at = at.map(f64::from);
        let (mut odd, mut on) = ([false; 3], false);
        for id in self.first[p as usize]..self.first[p as usize + 1] {
            let Some(t) = self.triangle(id, p) else { continue };
            let (a, b, c) = ([t[0] as f64, t[1] as f64, t[2] as f64], [t[3] as f64, t[4] as f64, t[5] as f64], [t[6] as f64, t[7] as f64, t[8] as f64]);
            let (e1, e2, tv) = (sub(b, a), sub(c, a), sub(at, a));
            for (k, d) in INSIDE_RAYS.iter().enumerate() {
                let q = cross(*d, e2);
                let det = dot(e1, q);
                if det.abs() < 1e-12 {
                    continue; // the ray runs along the face's plane
                }
                let inv = 1.0 / det;
                let u = dot(tv, q) * inv;
                let w = cross(tv, e1);
                let v = dot(*d, w) * inv;
                if u < -1e-9 || v < -1e-9 || u + v > 1.0 + 1e-9 {
                    continue;
                }
                let s = dot(e2, w) * inv;
                if s.abs() <= 1e-3 {
                    on = true; // on the face (to a millimetre: a world coordinate's own precision)
                } else if s > 0.0 {
                    odd[k] ^= true;
                }
            }
        }
        on || odd.iter().filter(|&&o| o).count() >= 2
    }

    /// The piece a triangle id belongs to.
    fn piece_of(&self, id: u32) -> u32 {
        self.first.partition_point(|&f| f <= id) as u32 - 1
    }

    /// A piece's box and where its vertices are.
    fn piece(&self, p: u32) -> Option<([f64; 6], usize)> {
        let t = self.table + p as usize * PIECE_LEN;
        let h = [f64::from(rdf32(&self.b, t + 8)), f64::from(rdf32(&self.b, t + 12)), f64::from(rdf32(&self.b, t + 16)), f64::from(rdf32(&self.b, t + 20)), f64::from(rdf32(&self.b, t + 24)), f64::from(rdf32(&self.b, t + 28))];
        Some((h, rd64(&self.b, t + 32) as usize))
    }

    /// A triangle's nine floats.
    fn triangle(&self, id: u32, p: u32) -> Option<[f32; 9]> {
        let (_, v) = self.piece(p)?;
        let (nv, k) = (self.verts_of(p), (id - self.first[p as usize]) as usize);
        let i = self.base + v + nv * 12 + k * 12;
        let mut t = [0f32; 9];
        for c in 0..3 {
            let ix = rd32(&self.b, i + c * 4) as usize;
            if ix >= nv {
                return None;
            }
            let j = self.base + v + ix * 12;
            t[3 * c..3 * c + 3].copy_from_slice(&[rdf32(&self.b, j), rdf32(&self.b, j + 4), rdf32(&self.b, j + 8)]);
        }
        Some(t)
    }

    /// The index cells the x-z range covers: (x0, z0, x1, z1) in cells; `None` outside the index or not finite.
    fn range(&self, x0: f32, z0: f32, x1: f32, z1: f32) -> Option<(u32, u32, u32, u32)> {
        if self.cw == 0 || self.ch == 0 || x1 < x0 || z1 < z0 || ![x0, z0, x1, z1].iter().all(|v| v.is_finite()) {
            return None;
        }
        let (c, r) = (|v: f32, o: f32| ((v - o) / CELL).floor(), |v: f32, o: f32, n: u32| ((v - o) / CELL).floor().clamp(0.0, n as f32 - 1.0) as u32);
        if c(x1, self.x0) < 0.0 || c(z1, self.z0) < 0.0 || c(x0, self.x0) >= self.cw as f32 || c(z0, self.z0) >= self.ch as f32 {
            return None;
        }
        Some((r(x0, self.x0, self.cw), r(z0, self.z0, self.ch), r(x1, self.x0, self.cw), r(z1, self.z0, self.ch)))
    }

    /// Calls `f` on every triangle the cells of `r` list, until it returns false: whether it called it on all.
    fn visit(&self, r: (u32, u32, u32, u32), mut f: impl FnMut(u32) -> bool) -> bool {
        for cz in r.1..=r.3 {
            for cx in r.0..=r.2 {
                let blk = self.blocks + ((cz / BLOCK) * self.bx + cx / BLOCK) as usize * 8;
                let (cf, cn) = (rd32(&self.b, blk), rd32(&self.b, blk + 4));
                // the block's cells ascending by (z, x): a record's first word is cx | cz << 16
                let want = cx | cz << 16;
                let key = |m: u32| rd32(&self.b, self.cells + (cf + m) as usize * CELL_LEN);
                let (mut lo, mut hi) = (0u32, cn);
                while lo < hi {
                    let m = (lo + hi) / 2;
                    if key(m) < want {
                        lo = m + 1;
                    } else {
                        hi = m;
                    }
                }
                if lo < cn && key(lo) == want {
                    let c = self.cells + (cf + lo) as usize * CELL_LEN;
                    let (f0, n) = (rd32(&self.b, c + 4), rd32(&self.b, c + 8));
                    for k in f0..f0 + n {
                        let id = rd32(&self.b, self.refs + k as usize * 4);
                        if id < self.tris && !f(id) {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }

    /// The pieces with a triangle inside `box` (x0, y0, z0, x1, y1, z1), each once, ascending.
    pub fn pieces_in(&self, b: [f32; 6]) -> Vec<u32> {
        let mut v: Vec<u32> = Vec::new();
        let Some(r) = self.range(b[0], b[2], b[3], b[5]) else { return v };
        let k = b.map(f64::from);
        let mut last: Option<(u32, bool)> = None;
        self.visit(r, |id| {
            let p = self.piece_of(id);
            let pass = match last {
                Some((q, pass)) if q == p => pass,
                _ => {
                    let pass = !self.piece(p).is_some_and(|(h, _)| overlaps(h, k));
                    last = Some((p, pass));
                    pass
                }
            };
            // a piece once found is not tested again, but the search goes on
            if !pass && self.triangle(id, p).is_some_and(|t| tri_box(t).is_some_and(|tb| overlaps(tb, k) && touches(&t, &k))) {
                v.push(p);
                last = Some((p, true));
            }
            true
        });
        v.sort_unstable();
        v.dedup();
        v
    }

    /// A piece with a triangle inside `box` (x0, y0, z0, x1, y1, z1) that `skip` does not name. A face the box only
    /// touches does not count.
    pub fn meets(&self, b: [f32; 6], skip: impl FnMut(u32) -> bool) -> Option<u32> {
        let mut hit = None;
        self.over(b, skip, |p| {
            hit = Some(p);
            false
        });
        hit
    }

    /// Calls `f` on every piece with a triangle inside `box` (x0, y0, z0, x1, y1, z1), as many times as index cells
    /// list one of its triangles (a caller keeps its own list). A face the box only touches does not count.
    pub fn each_in(&self, b: [f32; 6], mut f: impl FnMut(u32)) {
        self.over(b, |_| false, |p| {
            f(p);
            true
        });
    }

    /// The pieces of [`Self::meets`] and [`Self::each_in`]: `skip` names those left out; the first `f` returns false
    /// for is the one found, and the search stops there.
    fn over(&self, b: [f32; 6], mut skip: impl FnMut(u32) -> bool, mut f: impl FnMut(u32) -> bool) -> bool {
        let k = [b[0] + TOUCH, b[1] + TOUCH, b[2] + TOUCH, b[3] - TOUCH, b[4] - TOUCH, b[5] - TOUCH];
        let Some(r) = self.range(k[0], k[2], k[3], k[5]) else { return true };
        let k = k.map(f64::from);
        let mut last: Option<(u32, bool)> = None;
        self.visit(r, |id| {
            let p = self.piece_of(id);
            let pass = match last {
                Some((q, pass)) if q == p => pass,
                _ => {
                    let pass = skip(p) || !self.piece(p).is_some_and(|(h, _)| overlaps(h, k));
                    last = Some((p, pass));
                    pass
                }
            };
            if !pass && self.triangle(id, p).is_some_and(|t| tri_box(t).is_some_and(|t| overlaps(t, k)) && touches(&t, &k)) {
                last = Some((p, true));
                f(p)
            } else {
                true
            }
        })
    }

    /// The highest face of the layer turned up under (`x`, `z`), at least as flatly as the grid's steepest walkable
    /// floor ([`crate::grid::MAX_SLOPE_DEG`]), between `lo` and `hi` (world y): what a unit coming down there stands
    /// on. A face wound the other way (a ceiling seen from below) is not one.
    pub fn top_below(&self, x: f32, lo: f32, z: f32, hi: f32) -> Option<f32> {
        let flat = (crate::grid::MAX_SLOPE_DEG * std::f32::consts::PI / 180.0).cos();
        let mut best: Option<f32> = None;
        let Some(r) = self.range(x - TOUCH, z - TOUCH, x + TOUCH, z + TOUCH) else { return best };
        self.visit(r, |id| {
            let p = self.piece_of(id);
            if let Some(t) = self.triangle(id, p) {
                let (y0, y1) = (t[1].min(t[4]).min(t[7]), t[1].max(t[4]).max(t[7]));
                if y0 <= hi && y1 >= lo {
                    let e = [[t[3] as f64 - t[0] as f64, t[4] as f64 - t[1] as f64, t[5] as f64 - t[2] as f64], [t[6] as f64 - t[0] as f64, t[7] as f64 - t[1] as f64, t[8] as f64 - t[2] as f64]];
                    let n = cross(e[0], e[1]);
                    let len = dot(n, n).sqrt();
                    if len > 0.0 && n[1] / len >= flat as f64 {
                        let det = e[0][0] * e[1][2] - e[0][2] * e[1][0];
                        if det.abs() >= 1e-9 {
                            let (px, pz) = (x as f64 - t[0] as f64, z as f64 - t[2] as f64);
                            let i = (px * e[1][2] - e[0][2] * pz) / det;
                            let j = (e[0][0] * pz - px * e[1][0]) / det;
                            if i >= -1e-4 && j >= -1e-4 && i + j <= 1.0 + 1e-4 {
                                let y = (t[1] as f64 + i * e[0][1] + j * e[1][1]) as f32;
                                if y >= lo && y <= hi && best.is_none_or(|b| y > b) {
                                    best = Some(y);
                                }
                            }
                        }
                    }
                }
            }
            true
        });
        best
    }

    /// Whether the segment `a`-`b` crosses a triangle of a piece `skip` does not name (its ends excluded).
    pub fn blocked(&self, a: [f32; 3], b: [f32; 3], mut skip: impl FnMut(u32) -> bool) -> bool {
        let k = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2]), a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
        let Some(r) = self.range(k[0], k[2], k[3], k[5]) else { return false };
        let (k, a, b) = (k.map(f64::from), a.map(f64::from), b.map(f64::from));
        let mut hit = false;
        let mut last: Option<(u32, bool)> = None;
        self.visit(r, |id| {
            let p = self.piece_of(id);
            let pass = match last {
                Some((q, pass)) if q == p => pass,
                _ => {
                    let pass = skip(p) || !self.piece(p).is_some_and(|(h, _)| overlaps(h, k));
                    last = Some((p, pass));
                    pass
                }
            };
            if !pass && self.triangle(id, p).is_some_and(|t| tri_box(t).is_some_and(|t| overlaps(t, k)) && crossing(&t, a, b).is_some()) {
                hit = true;
                false
            } else {
                true
            }
        });
        hit
    }
}

/// A triangle's box, `None` when a corner is not finite.
fn tri_box(t: [f32; 9]) -> Option<[f64; 6]> {
    let mut k = [f64::INFINITY; 6];
    for c in 0..3 {
        for a in 0..3 {
            let v = t[3 * c + a];
            if !v.is_finite() {
                return None;
            }
            k[a] = k[a].min(v as f64);
            k[a + 3] = k[a + 3].max(v as f64);
        }
    }
    Some(k)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::m3::tests::{m3, m3_sets};
    use std::path::PathBuf;

    /// A cube's twelve triangles from (x, y, z), `s` on a side.
    fn cube(x: f32, y: f32, z: f32, s: f32) -> Piece {
        let v = [[x, y, z], [x + s, y, z], [x + s, y, z + s], [x, y, z + s], [x, y + s, z], [x + s, y + s, z], [x + s, y + s, z + s], [x, y + s, z + s]];
        let f = [[0, 2, 1], [0, 3, 2], [4, 5, 6], [4, 6, 7], [0, 1, 5], [0, 5, 4], [1, 2, 6], [1, 6, 5], [2, 3, 7], [2, 7, 6], [3, 0, 4], [3, 4, 7]];
        Piece { verts: v.to_vec(), tris: f.iter().map(|t| [t[0], t[1], t[2]]).collect() }
    }

    /// A horizontal quad's two triangles at `y` between (x0, z0) and (x1, z1).
    fn floor(x0: f32, y: f32, z0: f32, x1: f32, z1: f32) -> Piece {
        Piece { verts: vec![[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]], tris: vec![[0, 1, 2], [0, 2, 3]] }
    }

    #[test]
    fn a_layer_holds_what_lies_in_its_window() {
        let window = [0.0, 0.0, 1000.0, 1000.0];
        let mut bad = cube(400.0, 0.0, 400.0, 1.0);
        bad.verts[0] = [f32::NAN, 0.0, 400.0];
        let mut thin = cube(500.0, 0.0, 500.0, 1.0);
        thin.tris[0] = [1, 1, 1];
        let (bytes, b) = build(&[cube(10.0, 0.0, 20.0, 2.0), floor(50.0, 3.0, 50.0, 60.0, 60.0), cube(9000.0, 0.0, 0.0, 1.0), bad, thin], window);
        assert_eq!(
            (b.pieces, b.triangles, b.vertices, b.flat, b.outside, b.bytes),
            (4, 32, 27, 6, 12, bytes.len()),
            "five triangles with a corner that is not a number and one without area are left out; the other seven of that cube stay"
        );
        // the cube's x 10..12 lies in two cells: eight of its triangles in both, the faces at x 10 and at x 12 in one
        // each; the floor's x 50..60 and z 50..60 in sixteen
        assert_eq!((rd32(&bytes, 32), rd32(&bytes, 36), rd32(&bytes, 40), rd32(&bytes, 44)), (4, 32, 27, 20 + 32 + 7 + 11), "the header: pieces, triangles, vertices, index entries");
        let o = Obstacles::from_bytes(bytes.clone()).unwrap();
        assert_eq!((o.counts(), o.vertices(), o.byte_len()), ((4, 32), 27, bytes.len()));
        assert_eq!(o.bytes(), &bytes[..]);
        assert_eq!(o.pieces_in([9.0, -1.0, 19.0, 13.0, 3.0, 23.0]), [0]);
        assert_eq!(o.pieces_in([49.0, 2.9, 49.0, 61.0, 3.1, 61.0]), [1]);
        assert_eq!(o.pieces_in([49.0, 0.0, 49.0, 61.0, 2.9, 61.0]), [], "under the floor");
        assert_eq!(o.pieces_in([9000.0, 0.0, 0.0, 9001.0, 1.0, 1.0]), [], "outside the window");
        assert_eq!(o.pieces_in([11.0, 1.0, 21.0, 11.0, 1.0, 21.0]), [], "the layer holds faces: a point inside a solid is on none");
        assert_eq!(o.pieces_in([9.0, -1.0, 19.0, 200.0, 4.0, 200.0]), [0, 1], "across index blocks");
        // the cube is x 10..12, y 0..2, z 20..22
        let none = |_: u32| false;
        assert_eq!(o.meets([11.0, 0.5, 21.0, 15.0, 1.0, 21.5], none), Some(0), "inside it");
        assert_eq!(o.meets([0.0, 0.5, 21.0, 10.5, 1.0, 21.5], none), Some(0), "its corner inside the box");
        assert_eq!(o.meets([12.0, 0.5, 21.0, 16.0, 1.0, 21.5], none), None, "a face only touched");
        assert_eq!(o.meets([12.005, 0.5, 21.0, 16.0, 1.0, 21.5], none), None, "5 mm off");
        assert_eq!(o.meets([11.95, 0.5, 21.0, 16.0, 1.0, 21.5], none), Some(0), "5 cm in");
        assert_eq!(o.meets([11.0, 2.0, 21.0, 15.0, 5.0, 21.5], none), None, "on top of it");
        assert_eq!(o.meets([51.0, 3.0, 51.0, 59.0, 4.0, 59.0], none), None, "standing on the floor");
        assert_eq!(o.meets([51.0, 2.95, 51.0, 59.0, 4.0, 59.0], none), Some(1), "through the floor");
        assert_eq!(o.meets([11.0, 0.5, 21.0, 11.0, 1.0, 21.5], none), None, "a box without width");
        assert_eq!(o.meets([11.0, 0.5, 21.0, 15.0, 1.0, 21.5], |p| p == 0), None, "the piece left out");
        assert_eq!(o.meets([-500.0, 0.5, 21.0, -400.0, 1.0, 21.5], none), None, "outside the window");
        assert!(o.blocked([0.0, 1.0, 21.0], [30.0, 1.0, 21.0], none), "through the cube");
        assert!(!o.blocked([0.0, 5.0, 21.0], [30.0, 5.0, 21.0], none), "over it");
        assert!(!o.blocked([0.0, 1.0, 30.0], [30.0, 1.0, 30.0], none), "beside it");
        assert!(o.blocked([55.0, 5.0, 55.0], [55.0, 0.0, 55.0], none), "through the floor");
        assert!(!o.blocked([50.0, 3.5, 55.0], [60.0, 3.5, 55.0], none), "along the floor");
        assert!(!o.blocked([12.0, 1.0, 21.0], [30.0, 1.0, 21.0], none), "an end on its face");
        assert!(!o.blocked([0.0, 1.0, 21.0], [30.0, 1.0, 21.0], |p| p == 0), "the piece left out");
        assert!(!o.blocked([-50.0, 1.0, 1.0], [-10.0, 1.0, 1.0], none), "outside the window");
        // the same layer inside a larger buffer
        let mut big = vec![0u8; 37];
        big.extend_from_slice(&bytes);
        big.extend_from_slice(&[0u8; 19]);
        let w = Obstacles::within(Blob::from(big.clone()), 37, bytes.len()).unwrap();
        assert_eq!((w.counts(), w.bytes()), (o.counts(), &bytes[..]));
        assert_eq!(w.meets([11.0, 0.5, 21.0, 15.0, 1.0, 21.5], none), Some(0));
        assert!(Obstacles::within(Blob::from(big.clone()), big.len() - 10, 20).is_err(), "past its buffer");
        assert!(Obstacles::within(Blob::from(big.clone()), big.len() + 1, 0).is_err(), "outside its buffer");
        // nothing to hold
        let (empty, e) = build(&[], window);
        assert_eq!((e.pieces, e.triangles, e.bytes), (0, 0, empty.len()));
        let o = Obstacles::from_bytes(empty).unwrap();
        assert_eq!(o.counts(), (0, 0));
        assert_eq!(o.meets([11.0, 0.5, 21.0, 15.0, 1.0, 21.5], none), None);
        assert!(!o.blocked([0.0, 1.0, 21.0], [30.0, 1.0, 21.0], none));
        let (none_, e) = build(&[cube(10.0, 0.0, 20.0, 2.0)], [0.0, 0.0, 0.0, 0.0]);
        assert_eq!((e.pieces, e.triangles, e.outside, e.flat), (0, 0, 12, 0), "an empty window keeps nothing");
        assert_eq!(Obstacles::from_bytes(none_).unwrap().counts(), (0, 0));
    }

    #[test]
    fn a_blocks_cells_are_one_run_across_a_wide_window() {
        // six walls in a row (3 m thick, 9 m long), each in the next block across, all over the same rows of cells
        let walls = (0..6)
            .map(|i| {
                let mut w = cube(5.0 + 65.0 * i as f32, 0.0, 5.0, 3.0);
                for v in &mut w.verts {
                    v[2] = 5.0 + (v[2] - 5.0) * 3.0;
                }
                w
            })
            .collect::<Vec<_>>();
        let (bytes, b) = build(&walls, [0.0, 0.0, 400.0, 200.0]);
        assert_eq!((b.pieces, b.triangles), (6, 72));
        let o = Obstacles::from_bytes(bytes.clone()).unwrap();
        let none = |_: u32| false;
        for i in 0..6u32 {
            let x = 5.0 + 65.0 * i as f32;
            // the unit's box against the wall's west face, at each end of the rows and between
            for z in [5.5f32, 9.5, 13.5] {
                let k = [x - 0.5, 0.5, z - 0.5, x + 0.5, 1.5, z + 0.5];
                assert_eq!(o.pieces_in(k), [i], "wall {i} at z {z}");
                assert_eq!(o.meets(k, none), Some(i), "wall {i} at z {z}");
            }
            assert_eq!(o.meets([x + 1.0, 0.5, 13.0, x + 2.0, 1.5, 13.5], none), None, "inside wall {i}: the layer holds faces");
            assert!(o.blocked([x - 5.0, 1.0, 13.0], [x + 10.0, 1.0, 13.0], none), "through wall {i}");
        }
        assert_eq!(o.meets([40.0, 0.5, 13.0, 41.0, 1.5, 13.5], none), None, "between walls");
        // the block table tiles the cell list: each block's run where the last ended, holding its own cells
        let (bx, ncells) = (rd32(&bytes, 24) as usize, (rd64(&bytes, 64) - rd64(&bytes, 56)) as usize / CELL_LEN);
        let (blocks, cells) = (rd64(&bytes, 48) as usize, rd64(&bytes, 56) as usize);
        let (mut at, mut with_cells) = (0usize, 0usize);
        for blk in 0..bx * rd32(&bytes, 28) as usize {
            let (first, count) = (rd32(&bytes, blocks + blk * 8) as usize, rd32(&bytes, blocks + blk * 8 + 4) as usize);
            if count == 0 {
                continue;
            }
            with_cells += 1;
            assert_eq!(first, at, "block {blk} starts where the last ended");
            for k in at..at + count {
                let w = rd32(&bytes, cells + k * CELL_LEN);
                assert_eq!((w >> 16) as usize / BLOCK as usize * bx + (w & 0xffff) as usize / BLOCK as usize, blk, "cell {k} is block {blk}'s");
                assert!(k == at || rd32(&bytes, cells + (k - 1) * CELL_LEN) < w, "block {blk} ascending");
            }
            at += count;
        }
        assert_eq!((at, with_cells), (ncells, 6), "every cell record is in a block's run; six blocks hold cells");
        // a cell moved into another block's run is refused: the first cells of two blocks with their places swapped
        let mut m = bytes.clone();
        let second = rd32(&m, blocks + 8) as usize;
        let (w0, w1) = (rd32(&m, cells), rd32(&m, cells + second * CELL_LEN));
        m[cells..cells + 4].copy_from_slice(&w1.to_le_bytes());
        m[cells + second * CELL_LEN..cells + second * CELL_LEN + 4].copy_from_slice(&w0.to_le_bytes());
        assert!(Obstacles::from_bytes(m).unwrap_err().contains("not in their blocks"), "a cell in another block's run");
    }

    /// A cube with its faces wound outwards ([`cube`]'s the other way round: the way a model's collision mesh has a
    /// top).
    fn outward(x: f32, y: f32, z: f32, s: f32) -> Piece {
        let mut p = cube(x, y, z, s);
        for t in &mut p.tris {
            t.swap(1, 2);
        }
        p
    }

    #[test]
    fn a_closed_piece_says_so_has_an_inside_and_a_top() {
        // a screen on edge: a quad from the ground up
        let screen = Piece { verts: vec![[100.0, 0.0, 20.0], [100.0, 0.0, 22.0], [100.0, 4.0, 22.0], [100.0, 4.0, 20.0]], tris: vec![[0, 1, 2], [0, 2, 3]] };
        let (bytes, b) = build(&[cube(10.0, 0.0, 20.0, 2.0), floor(50.0, 3.0, 50.0, 60.0, 60.0), screen, outward(200.0, 0.0, 200.0, 2.0)], [0.0, 0.0, 1000.0, 1000.0]);
        assert_eq!((b.pieces, b.triangles, b.vertices), (4, 28, 24));
        let o = Obstacles::from_bytes(bytes.clone()).unwrap();
        assert_eq!((o.is_closed(0), o.is_closed(1), o.is_closed(2), o.is_closed(3)), (true, false, false, true), "the cubes are closed, whichever way their faces wind; a quad is not");
        assert_eq!(o.closed(), 2);
        assert_eq!((o.counts(), o.vertices()), ((4, 28), 24));
        // the piece table: a piece's vertices word carries the bit above the count, and the header's count is the count
        let table = rd64(&bytes, 72) as usize;
        assert_eq!((rd32(&bytes, table + 4), rd32(&bytes, table + PIECE_LEN + 4), rd32(&bytes, table + 3 * PIECE_LEN + 4)), (8 | CLOSED, 4, 8 | CLOSED));
        assert_eq!(rd32(&bytes, 40), 24);
        assert_eq!(o.pieces_in([11.0, 0.5, 21.0, 12.5, 1.0, 21.5]), [0], "a closed piece's triangles are read under the bit");
        assert_eq!(o.pieces_in([201.0, 0.5, 201.0, 202.5, 1.0, 201.5]), [3]);
        // the inside of a closed piece
        assert!(o.holds(0, [11.0, 1.0, 21.0]), "inside the cube (x 10..12, y 0..2, z 20..22)");
        assert!(o.holds(0, [10.0, 0.0, 20.0]), "in its corner");
        assert!(o.holds(0, [12.0, 1.0, 21.0]), "on its face");
        assert!(!o.holds(0, [12.01, 1.0, 21.0]), "a centimetre outside it");
        assert!(!o.holds(0, [11.0, 2.5, 21.0]), "over it");
        assert!(!o.holds(0, [11.0, -0.5, 21.0]), "under it");
        assert!(o.holds(3, [201.0, 1.0, 201.0]), "inside the other cube");
        assert!(!o.holds(1, [55.0, 3.0, 55.0]) && !o.holds(2, [100.0, 2.0, 21.0]), "an open piece has no inside");
        // a top: a face turned up at least as flatly as a walkable floor, between lo and hi under the point
        assert_eq!(o.top_below(201.0, -1.0, 201.0, 5.0), Some(2.0), "the cube's top");
        assert_eq!(o.top_below(201.0, 2.0, 201.0, 5.0), Some(2.0), "found from its own height");
        assert_eq!(o.top_below(201.0, 2.01, 201.0, 5.0), None, "nothing over its top");
        assert_eq!(o.top_below(201.0, -1.0, 201.0, 1.99), None, "its top above the window");
        assert_eq!(o.top_below(203.01, -1.0, 201.0, 5.0), None, "beside it");
        assert_eq!(o.top_below(11.0, 0.5, 21.0, 5.0), None, "the other cube's faces wind inwards: the one at its top is wound down, and is not a top");
        assert_eq!(o.top_below(55.0, 0.0, 55.0, 5.0), None, "a quad wound downwards is not a top either");
        assert_eq!(o.top_below(100.0, 0.0, 21.0, 5.0), None, "a screen on edge has no top");
        assert_eq!(o.top_below(500.0, -1.0, 500.0, 5.0), None, "nothing there");
        // every piece in a box, once per index cell that lists one of its triangles
        let mut in_ = Vec::new();
        o.each_in([9.5, -1.0, 20.5, 10.5, 3.0, 21.5], |p| in_.push(p));
        assert_eq!(in_, [0], "one cell lists it: once");
        in_.clear();
        o.each_in([9.0, -1.0, 19.0, 13.0, 3.0, 23.0], |p| in_.push(p));
        assert!(!in_.is_empty() && in_.iter().all(|&p| p == 0), "its corner inside the box, from every cell that lists it: {in_:?}");
        in_.clear();
        o.each_in([12.0, 0.5, 21.0, 16.0, 1.0, 21.5], |p| in_.push(p));
        assert!(in_.is_empty(), "a face only touched");
        in_.clear();
        o.each_in([-500.0, 0.5, 21.0, -400.0, 1.0, 21.5], |p| in_.push(p));
        assert!(in_.is_empty(), "outside the window");
        in_.clear();
        o.each_in([49.0, 0.0, 49.0, 61.0, 5.0, 61.0], |p| in_.push(p));
        assert!(in_.iter().all(|&p| p == 1), "the floor, and only the floor: {in_:?}");
    }

    #[test]
    fn a_layer_that_is_not_one_is_refused() {
        let (bytes, _) = build(&[cube(10.0, 0.0, 20.0, 2.0)], [0.0, 0.0, 1000.0, 1000.0]);
        let bad = |b: Vec<u8>| Obstacles::from_bytes(b).unwrap_err();
        assert!(bad(vec![]).contains("not an obstacle layer"));
        let mut b = bytes.clone();
        b[0] = b'X';
        assert!(bad(b.clone()).contains("not an obstacle layer"));
        let mut b = bytes.clone();
        b[4..8].copy_from_slice(&3u32.to_le_bytes());
        assert_eq!(bad(b.clone()), "obstacle layer version 3 (want 2)");
        let mut b = bytes.clone();
        b[4..8].copy_from_slice(&1u32.to_le_bytes());
        assert_eq!(bad(b), "obstacle layer version 1 (want 2)", "baked before a piece said whether it is closed");
        let e = bad(bytes[..bytes.len() - 1].to_vec());
        assert!(e.contains("piece outside"), "a piece cut off: {e}");
        assert!(bad(bytes[..60].to_vec()).contains("not an obstacle layer"));
        let at = |b: &[u8], o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap()) as usize;
        assert!(bad(bytes[..at(&bytes, 72) + 4].to_vec()).contains("truncated"), "the piece table cut off");
        let (blocks, cells, refs, table) = (at(&bytes, 48), at(&bytes, 56), at(&bytes, 64), at(&bytes, 72));
        assert!(blocks < cells && cells <= refs && refs <= table);
        let u32_at = |b: &[u8], o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap());
        assert!(u32_at(&bytes, blocks + 4) > 0, "the first block lists cells");
        let mut b = bytes.clone();
        b[16..20].copy_from_slice(&5.0f32.to_le_bytes());
        assert!(bad(b).contains("another index"), "cells of 5 m");
        let mut b = bytes.clone();
        b[20..24].copy_from_slice(&32u32.to_le_bytes());
        assert!(bad(b).contains("another index"), "blocks of 32 cells");
        let mut b = bytes.clone();
        b[24..28].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(bad(b).contains("another index"), "a block count that would overflow");
        let mut b = bytes.clone();
        b[blocks + 4..blocks + 8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(bad(b).contains("lists run past"), "a block's cells past the list");
        let mut b = bytes.clone();
        b[cells + 8..cells + 12].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(bad(b).contains("lists run past"), "a cell's triangles past the list");
        let mut b = bytes.clone();
        b[table + 32..table + 40].copy_from_slice(&(bytes.len() as u64).to_le_bytes());
        assert!(bad(b).contains("piece outside"), "a piece's vertices past the blob");
        let mut b = bytes.clone();
        b[56..64].copy_from_slice(&((refs + 4) as u64).to_le_bytes());
        assert!(bad(b).contains("out of order"), "the cell list after the triangle list");
        let mut b = bytes.clone();
        b[36..40].copy_from_slice(&11u32.to_le_bytes());
        assert!(Obstacles::from_bytes(b).is_err(), "fewer triangles than the pieces hold");
        let mut b = bytes.clone();
        b[44..48].copy_from_slice(&(((table - refs) / 4 + 1) as u32).to_le_bytes());
        assert!(bad(b).contains("out of order"), "an index list longer than its table");
        let mut b = bytes.clone();
        b[table + 8..table + 12].copy_from_slice(&f32::NAN.to_le_bytes());
        assert_eq!(Obstacles::from_bytes(b).unwrap().counts(), (1, 12), "a box that is not a number overlaps nothing");
        let mut b = bytes.clone();
        b[refs..refs + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(Obstacles::from_bytes(b).unwrap().counts(), (1, 12), "an id past the triangles is skipped");
    }

    /// An art tree for a test, under the temp dir (as the pack crate's tests make theirs); removed with it.
    struct Art(PathBuf);

    impl Art {
        fn new(tag: &str) -> Art {
            let root = std::env::temp_dir().join(format!("nav-obstacle-{tag}-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
            std::fs::create_dir_all(&root).unwrap();
            Art(root)
        }

        fn put(&self, path: &str, bytes: &[u8]) {
            let f = self.0.join(path);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, bytes).unwrap();
        }
    }

    impl Drop for Art {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_dressings_colliding_records_are_its_pieces() {
        let art = Art::new("bake");
        let v = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 2.0, 0.0], [1.0, 2.0, 0.0], [1.0, 2.0, 1.0], [0.0, 2.0, 1.0]];
        let i = [0u32, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 1, 2, 6, 1, 6, 5, 2, 3, 7, 2, 7, 6, 3, 0, 4, 3, 4, 7];
        let mut wall = m3(&v, &[(&[0, 1, 2], 0x02, 0, 4)], false);
        m3_sets(&mut wall, &[Some((&v, &i))]);
        let mut bare = m3(&v, &[(&[0, 1, 2], 0x02, 0, 4)], false);
        m3_sets(&mut bare, &[None]);
        art.put("Art/Wall.m3", &wall);
        art.put("Art/Bare.m3", &bare);
        art.put("Kit/STR_T.1.dgn", &dressing::tests::file(&[
            (0, "Art\\Wall.m3", [5.0, 0.0, 0.0]),
            (COLLISION_OFF, "Art\\Wall.m3", [9.0, 0.0, 0.0]),
            (0x20, "art\\WALL.M3", [5.0, 0.0, 4.0]),
            (0, "Kit\\Floor.i3", [0.0, 0.0, 0.0]),
            (0, "Art\\None.m3", [0.0, 0.0, 0.0]),
            (0x60, "art\\wall.m3", [20.0, 0.0, 0.0]),
            (0, "Art\\Bare.m3", [30.0, 0.0, 0.0]),
            (0, "Art\\Wall.m3", [2000.0, 0.0, 0.0]),
        ]));
        let kit = |uid: u32, n: u32, pos: [f32; 3]| area::Dressing { uid, path: "Kit\\STR_T.dgn".into(), n, x: Xform { pos, rot: [0.0, 0.0, 0.0, 1.0], scale: 1.0 } };
        let dressings = [kit(7, 1, [100.0, 0.0, 200.0]), kit(8, 2, [100.0, 0.0, 200.0]), kit(9, 1, [5000.0, 0.0, 5000.0])];
        let (bytes, r) = bake(Some(&art.0), &dressings, [0.0, 0.0, 1000.0, 1000.0]);
        assert_eq!(
            (r.dressings, r.dressings_out, r.dressings_missing, r.records, r.records_off, r.records_other, r.models_missing, r.records_empty, r.records_out),
            (3, 1, 1, 8, 2, 1, 1, 1, 1)
        );
        assert_eq!((r.pieces, r.triangles, r.vertices, r.flat, r.outside, r.bytes), (2, 24, 16, 0, 0, bytes.len()));
        let o = Obstacles::from_bytes(bytes).unwrap();
        // a record's scale is its model's (2: the cube is 2 x 4 x 2 m) and its position is not scaled: the first cube
        // is x 105..107, y 0..4, z 200..202
        let around = |x: f32, y: f32, z: f32| [x - 1.5, y - 1.5, z - 1.5, x + 1.5, y + 1.5, z + 1.5];
        assert_eq!(o.pieces_in(around(106.0, 1.0, 201.0)), [0]);
        assert_eq!(o.pieces_in(around(106.0, 1.0, 205.0)), [1], "a hidden prop still collides");
        assert_eq!(o.pieces_in(around(106.0, 1.0, 203.0)), [0, 1], "between them");
        assert_eq!(o.pieces_in(around(114.0, 1.0, 201.0)), [], "collision switched off");
        assert_eq!(o.pieces_in(around(141.0, 1.0, 205.0)), [], "hidden and switched off");
        assert_eq!(o.pieces_in(around(161.0, 1.0, 201.0)), [], "a model without collision");
        assert_eq!(o.pieces_in(around(101.0, 1.0, 201.0)), [], "a model that is not in the tree");
        assert_eq!(o.pieces_in(around(2001.0, 1.0, 201.0)), [], "outside the window");
        assert_eq!(o.meets(around(106.0, 1.0, 201.0), |p| p == 0), None, "the piece left out");
        assert!(o.blocked([100.0, 1.0, 201.0], [110.0, 1.0, 201.0], |_| false), "through the cube");
        assert!(!o.blocked([100.0, 1.0, 201.0], [110.0, 1.0, 201.0], |p| p == 0), "the piece left out");
        // without an art tree, or without dressings: an empty layer
        let (bytes, r) = bake(None, &dressings, [0.0, 0.0, 1000.0, 1000.0]);
        assert_eq!((r.dressings, r.dressings_missing, r.pieces, r.bytes), (3, 3, 0, bytes.len()));
        let (bytes, r) = bake(Some(&art.0), &[], [0.0, 0.0, 1000.0, 1000.0]);
        assert_eq!((r.dressings, r.records, r.pieces, r.bytes), (0, 0, 0, bytes.len()));
    }
}
