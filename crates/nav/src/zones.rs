//! World zone map parsed from client `.area` `CHNK` sub-cells (flag bit 16 + bit 28) and placed interior structures
//! (`PROp` kind-0 zone blobs + `FEDI` `.i3` bounding boxes).
//!
//! **What the client reads (`FUN_1402e4ec0`, `DAT_140c4134c`).** Each 512 m `.area` cell (`Map\<map>\<map>.RRCC.area`)
//! holds one `CHNK` chunk of up to 256 sub-cells (32 m, row-major, x fastest; header `u32 (skipped << 24 | size)`).
//! A sub-cell's flags word selects fixed-size blocks from [`crate::area::BLOCK_SIZES`]:
//! - **Bit 28** (16 bytes): four `u32` `WorldZone` IDs (unused slots are `0`).
//! - **Bit 16** (4,096 bytes): 64 x 64 byte zone index map at 0.5 m; sample `(z * 64 + x)` names slot `(byte >> 3) & 3`.
//!   A sub-cell without bit 16 is uniformly slot `0`.
//!
//! **Interiors.** A placed structure (`PROp` record of a `.dgn` or `.i3`) whose parameter blob (record `+24`:
//! `u32 n`, `n x (kind, a, b)`) carries `kind == 0` entries defines its own zones (`a == 0` is the structure's zone;
//! nonzero `a` entries are sector zones). The structure's local bounding box is read from the first box in its `FEDI`
//! `.i3` header (`+0x140` min, `+0x150` max), placed by the `PROp` position, rotation quaternion, and scale.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::area::{BLOCK_SIZES, SUB, chunks, f32_at, u32_at};

/// Grid cell bit marking a mixed [`ZoneBlock`] index instead of a uniform `WorldZone` ID.
pub const BLOCK: u32 = 0x8000_0000;
/// Mixed-block resolution: samples per sub-cell edge (2 m spacing across a 32 m sub-cell).
pub const BLOCK_N: usize = 16;

const F_INDEX: usize = 16;
const F_ZONES: usize = 28;

/// Downsampled 16 x 16 two-bit slot map for a sub-cell containing multiple `WorldZone` IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZoneBlock {
    pub zones: [u32; 4],
    /// 16 x 16 two-bit slot indices, row-major, x fastest, 4 per byte (low bits first).
    pub idx: [u8; 64],
}

impl ZoneBlock {
    pub fn slot(&self, px: usize, pz: usize) -> u32 {
        let k = pz * BLOCK_N + px;
        let s = (self.idx[k / 4] >> ((k % 4) * 2)) & 3;
        self.zones[s as usize]
    }
}

/// One sub-cell's decoded zones: uniform single zone or a mixed 16 x 16 block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubZone {
    Uniform(u32),
    Mixed(ZoneBlock),
}

/// A structure's placed oriented bounding box: `world = pos + R(rot) * (scale * local)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZoneVolume {
    pub pos: [f32; 3],
    /// Quaternion `(x, y, z, w)`.
    pub rot: [f32; 4],
    pub scale: f32,
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub zone: u32,
    /// Bounding-sphere radius around `pos` (world metres), for quick rejection.
    pub radius: f32,
}

impl ZoneVolume {
    pub fn contains(&self, p: [f32; 3]) -> bool {
        let d = [p[0] - self.pos[0], p[1] - self.pos[1], p[2] - self.pos[2]];
        if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] > self.radius * self.radius {
            return false;
        }
        let [x, y, z, w] = self.rot;
        let l = qrot([-x, -y, -z, w], d);
        let s = if self.scale > 0.0 { self.scale } else { 1.0 };
        (0..3).all(|i| {
            let v = l[i] / s;
            v >= self.min[i] && v <= self.max[i]
        })
    }

    /// World position of the box's centre.
    pub fn centre(&self) -> [f32; 3] {
        let s = if self.scale > 0.0 { self.scale } else { 1.0 };
        let c = [(self.min[0] + self.max[0]) * 0.5 * s, (self.min[1] + self.max[1]) * 0.5 * s, (self.min[2] + self.max[2]) * 0.5 * s];
        let r = qrot(self.rot, c);
        [self.pos[0] + r[0], self.pos[1] + r[1], self.pos[2] + r[2]]
    }

    /// Volume of the scaled box in cubic metres.
    pub fn size(&self) -> f32 {
        (0..3).map(|i| (self.max[i] - self.min[i]).max(0.0) * self.scale).product()
    }
}

fn qrot(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let [x, y, z, w] = q;
    let t = [2.0 * (y * v[2] - z * v[1]), 2.0 * (z * v[0] - x * v[2]), 2.0 * (x * v[1] - y * v[0])];
    [v[0] + w * t[0] + (y * t[2] - z * t[1]), v[1] + w * t[1] + (z * t[0] - x * t[2]), v[2] + w * t[2] + (x * t[1] - y * t[0])]
}

/// A placed structure (`PROp`) carrying `kind == 0` zone metadata.
#[derive(Debug, Clone, PartialEq)]
pub struct ZoneProp {
    pub uid: u32,
    pub path: String,
    pub pos: [f32; 3],
    pub rot: [f32; 4],
    pub scale: f32,
    /// `(sector_id, world_zone_id)` entries (`sector_id == 0` names the structure's own zone).
    pub zones: Vec<(u32, u32)>,
}

/// One world's zone map (terrain sub-cells, mixed blocks, structure volumes, and parent chain).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ZoneGrid {
    /// First sub-cell (global sub-cell index = `floor(world / 32) + 1024`) and grid dimensions in sub-cells.
    pub x0: i32,
    pub z0: i32,
    pub w: u32,
    pub h: u32,
    pub cells: Vec<u32>,
    pub blocks: Vec<ZoneBlock>,
    pub volumes: Vec<ZoneVolume>,
    /// Sorted `(zone, parent)` pairs for every zone named in the grid and its ancestors.
    pub parents: Vec<(u32, u32)>,
    /// Structures with zones whose model was missing from `art` (skipped).
    pub missing_models: usize,
}

impl ZoneGrid {
    /// Terrain `WorldZone` ID at world `(x, z)`.
    pub fn terrain_at(&self, x: f32, z: f32) -> Option<u32> {
        lookup_terrain(self.x0, self.z0, self.w, self.h, |i| self.cells[i], |b| self.blocks[b as usize], x, z)
    }

    /// `WorldZone` ID at world position `[x, y, z]`: the smallest enclosing structure box, else terrain — except when
    /// the terrain's zone is a more specific child of that enclosing structure box.
    pub fn zone_at(&self, p: [f32; 3]) -> Option<u32> {
        let mut best: Option<(f32, u32)> = None;
        for v in &self.volumes {
            if v.contains(p) {
                let s = v.size();
                if best.is_none_or(|b| s < b.0) {
                    best = Some((s, v.zone));
                }
            }
        }
        let tz = self.terrain_at(p[0], p[2]);
        match best.map(|b| b.1) {
            Some(vz) => {
                if let Some(t) = tz
                    && t != vz
                    && self.within(t, vz)
                {
                    Some(t)
                } else {
                    Some(vz)
                }
            }
            None => tz,
        }
    }

    pub fn parent(&self, zone: u32) -> u32 {
        self.parents.binary_search_by_key(&zone, |p| p.0).map_or(0, |i| self.parents[i].1)
    }

    /// Whether `zone` is `within` or one of its subzones (parent chain, at most 16 deep).
    pub fn within(&self, zone: u32, within: u32) -> bool {
        let mut z = zone;
        for _ in 0..16 {
            if z == 0 {
                return false;
            }
            if z == within {
                return true;
            }
            z = self.parent(z);
        }
        false
    }
}

/// Terrain zone lookup over any storage backing (vectors, mapped bytes, etc.).
pub fn lookup_terrain(x0: i32, z0: i32, w: u32, h: u32, cell: impl Fn(usize) -> u32, block: impl Fn(u32) -> ZoneBlock, x: f32, z: f32) -> Option<u32> {
    if !x.is_finite() || !z.is_finite() {
        return None;
    }
    let (fx, fz) = (x / SUB + 1024.0, z / SUB + 1024.0);
    let (sx, sz) = (fx.floor() as i64 - x0 as i64, fz.floor() as i64 - z0 as i64);
    if sx < 0 || sz < 0 || sx >= w as i64 || sz >= h as i64 {
        return None;
    }
    let v = cell(sz as usize * w as usize + sx as usize);
    let zone = if v & BLOCK != 0 {
        let b = block(v & !BLOCK);
        let px = (((fx - fx.floor()) * BLOCK_N as f32) as usize).min(BLOCK_N - 1);
        let pz = (((fz - fz.floor()) * BLOCK_N as f32) as usize).min(BLOCK_N - 1);
        b.slot(px, pz)
    } else {
        v
    };
    (zone != 0).then_some(zone)
}

/// Decode one `CHNK` sub-cell body's zone blocks (flag bit 28 zone list, optional flag bit 16 64 x 64 index map).
pub fn sub_zones(body: &[u8]) -> Option<SubZone> {
    let flags = u32_at(body, 0)?;
    let mut o = 4;
    let (mut zones, mut index) = (None, None);
    for (k, &n) in BLOCK_SIZES.iter().enumerate() {
        if flags >> k & 1 == 0 {
            continue;
        }
        let b = body.get(o..o + n)?;
        if k == F_ZONES {
            zones = Some([0, 4, 8, 12].map(|i| u32_at(b, i).unwrap_or(0)));
        } else if k == F_INDEX {
            index = Some(b);
        }
        o += n;
    }
    let z = zones?;
    let Some(ix) = index else { return Some(SubZone::Uniform(z[0])) };
    // Downsample the 0.5 m (64 x 64) map to 2 m (16 x 16): majority slot of each 4 x 4 samples (lowest slot on tie).
    let mut blk = ZoneBlock { zones: z, idx: [0; 64] };
    let mut used = [false; 4];
    for pz in 0..BLOCK_N {
        for px in 0..BLOCK_N {
            let mut n = [0u8; 4];
            for dz in 0..4 {
                for dx in 0..4 {
                    let s = (ix[(pz * 4 + dz) * 64 + px * 4 + dx] >> 3) & 3;
                    n[s as usize] += 1;
                }
            }
            let s = (0..4).max_by_key(|&s| (n[s], 3 - s)).unwrap_or(0);
            used[s] = true;
            let k = pz * BLOCK_N + px;
            blk.idx[k / 4] |= (s as u8) << ((k % 4) * 2);
        }
    }
    let one: Vec<usize> = (0..4).filter(|&s| used[s]).collect();
    if one.len() == 1 {
        return Some(SubZone::Uniform(z[one[0]]));
    }
    Some(SubZone::Mixed(blk))
}

/// Extract `(gx, gz, SubZone)` entries from one `.area` file (`rr`, `cc` from filename).
pub fn area_zones(d: &[u8], rr: i32, cc: i32) -> Vec<(i32, i32, SubZone)> {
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
            let gx = cc * 16 + (idx % 16) as i32;
            let gz = rr * 16 + (idx / 16) as i32;
            if let Some(sub) = sub_zones(sb) {
                out.push((gx, gz, sub));
            }
        }
    }
    out
}

/// Read the `FEDI` model header's first local bounding box `(min, max)` of a structure model at `art`/`path`
/// (following a `.dgn` to the `.i3` path it names).
pub fn model_box(art: &Path, path: &str) -> Option<([f32; 3], [f32; 3])> {
    let file = |p: &str| art.join(p.replace('\\', "/"));
    let read_ci = |p: &str| -> Option<Vec<u8>> {
        let f = file(p);
        if let Ok(b) = std::fs::read(&f) {
            return Some(b);
        }
        let dir = f.parent()?;
        let name = f.file_name()?.to_str()?.to_ascii_lowercase();
        let e = std::fs::read_dir(dir).ok()?.flatten().find(|e| e.file_name().to_str().is_some_and(|n| n.to_ascii_lowercase() == name))?;
        std::fs::read(e.path()).ok()
    };
    let lower = path.to_ascii_lowercase();
    let i3 = if lower.ends_with(".dgn") {
        let d = read_ci(path)?;
        let u: Vec<u16> = d.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        let s = String::from_utf16_lossy(&u);
        let end = s.to_ascii_lowercase().find(".i3")? + 3;
        let start = s[..end].rfind(|c: char| !(c.is_ascii_alphanumeric() || "\\/_.- ".contains(c))).map_or(0, |i| i + 1);
        s[start..end].to_string()
    } else {
        path.to_string()
    };
    let d = read_ci(&i3)?;
    if d.get(0..4)? != b"FEDI" {
        return None;
    }
    let min = [f32_at(&d, 0x140)?, f32_at(&d, 0x144)?, f32_at(&d, 0x148)?];
    let max = [f32_at(&d, 0x150)?, f32_at(&d, 0x154)?, f32_at(&d, 0x158)?];
    ((0..3).all(|i| min[i].is_finite() && max[i].is_finite() && min[i] <= max[i])).then_some((min, max))
}

/// Extract placed structures (`PROp` records of type `.i3` or `.dgn`) with `kind == 0` zone metadata from one `.area`
/// file. If `known_zones` is `Some`, filters zone IDs to keys present in that map (e.g. `WorldZone.tbl` IDs).
pub fn area_zone_props(d: &[u8], known_zones: Option<&BTreeMap<u32, u32>>) -> Vec<ZoneProp> {
    let mut out = Vec::new();
    if d.get(0..4) != Some(b"aera") {
        return out;
    }
    for (tag, body) in chunks(d) {
        if &tag != b"PROp" {
            continue;
        }
        let Some(n) = u32_at(body, 0) else { continue };
        for i in 0..n as usize {
            let r = 4 + i * 104;
            let (Some(uid), Some(ty), Some(path_off), Some(blob)) = (u32_at(body, r), u32_at(body, r + 16), u32_at(body, r + 20), u32_at(body, r + 24)) else { break };
            if blob == 0 || !(ty == 1 || ty == 3) || path_off == 0 {
                continue;
            }
            let b = blob as usize;
            let m = u32_at(body, b).unwrap_or(0) as usize;
            let zones: Vec<(u32, u32)> = (0..m.min(64))
                .filter_map(|k| Some((u32_at(body, b + 4 + 12 * k)?, u32_at(body, b + 8 + 12 * k)?, u32_at(body, b + 12 + 12 * k)?)))
                .filter(|e| e.0 == 0 && known_zones.is_none_or(|known| known.contains_key(&e.2)))
                .map(|e| (e.1, e.2))
                .collect();
            if zones.is_empty() {
                continue;
            }
            let p = path_off as usize;
            let mut q = p;
            while q + 1 < body.len() && (body[q] != 0 || body[q + 1] != 0) {
                q += 2;
            }
            let u: Vec<u16> = body[p..q].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            let f = |o: usize| f32_at(body, r + o).unwrap_or(0.0);
            out.push(ZoneProp { uid, path: String::from_utf16_lossy(&u), pos: [f(48), f(52), f(56)], rot: [f(32), f(36), f(40), f(44)], scale: f(28), zones });
        }
    }
    out
}

fn ancestors(parents: &BTreeMap<u32, u32>, mut z: u32) -> Vec<u32> {
    let mut v = vec![z];
    while let Some(&p) = parents.get(&z) {
        if p == 0 || v.contains(&p) || v.len() > 16 {
            break;
        }
        v.push(p);
        z = p;
    }
    v
}

/// Structure's zone: its `sector_id == 0` entry, else deepest common ancestor of its sectors' zones, else the first.
pub fn structure_zone(parents: &BTreeMap<u32, u32>, ents: &[(u32, u32)]) -> u32 {
    if let Some(e) = ents.iter().find(|e| e.0 == 0) {
        return e.1;
    }
    let chains: Vec<Vec<u32>> = ents.iter().map(|e| ancestors(parents, e.1)).collect();
    chains[0].iter().copied().find(|z| chains.iter().all(|c| c.contains(z))).unwrap_or(ents[0].1)
}

/// Shrink the grid to the bounding box of sub-cells that have a nonzero zone.
fn crop(g: &mut ZoneGrid) {
    let (w, h) = (g.w as usize, g.h as usize);
    let (mut x0, mut z0, mut x1, mut z1) = (w, h, 0usize, 0usize);
    for z in 0..h {
        for x in 0..w {
            if g.cells[z * w + x] != 0 {
                (x0, z0, x1, z1) = (x0.min(x), z0.min(z), x1.max(x + 1), z1.max(z + 1));
            }
        }
    }
    if x0 >= x1 {
        (x0, z0, x1, z1) = (0, 0, 0, 0);
    }
    let mut cells = Vec::with_capacity((x1 - x0) * (z1 - z0));
    for z in z0..z1 {
        cells.extend_from_slice(&g.cells[z * w + x0..z * w + x1]);
    }
    g.cells = cells;
    (g.x0, g.z0, g.w, g.h) = (g.x0 + x0 as i32, g.z0 + z0 as i32, (x1 - x0) as u32, (z1 - z0) as u32);
}

/// Build a cropped [`ZoneGrid`] from `.area` files `(rr, cc, path)`, world `bounds` (`[x0, z0, x1, z1]` in global
/// sub-cell units `+ 1024`), a `WorldZone` parent map (`zone_id -> parent_zone_id`), and an optional extracted `art`
/// directory for interior structure bounding boxes.
pub fn build_zone_grid(files: &[(i32, i32, PathBuf)], bounds: [i32; 4], parents: &BTreeMap<u32, u32>, art: Option<&Path>) -> Result<ZoneGrid, String> {
    let (w, h) = ((bounds[2] - bounds[0] + 1).max(0) as u32, (bounds[3] - bounds[1] + 1).max(0) as u32);
    let mut g = ZoneGrid { x0: bounds[0], z0: bounds[1], w, h, cells: vec![0; (w * h) as usize], ..Default::default() };
    let mut blocks: BTreeMap<([u32; 4], [u8; 64]), u32> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut named = BTreeSet::new();
    let (wx0, wz0, wx1, wz1) = ((bounds[0] - 1024) as f32 * SUB, (bounds[1] - 1024) as f32 * SUB, (bounds[2] - 1023) as f32 * SUB, (bounds[3] - 1023) as f32 * SUB);
    for (rr, cc, path) in files {
        let d = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        for (gx, gz, sub) in area_zones(&d, *rr, *cc) {
            let (lx, lz) = (gx - bounds[0], gz - bounds[1]);
            if lx < 0 || lz < 0 || lx >= w as i32 || lz >= h as i32 {
                continue;
            }
            let v = match sub {
                SubZone::Uniform(z) => {
                    named.insert(z);
                    z
                }
                SubZone::Mixed(blk) => {
                    named.extend(blk.zones);
                    let n = blocks.len() as u32;
                    let i = *blocks.entry((blk.zones, blk.idx)).or_insert(n);
                    if i == n {
                        g.blocks.push(blk);
                    }
                    BLOCK | i
                }
            };
            g.cells[lz as usize * w as usize + lx as usize] = v;
        }
        let filter = (!parents.is_empty()).then_some(parents);
        for prop in area_zone_props(&d, filter) {
            if !seen.insert(prop.uid) || !(wx0..wx1).contains(&prop.pos[0]) || !(wz0..wz1).contains(&prop.pos[2]) {
                continue;
            }
            let Some((min, max)) = art.and_then(|a| model_box(a, &prop.path)) else {
                g.missing_models += 1;
                continue;
            };
            let zone = structure_zone(parents, &prop.zones);
            named.insert(zone);
            let s = if prop.scale > 0.0 { prop.scale } else { 1.0 };
            let r = (0..3).map(|i| min[i].abs().max(max[i].abs()).powi(2)).sum::<f32>().sqrt() * s + 0.5;
            g.volumes.push(ZoneVolume { pos: prop.pos, rot: prop.rot, scale: s, min, max, zone, radius: r });
        }
    }
    crop(&mut g);
    named.remove(&0);
    let mut par = BTreeMap::new();
    for z in named {
        let chain = ancestors(parents, z);
        for w in chain.windows(2) {
            par.insert(w[0], w[1]);
        }
        if let Some(&last) = chain.last() {
            par.entry(last).or_insert(0);
        }
    }
    g.parents = par.into_iter().collect();
    Ok(g)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_area_with_zones(sub_cells: &[(u8, [u32; 4], Option<[u8; 4096]>)]) -> Vec<u8> {
        let mut chnk = Vec::new();
        let mut prev_idx: i32 = -1;
        for (sub_idx, zones, index_map) in sub_cells {
            let skip = (*sub_idx as i32 - prev_idx - 1) as u32;
            prev_idx = *sub_idx as i32;
            let mut flags = 1u32 << F_ZONES;
            if index_map.is_some() {
                flags |= 1u32 << F_INDEX;
            }
            let mut sb = Vec::new();
            sb.extend_from_slice(&flags.to_le_bytes());
            if let Some(ix) = index_map {
                sb.extend_from_slice(ix);
            }
            for z in zones {
                sb.extend_from_slice(&z.to_le_bytes());
            }
            let hdr = (skip << 24) | (sb.len() as u32);
            chnk.extend_from_slice(&hdr.to_le_bytes());
            chnk.extend_from_slice(&sb);
        }
        let mut area = Vec::new();
        area.extend_from_slice(b"aera");
        area.extend_from_slice(&0u32.to_le_bytes());
        area.extend_from_slice(&0x43484e4bu32.to_le_bytes()); // CHNK
        area.extend_from_slice(&(chnk.len() as u32).to_le_bytes());
        area.extend_from_slice(&chnk);
        area
    }

    #[test]
    fn parses_synthetic_area_chnk_zones_uniform_and_mixed() {
        // Sub-cell 0: uniform zone 101 (bit 28 only).
        // Sub-cell 1: mixed zones 201 (west half x < 32) and 202 (east half x >= 32) via bit 16 + bit 28.
        let mut ix = [0u8; 4096];
        for z in 0..64 {
            for x in 32..64 {
                ix[z * 64 + x] = 1 << 3; // slot 1
            }
        }
        let area = synthetic_area_with_zones(&[(0, [101, 0, 0, 0], None), (1, [201, 202, 0, 0], Some(ix))]);
        let parsed = area_zones(&area, 0x40, 0x40);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0], (1024, 1024, SubZone::Uniform(101)));
        assert_eq!(parsed[1].0, 1025);
        assert_eq!(parsed[1].1, 1024);
        match parsed[1].2 {
            SubZone::Mixed(blk) => {
                assert_eq!(blk.slot(0, 0), 201);
                assert_eq!(blk.slot(7, 15), 201);
                assert_eq!(blk.slot(8, 0), 202);
                assert_eq!(blk.slot(15, 15), 202);
            }
            other => panic!("expected mixed block, got {other:?}"),
        }
    }

    #[test]
    fn a_block_reads_its_slots_and_a_volume_its_rotated_box() {
        let mut b = ZoneBlock { zones: [10, 20, 0, 0], idx: [0; 64] };
        let k = 3 * BLOCK_N + 5;
        b.idx[k / 4] |= 1 << ((k % 4) * 2);
        assert_eq!((b.slot(5, 3), b.slot(4, 3)), (20, 10));
        let g = ZoneGrid { x0: 1024, z0: 1024, w: 2, h: 1, cells: vec![7, BLOCK], blocks: vec![b], parents: vec![(7, 0)], ..Default::default() };
        assert_eq!(g.terrain_at(1.0, 1.0), Some(7));
        assert_eq!(g.terrain_at(32.0 + 5.5 * 2.0, 3.5 * 2.0), Some(20));
        assert_eq!(g.terrain_at(32.0 + 4.5 * 2.0, 3.5 * 2.0), Some(10));
        assert_eq!(g.terrain_at(-1.0, 1.0), None);
        // Box 10 x 2 x 2 along local x, turned 90 degrees about y -> lies along world z.
        let h = std::f32::consts::FRAC_1_SQRT_2;
        let v = ZoneVolume { pos: [0.0, 0.0, 0.0], rot: [0.0, h, 0.0, h], scale: 1.0, min: [0.0, -1.0, -1.0], max: [10.0, 1.0, 1.0], zone: 99, radius: 11.0 };
        assert!(v.contains([0.0, 0.0, -5.0]) && !v.contains([5.0, 0.0, 0.0]));
        let g = ZoneGrid { volumes: vec![v], ..g };
        assert_eq!(g.zone_at([0.5, 0.0, -5.0]), Some(99));
        assert_eq!(g.zone_at([0.5, 5.0, 0.5]), Some(7), "above the box: terrain wins");
    }

    #[test]
    fn enclosing_structure_box_does_not_shadow_more_specific_terrain_child_zone() {
        let facility = ZoneVolume { pos: [0.0, 0.0, 0.0], rot: [0.0, 0.0, 0.0, 1.0], scale: 1.0, min: [0.0, -5.0, 0.0], max: [32.0, 5.0, 32.0], zone: 1686, radius: 40.0 };
        let lab = ZoneVolume { pos: [32.0, -20.0, 0.0], rot: [0.0, 0.0, 0.0, 1.0], scale: 1.0, min: [0.0, -5.0, 0.0], max: [32.0, 5.0, 32.0], zone: 1477, radius: 40.0 };
        let g = ZoneGrid {
            x0: 1024,
            z0: 1024,
            w: 2,
            h: 1,
            cells: vec![2962, 1414],
            blocks: Vec::new(),
            volumes: vec![facility, lab],
            parents: vec![(1414, 0), (1477, 1414), (1686, 0), (2962, 1686)],
            missing_models: 0,
        };
        assert_eq!(g.zone_at([10.0, 0.0, 10.0]), Some(2962));
        assert_eq!(g.zone_at([42.0, -20.0, 10.0]), Some(1477));
        assert_eq!(g.zone_at([42.0, 0.0, 10.0]), Some(1414));
    }
}
