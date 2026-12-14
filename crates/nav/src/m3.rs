//! The `.m3` props' collision triangles (rocks, trees, fences, tents, crates, `.m3` bridges, the Fort_Kit walkways and
//! kit walls).
//!
//! **Layout, from the client's own loader** (read-only Ghidra on the final client): `FUN_14030d8a0` loads a model file
//! and hands `FUN_14030cac0` the file and `file + 0x630`, the base every header offset counts from. `FUN_14030cac0`
//! checks the magic `LDOM` (`0x4D4F444C`) and the version 100 and turns each (count u32, offset u64) pair of the header
//! into a pointer, one fixer per array: the geometry array at +0x250 (`FUN_14030f340`, 200-byte elements; a nested
//! array's offsets count from the end of its parent array rounded up to 16 bytes, as in `FUN_14030f1e0`), and inside a
//! geometry (`FUN_14030b170`) the vertex buffer (+0x38 bytes, +0x40 offset), the index buffer (+0x70 bytes, +0x78
//! offset) and the meshes (+0x80 count, +0x88 offset, 0x70-byte elements, `FUN_14030ece0`). The vertex declaration
//! (`FUN_140327210`, given geometry + 0x18): vertex count +0x18, stride byte +0x1C, a u16 mask of the 11 fields
//! present +0x1E, each field's type byte at +0x20 + k and its byte offset at +0x2B + k; field 0 is the position.
//!
//! **Read from the files** (all 4,399 placed models of the phase-1 maps consistent: vertex buffer = count x stride, every
//! mesh's index and vertex range inside its geometry, one geometry per model): position type 1 is three f32, type 2
//! three i16 in 1/1024 m (every mesh's own bounding box, +0x40 min / +0x50 max as f32, matches the decoded vertices
//! at 1023.8-1024.0 units a metre); the index count is a u32 at geometry +0x68 and the index size the buffer's bytes
//! over it (2 or 4); a mesh is (first index, first vertex, index count, vertex count) u32 at +0 and its indices count
//! from its first vertex (9,668 of 9,668 meshes).
//!
//! **Which meshes collide** (BEST GUESS): the client's model query (`FUN_1402fd530`, a virtual method of the model
//! instance: a box, a class mask, an output) keeps the meshes whose byte +0x39 shares a bit with the mask (bits 0x1 and
//! 0x2). Bit 0x2 is the collision class: it is set on every mesh of the designers' invisible collision helpers
//! (`Art/FX/Collision/Collision_*.m3`) and on the hidden proxy meshes (byte +0x38 = 0x0a, +0x39 = 0x02: a house's or a
//! walkway's simplified hull), and never on grass, lights, smoke, cobwebs or honey puddles (the 666 models with no
//! 0x2 mesh); the render meshes of a model with a proxy carry 0x1 only. Which caller asks with 0x2 (the player mover) was
//! not traced. A colliding mesh over 60 m long and four times longer than every other mesh of its model (a cable, a
//! beam) is left out (`STRAY_M`). The query also skips a mesh whose group (+0x1E) the instance has switched off (449 of 6,399 colliding
//! meshes are in such groups, almost all on creature and mount models placed as props): every group counts here.
//! Triangles face up by (b - a) x (c - a), as the structures' (the Fort_Kit walkway's deck faces up above its
//! underside).
//!
//! **The collision sets** ([`collision_sets`]) are the client's class 4, what the player's mover collides with
//! the pair +0x490 (count u32) / +0x498 (offset u64 from `BASE`) is a table of
//! `SET_LEN`-byte sets; in a set, items (count +0x00, offset +0x08), vertices of three f32 (+0x10, +0x18), u32 indices
//! (+0x20, +0x28) and BVH nodes of 0x14 bytes (+0x30, +0x38), every offset counting from the end of the table. An item
//! is (root node u32, first index u32, index count u32, a visibility lookup u16, a material u16): `FUN_1402fd530` walks
//! the items of the set at the index `model + 0x138` (`FUN_1401d7e20`, the BVH against the query box) and keeps an item
//! out when a bit mask the client holds at run time is clear for its lookup. A set with no item returns nothing; no
//! render mesh is asked for.
//!
//! **Read from the files** (the 4,399 models of the art tree, 4,143 sets with indices): the table is where +0x498 says
//! and every set's arrays are in the file (3,792 are not when the offset counts from the file's start), every index is
//! under the vertex count, every index count is a multiple of three, and the BVH's leaves (first index +4, count +8)
//! cover the whole index range in sets of one item or many: a set's triangles are all of its indices, whichever item
//! and visibility group they belong to. 231 of the 5,764 items are behind such a lookup; the sets' union box +0x4b0 is
//! the vertices' box.

use crate::area::{f32_at, u32_at, u64_at};
use crate::model::Model;

/// Header offsets count from here (`FUN_14030d8a0`: `file + 0xC6 * 8`).
pub const BASE: usize = 0x630;
/// The client's model file version (`FUN_14030cac0`).
pub const VERSION: u32 = 100;
/// A geometry element's size (`FUN_14030f340`).
const GEOM_LEN: usize = 200;
/// A mesh element's size (`FUN_14030ece0`).
const MESH_LEN: usize = 0x70;
/// The mesh class bit that collides (BEST GUESS).
pub const MESH_COLLIDE: u8 = 0x02;
/// A colliding mesh longer than this and `STRAY_RATIO` times longer than every other mesh of its model is a stray cable
/// or beam, left out (BEST GUESS, from the placed models: the Geothermal
/// Monitoring Stations' 200-250 m cables, walkable ramps from the ground into the sky on Crimson Isle).
pub const STRAY_M: f32 = 60.0;
/// A colliding triangle wider than this (in x or z, in its model's frame) is a backdrop, left out (BEST GUESS: the
/// kit pieces, rocks and walkways are under 64 m a triangle; the HoloConstruct layout's 257 triangles of 0.3-1.2 km, a
/// 3 km plane under both arkships, made 10 M of the Destiny's 12 M prop columns).
pub const BACKDROP_M: f32 = 256.0;
pub const STRAY_RATIO: f32 = 4.0;
/// A collision set element's size (the table at +0x490 / +0x498).
const SET_LEN: usize = 0x40;

/// One collision set of a model ([`collision_sets`]): its vertices and its u32 triangle indices, in the model's frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CollisionSet {
    pub verts: Vec<[f32; 3]>,
    pub idx: Vec<u32>,
}

impl CollisionSet {
    pub fn len(&self) -> usize {
        self.idx.len() / 3
    }

    pub fn is_empty(&self) -> bool {
        self.idx.is_empty()
    }

    /// Its triangles, each nine floats (a, b, c).
    pub fn tris(&self) -> impl Iterator<Item = [f32; 9]> + '_ {
        self.idx.chunks_exact(3).map(|i| {
            let (a, b, c) = (self.verts[i[0] as usize], self.verts[i[1] as usize], self.verts[i[2] as usize]);
            [a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]]
        })
    }
}

/// Every collision set of a model file in the order of its table, an empty one included as empty (the index a model
/// instance uses is the word at `model + 0x138`, not traced: a caller that cannot know it takes them all). `None`: not a
/// well-formed model file, or a header too short for the pair.
pub fn collision_sets(d: &[u8]) -> Option<Vec<CollisionSet>> {
    if d.get(0..4)? != b"LDOM" || u32_at(d, 4)? != VERSION {
        return None;
    }
    let n = u32_at(d, 0x490)? as usize;
    let tab = BASE.checked_add(u64_at(d, 0x498)? as usize)?;
    let after = tab.checked_add(n.checked_mul(SET_LEN)?)?;
    if after > d.len() {
        return None;
    }
    let mut sets = Vec::with_capacity(n);
    for s in 0..n {
        let o = tab + s * SET_LEN;
        let (nv, ni) = (u32_at(d, o + 0x10)? as usize, u32_at(d, o + 0x20)? as usize);
        if ni == 0 {
            sets.push(CollisionSet::default());
            continue;
        }
        let v = after.checked_add(u64_at(d, o + 0x18)? as usize)?;
        let i = after.checked_add(u64_at(d, o + 0x28)? as usize)?;
        let (vb, ib) = (nv.checked_mul(12)?, ni.checked_mul(4)?);
        if ni % 3 != 0 || v.checked_add(vb)? > d.len() || i.checked_add(ib)? > d.len() {
            return None;
        }
        let verts = (0..nv).map(|k| Some([f32_at(d, v + 12 * k)?, f32_at(d, v + 12 * k + 4)?, f32_at(d, v + 12 * k + 8)?])).collect::<Option<Vec<_>>>()?;
        let idx = (0..ni).map(|k| u32_at(d, i + 4 * k)).collect::<Option<Vec<_>>>()?;
        if idx.iter().any(|&k| k as usize >= nv) {
            return None;
        }
        sets.push(CollisionSet { verts, idx });
    }
    Some(sets)
}

fn u16_at(d: &[u8], o: usize) -> Option<u16> {
    d.get(o..o + 2).map(|b| u16::from_le_bytes([b[0], b[1]]))
}

/// A model file's colliding triangles in its own frame (appended to `out`; `out.dropped` counts the others). `None`: not
/// a well-formed model file. A model with no geometry or no position field gives no triangles.
pub fn read(d: &[u8], out: &mut Model) -> Option<()> {
    if d.get(0..4)? != b"LDOM" || u32_at(d, 4)? != VERSION {
        return None;
    }
    let geoms = u32_at(d, 0x250)? as usize;
    if geoms == 0 {
        out.sectors += 1;
        return Some(());
    }
    let g = BASE.checked_add(u64_at(d, 0x258)? as usize)?;
    let base = g.checked_add((GEOM_LEN * geoms + 15) & !15)?;
    let nv = u32_at(d, g + 0x18)? as usize;
    let stride = *d.get(g + 0x1C)? as usize;
    let fields = u16_at(d, g + 0x1E)?;
    let (ptype, poff) = (*d.get(g + 0x20)?, *d.get(g + 0x2B)? as usize);
    let (vb_len, vb_off) = (u32_at(d, g + 0x38)? as usize, u64_at(d, g + 0x40)? as usize);
    let icount = u32_at(d, g + 0x68)? as usize;
    let (ib_len, ib_off) = (u32_at(d, g + 0x70)? as usize, u64_at(d, g + 0x78)? as usize);
    let (meshes, mesh_off) = (u32_at(d, g + 0x80)? as usize, u64_at(d, g + 0x88)? as usize);
    out.sectors += 1;
    if fields & 1 == 0 || nv == 0 || icount == 0 {
        return Some(());
    }
    let psize = match ptype {
        1 => 12,
        2 => 6,
        _ => return None,
    };
    let isz = ib_len / icount;
    if vb_len != nv * stride || poff + psize > stride || !(isz == 2 || isz == 4) || ib_len != isz * icount {
        return None;
    }
    let vb = base.checked_add(vb_off)?;
    let ib = base.checked_add(ib_off)?;
    let mb = base.checked_add(mesh_off)?;
    if vb + vb_len > d.len() || ib + ib_len > d.len() || mb + meshes * MESH_LEN > d.len() {
        return None;
    }
    let pos = |i: usize| -> [f32; 3] {
        let o = vb + i * stride + poff;
        if ptype == 1 {
            [f32_at(d, o).unwrap_or(0.0), f32_at(d, o + 4).unwrap_or(0.0), f32_at(d, o + 8).unwrap_or(0.0)]
        } else {
            let c = |k: usize| i16::from_le_bytes([d[o + 2 * k], d[o + 2 * k + 1]]) as f32 / 1024.0;
            [c(0), c(1), c(2)]
        }
    };
    let index = |k: usize| -> usize {
        let o = ib + k * isz;
        if isz == 2 { u16::from_le_bytes([d[o], d[o + 1]]) as usize } else { u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]) as usize }
    };
    // every mesh's longest extent (over its vertex range): a stray cable or beam is left out (`STRAY_M`)
    let mut ext = Vec::with_capacity(meshes);
    for m in 0..meshes {
        let o = mb + m * MESH_LEN;
        let (si, sv, ic, vc) = (u32_at(d, o)? as usize, u32_at(d, o + 4)? as usize, u32_at(d, o + 8)? as usize, u32_at(d, o + 12)? as usize);
        if si + ic > icount || sv + vc > nv || ic % 3 != 0 {
            return None;
        }
        let (mut lo, mut hi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
        for v in sv..sv + vc {
            let p = pos(v);
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        ext.push((0..3).map(|k| hi[k] - lo[k]).fold(0.0f32, f32::max));
    }
    for m in 0..meshes {
        let o = mb + m * MESH_LEN;
        let (si, sv, ic, vc) = (u32_at(d, o)? as usize, u32_at(d, o + 4)? as usize, u32_at(d, o + 8)? as usize, u32_at(d, o + 12)? as usize);
        let stray = ext[m] > STRAY_M && meshes > 1 && (0..meshes).filter(|&j| j != m).all(|j| ext[m] > STRAY_RATIO * ext[j]);
        if d[o + 0x39] & MESH_COLLIDE == 0 || stray {
            out.dropped += ic / 3;
            continue;
        }
        for t in 0..ic / 3 {
            let (a, b, c) = (index(si + 3 * t), index(si + 3 * t + 1), index(si + 3 * t + 2));
            if a >= vc || b >= vc || c >= vc {
                return None;
            }
            let (a, b, c) = (pos(sv + a), pos(sv + b), pos(sv + c));
            let ext = |k: usize| a[k].max(b[k]).max(c[k]) - a[k].min(b[k]).min(c[k]);
            if ext(0) > BACKDROP_M || ext(2) > BACKDROP_M {
                out.dropped += 1;
                continue;
            }
            if a.iter().chain(&b).chain(&c).all(|v| v.is_finite()) {
                out.tris.push([a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]]);
            }
        }
    }
    Some(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A model file with one geometry of i16 positions (or f32 with `float`) and the given meshes: (indices from the
    /// mesh's first vertex, class byte, first vertex, vertex count).
    pub fn m3(pos: &[[f32; 3]], meshes: &[(&[u16], u8, u32, u32)], float: bool) -> Vec<u8> {
        let mut d = vec![0u8; BASE];
        d[0..4].copy_from_slice(b"LDOM");
        d[4..8].copy_from_slice(&VERSION.to_le_bytes());
        d[0x250..0x254].copy_from_slice(&1u32.to_le_bytes());
        d[0x258..0x260].copy_from_slice(&0u64.to_le_bytes());
        let mut g = vec![0u8; 208];
        let stride = if float { 12 } else { 8 };
        let w32 = |b: &mut Vec<u8>, o: usize, v: u32| b[o..o + 4].copy_from_slice(&v.to_le_bytes());
        let w64 = |b: &mut Vec<u8>, o: usize, v: u64| b[o..o + 8].copy_from_slice(&v.to_le_bytes());
        let mut body = Vec::new();
        for p in pos {
            if float {
                p.iter().for_each(|v| body.extend_from_slice(&v.to_le_bytes()));
            } else {
                p.iter().for_each(|v| body.extend_from_slice(&((v * 1024.0) as i16).to_le_bytes()));
                body.extend_from_slice(&[0, 0]);
            }
        }
        let vb_len = body.len();
        let ib_off = body.len();
        let mut all: Vec<u16> = Vec::new();
        let mut rows = Vec::new();
        for (idx, class, sv, vc) in meshes {
            rows.push((all.len() as u32, idx.len() as u32, *class, *sv, *vc));
            all.extend_from_slice(idx);
        }
        all.iter().for_each(|v| body.extend_from_slice(&v.to_le_bytes()));
        while body.len() % 16 != 0 {
            body.push(0);
        }
        let mesh_off = body.len();
        for (si, ic, class, sv, vc) in &rows {
            let mut m = vec![0u8; MESH_LEN];
            m[0..4].copy_from_slice(&si.to_le_bytes());
            m[4..8].copy_from_slice(&sv.to_le_bytes());
            m[8..12].copy_from_slice(&ic.to_le_bytes());
            m[12..16].copy_from_slice(&vc.to_le_bytes());
            m[0x39] = *class;
            body.extend(m);
        }
        w32(&mut g, 0x18, pos.len() as u32);
        g[0x1C] = stride as u8;
        g[0x1E] = 1;
        g[0x20] = if float { 1 } else { 2 };
        w32(&mut g, 0x38, vb_len as u32);
        w64(&mut g, 0x40, 0);
        w32(&mut g, 0x68, all.len() as u32);
        w32(&mut g, 0x70, 2 * all.len() as u32);
        w64(&mut g, 0x78, ib_off as u64);
        w32(&mut g, 0x80, rows.len() as u32);
        w64(&mut g, 0x88, mesh_off as u64);
        d.extend(g);
        d.extend(body);
        d
    }

    /// Appends a collision-set table to a model file (`Some((vertices, indices))` a set, `None` an empty one; the items
    /// and the BVH are not written, the reader has no use for them): the table where +0x498 says, each set's arrays
    /// after it, indices before vertices and a gap before the first, so every offset is the set's own. The table's
    /// offset in the file.
    pub(crate) fn m3_sets(d: &mut Vec<u8>, sets: &[Option<(&[[f32; 3]], &[u32])>]) -> usize {
        while d.len() % 8 != 0 {
            d.push(0);
        }
        let tab = d.len();
        d.extend(std::iter::repeat_n(0u8, sets.len() * SET_LEN));
        let after = tab + sets.len() * SET_LEN;
        for (s, set) in sets.iter().enumerate() {
            let Some((verts, idx)) = set else { continue };
            let o = tab + s * SET_LEN;
            let ib = d.len();
            idx.iter().for_each(|v| d.extend_from_slice(&v.to_le_bytes()));
            let vb = d.len() + 4;
            d.extend(std::iter::repeat_n(0u8, 4));
            verts.iter().flatten().for_each(|v| d.extend_from_slice(&v.to_le_bytes()));
            d[o..o + 4].copy_from_slice(&(idx.len() as u32 / 3).to_le_bytes()); // the items: one a three indices
            d[o + 0x10..o + 0x14].copy_from_slice(&(verts.len() as u32).to_le_bytes());
            d[o + 0x18..o + 0x20].copy_from_slice(&((vb - after) as u64).to_le_bytes());
            d[o + 0x20..o + 0x24].copy_from_slice(&(idx.len() as u32).to_le_bytes());
            d[o + 0x28..o + 0x30].copy_from_slice(&((ib - after) as u64).to_le_bytes());
        }
        d[0x490..0x494].copy_from_slice(&(sets.len() as u32).to_le_bytes());
        d[0x498..0x4a0].copy_from_slice(&((tab - BASE) as u64).to_le_bytes());
        tab
    }

    #[test]
    fn a_collision_set_is_all_of_its_indices() {
        let p = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 0.0, 2.0], [0.0, 2.0, 0.0]];
        let mut d = m3(&p, &[(&[0, 1, 2], 0x02, 0, 4)], false);
        assert_eq!(collision_sets(&d), Some(vec![]), "a model without a table");
        let tab = m3_sets(&mut d, &[Some((&p, &[0, 1, 2, 1, 3, 2])), None, Some((&p[..3], &[2, 1, 0]))]);
        let sets = collision_sets(&d).unwrap();
        assert_eq!(sets.len(), 3);
        assert_eq!((sets[0].len(), sets[1].is_empty(), sets[2].len()), (2, true, 1));
        let t: Vec<[f32; 9]> = sets[0].tris().collect();
        assert_eq!(t[1][3..6], [0.0, 2.0, 0.0]);
        assert_eq!(sets[2].tris().next().unwrap()[..3], [0.0, 0.0, 2.0]);
        // the table is where +0x498 says, its arrays after it
        let mut bad = d.clone();
        bad[0x498..0x4a0].copy_from_slice(&(d.len() as u64).to_le_bytes());
        assert!(collision_sets(&bad).is_none(), "a table past the file's end");
        let mut bad = d.clone();
        bad[tab + 0x20] = 4; // an index count that is not a multiple of three
        assert!(collision_sets(&bad).is_none());
        let after = tab + 3 * SET_LEN;
        let ib = after + u64_at(&d, tab + 0x28).unwrap() as usize;
        for (o, v) in [(ib, 4u32), (ib, u32::MAX)] {
            // an index past the vertices (a render mesh's vertices are not borrowed to make it good)
            let mut bad = d.clone();
            bad[o..o + 4].copy_from_slice(&v.to_le_bytes());
            assert!(collision_sets(&bad).is_none());
        }
        let mut bad = d.clone();
        bad[tab + 0x18..tab + 0x20].copy_from_slice(&(d.len() as u64).to_le_bytes());
        assert!(collision_sets(&bad).is_none());
        assert!(collision_sets(&d[..0x49c]).is_none(), "a header too short for the pair");
        let mut bad = d.clone();
        bad[4] = 99;
        assert!(collision_sets(&bad).is_none());
    }

    #[test]
    fn only_the_collision_class_collides() {
        let p = [[0.0, 0.0, 0.0], [1.0, 0.5, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 1.0]];
        for float in [false, true] {
            let d = m3(&p, &[(&[0, 1, 2], 0x02, 0, 4), (&[1, 3, 2], 0x01, 0, 4), (&[0, 2, 3], 0x03, 0, 4)], float);
            let mut m = Model::default();
            read(&d, &mut m).unwrap();
            assert_eq!((m.tris.len(), m.dropped, m.sectors), (2, 1, 1));
            assert_eq!(m.tris[0][3..6], [1.0, 0.5, 0.0]);
            // a 30 m cable beside a 1 m box: left out when over 60 m (it is not: kept); i16 positions reach 32 m, so
            // the stray rule is shown with floats only
            if float {
                let c = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, 0.0], [90.0, 1.0, 0.0], [90.0, 0.9, 0.5]];
                let two = |len: f32| {
                    let mut c = c;
                    c[4][0] = len;
                    c[5][0] = len;
                    let mut m = Model::default();
                    read(&m3(&c, &[(&[0, 1, 2], 0x02, 0, 3), (&[0, 1, 2], 0x02, 3, 3)], true), &mut m).unwrap();
                    (m.tris.len(), m.dropped)
                };
                assert_eq!(two(90.0), (1, 1), "a 90 m cable beside a 1 m mesh goes");
                assert_eq!(two(50.0), (2, 0), "a 50 m beam stays");
            }
            let mut bad = d.clone();
            bad[4] = 99; // another version
            assert!(read(&bad, &mut Model::default()).is_none());
            let mut bad = d.clone();
            let o = d.len() - 3 * MESH_LEN + 8;
            bad[o] = 4; // an index count not a multiple of three
            assert!(read(&bad, &mut Model::default()).is_none());
        }
    }
}
