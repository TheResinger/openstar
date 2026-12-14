//! The client's map cells (`Map\<map>\<map>.RRCC.area`, 512 m each): the terrain heights of the `CHNK`
//! sub-cells and the placed models of the `PROp` chunk, composed into world space.
//!
//! **Heights** (sub-cell flag bit 0, 722 bytes): 19 x 19 `u16`, row-major, x fastest; sample `(i, j)` stands at
//! `(x0 - 2 + 2i, z0 - 2 + 2j)` (`x0`, `z0` the sub-cell's corner), so neighbouring sub-cells share three rows;
//! height = `(raw & 0x7FFF) / 8 - 2048`; `raw & 0x8000` marks a **hole** (BEST GUESS: every such sample cluster in
//! the Eastern cells sampled sits under a placed structure, the Robot Silo at (4617, -1117, -3735) for one). Derived
//! from the cell files and checked against the placed props (prop heights are their ground): x fastest with the 2 m
//! border fits 1,169 props of `Western.3e35` with a median height error of 0.038 m (z fastest 0.83 m; no border 0.32 m)
//! and 398 props of `Eastern.3a3f` with 0.22 m (2.5 m); the overlap of 16 samples between neighbours holds for all
//! 13,680 shared samples of `Western.3e35`. The block table is the client's (`DAT_140c4134c`).
//!
//! **Props** (`PROp`: `u32 n`, n x 104-byte records, then strings): +0 unique id, +4 parent group, +16 model type
//! (0 m3, 1 i3, 2 marker, 3 dgn, 4 group), +20 path offset, +28 scale, +32 rotation quaternion (x, y, z, w), +48
//! position; a record with a parent stores its transform relative to that group (from the files:
//! 163,455 of 163,457 composed children inside their own boxes). A `.dgn` placement's word +96 is the number of the
//! dressing it shows, `<stem>.<N>.dgn` beside it (`0xffffffff`: none; [`dressings`]; the records of those files:
//! [`crate::dressing`]).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The client's sub-cell block sizes per flag bit (`DAT_140c4134c`, `(x1 - x0) * row_bytes`; as pack::zones).
pub const BLOCK_SIZES: [usize; 32] = [
    722, 16, 8450, 8450, 8450, 4, 64, 16, 4225, 2178, 4, 578, 1, 4624, 2312, 8450, 4096, 2312, 2312, 2312, 2312, 1, 16, 16900, 8, 8450, 21316, 4096,
    16, 8450, 8450, 2312,
];
/// Sub-cell edge, metres.
pub const SUB: f32 = 32.0;
/// Height samples per sub-cell edge, with the border.
pub const HN: usize = 19;
/// The hole bit of a height sample.
pub const HOLE: u16 = 0x8000;

pub fn u32_at(d: &[u8], o: usize) -> Option<u32> {
    d.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

pub fn f32_at(d: &[u8], o: usize) -> Option<f32> {
    u32_at(d, o).map(f32::from_bits)
}

pub fn u64_at(d: &[u8], o: usize) -> Option<u64> {
    d.get(o..o + 8).map(|b| u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
}

/// A height sample in metres.
#[inline]
pub fn height_of(raw: u16) -> f32 {
    (raw & 0x7FFF) as f32 / 8.0 - 2048.0
}

/// Top-level chunks of an `.area` file: (tag as read big-endian, body).
pub fn chunks(d: &[u8]) -> Vec<([u8; 4], &[u8])> {
    let mut v = Vec::new();
    let mut o = 8;
    while let (Some(tag), Some(size)) = (u32_at(d, o), u32_at(d, o + 4)) {
        let (a, b) = (o + 8, o + 8 + size as usize);
        if b > d.len() {
            break;
        }
        v.push((tag.to_be_bytes(), &d[a..b]));
        o = b;
    }
    v
}

/// The cell files of `map` covering global sub-cells `b` (x0, z0, x1, z1; sub-cell units + 1024): (rr, cc, path).
pub fn cell_files(maps: &Path, map: &str, b: [i32; 4]) -> Vec<(i32, i32, PathBuf)> {
    let mut by_name: BTreeMap<String, PathBuf> = BTreeMap::new();
    for d in [maps.join(map).join(map), maps.join(map)] {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            if let Some(n) = e.file_name().to_str() {
                by_name.entry(n.to_ascii_lowercase()).or_insert_with(|| e.path());
            }
        }
    }
    let lower = map.to_ascii_lowercase();
    let mut out = Vec::new();
    for rr in b[1].div_euclid(16)..=b[3].div_euclid(16) {
        for cc in b[0].div_euclid(16)..=b[2].div_euclid(16) {
            if !(0..256).contains(&rr) || !(0..256).contains(&cc) {
                continue;
            }
            if let Some(p) = by_name.get(&format!("{lower}.{rr:02x}{cc:02x}.area")) {
                out.push((rr, cc, p.clone()));
            }
        }
    }
    out
}

/// One sub-cell's terrain: its global sub-cell index (+1024 units) and the 19 x 19 raw height samples.
#[derive(Clone)]
pub struct Terrain {
    pub gx: i32,
    pub gz: i32,
    pub raw: Box<[u16; HN * HN]>,
}

impl Terrain {
    /// World x, z of the sub-cell's corner.
    pub fn corner(&self) -> (f32, f32) {
        ((self.gx - 1024) as f32 * SUB, (self.gz - 1024) as f32 * SUB)
    }
}

/// The terrain sub-cells of one cell file (`rr`, `cc` from its name).
pub fn terrain(d: &[u8], rr: i32, cc: i32) -> Vec<Terrain> {
    let mut out = Vec::new();
    if d.get(0..4) != Some(b"aera") {
        return out;
    }
    for (tag, body) in chunks(d) {
        if &tag != b"CHNK" {
            continue;
        }
        let (mut o, mut idx) = (0usize, -1i64);
        while let Some(hdr) = u32_at(body, o) {
            let size = (hdr & 0xFF_FFFF) as usize;
            idx += 1 + (hdr >> 24) as i64;
            let Some(sb) = body.get(o + 4..o + 4 + size) else { break };
            o += 4 + size;
            if !(0..256).contains(&idx) {
                continue;
            }
            let Some(flags) = u32_at(sb, 0) else { continue };
            if flags & 1 == 0 || sb.len() < 4 + BLOCK_SIZES[0] {
                continue;
            }
            let mut raw = Box::new([0u16; HN * HN]);
            for (k, v) in raw.iter_mut().enumerate() {
                *v = u16::from_le_bytes([sb[4 + 2 * k], sb[5 + 2 * k]]);
            }
            out.push(Terrain { gx: cc * 16 + (idx % 16) as i32, gz: rr * 16 + (idx / 16) as i32, raw });
        }
    }
    out
}

/// A placed model of a `PROp` chunk, as stored.
#[derive(Debug, Clone, PartialEq)]
pub struct PropRec {
    pub uid: u32,
    pub parent: u32,
    pub kind: u32,
    pub path: String,
    pub scale: f32,
    pub rot: [f32; 4],
    pub pos: [f32; 3],
    /// A `.dgn` placement's dressing number (the word +96; [`NO_DRESSING`]: none). Words of the other kinds' records
    /// are not read.
    pub dressing: u32,
}

/// Model types of `PropRec::kind`.
pub const PROP_M3: u32 = 0;
pub const PROP_I3: u32 = 1;
pub const PROP_DGN: u32 = 3;
pub const PROP_GROUP: u32 = 4;
/// A `.dgn` placement's word +96 when it shows no dressing.
pub const NO_DRESSING: u32 = u32::MAX;

/// The `PROp` records of one cell file.
pub fn props(d: &[u8]) -> Vec<PropRec> {
    let mut out = Vec::new();
    for (tag, body) in chunks(d) {
        if &tag != b"PROp" {
            continue;
        }
        let Some(n) = u32_at(body, 0) else { continue };
        for i in 0..n as usize {
            let r = 4 + i * 104;
            if r + 104 > body.len() {
                break;
            }
            let u = |o: usize| u32_at(body, r + o).unwrap_or(0);
            let f = |o: usize| f32_at(body, r + o).unwrap_or(0.0);
            let po = u(20) as usize;
            let mut path = String::new();
            if po != 0 && po < body.len() {
                let mut q = po;
                while q + 1 < body.len() && (body[q] != 0 || body[q + 1] != 0) {
                    q += 2;
                }
                let w: Vec<u16> = body[po..q].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                path = String::from_utf16_lossy(&w);
            }
            out.push(PropRec { uid: u(0), parent: u(4), kind: u(16), path, scale: f(28), rot: [f(32), f(36), f(40), f(44)], pos: [f(48), f(52), f(56)], dressing: u(96) });
        }
    }
    out
}

/// A placement in world space: world = pos + R(rot) (scale x local).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Xform {
    pub pos: [f32; 3],
    pub rot: [f32; 4],
    pub scale: f32,
}

impl Xform {
    pub fn apply(&self, v: [f32; 3]) -> [f32; 3] {
        let s = [v[0] * self.scale, v[1] * self.scale, v[2] * self.scale];
        let r = qrot(self.rot, s);
        [r[0] + self.pos[0], r[1] + self.pos[1], r[2] + self.pos[2]]
    }

    /// `self` after `child` (a child's transform stored relative to this group).
    pub fn then(&self, child: &Xform) -> Xform {
        Xform { pos: self.apply(child.pos), rot: qmul(self.rot, child.rot), scale: self.scale * child.scale }
    }
}

pub fn qrot(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let [x, y, z, w] = q;
    let t = [2.0 * (y * v[2] - z * v[1]), 2.0 * (z * v[0] - x * v[2]), 2.0 * (x * v[1] - y * v[0])];
    [v[0] + w * t[0] + (y * t[2] - z * t[1]), v[1] + w * t[1] + (z * t[0] - x * t[2]), v[2] + w * t[2] + (x * t[1] - y * t[0])]
}

pub fn qmul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let [ax, ay, az, aw] = a;
    let [bx, by, bz, bw] = b;
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

/// A record's own transform: a scale that is not positive or not finite is 1, a rotation whose norm is not over 0.5
/// or not finite is the identity.
pub(crate) fn xform_new(pos: [f32; 3], rot: [f32; 4], scale: f32) -> Xform {
    let s = if scale > 0.0 && scale.is_finite() { scale } else { 1.0 };
    let n = rot.iter().map(|x| x * x).sum::<f32>().sqrt();
    let r = if n > 0.5 && n.is_finite() { rot.map(|x| x / n) } else { [0.0, 0.0, 0.0, 1.0] };
    Xform { pos, rot: r, scale: s }
}

fn xform_of(r: &PropRec) -> Xform {
    xform_new(r.pos, r.rot, r.scale)
}

/// A record's transform composed into world space through its groups (at most 8 deep).
fn composed(recs: &BTreeMap<u32, PropRec>, r: &PropRec) -> Xform {
    let mut x = xform_of(r);
    let mut p = r.parent;
    let mut depth = 0;
    while p != 0 && depth < 8 {
        let Some(g) = recs.get(&p) else { break };
        x = xform_of(g).then(&x);
        p = g.parent;
        depth += 1;
    }
    x
}

/// The structures (`.i3`, `.dgn`) and `.m3` props of a map's records (all its cell files, first record per id), composed
/// into world space through their groups (at most 8 deep): (uid, path, transform).
pub fn structures(recs: &BTreeMap<u32, PropRec>) -> Vec<(u32, String, Xform)> {
    recs.values()
        .filter(|r| (r.kind == PROP_I3 || r.kind == PROP_DGN || r.kind == PROP_M3) && !r.path.is_empty())
        .map(|r| (r.uid, r.path.clone(), composed(recs, r)))
        .collect()
}

/// A placed dungeon kit and the dressing it shows ([`dressings`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Dressing {
    pub uid: u32,
    /// The kit's own path (`<stem>.dgn`); the dressing is `<stem>.<N>.dgn` beside it.
    pub path: String,
    pub n: u32,
    pub x: Xform,
}

/// The `.dgn` placements of a map's records that show a dressing (all its cell files, first record per id), composed
/// into world space through their groups as [`structures`] does.
pub fn dressings(recs: &BTreeMap<u32, PropRec>) -> Vec<Dressing> {
    recs.values()
        .filter(|r| r.kind == PROP_DGN && !r.path.is_empty() && r.dressing != NO_DRESSING)
        .map(|r| Dressing { uid: r.uid, path: r.path.clone(), n: r.dressing, x: composed(recs, r) })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turned_group_carries_its_child() {
        let h = std::f32::consts::FRAC_1_SQRT_2;
        // a group at (10, 0, 0) turned 90 degrees about y (local +x -> world -z), scale 2; a child 1 m along local x
        let g = Xform { pos: [10.0, 0.0, 0.0], rot: [0.0, h, 0.0, h], scale: 2.0 };
        let c = Xform { pos: [1.0, 0.0, 0.0], rot: [0.0, 0.0, 0.0, 1.0], scale: 1.0 };
        let w = g.then(&c);
        assert!((w.pos[0] - 10.0).abs() < 1e-4 && (w.pos[2] + 2.0).abs() < 1e-4, "{:?}", w.pos);
        assert_eq!(w.scale, 2.0);
        let p = w.apply([1.0, 0.0, 0.0]);
        assert!((p[0] - 10.0).abs() < 1e-4 && (p[2] + 4.0).abs() < 1e-4, "{p:?}");
        assert_eq!(height_of(0x4000), 0.0);
        assert_eq!(height_of(0x4000 | HOLE), 0.0);
    }
}
