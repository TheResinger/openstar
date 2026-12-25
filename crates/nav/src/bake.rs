//! Baking a nav grid from what the caller read of a world: the terrain of its 16 m tiles and the triangles a mover
//! collides with, each model with the places it stands in ([`Inputs`]; this crate reads no file of the game's). They are
//! rasterised into columns of a cell of solid spans (the Recast heightfield's idea, our own code), then floors, cell classes,
//! regions and the region graph. Each placement's world box is binned by the tiles it covers; tiles are rasterised
//! and finished in parallel, each by one thread with its placements in the order given, so the bytes do not depend on
//! the threads.
//!
//! Solid spans: every triangle is clipped to each column it covers; the clipped polygon's height range is a span,
//! walkable on top when the triangle faces up steeply enough ([`Inputs::max_slope`]) (the client's
//! winding faces floors up). Spans that touch (0.1 m) merge; the merged top keeps the walkable flag when the tops are
//! within a step ([`STEP`]), else the higher top's. A floor keeps how far down its walkable surface goes in the column,
//! as far as it is one surface, so that a slope is told from a ledge ([`step_ok`]). The terrain is a surface 1 m thick at its
//! height (BEST GUESS), walkable where its triangles that lie in the cell are; a cell in a hole has none. A
//! floor is a span's top with the open space up to the next span; it is walkable when its top is and the agent fits
//! under what is over it (AGENT_H).

use std::collections::{BTreeMap, HashMap};

use crate::grid::Floor;
use crate::grid::*;

/// One tile's terrain.
#[derive(Debug, Clone)]
pub struct Terrain {
    /// The tile's global index: floor(world / 16) + [`ORIGIN`].
    pub gx: i32,
    pub gz: i32,
    /// The heights of its 9 x 9 corners 2 m apart, x fastest, in eighths of a metre over -2048 (as the client's
    /// samples, without their hole bit).
    pub corners: Box<[u16; SAMPLES * SAMPLES]>,
    /// The height at the middle of each of its 8 x 8 quads, where its four triangles meet; `NaN` for a quad that is a
    /// hole.
    pub centres: Box<[f32; QUADS * QUADS]>,
}

/// The quads of a tile's side, and the cells of a quad's.
pub const QUADS: usize = SAMPLES - 1;
const QUAD_CELLS: usize = CELLS / QUADS;

impl Terrain {
    /// Terrain whose corners have the heights `f(i, j)`, each quad's middle their mean (tests).
    pub fn from_heights(gx: i32, gz: i32, f: impl Fn(usize, usize) -> f32) -> Terrain {
        let corners: Box<[u16; SAMPLES * SAMPLES]> = Box::new(std::array::from_fn(|k| q_of(f(k % SAMPLES, k / SAMPLES))));
        let y = |i: usize, j: usize| y_of(corners[j * SAMPLES + i]);
        let centres = Box::new(std::array::from_fn(|k| {
            let (i, j) = (k % QUADS, k / QUADS);
            (y(i, j) + y(i + 1, j) + y(i, j + 1) + y(i + 1, j + 1)) * 0.25
        }));
        Terrain { gx, gz, corners, centres }
    }

    /// The height at the middle of a cell's quad.
    fn centre(&self, cell: usize) -> f32 {
        self.centres[cell / CELLS / QUAD_CELLS * QUADS + cell % CELLS / QUAD_CELLS]
    }

    /// The height at a cell's centre as the grid's reader has it, and how much it rises over half a cell each way;
    /// `None` in a hole.
    fn at(&self, cell: usize) -> Option<(f32, f32)> {
        if self.centre(cell).is_nan() {
            return None;
        }
        let (q, u, v) = in_quad(&self.corners, cell);
        Some((blend(q, u, v), half_cell_rise(q, u, v)))
    }

    /// Whether the triangles that lie in a cell (its quad's, on the side the cell is nearest, or on two) are flat enough.
    fn walkable(&self, cell: usize, walk_cos: f32) -> bool {
        let middle = self.centre(cell);
        let (q, u, v) = in_quad(&self.corners, cell);
        let [c00, c10, c01, c11] = q.map(y_of);
        // a triangle from the quad's middle to a side 2 m long, 1 m away: how it rises to the side and along it
        let flat = |(a, b): (f32, f32)| {
            let (out, along) = ((a + b) * 0.5 - middle, (b - a) * 0.5);
            1.0 / (1.0 + out * out + along * along).sqrt() >= walk_cos
        };
        let (dx, dz) = ((u - 0.5).abs(), (v - 0.5).abs());
        let on_x = || flat(if u < 0.5 { (c00, c01) } else { (c10, c11) });
        let on_z = || flat(if v < 0.5 { (c00, c10) } else { (c01, c11) });
        (dx < dz || on_x()) && (dz < dx || on_z())
    }
}

/// The samples of the quad a cell lies in, and where in it (0..1) the cell's centre is.
fn in_quad(corners: &[u16; SAMPLES * SAMPLES], cell: usize) -> ([u16; 4], f32, f32) {
    let (x, z) = (cell % CELLS, cell / CELLS);
    let k = z / QUAD_CELLS * SAMPLES + x / QUAD_CELLS;
    let part = |c: usize| ((c % QUAD_CELLS) as f32 + 0.5) / QUAD_CELLS as f32;
    ([corners[k], corners[k + 1], corners[k + SAMPLES], corners[k + SAMPLES + 1]], part(x), part(z))
}

/// Where a model stands: the images of its x, y and z axes, then of its origin (an affine transform by columns).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place(pub [f32; 12]);

impl Place {
    pub const HERE: Place = Place([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]);

    #[inline]
    pub fn apply(&self, v: [f32; 3]) -> [f32; 3] {
        let m = &self.0;
        std::array::from_fn(|i| m[i] * v[0] + m[3 + i] * v[1] + m[6 + i] * v[2] + m[9 + i])
    }
}

/// A model a mover collides with, and everywhere it stands.
#[derive(Debug, Clone, Default)]
pub struct Solid {
    /// Its colliding triangles in its own frame, 9 floats each (a, b, c).
    pub tris: Vec<[f32; 9]>,
    /// It is a prop, not a part of a structure: its floors no walk reaches are pruned ([`prune`]).
    pub prop: bool,
    pub places: Vec<Place>,
}

/// What a grid is baked from.
#[derive(Debug, Clone)]
pub struct Inputs {
    pub terrain: Vec<Terrain>,
    pub solids: Vec<Solid>,
    /// The steepest ground taken for walkable (degrees from level): [`MAX_SLOPE_DEG`] or [`EASY_SLOPE_DEG`].
    pub max_slope: f32,
    /// The highest ledge stepped onto (m): [`STEP`] or [`EASY_STEP`].
    pub max_step: f32,
}

/// What a bake did.
#[derive(Debug, Clone, Default)]
pub struct BakeReport {
    pub terrain_tiles: usize,
    /// The structures' parts and the props placed over the grid, and their triangles.
    pub structures: usize,
    pub triangles: usize,
    pub props: usize,
    pub prop_triangles: usize,
    pub tiles: usize,
    pub layered: usize,
    pub complex_columns: usize,
    pub entries: usize,
    pub regions: usize,
    pub edges: usize,
    /// Walkable prop floors no walk reaches, pruned (`prune`).
    pub pruned: usize,
    pub bytes: usize,
    pub seconds: f64,
}

/// The terrain surface's thickness in a column with structure spans (BEST GUESS).
pub const TERRAIN_THICK: f32 = 1.0;

#[derive(Clone, Copy, Debug)]
struct Span {
    lo: f32,
    hi: f32,
    walk: bool,
    /// Every surface of it is an `.m3` prop's (not the terrain's, not a structure's).
    prop: bool,
}

/// A tile's columns under way.
struct Columns {
    spans: Vec<Vec<Span>>,
    /// The height ranges of the walkable triangles in each column.
    walks: Vec<Vec<(f32, f32)>>,
}

impl Columns {
    fn new() -> Columns {
        Columns { spans: vec![Vec::new(); CELLS * CELLS], walks: vec![Vec::new(); CELLS * CELLS] }
    }
}

/// Walkable triangles of a cell no farther apart in height than this are one surface (m); more is a ledge.
const JOINED: f32 = 0.15;

/// How far down the walkable surface with its top at `top` goes: the ranges (`walks`, highest top first) from there
/// down, each joined to the one before.
fn low_of(walks: &[(f32, f32)], top: f32) -> f32 {
    let mut low = top;
    for &(lo, hi) in walks.iter().filter(|w| w.1 <= top + 0.1) {
        if hi < low - JOINED {
            break;
        }
        low = low.min(lo);
    }
    low
}

/// A floor of a complex column: its top (q) and ceiling (code), class and region, whether its span is a prop's alone, and
/// how far its surface goes down (eighths).
#[derive(Clone, Copy, Debug)]
struct Entry {
    top: u16,
    ceil: u8,
    cls: u8,
    region: u8,
    prop: bool,
    low: u8,
}

/// A finished tile before encoding.
struct TileData {
    gx: i32,
    gz: i32,
    /// 9 x 9 q samples or none.
    heights: Option<Box<[u16; SAMPLES * SAMPLES]>>,
    /// Terrain cells' classes (0 blocked, 1 walk, 2 walk + edge, NO_GROUND).
    tcls: Box<[u8; CELLS * CELLS]>,
    treg: Box<[u8; CELLS * CELLS]>,
    /// Complex columns: (cell, floors).
    complex: Vec<(u16, Vec<Entry>)>,
    nregions: u16,
    first_region: u32,
}

fn add_span(col: &mut Vec<Span>, mut s: Span) {
    const TOUCH: f32 = 0.1;
    let mut i = 0;
    while i < col.len() {
        let c = col[i];
        if c.lo > s.hi + TOUCH {
            break;
        }
        if c.hi < s.lo - TOUCH {
            i += 1;
            continue;
        }
        // merge c into s
        let walk = if (c.hi - s.hi).abs() <= STEP { c.walk || s.walk } else if c.hi > s.hi { c.walk } else { s.walk };
        s = Span { lo: c.lo.min(s.lo), hi: c.hi.max(s.hi), walk, prop: c.prop && s.prop };
        col.remove(i);
    }
    col.insert(i, s);
}

/// Merge a column's spans whose gap is under the agent's height: such a gap holds no walkable floor (a span's top is
/// walkable only with that much free over it), so only unwalkable floors go.
fn solidify(col: &mut Vec<Span>) {
    let mut k = 0;
    while k + 1 < col.len() {
        let (a, b) = (col[k], col[k + 1]);
        if b.lo - a.hi < AGENT_H {
            col[k] = Span { lo: a.lo, hi: b.hi, walk: b.walk, prop: a.prop && b.prop };
            col.remove(k + 1);
        } else {
            k += 1;
        }
    }
}

/// Over a column's highest walkable floor below it, a solid this far up or more changes no step (a step climbs at most
/// `CLIMB_DIAG` and needs `AGENT_H` free over the higher floor).
pub const REACH: f32 = CLIMB_DIAG + AGENT_H;

/// Drop the prop spans out of reach (BEST GUESS): an `.m3` prop's span under a column's lowest walkable floor (a
/// rock's foot buried under the terrain), and an unwalkable one (a canopy's underside, a hut's roof) whose bottom is
/// `REACH` or more over the highest walkable floor under it, or, in a column with no walkable floor, over its lowest
/// span. No step and no walkable floor changes (their clearances stay over the agent's height); only sight passes where the dropped
/// solid was (through tree tops). Terrain and structure spans all stay: a room's ceiling blocks sight up.
fn out_of_reach(col: &mut Vec<Span>) {
    // under the lowest walkable floor nothing walks: the prop spans there (a rock's buried foot) go
    if let Some(w) = col.iter().position(|s| s.walk) {
        let mut k = 0;
        col.retain(|s| {
            k += 1;
            k > w || !s.prop
        });
    }
    let mut anchor: Option<f32> = None;
    let mut k = 0;
    while k < col.len() {
        let s = col[k];
        if k == 0 || s.walk || !s.prop || anchor.is_some_and(|a| s.lo < a + REACH) {
            if s.walk {
                anchor = Some(s.hi);
            }
            k += 1;
        } else {
            col.remove(k);
        }
    }
}

/// Clip the triangle to the column whose corner is (x0, z0): the clipped part's height range.
fn clip_range(t: &[f32; 9], x0: f32, z0: f32) -> Option<(f32, f32)> {
    let mut a: [[f32; 3]; 12] = [[0.0; 3]; 12];
    let mut b: [[f32; 3]; 12] = [[0.0; 3]; 12];
    let mut n = 3;
    for k in 0..3 {
        a[k] = [t[3 * k], t[3 * k + 1], t[3 * k + 2]];
    }
    // planes: x >= x0, x <= x0 + CELL, z >= z0, z <= z0 + CELL
    for plane in 0..4 {
        let (axis, lim, keep_ge) = match plane {
            0 => (0, x0, true),
            1 => (0, x0 + CELL, false),
            2 => (2, z0, true),
            _ => (2, z0 + CELL, false),
        };
        let inside = |p: &[f32; 3]| if keep_ge { p[axis] >= lim } else { p[axis] <= lim };
        let mut m = 0;
        for i in 0..n {
            let p = a[i];
            let q = a[(i + 1) % n];
            let (ip, iq) = (inside(&p), inside(&q));
            if ip {
                if m < 12 {
                    b[m] = p;
                    m += 1;
                }
            }
            if ip != iq {
                let d = q[axis] - p[axis];
                if d.abs() > 1e-12 {
                    let k = (lim - p[axis]) / d;
                    if m < 12 {
                        b[m] = [p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k, p[2] + (q[2] - p[2]) * k];
                        m += 1;
                    }
                }
            }
        }
        if m == 0 {
            return None;
        }
        a = b;
        n = m;
    }
    let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
    for p in &a[..n] {
        lo = lo.min(p[1]);
        hi = hi.max(p[1]);
    }
    Some((lo, hi))
}

/// Rasterise one world-space triangle into one tile's columns (the tile whose corner is world (`tx0`, `tz0`)).
fn rasterise(tri: &[f32; 9], tx0: f32, tz0: f32, cols: &mut Option<Columns>, walk_cos: f32, prop: bool, rays: &mut Vec<(u16, f32, i8)>) {
    let xs = [tri[0], tri[3], tri[6]];
    let zs = [tri[2], tri[5], tri[8]];
    let (x0, x1) = (xs[0].min(xs[1]).min(xs[2]), xs[0].max(xs[1]).max(xs[2]));
    let (z0, z1) = (zs[0].min(zs[1]).min(zs[2]), zs[0].max(zs[1]).max(zs[2]));
    if x1 < tx0 || z1 < tz0 || x0 >= tx0 + TILE || z0 >= tz0 + TILE || !(x1 - x0 <= 4096.0 && z1 - z0 <= 4096.0) {
        return;
    }
    let (ax, ay, az) = (tri[0], tri[1], tri[2]);
    let u = [tri[3] - ax, tri[4] - ay, tri[5] - az];
    let v = [tri[6] - ax, tri[7] - ay, tri[8] - az];
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if !(len > 1e-9) {
        return;
    }
    // the client's winding faces floors up ((b - a) x (c - a): the Exo-Lab 985 interior's floors at local y -4..0 face
    // up, its ceilings at 9..18 down): only an up-facing surface is a floor
    let walk = n[1] / len >= walk_cos;
    let (ix0, ix1) = (((x0.max(tx0) - tx0) / CELL) as usize, ((x1.min(tx0 + TILE - 0.001) - tx0) / CELL) as usize);
    let (iz0, iz1) = (((z0.max(tz0) - tz0) / CELL) as usize, ((z1.min(tz0 + TILE - 0.001) - tz0) / CELL) as usize);
    for iz in iz0..=iz1 {
        for ix in ix0..=ix1 {
            let Some((lo, hi)) = clip_range(tri, tx0 + ix as f32 * CELL, tz0 + iz as f32 * CELL) else { continue };
            let cols = cols.get_or_insert_with(Columns::new);
            add_span(&mut cols.spans[iz * CELLS + ix], Span { lo, hi, walk, prop });
            if walk {
                cols.walks[iz * CELLS + ix].push((lo, hi));
            }
            // the column's ray (a vertical line just off its centre, off the 1/1024 m vertex lattice): where it crosses
            // the triangle, and whether it goes in (the surface faces down) or out
            if n[1] != 0.0 {
                let (px, pz) = (tx0 + ix as f32 * CELL + RAY_OFF, tz0 + iz as f32 * CELL + RAY_OFF2);
                let d = (tri[5] - tri[8]) * (tri[0] - tri[6]) + (tri[6] - tri[3]) * (tri[2] - tri[8]);
                if d.abs() > 1e-12 {
                    let l1 = ((tri[5] - tri[8]) * (px - tri[6]) + (tri[6] - tri[3]) * (pz - tri[8])) / d;
                    let l2 = ((tri[8] - tri[2]) * (px - tri[6]) + (tri[0] - tri[6]) * (pz - tri[8])) / d;
                    let l3 = 1.0 - l1 - l2;
                    if l1 >= 0.0 && l2 >= 0.0 && l3 >= 0.0 {
                        let y = l1 * tri[1] + l2 * tri[4] + l3 * tri[7];
                        rays.push(((iz * CELLS + ix) as u16, y, if n[1] < 0.0 { 1 } else { -1 }));
                    }
                }
            }
        }
    }
}

/// The column ray's offset from a column's corner (BEST GUESS: near the centre, off the vertex lattice).
const RAY_OFF: f32 = 0.5 * CELL + 0.000_137;
const RAY_OFF2: f32 = 0.5 * CELL + 0.000_291;

/// One placement's insides along the columns' rays, as spans (BEST GUESS): along a column's ray a down-facing
/// surface goes into the model's solid and an up-facing one out of it; where the count is above zero the ray is inside
/// (a rock, a pillar sunk in the terrain, a slab between its faces). A column whose crossings do not come back to zero
/// (the model is open along that ray: a single-sided plane, a hull with a hole) gives nothing.
fn insides(rays: &mut Vec<(u16, f32, i8)>, cols: &mut Option<Columns>, prop: bool) {
    if rays.is_empty() {
        return;
    }
    rays.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut i = 0;
    let mut found: Vec<(f32, f32)> = Vec::new();
    while i < rays.len() {
        let cell = rays[i].0;
        let mut j = i;
        while j < rays.len() && rays[j].0 == cell {
            j += 1;
        }
        let (mut count, mut start, mut ok) = (0i32, 0.0f32, true);
        found.clear();
        for &(_, y, e) in &rays[i..j] {
            let was = count;
            count += e as i32;
            if count < 0 {
                ok = false;
                break;
            }
            if was == 0 && count > 0 {
                start = y;
            } else if was > 0 && count == 0 && y > start {
                found.push((start, y));
            }
        }
        if ok && count == 0
            && let Some(cols) = cols.as_mut()
        {
            for &(lo, hi) in &found {
                add_span(&mut cols.spans[cell as usize], Span { lo, hi, walk: false, prop });
            }
        }
        i = j;
    }
    rays.clear();
}

/// A placed model's world-space box in x and z (its model-space box's corners transformed).
fn placed_box(lo: [f32; 3], hi: [f32; 3], x: &Place) -> [f32; 4] {
    let mut b = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
    for k in 0..8 {
        let c = [if k & 1 == 0 { lo[0] } else { hi[0] }, if k & 2 == 0 { lo[1] } else { hi[1] }, if k & 4 == 0 { lo[2] } else { hi[2] }];
        let w = x.apply(c);
        b = [b[0].min(w[0]), b[1].min(w[2]), b[2].max(w[0]), b[3].max(w[2])];
    }
    b
}

/// Bake the nav grid of `bounds` (x0, z0, x1, z1: tiles, both ends in it, in their global indices).
pub fn bake(inputs: &Inputs, bounds: [i32; 4]) -> (Vec<u8>, BakeReport) {
    let t0 = std::time::Instant::now();
    let mut rep = BakeReport::default();
    let mut terrain: BTreeMap<(i32, i32), &Terrain> = BTreeMap::new();
    for t in inputs.terrain.iter().filter(|t| (bounds[0]..=bounds[2]).contains(&t.gx) && (bounds[1]..=bounds[3]).contains(&t.gz)) {
        terrain.entry((t.gx, t.gz)).or_insert(t);
    }
    rep.terrain_tiles = terrain.len();
    let walk_cos = inputs.max_slope.to_radians().cos();
    // every placement's world box, binned by the tiles it covers
    let solids = &inputs.solids;
    let mut placed: Vec<(u32, Place)> = Vec::new();
    let (wx0, wz0) = ((bounds[0] - ORIGIN) as f32 * TILE, (bounds[1] - ORIGIN) as f32 * TILE);
    let (wx1, wz1) = ((bounds[2] + 1 - ORIGIN) as f32 * TILE, (bounds[3] + 1 - ORIGIN) as f32 * TILE);
    let mut bins: BTreeMap<(i32, i32), Vec<u32>> = BTreeMap::new();
    for (si, s) in solids.iter().enumerate().filter(|(_, s)| !s.tris.is_empty()) {
        let (mut lo, mut hi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
        for t in &s.tris {
            for k in 0..9 {
                lo[k % 3] = lo[k % 3].min(t[k]);
                hi[k % 3] = hi[k % 3].max(t[k]);
            }
        }
        for x in &s.places {
            let b = placed_box(lo, hi, x);
            // (no size limit on the box: one stray triangle can stretch a structure's box over kilometres, and the
            // rasteriser drops such a triangle itself; the bins are clamped to the grid)
            if b[2] < wx0 || b[3] < wz0 || b[0] >= wx1 || b[1] >= wz1 || !b.iter().all(|v| v.is_finite()) {
                continue;
            }
            if s.prop {
                rep.props += 1;
                rep.prop_triangles += s.tris.len();
            } else {
                rep.structures += 1;
                rep.triangles += s.tris.len();
            }
            let k = placed.len() as u32;
            placed.push((si as u32, *x));
            let g = |v: f32, w0: f32, w1: f32| ((v.clamp(w0, w1 - 0.001) / TILE).floor() as i32) + ORIGIN;
            for gz in g(b[1], wz0, wz1)..=g(b[3], wz0, wz1) {
                for gx in g(b[0], wx0, wx1)..=g(b[2], wx0, wx1) {
                    bins.entry((gx, gz)).or_default().push(k);
                }
            }
        }
    }
    // every tile with terrain or a placement over it, in order; rasterised and finished in parallel, a tile at a time
    let mut keys: Vec<(i32, i32)> = terrain.keys().copied().chain(bins.keys().copied()).collect();
    keys.sort_unstable();
    keys.dedup();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 8);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut built: Vec<Option<TileData>> = (0..keys.len()).map(|_| None).collect();
    std::thread::scope(|sc| {
        let hs: Vec<_> = (0..threads)
            .map(|_| {
                let (keys, next, terrain, bins, placed) = (&keys, &next, &terrain, &bins, &placed);
                sc.spawn(move || {
                    let mut out = Vec::new();
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(&(gx, gz)) = keys.get(i) else { break };
                        let (tx0, tz0) = ((gx - ORIGIN) as f32 * TILE, (gz - ORIGIN) as f32 * TILE);
                        let mut cols: Option<Columns> = None;
                        let mut rays = Vec::new();
                        for &k in bins.get(&(gx, gz)).map_or(&[][..], |v| v.as_slice()) {
                            let (si, x) = &placed[k as usize];
                            let s = &solids[*si as usize];
                            for t in &s.tris {
                                let a = x.apply([t[0], t[1], t[2]]);
                                let b = x.apply([t[3], t[4], t[5]]);
                                let c = x.apply([t[6], t[7], t[8]]);
                                rasterise(&[a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]], tx0, tz0, &mut cols, walk_cos, s.prop, &mut rays);
                            }
                            insides(&mut rays, &mut cols, s.prop);
                        }
                        out.push((i, finish_tile(gx, gz, terrain.get(&(gx, gz)).copied(), cols, walk_cos)));
                    }
                    out
                })
            })
            .collect();
        for h in hs {
            for (i, d) in h.join().expect("tile build") {
                built[i] = Some(d);
            }
        }
    });
    let mut data: Vec<TileData> = built.into_iter().flatten().collect();
    let (mut regions, mut edges) = link(&mut data, inputs.max_step);
    // the floors no walk reaches go (canopies, roofs), then the links again
    rep.pruned = prune(&mut data, &regions, &edges);
    if rep.pruned > 0 {
        for d in data.iter_mut() {
            // a terrain cell's class is a value (1 walk, 2 walk + edge), not flags: the edge cells stay walkable
            d.tcls.iter_mut().filter(|c| **c == 2).for_each(|c| *c = 1);
            d.treg.iter_mut().for_each(|r| *r = NO_REGION);
            for (_, fl) in d.complex.iter_mut() {
                for e in fl.iter_mut() {
                    e.cls &= WALK;
                    e.region = NO_REGION;
                }
            }
            d.nregions = 0;
            d.first_region = 0;
        }
        (regions, edges) = link(&mut data, inputs.max_step);
    }
    let blob = encode(&data, &regions, &edges, inputs.max_step);
    let nav = Nav::from_bytes(blob.clone()).expect("final nav");
    let (_, layered, complex, entries) = nav.counts();
    rep.tiles = data.len();
    rep.layered = layered;
    rep.complex_columns = complex;
    rep.entries = entries;
    rep.regions = regions.len();
    rep.edges = edges.len();
    rep.bytes = blob.len();
    rep.seconds = t0.elapsed().as_secs_f64();
    (blob, rep)
}

/// The links of a world's tiles (on a provisional grid read with the reader's own step rule): EDGE classes, the
/// regions (a tile's walkable floors connected inside it) and the region graph (regions joined across tile borders).
fn link(data: &mut [TileData], step: f32) -> (Vec<Region>, Vec<u32>) {
    // pass 1: a provisional blob to walk with the reader's own step rule (edges of walkable floors, regions)
    let blob = encode(&data, &[], &[], step);
    let nav = Nav::from_bytes(blob).expect("provisional nav");
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 8);
    let chunk = data.len().div_ceil(threads).max(1);
    // EDGE (a walkable floor with a step it cannot take), then the regions (its walkable floors connected inside it)
    let mut local: Vec<Vec<Region>> = Vec::new();
    std::thread::scope(|sc| {
        let hs: Vec<_> = data
            .chunks_mut(chunk)
            .map(|part| {
                let nav = &nav;
                sc.spawn(move || part.iter_mut().map(|d| tile_pass(nav, d)).collect::<Vec<Vec<Region>>>())
            })
            .collect();
        for h in hs {
            local.extend(h.join().expect("tile pass"));
        }
    });
    let mut regions: Vec<Region> = Vec::new();
    for (d, rs) in data.iter_mut().zip(local) {
        d.first_region = regions.len() as u32;
        d.nregions = rs.len() as u16;
        let tile = (d.gz - nav.z0) as u32 * nav.w + (d.gx - nav.x0) as u32;
        regions.extend(rs.into_iter().map(|r| Region { tile, ..r }));
    }
    // region edges: every pair of regions a step across a tile border joins
    let mut at = vec![u32::MAX; (nav.w * nav.h) as usize];
    for (i, d) in data.iter().enumerate() {
        at[((d.gz - nav.z0) as u32 * nav.w + (d.gx - nav.x0) as u32) as usize] = i as u32;
    }
    let region_at = |tile: u32, cell: usize, layer: u8| -> Option<u32> {
        let d = &data[*at.get(tile as usize)? as usize];
        let r = get_region(d, cell, layer);
        (r != NO_REGION).then(|| d.first_region + r as u32)
    };
    let mut pairs: Vec<(u32, u32)> = Vec::new();
    std::thread::scope(|sc| {
        let hs: Vec<_> = data
            .chunks(chunk)
            .map(|part| {
                let (nav, region_at) = (&nav, &region_at);
                sc.spawn(move || {
                    let mut out = Vec::new();
                    for d in part {
                        let Some(t) = nav.tile(d.gx - nav.x0, d.gz - nav.z0) else { continue };
                        for cell in 0..CELLS * CELLS {
                            let (x, z) = (cell % CELLS, cell / CELLS);
                            if x != 0 && x != CELLS - 1 && z != 0 && z != CELLS - 1 {
                                continue;
                            }
                            for f in nav.floors(&t, cell) {
                                let Some(ra) = region_at(t.index, cell, f.layer) else { continue };
                                nav.for_each_move(&t, cell, &f, |nt, nc, g, _| {
                                    if nt.index != t.index
                                        && let Some(rb) = region_at(nt.index, nc, g.layer)
                                    {
                                        out.push((ra, rb));
                                        out.push((rb, ra));
                                    }
                                });
                            }
                        }
                    }
                    out
                })
            })
            .collect();
        for h in hs {
            pairs.extend(h.join().expect("edge pass"));
        }
    });
    pairs.sort_unstable();
    pairs.dedup();
    // (an edge's cost is the distance between the representatives: grid::edge_cost, computed by the reader)
    let mut edges: Vec<u32> = Vec::with_capacity(pairs.len());
    let mut k = 0;
    for (i, r) in regions.iter_mut().enumerate() {
        r.first_edge = edges.len() as u32;
        while k < pairs.len() && pairs[k].0 == i as u32 {
            edges.push(pairs[k].1);
            k += 1;
        }
        r.edges = (edges.len() as u32 - r.first_edge) as u16;
    }
    drop(nav);
    (regions, edges)
}

/// Prune the floors no walk reaches (BEST GUESS): a walkable floor whose span is a prop's alone, in a component
/// (regions joined by steps) of fewer than `PRUNE_CELLS` cells with no terrain or structure floor in it, at least half
/// of whose floors stand over another walkable floor of their column: a tree's canopy, a tent's or a hut's roof. A
/// walk from the ground or a structure never reaches it (bots and creatures do not jump). A prop floor with nothing
/// walkable under it stays (a rock's top a quest unit stands on; an arkship room floored with deck plates, joined to the
/// next room by a teleport pad). The floor turns unwalkable and, as any unwalkable floor, goes when it is
/// out of reach (`out_of_reach`); a column left with the terrain's floor alone is a terrain cell again. Returns the
/// floors pruned.
fn prune(data: &mut [TileData], regions: &[Region], edges: &[u32]) -> usize {
    let n = regions.len();
    let mut parent: Vec<u32> = (0..n as u32).collect();
    fn find(p: &mut [u32], mut x: u32) -> u32 {
        while p[x as usize] != x {
            p[x as usize] = p[p[x as usize] as usize];
            x = p[x as usize];
        }
        x
    }
    for (r, reg) in regions.iter().enumerate() {
        for &to in &edges[reg.first_edge as usize..(reg.first_edge + reg.edges as u32) as usize] {
            let (a, b) = (find(&mut parent, r as u32), find(&mut parent, to));
            if a != b {
                parent[a.max(b) as usize] = a.min(b);
            }
        }
    }
    let comp: Vec<u32> = (0..n as u32).map(|r| find(&mut parent, r)).collect();
    let (mut cells, mut fixed, mut over) = (vec![0u32; n], vec![false; n], vec![0u32; n]);
    for d in data.iter() {
        for c in 0..CELLS * CELLS {
            if d.treg[c] != NO_REGION && d.complex.binary_search_by_key(&(c as u16), |e| e.0).is_err() {
                let k = comp[(d.first_region + d.treg[c] as u32) as usize] as usize;
                cells[k] += 1;
                fixed[k] = true;
            }
        }
        for (_, fl) in &d.complex {
            let mut below = false;
            for e in fl {
                if e.region != NO_REGION {
                    let k = comp[(d.first_region + e.region as u32) as usize] as usize;
                    cells[k] += 1;
                    fixed[k] |= !e.prop;
                    over[k] += below as u32;
                }
                below |= e.cls & WALK != 0;
            }
        }
    }
    let mut pruned = 0;
    for d in data.iter_mut() {
        let heights = d.heights.as_deref();
        let tcls = &d.tcls;
        let first = d.first_region;
        d.complex.retain_mut(|(cell, fl)| {
            let mut any = false;
            for e in fl.iter_mut() {
                if e.cls & WALK != 0 && e.prop && e.region != NO_REGION {
                    let k = comp[(first + e.region as u32) as usize] as usize;
                    if !fixed[k] && cells[k] < PRUNE_CELLS && 2 * over[k] >= cells[k] {
                        e.cls = 0;
                        any = true;
                        pruned += 1;
                    }
                }
            }
            if !any {
                return true;
            }
            // out of reach, on the floors (a floor's span starts at the ceiling of the floor under it)
            if let Some(w) = fl.iter().position(|e| e.cls & WALK != 0) {
                let mut k = 0;
                fl.retain(|e| {
                    k += 1;
                    k > w || !e.prop
                });
            }
            let mut anchor: Option<f32> = None;
            let mut k = 0;
            while k < fl.len() {
                let (ty, walk) = (y_of(fl[k].top), fl[k].cls & WALK != 0);
                let lo = if k == 0 { f32::NEG_INFINITY } else { ceil_of(y_of(fl[k - 1].top), fl[k - 1].ceil) };
                if k == 0 || walk || !fl[k].prop || anchor.is_some_and(|a| lo < a + REACH) {
                    if walk {
                        anchor = Some(ty);
                    }
                    k += 1;
                } else {
                    let up = ceil_of(ty, fl[k].ceil);
                    fl[k - 1].ceil = ceil_code(y_of(fl[k - 1].top), up);
                    fl.remove(k);
                }
            }
            !flush(fl, ground_of(heights, tcls, *cell as usize), tcls[*cell as usize])
        });
    }
    pruned
}

/// A prop-only component smaller than this many cells, with no terrain or structure floor, is pruned (BEST GUESS).
pub const PRUNE_CELLS: u32 = 16384;

/// Whether a column's floors come to the terrain's own (`ground` at the cell's centre, of class `cls`): one floor under
/// the sky, flush with it. Such a column (a structure buried in it) stays a terrain cell.
fn flush(floors: &[Entry], ground: Option<f32>, cls: u8) -> bool {
    let [e] = floors else { return false };
    e.ceil == 255 && ground.is_some_and(|h| (y_of(e.top) - h).abs() <= 0.13) && (e.cls & WALK != 0) == (cls == 1)
}

/// The terrain's height at a tile cell's centre (`None` at a hole or without terrain).
fn ground_of(heights: Option<&[u16; SAMPLES * SAMPLES]>, tcls: &[u8; CELLS * CELLS], cell: usize) -> Option<f32> {
    let h = heights.filter(|_| tcls[cell] != NO_GROUND)?;
    let (q, u, v) = in_quad(h, cell);
    Some(blend(q, u, v))
}

/// One tile's EDGE classes and regions (on the provisional grid); the regions' representatives (tile left 0).
fn tile_pass(nav: &Nav, d: &mut TileData) -> Vec<Region> {
    let Some(t) = nav.tile(d.gx - nav.x0, d.gz - nav.z0) else { return vec![] };
    for cell in 0..CELLS * CELLS {
        for f in nav.floors(&t, cell) {
            if !f.walkable() {
                continue;
            }
            let mut n = 0;
            nav.for_each_move(&t, cell, &f, |_, _, _, _| n += 1);
            if n < 8 {
                set_cls(d, cell, f.layer, EDGE);
            }
        }
    }
    let mut out = Vec::new();
    let mut seen: HashMap<(u16, u8), u8> = HashMap::new();
    let mut stack: Vec<(usize, Floor)> = Vec::new();
    let mut members: Vec<(usize, Floor)> = Vec::new();
    for cell in 0..CELLS * CELLS {
        for f in nav.floors(&t, cell) {
            if !f.walkable() || seen.contains_key(&(cell as u16, f.layer)) || out.len() >= 254 {
                continue;
            }
            let r = out.len() as u8;
            stack.clear();
            members.clear();
            stack.push((cell, f));
            seen.insert((cell as u16, f.layer), r);
            while let Some((c, g)) = stack.pop() {
                members.push((c, g));
                nav.for_each_move(&t, c, &g, |nt, nc, h, _| {
                    if nt.index == t.index && !seen.contains_key(&(nc as u16, h.layer)) {
                        seen.insert((nc as u16, h.layer), r);
                        stack.push((nc, h));
                    }
                });
            }
            // the representative: the member nearest the centroid
            let (mut sx, mut sy, mut sz) = (0.0f64, 0.0f64, 0.0f64);
            for (c, g) in &members {
                sx += (c % CELLS) as f64;
                sz += (c / CELLS) as f64;
                sy += g.top as f64;
            }
            let k = members.len() as f64;
            let (mx, my, mz) = (sx / k, sy / k, sz / k);
            let key = |m: &(usize, Floor)| ((m.0 % CELLS) as f64 - mx).powi(2) + ((m.0 / CELLS) as f64 - mz).powi(2) + ((m.1.top as f64 - my) / 4.0).powi(2);
            let best = members.iter().min_by(|a, b| key(a).total_cmp(&key(b)).then(a.0.cmp(&b.0))).copied().unwrap();
            let (cx, cz) = nav.tile_corner(t.tx, t.tz);
            out.push(Region { pos: [cx + mid(best.0 % CELLS), best.1.top, cz + mid(best.0 / CELLS)], tile: 0, cell: best.0 as u16, first_edge: 0, edges: 0 });
        }
    }
    for (&(cell, layer), &r) in &seen {
        set_region(d, cell as usize, layer, r);
    }
    out
}

fn get_region(d: &TileData, cell: usize, layer: u8) -> u8 {
    if let Ok(k) = d.complex.binary_search_by_key(&(cell as u16), |c| c.0) {
        d.complex[k].1.get(layer as usize).map_or(NO_REGION, |e| e.region)
    } else if layer == 0 {
        d.treg[cell]
    } else {
        NO_REGION
    }
}

fn set_cls(d: &mut TileData, cell: usize, layer: u8, bit: u8) {
    if let Ok(k) = d.complex.binary_search_by_key(&(cell as u16), |c| c.0) {
        if let Some(e) = d.complex[k].1.get_mut(layer as usize) {
            e.cls |= bit;
        }
    } else if bit == EDGE && d.tcls[cell] == 1 {
        d.tcls[cell] = 2;
    }
}

fn set_region(d: &mut TileData, cell: usize, layer: u8, r: u8) {
    if let Ok(k) = d.complex.binary_search_by_key(&(cell as u16), |c| c.0) {
        if let Some(e) = d.complex[k].1.get_mut(layer as usize) {
            e.region = r;
        }
    } else {
        d.treg[cell] = r;
    }
}

/// Floors of one tile from its terrain and its solid columns.
fn finish_tile(gx: i32, gz: i32, terrain: Option<&Terrain>, cols: Option<Columns>, walk_cos: f32) -> TileData {
    let mut tcls = Box::new([NO_GROUND; CELLS * CELLS]);
    if let Some(t) = terrain {
        for cell in (0..CELLS * CELLS).filter(|&c| t.at(c).is_some()) {
            tcls[cell] = u8::from(t.walkable(cell, walk_cos));
        }
    }
    let mut complex = Vec::new();
    if let Some(cols) = cols {
        for (cell, (mut col, mut walks)) in cols.spans.into_iter().zip(cols.walks).enumerate() {
            if col.is_empty() {
                continue;
            }
            let ground = terrain.and_then(|t| t.at(cell));
            if let Some((h, rise)) = ground {
                // the terrain is a surface, not a solid: caves and labs lie under it (BEST GUESS: 1 m thick)
                add_span(&mut col, Span { lo: h - TERRAIN_THICK, hi: h, walk: tcls[cell] == 1, prop: false });
                if tcls[cell] == 1 {
                    // (its top is the centre's height: what it rises over that is let down with the rest)
                    walks.push((h - 2.0 * rise, h));
                }
            }
            walks.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then(a.0.total_cmp(&b.0)));
            solidify(&mut col);
            out_of_reach(&mut col);
            let mut fl: Vec<Entry> = Vec::new();
            for (k, s) in col.iter().enumerate() {
                let top = q_of(s.hi);
                let ty = y_of(top);
                let ceil = col.get(k + 1).map_or(255, |n| ceil_code(ty, n.lo.max(ty)));
                let clear = ceil_of(ty, ceil) - ty >= AGENT_H;
                let cls = if s.walk && clear { WALK } else { 0 };
                let low = ((ty - low_of(&walks, s.hi)) * 8.0).round().clamp(0.0, 255.0) as u8;
                fl.push(Entry { top, ceil, cls, region: NO_REGION, prop: s.prop, low });
            }
            if flush(&fl, ground.map(|g| g.0), tcls[cell]) {
                continue;
            }
            if fl.len() > MAX_LAYERS {
                // keep the top floors (the ground of a deep column is under them all)
                fl.drain(0..fl.len() - MAX_LAYERS);
            }
            complex.push((cell as u16, fl));
        }
    }
    TileData {
        gx,
        gz,
        heights: terrain.map(|t| t.corners.clone()),
        tcls,
        treg: Box::new([NO_REGION; CELLS * CELLS]),
        complex,
        nregions: 0,
        first_region: 0,
    }
}

fn align(o: &mut Vec<u8>, a: usize) {
    while o.len() % a != 0 {
        o.push(0);
    }
}

fn encode(data: &[TileData], regions: &[Region], edges: &[u32], step: f32) -> Vec<u8> {
    let (mut gx0, mut gz0, mut gx1, mut gz1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for d in data {
        (gx0, gz0, gx1, gz1) = (gx0.min(d.gx), gz0.min(d.gz), gx1.max(d.gx), gz1.max(d.gz));
    }
    if data.is_empty() {
        (gx0, gz0, gx1, gz1) = (0, 0, -1, -1);
    }
    let (w, h) = ((gx1 - gx0 + 1).max(0) as u32, (gz1 - gz0 + 1).max(0) as u32);
    let mut index = vec![0u32; (w * h) as usize];
    let mut td: Vec<u8> = Vec::new();
    for d in data {
        align(&mut td, 8);
        let off = td.len();
        index[((d.gz - gz0) as u32 * w + (d.gx - gx0) as u32) as usize] = (off / 8) as u32 + 1;
        let kind = if d.complex.is_empty() { 0u8 } else { 1 };
        let (hmode, hbase) = match &d.heights {
            None => (0u8, 0u16),
            Some(hs) => {
                let (mn, mx) = (hs.iter().copied().min().unwrap_or(0), hs.iter().copied().max().unwrap_or(0));
                if mx - mn <= 255 {
                    (1, mn)
                } else if mx - mn <= 510 {
                    (3, mn)
                } else {
                    (2, 0)
                }
            }
        };
        let walk_cells: Vec<usize> = (0..CELLS * CELLS).filter(|&c| matches!(d.tcls[c], 1 | 2)).collect();
        let first = d.tcls[0];
        let uniform = if d.tcls.iter().all(|&c| c == first) { first } else { 0xFF };
        let need_map = d.nregions > 1 || walk_cells.iter().any(|&c| d.treg[c] != 0 && d.treg[c] != NO_REGION);
        let rbits: u8 = if !need_map {
            0
        } else if d.nregions <= 3 {
            2
        } else if d.nregions <= 15 {
            4
        } else {
            8
        };
        let entries: usize = d.complex.iter().map(|c| c.1.len()).sum();
        td.push(kind);
        td.push(hmode);
        td.extend_from_slice(&d.nregions.to_le_bytes());
        td.extend_from_slice(&d.first_region.to_le_bytes());
        td.extend_from_slice(&hbase.to_le_bytes());
        td.push(uniform);
        td.push(rbits);
        td.extend_from_slice(&(d.complex.len() as u16).to_le_bytes());
        td.extend_from_slice(&(entries as u16).to_le_bytes());
        if let Some(hs) = &d.heights {
            for &v in hs.iter() {
                if hmode == 1 {
                    td.push((v - hbase) as u8);
                } else if hmode == 3 {
                    td.push(((v - hbase) / 2) as u8);
                } else {
                    td.extend_from_slice(&v.to_le_bytes());
                }
            }
        }
        align(&mut td, 2);
        if uniform == 0xFF {
            let mut m = [0u8; 256];
            for c in 0..CELLS * CELLS {
                m[c / 4] |= (d.tcls[c] & 3) << ((c % 4) * 2);
            }
            td.extend_from_slice(&m);
        }
        match rbits {
            0 => {}
            8 => td.extend_from_slice(&d.treg[..]),
            bits => {
                let per = 8 / bits as usize;
                let none = (1u8 << bits) - 1;
                let mut m = vec![0u8; CELLS * CELLS / per];
                for c in 0..CELLS * CELLS {
                    let v = if d.treg[c] == NO_REGION { none } else { d.treg[c] };
                    m[c / per] |= v << ((c % per) * bits as usize);
                }
                td.extend_from_slice(&m);
            }
        }
        align(&mut td, 2);
        if kind == 1 {
            // the column bitmap and its rank table (columns are sorted by cell), then the first entries
            align(&mut td, 8);
            let mut bits = [0u64; CELLS * CELLS / 64];
            for c in &d.complex {
                bits[c.0 as usize >> 6] |= 1 << (c.0 & 63);
            }
            for w in bits {
                td.extend_from_slice(&w.to_le_bytes());
            }
            let mut before = 0u16;
            for w in bits {
                td.extend_from_slice(&before.to_le_bytes());
                before += w.count_ones() as u16;
            }
            let mut s = 0u16;
            for c in &d.complex {
                td.extend_from_slice(&s.to_le_bytes());
                s += c.1.len() as u16;
            }
            td.extend_from_slice(&s.to_le_bytes());
            for c in &d.complex {
                for e in &c.1 {
                    td.extend_from_slice(&entry_top(e.top, e.cls).to_le_bytes());
                    td.push(e.ceil);
                    td.push(entry_region(e.cls, e.region));
                    td.push(e.low);
                }
            }
        }
    }
    align(&mut td, 8);
    let mut o = Vec::with_capacity(HEADER_LEN + index.len() * 4 + td.len() + regions.len() * REGION_LEN + edges.len() * EDGE_LEN);
    let index_off = HEADER_LEN;
    let data_off = index_off + index.len() * 4;
    let data_off = (data_off + 7) & !7;
    let region_off = data_off + td.len();
    let edge_off = region_off + regions.len() * REGION_LEN;
    o.extend_from_slice(MAGIC);
    for v in [VERSION, gx0 as u32, gz0 as u32, w, h, data.len() as u32, regions.len() as u32, edges.len() as u32, step.to_bits()] {
        o.extend_from_slice(&v.to_le_bytes());
    }
    for v in [index_off as u64, data_off as u64, region_off as u64, edge_off as u64] {
        o.extend_from_slice(&v.to_le_bytes());
    }
    o.resize(HEADER_LEN, 0);
    for v in &index {
        o.extend_from_slice(&v.to_le_bytes());
    }
    o.resize(data_off, 0);
    o.extend_from_slice(&td);
    for r in regions {
        o.extend_from_slice(&r.pos[1].to_le_bytes());
        o.extend_from_slice(&r.tile.to_le_bytes());
        o.extend_from_slice(&r.first_edge.to_le_bytes());
        o.extend_from_slice(&r.edges.to_le_bytes());
        o.extend_from_slice(&r.cell.to_le_bytes());
    }
    for to in edges {
        o.extend_from_slice(&to.to_le_bytes());
    }
    o
}

/// A floor entry's stored top: q (15 bits: what stands over 2048 m is put there) with EDGE in bit 15.
fn entry_top(q: u16, cls: u8) -> u16 {
    q.min(TOP_EDGE - 1) | if cls & EDGE != 0 { TOP_EDGE } else { 0 }
}

/// A floor entry's region byte: REG_BLOCKED (not walkable: no class bit is kept), REG_NONE, or the region.
fn entry_region(cls: u8, region: u8) -> u8 {
    if cls & WALK == 0 {
        debug_assert!(cls & EDGE == 0 && region == NO_REGION, "an unwalkable floor with a class or a region");
        REG_BLOCKED
    } else if region == NO_REGION {
        REG_NONE
    } else {
        debug_assert!(region < REG_NONE, "region {region} over the tile's cap");
        region
    }
}

/// A synthetic world for tests: flat terrain at `y` over `n` x `n` squares of 32 m from the world's origin, plus world-space triangles.
pub fn bake_synthetic(n: i32, y: f32, tris: &[[f32; 9]]) -> (Vec<u8>, BakeReport) {
    bake_synthetic_props(n, y, tris, &[])
}

/// [`bake_synthetic`] with props' triangles too (world space; one placement).
pub fn bake_synthetic_props(n: i32, y: f32, tris: &[[f32; 9]], props: &[[f32; 9]]) -> (Vec<u8>, BakeReport) {
    let terrain = (0..2 * n).flat_map(|z| (0..2 * n).map(move |x| Terrain::from_heights(ORIGIN + x, ORIGIN + z, |_, _| y))).collect();
    let solid = |tris: &[[f32; 9]], prop| Solid { tris: tris.to_vec(), prop, places: vec![Place::HERE] };
    bake(&Inputs { terrain, solids: vec![solid(tris, false), solid(props, true)], max_slope: MAX_SLOPE_DEG, max_step: STEP }, [ORIGIN, ORIGIN, ORIGIN + 2 * n - 1, ORIGIN + 2 * n - 1])
}
