//! Baking a world's nav grid from the client's files: the terrain of its `.area` cells and the colliding
//! triangles of every structure and `.m3` prop placed in them, rasterised into 1 m columns of solid spans (the Recast
//! heightfield's idea, our own code), then floors, cell classes, regions and the region graph. Each placement's world
//! box is binned by the 32 m tiles it covers; tiles are rasterised and finished in parallel, each by one thread with its
//! placements in a fixed order (by model path, then placement), so the bytes do not depend on the threads.
//!
//! Solid spans: every colliding triangle is clipped to each 1 m column it covers; the clipped polygon's height range is
//! a span, walkable on top when the triangle faces up at most 50 degrees from vertical (BEST GUESS; the client's
//! winding faces floors up). Spans that touch (0.1 m) merge; the merged top keeps the walkable flag when the tops are
//! within 1 m, else the higher top's. The terrain is a surface 1 m thick at its height (bilinear over the 2 m samples;
//! BEST GUESS), walkable when no neighbouring cell centre differs by more than tan 50 degrees per metre; a hole
//! sample removes the terrain from the cells around it. A floor is a span's top with the open space up to the next span; it is walkable when its top is
//! and the agent's 2 m fit (AGENT_H).

use std::collections::{BTreeMap, HashMap};

use crate::grid::Floor;
use std::path::Path;

use crate::area::{self, HN, HOLE, Terrain, Xform};
use crate::grid::*;
use crate::model::{self, Model};

/// What a bake did.
#[derive(Debug, Clone, Default)]
pub struct BakeReport {
    pub cells_read: usize,
    pub terrain_subcells: usize,
    pub structures: usize,
    pub structures_missing: usize,
    pub models: usize,
    pub triangles: usize,
    pub triangles_dropped: usize,
    /// `.m3` props placed (with or without colliding triangles), missing from the art, their models, their colliding
    /// triangles placed and their other triangles.
    pub props: usize,
    pub props_missing: usize,
    pub prop_models: usize,
    pub prop_triangles: usize,
    pub prop_triangles_dropped: usize,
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

/// The bake rules' version (part of the packs' bake cache key: bump it with any change to what a bake produces).
/// 7: terrain EDGE cells stay walkable when pruned floors go (nav-coldwater-1), so a blob cached under 6 is the old grid.
pub const RULES: u32 = 7;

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

struct TileBuild {
    raw: Option<Box<[u16; HN * HN]>>,
    cols: Option<Vec<Vec<Span>>>,
}

/// A finished tile before encoding.
struct TileData {
    gx: i32,
    gz: i32,
    /// 17 x 17 q samples (bit 15 = hole) or none.
    heights: Option<Box<[u16; SAMPLES * SAMPLES]>>,
    /// Terrain cells' classes (0 blocked, 1 walk, 2 walk + edge).
    tcls: Box<[u8; CELLS * CELLS]>,
    treg: Box<[u8; CELLS * CELLS]>,
    /// Complex columns: (cell, floors (top q, ceil code, class, region, prop: the floor's span is a prop's alone)).
    complex: Vec<(u16, Vec<(u16, u8, u8, u8, bool)>)>,
    nregions: u16,
    first_region: u32,
}

fn add_span(col: &mut Vec<Span>, mut s: Span) {
    const TOUCH: f32 = 0.1;
    const FLAG_MERGE: f32 = 1.0;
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
        let walk = if (c.hi - s.hi).abs() <= FLAG_MERGE { c.walk || s.walk } else if c.hi > s.hi { c.walk } else { s.walk };
        s = Span { lo: c.lo.min(s.lo), hi: c.hi.max(s.hi), walk, prop: c.prop && s.prop };
        col.remove(i);
    }
    col.insert(i, s);
}

/// Merge a column's spans whose gap is under the agent's height: such a gap holds no walkable floor (a span's top is
/// walkable only with 2 m free over it), so only unwalkable floors go.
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
/// span. No step and no walkable floor changes (their clearances stay over 2 m); only sight passes where the dropped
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

/// Clip the triangle to the column square [x0, x0 + 1] x [z0, z0 + 1]: the clipped part's height range.
fn clip_range(t: &[f32; 9], x0: f32, z0: f32) -> Option<(f32, f32)> {
    let mut a: [[f32; 3]; 12] = [[0.0; 3]; 12];
    let mut b: [[f32; 3]; 12] = [[0.0; 3]; 12];
    let mut n = 3;
    for k in 0..3 {
        a[k] = [t[3 * k], t[3 * k + 1], t[3 * k + 2]];
    }
    // planes: x >= x0, x <= x0 + 1, z >= z0, z <= z0 + 1
    for plane in 0..4 {
        let (axis, lim, keep_ge) = match plane {
            0 => (0, x0, true),
            1 => (0, x0 + 1.0, false),
            2 => (2, z0, true),
            _ => (2, z0 + 1.0, false),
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

/// The height of a 19 x 19 sub-cell sample grid at local (lx, lz) in [-2, 34] (bilinear; `None` at a hole).
fn h19(raw: &[u16; HN * HN], lx: f32, lz: f32) -> Option<f32> {
    let fx = ((lx + 2.0) * 0.5).clamp(0.0, 18.0);
    let fz = ((lz + 2.0) * 0.5).clamp(0.0, 18.0);
    let (i, j) = ((fx as usize).min(17), (fz as usize).min(17));
    let (u, v) = (fx - i as f32, fz - j as f32);
    let s = |a: usize, b: usize| {
        let r = raw[b * HN + a];
        (r & HOLE == 0).then(|| area::height_of(r))
    };
    let (a, b, c, d) = (s(i, j)?, s(i + 1, j)?, s(i, j + 1)?, s(i + 1, j + 1)?);
    Some((a + (b - a) * u) + ((c + (d - c) * u) - (a + (b - a) * u)) * v)
}

fn tan_slope() -> f32 {
    MAX_SLOPE_DEG.to_radians().tan()
}

/// Rasterise one world-space triangle into one tile's columns (the tile whose corner is world (`tx0`, `tz0`)).
fn rasterise(tri: &[f32; 9], tx0: f32, tz0: f32, cols: &mut Option<Vec<Vec<Span>>>, walk_cos: f32, prop: bool, rays: &mut Vec<(u16, f32, i8)>) {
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
    let (ix0, ix1) = ((x0.max(tx0) - tx0).floor() as usize, ((x1.min(tx0 + TILE - 0.001) - tx0).floor() as usize).min(CELLS - 1));
    let (iz0, iz1) = ((z0.max(tz0) - tz0).floor() as usize, ((z1.min(tz0 + TILE - 0.001) - tz0).floor() as usize).min(CELLS - 1));
    for iz in iz0..=iz1 {
        for ix in ix0..=ix1 {
            let Some((lo, hi)) = clip_range(tri, tx0 + ix as f32, tz0 + iz as f32) else { continue };
            let cols = cols.get_or_insert_with(|| vec![Vec::new(); CELLS * CELLS]);
            add_span(&mut cols[iz * CELLS + ix], Span { lo, hi, walk, prop });
            // the column's ray (a vertical line just off its centre, off the 1/1024 m vertex lattice): where it crosses
            // the triangle, and whether it goes in (the surface faces down) or out
            if n[1] != 0.0 {
                let (px, pz) = (tx0 + ix as f32 + RAY_OFF, tz0 + iz as f32 + RAY_OFF2);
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
const RAY_OFF: f32 = 0.5 + 0.000_137;
const RAY_OFF2: f32 = 0.5 + 0.000_291;

/// One placement's insides along the columns' rays, as spans (BEST GUESS): along a column's ray a down-facing
/// surface goes into the model's solid and an up-facing one out of it; where the count is above zero the ray is inside
/// (a rock, a pillar sunk in the terrain, a slab between its faces). A column whose crossings do not come back to zero
/// (the model is open along that ray: a single-sided plane, a hull with a hole) gives nothing.
fn insides(rays: &mut Vec<(u16, f32, i8)>, cols: &mut Option<Vec<Vec<Span>>>, prop: bool) {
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
                add_span(&mut cols[cell as usize], Span { lo, hi, walk: false, prop });
            }
        }
        i = j;
    }
    rays.clear();
}

/// A placed model's world-space box in x and z (its model-space box's corners transformed).
fn placed_box(lo: [f32; 3], hi: [f32; 3], x: &Xform) -> [f32; 4] {
    let mut b = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
    for k in 0..8 {
        let c = [if k & 1 == 0 { lo[0] } else { hi[0] }, if k & 2 == 0 { lo[1] } else { hi[1] }, if k & 4 == 0 { lo[2] } else { hi[2] }];
        let w = x.apply(c);
        b = [b[0].min(w[0]), b[1].min(w[2]), b[2].max(w[0]), b[3].max(w[2])];
    }
    b
}

/// The world's inputs read from the client's files.
pub struct Inputs {
    pub terrain: Vec<Terrain>,
    pub structures: Vec<(u32, String, Xform)>,
    pub cells_read: usize,
}

/// Read a world's terrain sub-cells and placed structures (`bounds`: `World.chunkBounds`, sub-cell units + 1024).
pub fn read_inputs(maps: &Path, map: &str, bounds: [i32; 4]) -> Result<Inputs, String> {
    let files = area::cell_files(maps, map, bounds);
    let mut terrain = Vec::new();
    let mut recs: BTreeMap<u32, area::PropRec> = BTreeMap::new();
    for (rr, cc, path) in &files {
        let d = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        for t in area::terrain(&d, *rr, *cc) {
            if (bounds[0]..=bounds[2]).contains(&t.gx) && (bounds[1]..=bounds[3]).contains(&t.gz) {
                terrain.push(t);
            }
        }
        for r in area::props(&d) {
            recs.entry(r.uid).or_insert(r);
        }
    }
    let (wx0, wz0) = ((bounds[0] - 1024) as f32 * TILE - 256.0, (bounds[1] - 1024) as f32 * TILE - 256.0);
    let (wx1, wz1) = ((bounds[2] - 1023) as f32 * TILE + 256.0, (bounds[3] - 1023) as f32 * TILE + 256.0);
    let structures = area::structures(&recs).into_iter().filter(|(_, _, x)| (wx0..wx1).contains(&x.pos[0]) && (wz0..wz1).contains(&x.pos[2])).collect();
    Ok(Inputs { terrain, structures, cells_read: files.len() })
}

/// A world's placed records read from its map cells in `bounds` (as [`read_inputs`] reads them: the first record per
/// id): what [`area::dressings`] takes for the obstacle layer ([`crate::obstacle::bake_world`]).
pub fn read_props(maps: &Path, map: &str, bounds: [i32; 4]) -> Result<BTreeMap<u32, area::PropRec>, String> {
    let mut recs: BTreeMap<u32, area::PropRec> = BTreeMap::new();
    for (_, _, path) in area::cell_files(maps, map, bounds) {
        let d = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        for r in area::props(&d) {
            recs.entry(r.uid).or_insert(r);
        }
    }
    Ok(recs)
}

/// The world's window in world space (x0, z0, x1, z1): `bounds` (`World.chunkBounds`, sub-cell units + 1024) as the
/// bake covers it.
pub fn window(bounds: [i32; 4]) -> [f32; 4] {
    [(bounds[0] - 1024) as f32 * TILE, (bounds[1] - 1024) as f32 * TILE, (bounds[2] - 1023) as f32 * TILE, (bounds[3] - 1023) as f32 * TILE]
}

/// Bake a world's nav grid. `art`: the extracted structure models (missing ones are counted and left out).
pub fn bake(inputs: &Inputs, bounds: [i32; 4], art: Option<&Path>) -> (Vec<u8>, BakeReport) {
    bake_inner(inputs, bounds, art, &[], &[])
}

fn bake_inner(inputs: &Inputs, bounds: [i32; 4], art: Option<&Path>, extra: &[[f32; 9]], extra_props: &[[f32; 9]]) -> (Vec<u8>, BakeReport) {
    let t0 = std::time::Instant::now();
    let mut rep = BakeReport { cells_read: inputs.cells_read, terrain_subcells: inputs.terrain.len(), ..Default::default() };
    let mut terrain: BTreeMap<(i32, i32), &Terrain> = BTreeMap::new();
    for t in &inputs.terrain {
        terrain.entry((t.gx, t.gz)).or_insert(t);
    }
    let walk_cos = MAX_SLOPE_DEG.to_radians().cos();
    // the placed models (structures and .m3 props), grouped by model so each is read once; then every placement's
    // world box, binned by the tiles it covers
    let mut by_model: BTreeMap<String, (&str, Vec<&Xform>)> = BTreeMap::new();
    for (_, p, x) in &inputs.structures {
        by_model.entry(p.to_ascii_lowercase()).or_insert((p.as_str(), Vec::new())).1.push(x);
    }
    let mut models: Vec<(Model, [f32; 3], [f32; 3], bool)> = Vec::new();
    let mut placed: Vec<(u32, Xform)> = Vec::new();
    let (wx0, wz0) = ((bounds[0] - 1024) as f32 * TILE, (bounds[1] - 1024) as f32 * TILE);
    let (wx1, wz1) = ((bounds[2] - 1023) as f32 * TILE, (bounds[3] - 1023) as f32 * TILE);
    let mut bins: BTreeMap<(i32, i32), Vec<u32>> = BTreeMap::new();
    let mut place = |models: &Vec<(Model, [f32; 3], [f32; 3], bool)>, mi: usize, x: Xform, bins: &mut BTreeMap<(i32, i32), Vec<u32>>| -> bool {
        let (_, lo, hi, _) = &models[mi];
        let b = placed_box(*lo, *hi, &x);
        // (no size limit on the box: one stray triangle can stretch a structure's box over kilometres, and the
        // rasteriser drops such a triangle itself; the bins are clamped to the world)
        if b[2] < wx0 || b[3] < wz0 || b[0] >= wx1 || b[1] >= wz1 || !b.iter().all(|v| v.is_finite()) {
            return false;
        }
        let k = placed.len() as u32;
        placed.push((mi as u32, x));
        let g = |v: f32, w0: f32, w1: f32| ((v.clamp(w0, w1 - 0.001) / TILE).floor() as i32) + 1024;
        for gz in g(b[1], wz0, wz1)..=g(b[3], wz0, wz1) {
            for gx in g(b[0], wx0, wx1)..=g(b[2], wx0, wx1) {
                bins.entry((gx, gz)).or_default().push(k);
            }
        }
        true
    };
    for (path, xs) in by_model.values() {
        let is_m3 = path.to_ascii_lowercase().ends_with(".m3");
        let Some(m) = art.and_then(|a| model::load(a, path)) else {
            if is_m3 {
                rep.props_missing += xs.len();
            } else {
                rep.structures_missing += xs.len();
            }
            continue;
        };
        if is_m3 {
            rep.prop_models += 1;
        } else {
            rep.models += 1;
        }
        if m.tris.is_empty() {
            // a model with no colliding triangles (grass, lights): placed, nothing to rasterise
            if is_m3 {
                rep.props += xs.len();
            } else {
                rep.structures += xs.len();
            }
            continue;
        }
        let (mut lo, mut hi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
        for t in &m.tris {
            for k in 0..9 {
                lo[k % 3] = lo[k % 3].min(t[k]);
                hi[k % 3] = hi[k % 3].max(t[k]);
            }
        }
        let (n, dropped) = (m.tris.len(), m.dropped);
        models.push((m, lo, hi, is_m3));
        let mi = models.len() - 1;
        for x in xs {
            if is_m3 {
                rep.props += 1;
                rep.prop_triangles_dropped += dropped;
            } else {
                rep.structures += 1;
                rep.triangles_dropped += dropped;
            }
            if place(&models, mi, **x, &mut bins) {
                if is_m3 {
                    rep.prop_triangles += n;
                } else {
                    rep.triangles += n;
                }
            }
        }
    }
    for (tris, is_m3) in [(extra, false), (extra_props, true)] {
        if tris.is_empty() {
            continue;
        }
        let mut m = Model::default();
        m.tris.extend_from_slice(tris);
        let (lo, hi) = ([wx0, -1.0e6, wz0], [wx1, 1.0e6, wz1]);
        models.push((m, lo, hi, is_m3));
        let mi = models.len() - 1;
        if place(&models, mi, Xform { pos: [0.0; 3], rot: [0.0, 0.0, 0.0, 1.0], scale: 1.0 }, &mut bins) {
            if is_m3 {
                rep.prop_triangles += tris.len();
            } else {
                rep.triangles += tris.len();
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
                let (keys, next, terrain, bins, models, placed) = (&keys, &next, &terrain, &bins, &models, &placed);
                sc.spawn(move || {
                    let mut out = Vec::new();
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(&(gx, gz)) = keys.get(i) else { break };
                        let (tx0, tz0) = ((gx - 1024) as f32 * TILE, (gz - 1024) as f32 * TILE);
                        let mut cols: Option<Vec<Vec<Span>>> = None;
                        let mut rays = Vec::new();
                        for &k in bins.get(&(gx, gz)).map_or(&[][..], |v| v.as_slice()) {
                            let (mi, x) = &placed[k as usize];
                            let (m, _, _, prop) = &models[*mi as usize];
                            for t in &m.tris {
                                let a = x.apply([t[0], t[1], t[2]]);
                                let b = x.apply([t[3], t[4], t[5]]);
                                let c = x.apply([t[6], t[7], t[8]]);
                                rasterise(&[a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]], tx0, tz0, &mut cols, walk_cos, *prop, &mut rays);
                            }
                            insides(&mut rays, &mut cols, *prop);
                        }
                        let raw = terrain.get(&(gx, gz)).map(|t| t.raw.clone());
                        out.push((i, finish_tile(gx, gz, TileBuild { raw, cols })));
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
    let (mut regions, mut edges) = link(&mut data);
    // the floors no walk reaches go (canopies, roofs), then the links again
    rep.pruned = prune(&mut data, &regions, &edges);
    if rep.pruned > 0 {
        for d in data.iter_mut() {
            // a terrain cell's class is a value (1 walk, 2 walk + edge), not flags: the edge cells stay walkable
            d.tcls.iter_mut().for_each(|c| *c = u8::from(*c != 0));
            d.treg.iter_mut().for_each(|r| *r = NO_REGION);
            for (_, fl) in d.complex.iter_mut() {
                for e in fl.iter_mut() {
                    e.2 &= WALK;
                    e.3 = NO_REGION;
                }
            }
            d.nregions = 0;
            d.first_region = 0;
        }
        (regions, edges) = link(&mut data);
    }
    let blob = encode(&data, &regions, &edges);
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
fn link(data: &mut [TileData]) -> (Vec<Region>, Vec<u32>) {
    // pass 1: a provisional blob to walk with the reader's own step rule (edges of walkable floors, regions)
    let blob = encode(&data, &[], &[]);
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
                if e.3 != NO_REGION {
                    let k = comp[(d.first_region + e.3 as u32) as usize] as usize;
                    cells[k] += 1;
                    fixed[k] |= !e.4;
                    over[k] += below as u32;
                }
                below |= e.2 & WALK != 0;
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
                if e.2 & WALK != 0 && e.4 && e.3 != NO_REGION {
                    let k = comp[(first + e.3 as u32) as usize] as usize;
                    if !fixed[k] && cells[k] < PRUNE_CELLS && 2 * over[k] >= cells[k] {
                        e.2 = 0;
                        any = true;
                        pruned += 1;
                    }
                }
            }
            if !any {
                return true;
            }
            // out of reach, on the floors (a floor's span starts at the ceiling of the floor under it)
            if let Some(w) = fl.iter().position(|e| e.2 & WALK != 0) {
                let mut k = 0;
                fl.retain(|e| {
                    k += 1;
                    k > w || !e.4
                });
            }
            let mut anchor: Option<f32> = None;
            let mut k = 0;
            while k < fl.len() {
                let (ty, walk) = (y_of(fl[k].0), fl[k].2 & WALK != 0);
                let lo = if k == 0 { f32::NEG_INFINITY } else { ceil_of(y_of(fl[k - 1].0), fl[k - 1].1) };
                if k == 0 || walk || !fl[k].4 || anchor.is_some_and(|a| lo < a + REACH) {
                    if walk {
                        anchor = Some(ty);
                    }
                    k += 1;
                } else {
                    let up = ceil_of(ty, fl[k].1);
                    fl[k - 1].1 = ceil_code(y_of(fl[k - 1].0), up);
                    fl.remove(k);
                }
            }
            let flush = fl.len() == 1
                && fl[0].1 == 255
                && ground_of(heights, *cell as usize).is_some_and(|h| (y_of(fl[0].0) - h).abs() <= 0.13)
                && (fl[0].2 & WALK != 0) == (tcls[*cell as usize] == 1);
            !flush
        });
    }
    pruned
}

/// A prop-only component smaller than this many cells, with no terrain or structure floor, is pruned (BEST GUESS).
pub const PRUNE_CELLS: u32 = 4096;

/// The terrain's height at a tile cell's centre (bilinear over the tile's samples; `None` at a hole or without terrain).
fn ground_of(heights: Option<&[u16; SAMPLES * SAMPLES]>, cell: usize) -> Option<f32> {
    let h = heights?;
    bilinear(|i, j| {
        let v = h[j * SAMPLES + i];
        (v & HOLE == 0).then_some(v)
    }, (cell % CELLS) as f32 + 0.5, (cell / CELLS) as f32 + 0.5)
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
            out.push(Region { pos: [cx + (best.0 % CELLS) as f32 + 0.5, best.1.top, cz + (best.0 / CELLS) as f32 + 0.5], tile: 0, cell: best.0 as u16, first_edge: 0, edges: 0 });
        }
    }
    for (&(cell, layer), &r) in &seen {
        set_region(d, cell as usize, layer, r);
    }
    out
}

fn get_region(d: &TileData, cell: usize, layer: u8) -> u8 {
    if let Ok(k) = d.complex.binary_search_by_key(&(cell as u16), |c| c.0) {
        d.complex[k].1.get(layer as usize).map_or(NO_REGION, |e| e.3)
    } else if layer == 0 {
        d.treg[cell]
    } else {
        NO_REGION
    }
}

fn set_cls(d: &mut TileData, cell: usize, layer: u8, bit: u8) {
    if let Ok(k) = d.complex.binary_search_by_key(&(cell as u16), |c| c.0) {
        if let Some(e) = d.complex[k].1.get_mut(layer as usize) {
            e.2 |= bit;
        }
    } else if bit == EDGE && d.tcls[cell] == 1 {
        d.tcls[cell] = 2;
    }
}

fn set_region(d: &mut TileData, cell: usize, layer: u8, r: u8) {
    if let Ok(k) = d.complex.binary_search_by_key(&(cell as u16), |c| c.0) {
        if let Some(e) = d.complex[k].1.get_mut(layer as usize) {
            e.3 = r;
        }
    } else {
        d.treg[cell] = r;
    }
}

/// Floors of one tile from its terrain samples and structure spans.
fn finish_tile(gx: i32, gz: i32, tb: TileBuild) -> TileData {
    let heights = tb.raw.as_ref().map(|raw| {
        let mut h = Box::new([0u16; SAMPLES * SAMPLES]);
        for j in 0..SAMPLES {
            for i in 0..SAMPLES {
                h[j * SAMPLES + i] = raw[(j + 1) * HN + (i + 1)];
            }
        }
        h
    });
    let ground = |cell: usize| -> Option<f32> {
        let h = heights.as_ref()?;
        bilinear(|i, j| {
            let v = h[j * SAMPLES + i];
            (v & HOLE == 0).then_some(v)
        }, (cell % CELLS) as f32 + 0.5, (cell / CELLS) as f32 + 0.5)
    };
    let tan = tan_slope();
    let mut tcls = Box::new([0u8; CELLS * CELLS]);
    if let Some(raw) = &tb.raw {
        for cell in 0..CELLS * CELLS {
            let (x, z) = ((cell % CELLS) as f32 + 0.5, (cell / CELLS) as f32 + 0.5);
            let Some(h) = ground(cell) else { continue };
            let steep = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter().any(|(dx, dz)| h19(raw, x + dx, z + dz).is_none_or(|n| (n - h).abs() > tan));
            tcls[cell] = if steep { 0 } else { 1 };
        }
    }
    let mut complex = Vec::new();
    if let Some(cols) = &tb.cols {
        for (cell, spans) in cols.iter().enumerate() {
            if spans.is_empty() {
                continue;
            }
            let mut col = spans.clone();
            if let Some(h) = ground(cell) {
                // the terrain is a surface, not a solid: caves and labs lie under it (BEST GUESS: 1 m thick)
                add_span(&mut col, Span { lo: h - TERRAIN_THICK, hi: h, walk: tcls[cell] == 1, prop: false });
            }
            solidify(&mut col);
            out_of_reach(&mut col);
            let mut fl: Vec<(u16, u8, u8, u8, bool)> = Vec::new();
            for (k, s) in col.iter().enumerate() {
                let top = q_of(s.hi);
                let ty = y_of(top);
                let code = col.get(k + 1).map_or(255, |n| ceil_code(ty, n.lo.max(ty)));
                let clear = ceil_of(ty, code) - ty >= AGENT_H;
                fl.push((top, code, if s.walk && clear { WALK } else { 0 }, NO_REGION, s.prop));
            }
            // a column whose only floor is the terrain's own (a structure buried in it, or flush with it) stays a
            // terrain cell
            if fl.len() == 1 && fl[0].1 == 255 && ground(cell).is_some_and(|h| (y_of(fl[0].0) - h).abs() <= 0.13) && (fl[0].2 & WALK != 0) == (tcls[cell] == 1) {
                continue;
            }
            if fl.len() > MAX_LAYERS {
                // keep the top floors (the ground of a deep column is under them all)
                fl.drain(0..fl.len() - MAX_LAYERS);
            }
            complex.push((cell as u16, fl));
        }
    }
    TileData { gx, gz, heights, tcls, treg: Box::new([NO_REGION; CELLS * CELLS]), complex, nregions: 0, first_region: 0 }
}

fn align(o: &mut Vec<u8>, a: usize) {
    while o.len() % a != 0 {
        o.push(0);
    }
}

fn encode(data: &[TileData], regions: &[Region], edges: &[u32]) -> Vec<u8> {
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
                let vals: Vec<u16> = hs.iter().filter(|v| **v & HOLE == 0).copied().collect();
                let (mn, mx) = (vals.iter().copied().min().unwrap_or(0), vals.iter().copied().max().unwrap_or(0));
                if mx - mn <= 254 {
                    (1, mn)
                } else if mx - mn <= 508 {
                    (3, mn)
                } else {
                    (2, 0)
                }
            }
        };
        let walk_cells: Vec<usize> = (0..CELLS * CELLS).filter(|&c| d.tcls[c] != 0).collect();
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
                    td.push(if v & HOLE != 0 { 255 } else { (v - hbase) as u8 });
                } else if hmode == 3 {
                    td.push(if v & HOLE != 0 { 255 } else { ((v - hbase) / 2) as u8 });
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
                    td.extend_from_slice(&entry_top(e.0, e.2).to_le_bytes());
                    td.push(e.1);
                    td.push(entry_region(e.2, e.3));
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
    for v in [VERSION, gx0 as u32, gz0 as u32, w, h, data.len() as u32, regions.len() as u32, edges.len() as u32, 0] {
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

/// A floor entry's stored top: q (15 bits: heights stay under 2048 m) with EDGE in bit 15.
fn entry_top(q: u16, cls: u8) -> u16 {
    assert!(q < TOP_EDGE, "a floor at q {q} (over 2048 m): the 4-byte entry has no room for it");
    q | if cls & EDGE != 0 { TOP_EDGE } else { 0 }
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

/// Bake a world from the client's files: its map name and `World.chunkBounds` (sub-cell units + 1024).
pub fn bake_world(maps: &Path, art: Option<&Path>, map: &str, bounds: [i32; 4]) -> Result<(Vec<u8>, BakeReport), String> {
    let inputs = read_inputs(maps, map, bounds)?;
    Ok(bake(&inputs, bounds, art))
}

/// A synthetic world for tests: flat terrain at `y` over `n` x `n` sub-cells from global sub-cell (1024, 1024)
/// (world (0, 0)), plus world-space triangles.
pub fn bake_synthetic(n: i32, y: f32, tris: &[[f32; 9]]) -> (Vec<u8>, BakeReport) {
    bake_synthetic_props(n, y, tris, &[])
}

/// [`bake_synthetic`] with `.m3` prop triangles too (world space; one placement).
pub fn bake_synthetic_props(n: i32, y: f32, tris: &[[f32; 9]], props: &[[f32; 9]]) -> (Vec<u8>, BakeReport) {
    let raw = (((y + 2048.0) * 8.0).round() as u16) & 0x7FFF;
    let terrain = (0..n).flat_map(|z| (0..n).map(move |x| (x, z))).map(|(x, z)| Terrain { gx: 1024 + x, gz: 1024 + z, raw: Box::new([raw; HN * HN]) }).collect();
    let inputs = Inputs { terrain, structures: vec![], cells_read: 0 };
    let bounds = [1024, 1024, 1024 + n - 1, 1024 + n - 1];
    bake_inner(&inputs, bounds, None, tris, props)
}

/// [`bake`] with extra world-space triangles (tests).
pub fn bake_with_tris(inputs: &Inputs, bounds: [i32; 4], tris: &[[f32; 9]]) -> (Vec<u8>, BakeReport) {
    bake_inner(inputs, bounds, None, tris, &[])
}
