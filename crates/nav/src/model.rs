//! The structure models' collision triangles (`.i3` structures and the `.dgn` buildings that name them).
//!
//! **What is decoded** (from the files, all 519 sector files of the phase-1 maps' 223 placed structures consistent):
//! a structure `<stem>.i3` (magic `FEDI`; its first box at +0x140 bounds it) has its geometry in sector
//! files `<stem>.<sector>.i3` beside it (magic `FEDS`), in the structure's own frame (every sector's vertex bounds lie in
//! the `FEDI` box: 519 of 519). A `FEDS` header holds (count u64, offset u64) pairs, offsets from +0x1B0 (the sector
//! name, UTF-16, is first): +0x38 positions (f32 x 3), +0x48 the same count of 20-byte vertex attributes (not read),
//! +0x58 indices (u32, three per triangle), +0x68 one u16 per triangle. The u16's low three bits are non-zero on
//! 8,704,282 of 9,018,378 triangles; the rest (0x008, 0x208, 0x408: decals, glass, trims) are left out: **BEST GUESS**
//! (which bit means what is not traced in the client) a triangle collides when `flags & 7 != 0`. A `.dgn` names its
//! `.i3` (its first UTF-16 string ending in `.i3`); its own sector files (`.N.dgn`) list interior props, not read.
//!
//! `.m3` props (rocks, trees, fences, tents, crates, kit walls and walkways) are read by `crate::m3`.

use std::path::{Path, PathBuf};

use crate::area::{f32_at, u32_at, u64_at};

/// Triangle flag bits that collide (BEST GUESS).
pub const COLLIDE_MASK: u16 = 0x7;
/// `FEDS` offsets are from here.
const FEDS_BASE: usize = 0x1B0;

/// A structure's collision triangles in its own frame: 9 floats per triangle (a, b, c).
#[derive(Debug, Clone, Default)]
pub struct Model {
    pub tris: Vec<[f32; 9]>,
    pub sectors: usize,
    /// Triangles left out by the flag mask.
    pub dropped: usize,
}

/// Read a file at an archive path under `art`, case-insensitively (every component: the placements name 163 of the
/// phase-1 maps' `.m3` paths in another case than the archive's folders).
pub fn read_art(art: &Path, path: &str) -> Option<Vec<u8>> {
    let f = art.join(path.replace('\\', "/"));
    if let Ok(b) = std::fs::read(&f) {
        return Some(b);
    }
    let mut at = art.to_path_buf();
    for part in path.split(['\\', '/']).filter(|p| !p.is_empty()) {
        let exact = at.join(part);
        if exact.exists() {
            at = exact;
            continue;
        }
        let want = part.to_ascii_lowercase();
        let e = std::fs::read_dir(&at).ok()?.flatten().find(|e| e.file_name().to_str().is_some_and(|n| n.to_ascii_lowercase() == want))?;
        at = e.path();
    }
    std::fs::read(at).ok()
}

/// The `.i3` a `.dgn` names (its first UTF-16 string ending in `.i3`), or the path itself for an `.i3`.
pub fn structure_i3(art: &Path, path: &str) -> Option<String> {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".i3") {
        return Some(path.to_string());
    }
    if !lower.ends_with(".dgn") {
        return None;
    }
    let d = read_art(art, path)?;
    let u: Vec<u16> = d.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    let s = String::from_utf16_lossy(&u);
    let end = s.to_ascii_lowercase().find(".i3")? + 3;
    let start = s[..end].rfind(|c: char| !(c.is_ascii_alphanumeric() || "\\/_.- ".contains(c))).map_or(0, |i| i + 1);
    Some(s[start..end].to_string())
}

/// The sector files of a structure `.i3` (`<stem>.<sector>.i3` in its directory), sorted by name.
pub fn sector_files(art: &Path, i3: &str) -> Vec<PathBuf> {
    let f = art.join(i3.replace('\\', "/"));
    let (Some(dir), Some(name)) = (f.parent(), f.file_name().and_then(|n| n.to_str())) else { return vec![] };
    let stem = name.to_ascii_lowercase().trim_end_matches(".i3").to_string() + ".";
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_str().is_some_and(|n| {
            let l = n.to_ascii_lowercase();
            l.starts_with(&stem) && l.ends_with(".i3") && l.len() > stem.len() + 3
        }))
        .map(|e| e.path())
        .collect();
    v.sort();
    v
}

/// One sector file's colliding triangles (appended to `out`); `None` when it is not a well-formed `FEDS`.
pub fn read_sector(d: &[u8], out: &mut Model) -> Option<()> {
    if d.get(0..4)? != b"FEDS" {
        return None;
    }
    let q = |o: usize| u64_at(d, o).map(|v| v as usize);
    let (pn, po, an, inn, io, tn, to) = (q(0x38)?, q(0x40)?, q(0x48)?, q(0x58)?, q(0x60)?, q(0x68)?, q(0x70)?);
    if pn != an || inn % 3 != 0 || tn * 3 != inn || FEDS_BASE + po + 12 * pn > d.len() || FEDS_BASE + io + 4 * inn > d.len() || FEDS_BASE + to + 2 * tn > d.len() {
        return None;
    }
    let pos = |i: usize| -> Option<[f32; 3]> {
        if i >= pn {
            return None;
        }
        let o = FEDS_BASE + po + 12 * i;
        Some([f32_at(d, o)?, f32_at(d, o + 4)?, f32_at(d, o + 8)?])
    };
    for t in 0..tn {
        let o = FEDS_BASE + to + 2 * t;
        let flags = u16::from_le_bytes([d[o], d[o + 1]]);
        if flags & COLLIDE_MASK == 0 {
            out.dropped += 1;
            continue;
        }
        let i = |k: usize| u32_at(d, FEDS_BASE + io + 4 * (3 * t + k)).map(|v| v as usize);
        let (Some(a), Some(b), Some(c)) = (pos(i(0)?), pos(i(1)?), pos(i(2)?)) else { return None };
        if a.iter().chain(&b).chain(&c).all(|v| v.is_finite()) {
            out.tris.push([a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]]);
        }
    }
    out.sectors += 1;
    Some(())
}

/// A placed model's colliding triangles in its own frame: a structure (`.i3`, `.dgn`: its sector files) or an `.m3`
/// prop (`crate::m3`). `None`: the model is not in `art` (or not well formed).
pub fn load(art: &Path, path: &str) -> Option<Model> {
    if path.to_ascii_lowercase().ends_with(".m3") {
        let d = read_art(art, path)?;
        let mut m = Model::default();
        crate::m3::read(&d, &mut m)?;
        return Some(m);
    }
    let i3 = structure_i3(art, path)?;
    let mut m = Model::default();
    for f in sector_files(art, &i3) {
        if let Ok(d) = std::fs::read(&f) {
            let _ = read_sector(&d, &mut m);
        }
    }
    (m.sectors > 0).then_some(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feds(pos: &[[f32; 3]], idx: &[u32], flags: &[u16]) -> Vec<u8> {
        let mut d = vec![0u8; FEDS_BASE];
        d[0..4].copy_from_slice(b"FEDS");
        let mut body = vec![0u8; 0x30];
        let po = body.len();
        pos.iter().flatten().for_each(|v| body.extend_from_slice(&v.to_le_bytes()));
        let ao = body.len();
        body.extend(std::iter::repeat_n(0u8, 20 * pos.len()));
        let io = body.len();
        idx.iter().for_each(|v| body.extend_from_slice(&v.to_le_bytes()));
        let to = body.len();
        flags.iter().for_each(|v| body.extend_from_slice(&v.to_le_bytes()));
        let w = |d: &mut Vec<u8>, o: usize, v: usize| d[o..o + 8].copy_from_slice(&(v as u64).to_le_bytes());
        w(&mut d, 0x38, pos.len());
        w(&mut d, 0x40, po);
        w(&mut d, 0x48, pos.len());
        w(&mut d, 0x50, ao);
        w(&mut d, 0x58, idx.len());
        w(&mut d, 0x60, io);
        w(&mut d, 0x68, flags.len());
        w(&mut d, 0x70, to);
        d.extend(body);
        d
    }

    #[test]
    fn a_sector_gives_its_colliding_triangles() {
        let p = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 1.0]];
        let d = feds(&p, &[0, 1, 2, 1, 3, 2], &[0x117, 0x408]);
        let mut m = Model::default();
        read_sector(&d, &mut m).unwrap();
        assert_eq!((m.tris.len(), m.dropped), (1, 1));
        assert_eq!(m.tris[0][3], 1.0);
        let mut bad = d.clone();
        bad[0x58] = 7; // indices not a multiple of three
        assert!(read_sector(&bad, &mut Model::default()).is_none());
    }
}
