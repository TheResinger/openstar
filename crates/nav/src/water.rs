//! Per-world water surface heights parsed from client `.area` `CHNK` `WAtG` sub-cells, plus runtime surface lookup
//! (`WildStar64.exe` `FUN_1402e4ec0`, `FUN_1402e5720`, `FUN_140387910`).

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::area::{BLOCK_SIZES, chunks, f32_at, u32_at};

/// `.area` sub-cell edge in metres (matches [`crate::area::SUB`]).
pub const SUB: f32 = 32.0;

/// Global ocean floor fallback in `WildStar64.exe` `FUN_140387910` (`0xc47a0000` = `-1000.0`).
pub const OCEAN_Y: f32 = -1000.0;

/// How far above a water body's surface a unit's feet may stand and still count as in that body (a shelf in the
/// shallows; the client puts a wading unit's feet on the bed, a swimmer's below the surface).
pub const FEET_ABOVE_SURFACE_TOLERANCE: f32 = 0.5;

/// Two surfaces of one sub-cell closer than this (1 cm) are merged as the same body.
const SAME_SURFACE_EPS: f32 = 0.01;

/// Samples per edge of a sloped surface's lattice over its sub-cell ([`SLOPE_STEP`] apart, both edges included).
pub const SLOPE_N: usize = 9;

/// Lattice spacing of a sloped surface, metres.
pub const SLOPE_STEP: f32 = SUB / (SLOPE_N - 1) as f32;

/// Water bodies sloping more than this (highest minus lowest vertex) are sampled onto a height lattice.
pub const SLOPE_MIN_DROP: f32 = 0.25;

type Lattice = Box<[f32; SLOPE_N * SLOPE_N]>;

/// One water surface height in a sub-cell (global sub-cell index = `floor(world / 32) + 1024`); a sub-cell with
/// water bodies at several heights has one entry per distinct height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterCell {
    pub gx: i32,
    pub gz: i32,
    pub y: f32,
}

/// The heights of one sloped water body over its sub-cell: `h[j * SLOPE_N + i]` at world
/// `((gx - 1024) * 32 + i * SLOPE_STEP, (gz - 1024) * 32 + j * SLOPE_STEP)`, `NaN` where the body does not reach.
/// `key` is the body's highest vertex, matching its [`WaterCell`] record.
#[derive(Clone, Debug, PartialEq)]
pub struct SlopedSurface {
    pub gx: i32,
    pub gz: i32,
    pub key: f32,
    pub h: Lattice,
}

impl SlopedSurface {
    /// Bilinear height at world `(x, z)` from the lattice corners the body covers; `None` where it covers none.
    pub fn height_at(&self, world_x: f32, world_z: f32) -> Option<f32> {
        let fx = ((world_x - (self.gx - 1024) as f32 * SUB) / SLOPE_STEP).clamp(0.0, (SLOPE_N - 1) as f32);
        let fz = ((world_z - (self.gz - 1024) as f32 * SUB) / SLOPE_STEP).clamp(0.0, (SLOPE_N - 1) as f32);
        let (i, j) = ((fx as usize).min(SLOPE_N - 2), (fz as usize).min(SLOPE_N - 2));
        let (tx, tz) = (fx - i as f32, fz - j as f32);
        let (mut sum, mut wsum) = (0.0f32, 0.0f32);
        for (di, dj, w) in [(0, 0, (1.0 - tx) * (1.0 - tz)), (1, 0, tx * (1.0 - tz)), (0, 1, (1.0 - tx) * tz), (1, 1, tx * tz)] {
            let v = self.h[(j + dj) * SLOPE_N + i + di];
            if v.is_finite() {
                sum += v * w;
                wsum += w;
            }
        }
        (wsum > 1e-4).then(|| sum / wsum)
    }
}

/// Sparse sorted water heights extracted from `.area` files.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WaterGrid {
    pub cells: Vec<WaterCell>,
    /// Sorted by `(gz, gx, key)`.
    pub slopes: Vec<SlopedSurface>,
}

impl WaterGrid {
    /// Parse and merge water cells and sloped surfaces across a set of `.area` files `(rr, cc, path)`.
    pub fn from_area_files(files: &[(i32, i32, PathBuf)]) -> Result<Self, String> {
        let mut map_cells: BTreeMap<(i32, i32), Vec<f32>> = BTreeMap::new();
        let mut slopes = Vec::new();
        for (rr, cc, path) in files {
            let d = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
            let (cells, sl) = area_water_slopes(&d, *rr, *cc);
            for c in cells {
                map_cells.entry((c.gz, c.gx)).or_default().push(c.y);
            }
            slopes.extend(sl);
        }
        let mut cells: Vec<WaterCell> = Vec::with_capacity(map_cells.len());
        for ((gz, gx), mut ys) in map_cells {
            ys.sort_by(f32::total_cmp);
            ys.dedup_by(|y, last| *y - *last < SAME_SURFACE_EPS);
            cells.extend(ys.into_iter().map(|y| WaterCell { gx, gz, y }));
        }
        slopes.sort_by(|a: &SlopedSurface, b: &SlopedSurface| (a.gz, a.gx).cmp(&(b.gz, b.gx)).then_with(|| a.key.total_cmp(&b.key)));
        slopes.dedup_by(|s, last| last.gx == s.gx && last.gz == s.gz && (s.key - last.key).abs() < SAME_SURFACE_EPS);
        Ok(Self { cells, slopes })
    }

    /// Build a runtime [`WaterSurface`] query structure from this grid.
    pub fn to_surface(&self) -> WaterSurface {
        WaterSurface::from_cells(self.cells.iter().map(|c| (c.gx, c.gz, c.y))).with_slopes(self.slopes.clone())
    }
}

/// Sparse sorted lookup of water surface `y` heights per world `(gx, gz)` sub-cell (`floor(pos / 32) + 1024`).
/// A sub-cell may hold several water bodies at different heights (e.g. stepped pools): every distinct surface is kept.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WaterSurface {
    /// Sorted by `(gz, gx, water_y)`: `(gx, gz, water_y)`.
    cells: Vec<(i32, i32, f32)>,
    /// Sloped bodies, sorted by `(gz, gx, key)`: a cell record whose surface is one of these reads its local height.
    slopes: Vec<SlopedSurface>,
}

impl WaterSurface {
    /// Construct from arbitrary `(gx, gz, y)` tuples, sorting and keeping every distinct finite surface per sub-cell.
    pub fn from_cells(cells: impl IntoIterator<Item = (i32, i32, f32)>) -> Self {
        let mut v: Vec<(i32, i32, f32)> = cells.into_iter().filter(|c| c.2.is_finite()).collect();
        v.sort_by(|a, b| (a.1, a.0).cmp(&(b.1, b.0)).then_with(|| a.2.total_cmp(&b.2)));
        v.dedup_by(|c, last| last.0 == c.0 && last.1 == c.1 && c.2 - last.2 < SAME_SURFACE_EPS);
        Self { cells: v, slopes: Vec::new() }
    }

    /// Attach the sub-cells' sloped bodies ([`SlopedSurface`]); one whose `key` matches no cell record is dropped.
    pub fn with_slopes(mut self, slopes: impl IntoIterator<Item = SlopedSurface>) -> Self {
        let mut v: Vec<SlopedSurface> = slopes
            .into_iter()
            .filter(|s| s.key.is_finite() && self.cells.iter().any(|c| c.0 == s.gx && c.1 == s.gz && (c.2 - s.key).abs() < SAME_SURFACE_EPS))
            .collect();
        v.sort_by(|a, b| (a.gz, a.gx).cmp(&(b.gz, b.gx)).then_with(|| a.key.total_cmp(&b.key)));
        v.dedup_by(|s, last| last.gx == s.gx && last.gz == s.gz && (s.key - last.key).abs() < SAME_SURFACE_EPS);
        self.slopes = v;
        self
    }

    #[inline]
    pub fn slopes(&self) -> &[SlopedSurface] {
        &self.slopes
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    #[inline]
    pub fn cells(&self) -> &[(i32, i32, f32)] {
        &self.cells
    }

    /// World-space water surface `y` of the body a unit at world `(x, y, z)` (`y`: feet) is in: of the sub-cell's
    /// surfaces, the lowest one not more than [`FEET_ABOVE_SURFACE_TOLERANCE`] below the feet; the highest when the
    /// feet are above them all. Falls back to [`OCEAN_Y`] when below `-1000.0` outside any `WAtG` sub-cell
    /// (`FUN_140387910`).
    pub fn surface_y(&self, world_x: f32, world_z: f32, world_y: f32) -> Option<f32> {
        if !world_x.is_finite() || !world_z.is_finite() || !world_y.is_finite() {
            return None;
        }
        let gx = (world_x / SUB).floor() as i32 + 1024;
        let gz = (world_z / SUB).floor() as i32 + 1024;
        let lo = self.cells.partition_point(|c| (c.1, c.0) < (gz, gx));
        let hi = lo + self.cells[lo..].partition_point(|c| (c.1, c.0) == (gz, gx));
        let here = &self.cells[lo..hi];
        if here.is_empty() {
            return (world_y < OCEAN_Y).then_some(OCEAN_Y);
        }
        let slo = self.slopes.partition_point(|s| (s.gz, s.gx) < (gz, gx));
        let sloped = &self.slopes[slo..slo + self.slopes[slo..].partition_point(|s| (s.gz, s.gx) == (gz, gx))];
        let mut local = [0f32; 8];
        let mut n = 0;
        let mut extra = Vec::new();
        for c in here {
            let y = sloped
                .iter()
                .find(|s| (s.key - c.2).abs() < SAME_SURFACE_EPS)
                .and_then(|s| s.height_at(world_x, world_z))
                .unwrap_or(c.2);
            if n < local.len() {
                local[n] = y;
                n += 1;
            } else {
                extra.push(y);
            }
        }
        let mut spill: Vec<f32>;
        let ys: &mut [f32] = if extra.is_empty() {
            &mut local[..n]
        } else {
            spill = local[..n].to_vec();
            spill.extend(extra);
            &mut spill
        };
        ys.sort_by(f32::total_cmp);
        let floor = world_y - FEET_ABOVE_SURFACE_TOLERANCE;
        Some(ys.iter().copied().find(|&y| y >= floor).unwrap_or(ys[ys.len() - 1]))
    }
}

/// Extract `(gx, gz, water_y)` entries from one `.area` file (`rr`, `cc` from filename): one per distinct `WAtG`
/// mesh height in each sub-cell.
pub fn area_water(d: &[u8], rr: i32, cc: i32) -> Vec<WaterCell> {
    area_water_slopes(d, rr, cc).0
}

/// [`area_water`] and the sub-cells' sloped bodies ([`SlopedSurface`]).
pub fn area_water_slopes(d: &[u8], rr: i32, cc: i32) -> (Vec<WaterCell>, Vec<SlopedSurface>) {
    let mut out = Vec::new();
    let mut slopes = Vec::new();
    if d.get(0..4) != Some(b"aera") {
        return (out, slopes);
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
            for (y, lattice) in sub_water(sb, gx, gz) {
                out.push(WaterCell { gx, gz, y });
                if let Some(h) = lattice {
                    slopes.push(SlopedSurface { gx, gz, key: y, h });
                }
            }
        }
    }
    (out, slopes)
}

/// Each `WAtG` mesh's highest vertex Y in one `CHNK` sub-cell body (`FUN_1402e4ec0` / `FUN_1402e5720`), ascending,
/// heights within 1 cm merged: a sub-cell can hold several water bodies at different heights. A sloped mesh carries
/// its surface sampled on the sub-cell's lattice.
fn sub_water(sb: &[u8], gx: i32, gz: i32) -> Vec<(f32, Option<Lattice>)> {
    let mut ys = Vec::new();
    let Some(flags) = u32_at(sb, 0) else { return ys };
    let mut off = 4usize;
    for (k, &sz) in BLOCK_SIZES.iter().enumerate() {
        if (flags >> k) & 1 != 0 {
            match off.checked_add(sz) {
                Some(o) => off = o,
                None => return ys,
            }
        }
    }
    if off > sb.len() {
        return ys;
    }
    let mut so = off;
    while let (Some(tag), Some(ssz)) = (u32_at(sb, so), u32_at(sb, so + 4)) {
        let end = so + 8 + ssz as usize;
        if end > sb.len() {
            break;
        }
        if &tag.to_be_bytes() == b"WAtG" {
            scan_watg(&sb[so + 8..end], gx, gz, &mut ys);
        }
        so = end;
    }
    ys.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f32, Option<Lattice>)> = Vec::with_capacity(ys.len());
    for (y, l) in ys {
        match out.last_mut() {
            Some(last) if y - last.0 < SAME_SURFACE_EPS => {
                if last.1.is_none() {
                    last.1 = l;
                }
            }
            _ => out.push((y, l)),
        }
    }
    out
}

/// A sloped mesh's surface on the sub-cell's lattice: each point's height on the triangle (projected on `xz`) that
/// holds it, `NaN` where none does; `None` when no lattice point lies on the mesh.
fn sample_lattice(verts: &[[f32; 3]], tris: &[[usize; 3]], gx: i32, gz: i32) -> Option<Lattice> {
    let (ox, oz) = ((gx - 1024) as f32 * SUB, (gz - 1024) as f32 * SUB);
    let mut h: Lattice = Box::new([f32::NAN; SLOPE_N * SLOPE_N]);
    let mut any = false;
    for j in 0..SLOPE_N {
        for i in 0..SLOPE_N {
            let (px, pz) = (ox + i as f32 * SLOPE_STEP, oz + j as f32 * SLOPE_STEP);
            for t in tris {
                let [a, b, c] = [verts[t[0]], verts[t[1]], verts[t[2]]];
                let d = (b[2] - c[2]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[2] - c[2]);
                if d.abs() < 1e-6 {
                    continue;
                }
                let l1 = ((b[2] - c[2]) * (px - c[0]) + (c[0] - b[0]) * (pz - c[2])) / d;
                let l2 = ((c[2] - a[2]) * (px - c[0]) + (a[0] - c[0]) * (pz - c[2])) / d;
                let l3 = 1.0 - l1 - l2;
                const EPS: f32 = -1e-3;
                if l1 >= EPS && l2 >= EPS && l3 >= EPS {
                    h[j * SLOPE_N + i] = l1 * a[1] + l2 * b[1] + l3 * c[1];
                    any = true;
                    break;
                }
            }
        }
    }
    any.then_some(h)
}

/// Push each mesh's highest vertex Y, with its lattice when it slopes more than [`SLOPE_MIN_DROP`].
fn scan_watg(body: &[u8], gx: i32, gz: i32, ys: &mut Vec<(f32, Option<Lattice>)>) {
    let Some(count) = u32_at(body, 0) else { return };
    let mut po = 4usize;
    for _ in 0..count {
        if po + 0x50 > body.len() {
            break;
        }
        let n_idx = u32_at(body, po + 0x40).unwrap_or(0) as usize;
        let n_vrt = u32_at(body, po + 0x44).unwrap_or(0) as usize;
        let Some(idx_bytes) = n_idx.checked_mul(4) else { break };
        let Some(vrt_bytes) = n_vrt.checked_mul(0x48) else { break };
        let Some(vo) = po.checked_add(0x50).and_then(|v| v.checked_add(idx_bytes)) else { break };
        let Some(next) = vo.checked_add(vrt_bytes) else { break };
        if next > body.len() {
            break;
        }
        let mut best: Option<f32> = None;
        let mut low = f32::INFINITY;
        let mut verts = Vec::with_capacity(n_vrt);
        for vi in 0..n_vrt {
            let at = vo + vi * 0x48;
            let v = [f32_at(body, at).unwrap_or(f32::NAN), f32_at(body, at + 4).unwrap_or(f32::NAN), f32_at(body, at + 8).unwrap_or(f32::NAN)];
            verts.push(v);
            let y = v[1];
            if y.is_finite() {
                low = low.min(y);
                if best.is_none_or(|b| y > b) {
                    best = Some(y);
                }
            }
        }
        if let Some(top) = best {
            let lattice = (top - low > SLOPE_MIN_DROP)
                .then(|| {
                    let tris: Vec<[usize; 3]> = (0..n_idx / 3)
                        .filter_map(|t| {
                            let ix = |k: usize| u32_at(body, po + 0x50 + (t * 3 + k) * 4).map(|v| v as usize).filter(|&v| v < n_vrt);
                            let t = [ix(0)?, ix(1)?, ix(2)?];
                            t.iter().all(|&v| verts[v].iter().all(|c| c.is_finite())).then_some(t)
                        })
                        .collect();
                    sample_lattice(&verts, &tris, gx, gz)
                })
                .flatten();
            ys.push((top, lattice));
        }
        po = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_area_with_watg_mesh(sub_idx: u8, verts: &[[f32; 3]], indices: &[u32]) -> Vec<u8> {
        let mut watg = Vec::new();
        watg.extend_from_slice(&1u32.to_le_bytes()); // count
        watg.extend_from_slice(&[0u8; 0x40]); // header up to 0x40
        watg.extend_from_slice(&(indices.len() as u32).to_le_bytes()); // n_idx
        watg.extend_from_slice(&(verts.len() as u32).to_le_bytes()); // n_vrt
        watg.extend_from_slice(&[0u8; 8]); // remaining 0x50 header
        for &idx in indices {
            watg.extend_from_slice(&idx.to_le_bytes());
        }
        for v in verts {
            let mut vert = [0u8; 0x48];
            vert[0..4].copy_from_slice(&v[0].to_le_bytes());
            vert[4..8].copy_from_slice(&v[1].to_le_bytes());
            vert[8..12].copy_from_slice(&v[2].to_le_bytes());
            watg.extend_from_slice(&vert);
        }

        let mut sb = Vec::new();
        sb.extend_from_slice(&0u32.to_le_bytes()); // flags = 0 (no terrain blocks)
        sb.extend_from_slice(&0x57417447u32.to_le_bytes()); // WAtG
        sb.extend_from_slice(&(watg.len() as u32).to_le_bytes());
        sb.extend_from_slice(&watg);

        let hdr = ((sub_idx as u32) << 24) | (sb.len() as u32);
        let mut chnk = Vec::new();
        chnk.extend_from_slice(&hdr.to_le_bytes());
        chnk.extend_from_slice(&sb);

        let mut area = Vec::new();
        area.extend_from_slice(b"aera");
        area.extend_from_slice(&0u32.to_le_bytes());
        area.extend_from_slice(&0x43484e4bu32.to_le_bytes()); // CHNK
        area.extend_from_slice(&(chnk.len() as u32).to_le_bytes());
        area.extend_from_slice(&chnk);
        area
    }

    #[test]
    fn parses_synthetic_flat_watg() {
        let area = synthetic_area_with_watg_mesh(177, &[[0.0, -821.49, 0.0]], &[0, 0, 0]);
        let cells = area_water(&area, 0x39, 0x3b);
        assert_eq!(cells, vec![WaterCell { gx: 0x3b * 16 + (177 % 16), gz: 0x39 * 16 + (177 / 16), y: -821.49 }]);
    }

    #[test]
    fn parses_synthetic_sloped_watg_and_queries_surface() {
        // Sub-cell (1024, 1024) covers world [0, 32] x [0, 32] (rr = 0x40, cc = 0x40, sub_idx = 0).
        // Sloping plane: y = 10.0 at x = 0 dropping linearly to y = 6.0 at x = 32.
        let verts = [[0.0, 10.0, 0.0], [32.0, 6.0, 0.0], [32.0, 6.0, 32.0], [0.0, 10.0, 32.0]];
        let indices = [0, 1, 2, 0, 2, 3];
        let area = synthetic_area_with_watg_mesh(0, &verts, &indices);
        let (cells, slopes) = area_water_slopes(&area, 0x40, 0x40);
        assert_eq!(cells, vec![WaterCell { gx: 1024, gz: 1024, y: 10.0 }]);
        assert_eq!(slopes.len(), 1);
        let grid = WaterGrid { cells, slopes };
        let surf = grid.to_surface();
        let mid = surf.surface_y(16.0, 16.0, 7.0).unwrap();
        assert!((mid - 8.0).abs() < 0.01, "mid slope {mid}");
        let east = surf.surface_y(30.0, 16.0, 5.0).unwrap();
        assert!((east - 6.25).abs() < 0.01, "east slope {east}");
    }

    #[test]
    fn water_surface_lookup_and_ocean_fallback() {
        let ws = WaterSurface::from_cells([(945, 923, -821.49), (945, 923, -821.495), (946, 923, -821.49)]);
        assert_eq!(ws.len(), 2, "surfaces within 1 cm are one");
        assert_eq!(ws.surface_y(-2496.4, -3213.0, -828.0), Some(-821.495));
        assert_eq!(ws.surface_y(0.0, 0.0, -500.0), None);
        assert_eq!(ws.surface_y(0.0, 0.0, -1005.0), Some(OCEAN_Y));
    }

    #[test]
    fn stepped_pools_in_one_sub_cell_measure_each_body_against_its_own_surface() {
        let ws = WaterSurface::from_cells([(931, 899, -816.71), (931, 899, -822.10), (931, 899, -816.71)]);
        assert_eq!(ws.len(), 2);
        let (x, z) = (-2970.0, -3975.0);
        assert_eq!(ws.surface_y(x, z, -823.6), Some(-822.10));
        assert_eq!(ws.surface_y(x, z, -827.0), Some(-822.10));
        assert_eq!(ws.surface_y(x, z, -821.7), Some(-822.10));
        assert_eq!(ws.surface_y(x, z, -818.2), Some(-816.71));
        assert_eq!(ws.surface_y(x, z, -810.0), Some(-816.71));
        assert_eq!(ws.surface_y(x + 32.0, z, -823.6), None);
    }

    #[test]
    fn a_sloped_stream_is_measured_at_the_units_position() {
        let mut h = Box::new([0f32; SLOPE_N * SLOPE_N]);
        for j in 0..SLOPE_N {
            for i in 0..SLOPE_N {
                h[j * SLOPE_N + i] = -812.62 - 4.4 * i as f32 / (SLOPE_N - 1) as f32;
            }
        }
        h[SLOPE_N * SLOPE_N - 1] = f32::NAN;
        let stream = SlopedSurface { gx: 924, gz: 917, key: -812.62, h };
        let ws = WaterSurface::from_cells([(924, 917, -812.62), (924, 917, -830.0)]).with_slopes([stream]);
        assert_eq!(ws.slopes().len(), 1);
        let (x0, z0) = (-3200.0, -3424.0);
        let east = ws.surface_y(x0 + 31.5, z0 + 6.5, -818.1).unwrap();
        assert!((east - -816.95).abs() < 0.05, "east edge {east}");
        let west = ws.surface_y(x0 + 0.5, z0 + 6.5, -815.0).unwrap();
        assert!((west - -812.69).abs() < 0.05, "west edge {west}");
        let ne = ws.surface_y(x0 + 31.9, z0 + 31.9, -818.1).unwrap();
        assert!((-817.03..=-816.46).contains(&ne), "north-east {ne}: between its covered neighbours");
        assert_eq!(ws.surface_y(x0 + 16.0, z0 + 16.0, -835.0), Some(-830.0));
        let stray = SlopedSurface { gx: 924, gz: 917, key: -700.0, h: Box::new([0.0; SLOPE_N * SLOPE_N]) };
        assert!(WaterSurface::from_cells([(924, 917, -812.62)]).with_slopes([stray]).slopes().is_empty());
    }
}
