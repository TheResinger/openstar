//! The props a dungeon kit's dressing places (its `.N.dgn` files), each as the client stores it. A kit is a `.dgn` a
//! map cell places; the number in that placement's record selects the dressing beside it ([`crate::area::dressings`]);
//! the dressing's records place the kit's interior props in the kit's frame.
//!
//! **Layout** (read from the files: the art tree's eight dressings, 3,414 records): a header of six u64 (the dressing's
//! number, the record count, 0, a type, the end of the strings, 0), 128-byte records from +0x30, then the names
//! (UTF-16, each NUL-terminated) from `0x30 + 128 * count`. In a record: +0x00 the name's index with the flags in its
//! high u32, +0x08 the name's length in units with its NUL, +0x10 the name's offset from the first name, +0x30 the
//! scale, +0x40 the position, +0x50 the rotation (x, y, z, w). Of the flags 0x20 hides the prop and [`COLLISION_OFF`]
//! switches its collision off, independently (FUN_140376790); the rest are the collision filter, which the player's
//! mover does not ask for.

use crate::area::{Xform, f32_at, u64_at, xform_new};

/// A dressing record's flag that switches its prop's collision off (FUN_140376790). 0x20 hides the prop, independently.
pub const COLLISION_OFF: u32 = 0x40;

/// One record of a dressing.
#[derive(Debug, Clone, PartialEq)]
pub struct DressRec {
    /// The record's flags (the high u32 of its first word).
    pub flags: u32,
    /// The prop's model at its archive path.
    pub path: String,
    /// In the kit's frame.
    pub x: Xform,
}

/// The records of a dressing file. `None`: not a dressing file (a header's zero word is not zero, a record or a name
/// lies outside the file, a name without its NUL or not UTF-16).
pub fn read(d: &[u8]) -> Option<Vec<DressRec>> {
    if u64_at(d, 16)? != 0 || u64_at(d, 40)? != 0 || u64_at(d, 24)? == 0 {
        return None;
    }
    let n = usize::try_from(u64_at(d, 8)?).ok()?;
    let first = 0x30usize.checked_add(n.checked_mul(128)?)?;
    (0..n)
        .map(|i| {
            let c = 0x30 + 128 * i;
            let (raw, len, off) = (u64_at(d, c)?, u64_at(d, c + 8)?, u64_at(d, c + 0x10)?);
            let len = usize::try_from(len.checked_sub(1)?).ok()?;
            let s = first.checked_add(usize::try_from(off).ok()?)?;
            let b = d.get(s..s.checked_add(len.checked_mul(2)?)?.checked_add(2)?)?;
            if &b[2 * len..] != [0, 0] {
                return None;
            }
            let units: Vec<u16> = b[..2 * len].chunks_exact(2).map(|u| u16::from_le_bytes([u[0], u[1]])).collect();
            Some(DressRec {
                flags: (raw >> 32) as u32,
                path: String::from_utf16(&units).ok()?,
                x: xform_new(
                    [f32_at(d, c + 0x40)?, f32_at(d, c + 0x44)?, f32_at(d, c + 0x48)?],
                    [f32_at(d, c + 0x50)?, f32_at(d, c + 0x54)?, f32_at(d, c + 0x58)?, f32_at(d, c + 0x5c)?],
                    f32_at(d, c + 0x30)?,
                ),
            })
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn put(d: &mut Vec<u8>, o: usize, b: &[u8]) {
        d[o..o + b.len()].copy_from_slice(b);
    }

    /// A dressing file of `recs`: (flags, name, position). Its bytes' length.
    pub(crate) fn file(recs: &[(u32, &str, [f32; 3])]) -> Vec<u8> {
        let first = 0x30 + 128 * recs.len();
        let mut d = vec![0u8; first];
        for (i, (_, name, pos)) in recs.iter().enumerate() {
            let c = 0x30 + 128 * i;
            let units: Vec<u16> = name.encode_utf16().chain([0]).collect();
            let at = d.len() - first;
            put(&mut d, c + 8, &((units.len() as u64).to_le_bytes()));
            put(&mut d, c + 0x10, &(at as u64).to_le_bytes());
            put(&mut d, c + 0x30, &2.0f32.to_le_bytes());
            for (k, v) in pos.iter().enumerate() {
                put(&mut d, c + 0x40 + 4 * k, &v.to_le_bytes());
            }
            put(&mut d, c + 0x50, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x80, 0x3f]);
            d.extend(units.into_iter().flat_map(|u| u.to_le_bytes()));
            put(&mut d, c, &(((recs[i].0 as u64) << 32) | i as u64).to_le_bytes());
        }
        let end = d.len() as u64;
        put(&mut d, 8, &(recs.len() as u64).to_le_bytes());
        put(&mut d, 24, &3u64.to_le_bytes());
        put(&mut d, 32, &end.to_le_bytes());
        d
    }

    #[test]
    fn a_dressings_records_are_its_props() {
        let d = file(&[(0, "Art\\A.m3", [1.0, 2.0, 3.0]), (0x60, "Art\\b\\B.m3", [-4.0, 0.0, 0.5])]);
        let r = read(&d).unwrap();
        assert_eq!(r.len(), 2);
        assert_eq!((r[0].flags, r[0].path.as_str(), r[0].x.pos, r[0].x.scale, r[0].x.rot), (0, "Art\\A.m3", [1.0, 2.0, 3.0], 2.0, [0.0, 0.0, 0.0, 1.0]));
        assert_eq!((r[1].flags, r[1].path.as_str(), r[1].x.pos), (0x60, "Art\\b\\B.m3", [-4.0, 0.0, 0.5]));
        assert!(read(&file(&[])).unwrap().is_empty(), "a dressing without records");
        // not a dressing, or one the layout does not hold for
        assert!(read(&[]).is_none());
        assert!(read(&d[..0x30]).is_none());
        for (o, v) in [(8usize, 3u64), (16, 1), (24, 0), (40, 1)] {
            let mut b = d.clone();
            put(&mut b, o, &v.to_le_bytes());
            assert!(read(&b).is_none(), "word {o} = {v}");
        }
        let mut b = d.clone();
        b[0x30 + 8] = 3; // a length past the name's end
        assert!(read(&b).is_none());
        let mut b = d.clone();
        b.truncate(d.len() - 2); // the last name's NUL cut off
        assert!(read(&b).is_none());
        let mut b = d.clone();
        *b.last_mut().unwrap() = 1; // no NUL
        assert!(read(&b).is_none());
        let mut b = d.clone();
        b[0x30 + 0x14] = 0xff; // a name's offset past the file
        assert!(read(&b).is_none());
        let mut b = d.clone();
        put(&mut b, 0x30 + 0x12, &0xdc00u16.to_le_bytes()); // a lone low surrogate
        assert!(read(&b).is_none());
    }
}
