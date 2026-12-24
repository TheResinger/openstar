//! Loader for WildStar's **`.dgn`** files: a building as the maps place it. A `.dgn` names the `.i3` structure it uses and
//! its **dressings**, sets of props that furnish it, of which a placement shows one. Each dressing is a file beside the
//! `.dgn`, `<stem>.<id>.dgn`, of another layout and without a signature.
//!
//! The layouts, from the client's loaders (`FUN_1402d5650`, `FUN_1402d5560`), and what the fields mean, are in
//! `spec/rules/structure-dgn.md`. Which dressing a placement shows is [`Prop::dressing`](crate::area::Prop::dressing)
//! with [`Dgn::dressing`]; where its props then stand is [`DressedProp::placed`].

use std::convert::TryInto;

use crate::area::{self, Detail, Prop};

const MAGIC: u32 = 0x444E_474E; // "NGND"
const VERSION: u32 = 6;
/// Size of a `.dgn`'s header, from which its arrays' offsets count.
const HEADER_SIZE: usize = 0x50;
/// Size of a dressing file's header, from which its two lists' offsets count.
const DRESSING_HEADER_SIZE: usize = 0x30;
const DRESSING_REF_SIZE: usize = 0x28;
const PROP_SIZE: usize = 0x80;
const SECTOR_SKY_SIZE: usize = 0x14;

/// Errors produced while parsing a `.dgn` or a dressing.
#[derive(Debug, thiserror::Error)]
pub enum DgnError {
    #[error("not a .dgn file (missing NGND signature)")]
    BadSignature,
    #[error("unsupported .dgn version {0}")]
    BadVersion(u32),
    #[error("{0}")]
    Malformed(String),
}

type Result<T> = std::result::Result<T, DgnError>;

/// A building: its structure and the dressings it can wear.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dgn {
    pub guid: String,
    pub name: String,
    /// The `.i3` it uses, as stored (`Art\Structure\...\Foo.i3`).
    pub structure: String,
    /// In file order; the first is the default (id 0, "Default Dressing", in every shipped file).
    pub dressings: Vec<DressingRef>,
}

/// A dressing as its `.dgn` names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DressingRef {
    /// What a placement names it by.
    pub id: u32,
    pub name: String,
    /// The dressing's file, as stored (`Art\Structure\...\Foo.1.dgn`).
    pub path: String,
}

/// A stored path as an archive-qualified one (`ClientData://Art/...`).
pub fn qualified_path(path: &str) -> String {
    format!("ClientData://{}", path.replace('\\', "/"))
}

/// The hash by which a building's sectors and passes are named in dressings and placements: of the name's UTF-16 units,
/// case and all (`FUN_1402cb820`).
pub fn name_hash(name: &str) -> u32 {
    name.encode_utf16().fold(0u32, |h, c| h.wrapping_mul(0xAA7F_8EA9).wrapping_add(u32::from(c)))
}

impl Dgn {
    /// Parse a `.dgn` file's bytes (not a dressing's: [`Dressing::parse`]).
    pub fn parse(bytes: &[u8]) -> Result<Dgn> {
        if u32_at(bytes, 0)? != MAGIC {
            return Err(DgnError::BadSignature);
        }
        let version = u32_at(bytes, 4)?;
        if version != VERSION {
            return Err(DgnError::BadVersion(version));
        }
        let (table, count) = array(bytes, 0x38, HEADER_SIZE, DRESSING_REF_SIZE)?;
        // The entries' strings count from the end of the table, on the next 16 bytes.
        let strings = table + (count * DRESSING_REF_SIZE).next_multiple_of(16);
        let dressings = (0..count)
            .map(|i| {
                let at = table + i * DRESSING_REF_SIZE;
                Ok(DressingRef {
                    id: u32_at(bytes, at)?,
                    name: string(bytes, at + 0x08, strings)?,
                    path: string(bytes, at + 0x18, strings)?,
                })
            })
            .collect::<Result<_>>()?;
        Ok(Dgn {
            guid: string(bytes, 0x08, HEADER_SIZE)?,
            name: string(bytes, 0x18, HEADER_SIZE)?,
            structure: string(bytes, 0x28, HEADER_SIZE)?,
            dressings,
        })
    }

    /// The one dressing a placement that names `id` shows: that one, or the first when it names none or one the building
    /// does not have (`FUN_1402cc040`). `None` only for a building without dressings.
    pub fn dressing(&self, id: Option<u32>) -> Option<&DressingRef> {
        self.dressings.iter().find(|d| Some(d.id) == id).or(self.dressings.first())
    }
}

/// A dressing: the props that furnish a building.
#[derive(Debug, Clone, PartialEq)]
pub struct Dressing {
    pub id: u32,
    pub props: Vec<DressedProp>,
    pub sector_skies: Vec<SectorSky>,
}

/// The sky that lights one of the building's sectors under this dressing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SectorSky {
    /// [`name_hash`] of the sector's name (`Sector_Exterior`, ...).
    pub sector: u32,
    /// `WorldSky.tbl` id; 0 leaves the sector the sky its `.i3` gives it.
    pub sky: u32,
}

/// One prop of a dressing. Its place is in the building's frame ([`placed`](Self::placed)).
#[derive(Debug, Clone, PartialEq)]
pub struct DressedProp {
    /// Its id in the dressing. With the placement's it names the prop to the server (`spec/rules/doors-and-barriers.md`).
    pub id: u32,
    /// As a map prop's: 0x40 without collision, 0x80 casts no shadow, 0x800 shows every keyed part of the model that is
    /// on by default (`spec/rules/structure-dgn.md` §2.1).
    /// 0x20 does not hide it.
    pub flags: u32,
    /// The `.m3`, as stored.
    pub path: String,
    /// Tint, 1 neutral (a map prop's colour byte times 2 / 255).
    pub colour: [f32; 4],
    pub scale: f32,
    pub position: [f32; 3],
    /// Quaternion `(x, y, z, w)`. Some shipped ones are not of unit length, and the client does not normalise them.
    pub rotation: [f32; 4],
    /// The sectors it stands in, indices into the `.i3`'s: what it is drawn with (**PROVISIONAL**). A few shipped ones are
    /// past the structure's last sector, and the client skips those.
    pub sectors: Vec<u32>,
    pub details: Vec<Detail>,
}

impl DressedProp {
    /// Flag 0x20 (`FUN_140376790`): it answers no at the prop's vtable `+0x110`, which keeps its drawn triangles out of
    /// one of the client's triangle queries. It is still drawn: the real client draws the map's props that have it.
    /// **PROVISIONAL**: what the query is for.
    pub fn is_unqueried(&self) -> bool {
        self.flags & 0x20 != 0
    }

    /// Whether it is drawn into the sun's shadow map, as [`Prop::casts_shadow`] says of a map's prop.
    pub fn casts_shadow(&self) -> bool {
        self.flags & 0x80 == 0
    }

    /// Whether nothing collides with it (`FUN_140376790`).
    pub fn is_passable(&self) -> bool {
        self.flags & 0x40 != 0
    }

    /// Its scale, rotation and position in the world, when the building stands as `building` places it: its own transform,
    /// then the building's (`FUN_1402cd410`).
    ///
    /// For a [`rotation`](Self::rotation) not of unit length this is only near what the client does, which multiplies the
    /// two matrices.
    pub fn placed(&self, building: &Prop) -> (f32, [f32; 4], [f32; 3]) {
        let turned = area::rotate(building.rotation, self.position.map(|c| c * building.scale));
        let at = building.position;
        (
            building.scale * self.scale,
            area::multiply(building.rotation, self.rotation),
            [at[0] + turned[0], at[1] + turned[1], at[2] + turned[2]],
        )
    }
}

impl Dressing {
    /// Parse a dressing file's bytes (`<stem>.<id>.dgn`).
    pub fn parse(bytes: &[u8]) -> Result<Dressing> {
        let (table, count) = array(bytes, 0x08, DRESSING_HEADER_SIZE, PROP_SIZE)?;
        // The props' own arrays count from the end of the table.
        let nested = table + count * PROP_SIZE;
        let props = (0..count).map(|i| read_prop(bytes, table + i * PROP_SIZE, nested)).collect::<Result<_>>()?;
        let (skies, count) = array(bytes, 0x18, DRESSING_HEADER_SIZE, SECTOR_SKY_SIZE)?;
        let sector_skies = (0..count)
            .map(|i| {
                let at = skies + i * SECTOR_SKY_SIZE;
                Ok(SectorSky { sector: u32_at(bytes, at)?, sky: u32_at(bytes, at + 4)? })
            })
            .collect::<Result<_>>()?;
        Ok(Dressing { id: u32_at(bytes, 0)?, props, sector_skies })
    }
}

fn read_prop(bytes: &[u8], at: usize, nested: usize) -> Result<DressedProp> {
    let f = |offset: usize| u32_at(bytes, at + offset).map(f32::from_bits);
    let (sectors, sector_count) = array(bytes, at + 0x60, nested, 4)?;
    let (details, detail_count) = array(bytes, at + 0x70, nested, 12)?;
    Ok(DressedProp {
        id: u32_at(bytes, at)?,
        flags: u32_at(bytes, at + 4)?,
        path: string(bytes, at + 0x08, nested)?,
        colour: [f(0x20)?, f(0x24)?, f(0x28)?, f(0x2C)?],
        scale: f(0x30)?,
        position: [f(0x40)?, f(0x44)?, f(0x48)?],
        rotation: [f(0x50)?, f(0x54)?, f(0x58)?, f(0x5C)?],
        sectors: (0..sector_count).map(|i| u32_at(bytes, sectors + i * 4)).collect::<Result<_>>()?,
        details: (0..detail_count)
            .map(|i| {
                let d = details + i * 12;
                Ok(Detail { kind: u32_at(bytes, d)?, key: u32_at(bytes, d + 4)?, value: u32_at(bytes, d + 8)? })
            })
            .collect::<Result<_>>()?,
    })
}

/// The array described at `at` (`u32` count, then at `+8` a `u64` offset from `base`): where it starts and its count.
fn array(bytes: &[u8], at: usize, base: usize, size: usize) -> Result<(usize, usize)> {
    let count = u32_at(bytes, at)? as usize;
    let offset = u64::from(u32_at(bytes, at + 8)?) | u64::from(u32_at(bytes, at + 12)?) << 32;
    let start = usize::try_from(offset).ok().and_then(|o| base.checked_add(o));
    start
        .filter(|s| count.checked_mul(size).and_then(|n| s.checked_add(n)).is_some_and(|end| end <= bytes.len()))
        .map(|s| (s, count))
        .ok_or_else(|| DgnError::Malformed(format!("array at 0x{at:X}: {count} items at offset 0x{offset:X} overrun the file")))
}

/// The UTF-16 string described at `at`, whose count takes in its NUL.
fn string(bytes: &[u8], at: usize, base: usize) -> Result<String> {
    let (start, count) = array(bytes, at, base, 2)?;
    let units = bytes[start..start + count * 2].as_chunks::<2>().0.iter().map(|&b| u16::from_le_bytes(b));
    Ok(String::from_utf16_lossy(&units.take_while(|&u| u != 0).collect::<Vec<_>>()))
}

fn u32_at(b: &[u8], at: usize) -> Result<u32> {
    b.get(at..at + 4)
        .map(|s| u32::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| DgnError::Malformed(format!("read past end at 0x{at:X}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::area::ModelType;

    fn put(b: &mut [u8], at: usize, v: u32) {
        b[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }

    /// Append `data` on the next 16 bytes and describe it at `at` as `count` items, offset from `base`.
    fn append(b: &mut Vec<u8>, at: usize, base: usize, count: usize, data: &[u8]) {
        b.resize(b.len().next_multiple_of(16), 0);
        let offset = (b.len() - base) as u32;
        put(b, at, count as u32);
        put(b, at + 8, offset);
        b.extend_from_slice(data);
    }

    fn append_string(b: &mut Vec<u8>, at: usize, base: usize, s: &str) {
        let units: Vec<u8> = s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
        append(b, at, base, units.len() / 2, &units);
    }

    fn append_u32s(b: &mut Vec<u8>, at: usize, base: usize, items: usize, values: &[u32]) {
        let raw: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        append(b, at, base, items, &raw);
    }

    fn dgn_file(dressings: &[(u32, &str, &str)]) -> Vec<u8> {
        let mut b = vec![0; HEADER_SIZE];
        put(&mut b, 0, MAGIC);
        put(&mut b, 4, VERSION);
        append_string(&mut b, 0x08, HEADER_SIZE, "37f0056e");
        append_string(&mut b, 0x18, HEADER_SIZE, "STR_Foo_A");
        append_string(&mut b, 0x28, HEADER_SIZE, "Art\\Foo.i3");
        append(&mut b, 0x38, HEADER_SIZE, dressings.len(), &vec![0; dressings.len() * DRESSING_REF_SIZE]);
        let table = b.len() - dressings.len() * DRESSING_REF_SIZE;
        b.resize(b.len().next_multiple_of(16), 0);
        let strings = b.len();
        for (i, &(id, name, path)) in dressings.iter().enumerate() {
            let at = table + i * DRESSING_REF_SIZE;
            put(&mut b, at, id);
            append_string(&mut b, at + 0x08, strings, name);
            append_string(&mut b, at + 0x18, strings, path);
        }
        b
    }

    fn dressing_file() -> Vec<u8> {
        let nested = DRESSING_HEADER_SIZE + 2 * PROP_SIZE;
        let mut b = vec![0; nested];
        put(&mut b, 0, 7);
        put(&mut b, 0x08, 2);
        for (i, path) in ["Art\\A.m3", "Art\\B.m3"].into_iter().enumerate() {
            let at = DRESSING_HEADER_SIZE + i * PROP_SIZE;
            put(&mut b, at, 100 + i as u32);
            append_string(&mut b, at + 0x08, nested, path);
            let floats = [(0x20, 0.5), (0x24, 0.25), (0x28, 1.0), (0x2C, 1.0), (0x30, 2.0), (0x40, 1.0), (0x44, 2.0), (0x48, 3.0), (0x5C, 1.0)];
            for (offset, v) in floats {
                put(&mut b, at + offset, f32::to_bits(v));
            }
        }
        let second = DRESSING_HEADER_SIZE + PROP_SIZE;
        put(&mut b, second + 4, 0x60);
        append_u32s(&mut b, second + 0x60, nested, 2, &[1, 4]);
        append_u32s(&mut b, second + 0x70, nested, 1, &[5, 0, 1118]);
        append_u32s(&mut b, 0x18, DRESSING_HEADER_SIZE, 2, &[0x04EC_49A9, 0, 0, 0, 0, 0x19C4_23FB, 89, 0, 0, 0]);
        b
    }

    #[test]
    fn a_dgn_names_its_structure_and_dressings() {
        // Three entries take 0x78 bytes, so the strings start 8 bytes past the table.
        let d = Dgn::parse(&dgn_file(&[(0, "Default Dressing", "Art\\F.0.dgn"), (3, "Winterfest", "Art\\F.3.dgn"), (4, "", "x")])).unwrap();
        assert_eq!((d.guid.as_str(), d.name.as_str(), d.structure.as_str()), ("37f0056e", "STR_Foo_A", "Art\\Foo.i3"));
        assert_eq!(d.dressings.len(), 3);
        assert_eq!(d.dressings[1], DressingRef { id: 3, name: "Winterfest".into(), path: "Art\\F.3.dgn".into() });
        assert_eq!(qualified_path(&d.dressings[1].path), "ClientData://Art/F.3.dgn");
    }

    #[test]
    fn a_placement_shows_the_dressing_it_names_or_the_first() {
        let d = Dgn::parse(&dgn_file(&[(0, "Default Dressing", "a"), (3, "Winterfest", "b")])).unwrap();
        let shown = |id| d.dressing(id).unwrap().id;
        assert_eq!((shown(Some(3)), shown(Some(0)), shown(Some(9)), shown(None)), (3, 0, 0, 0));
        assert_eq!(Dgn::parse(&dgn_file(&[])).unwrap().dressing(Some(0)), None);
    }

    #[test]
    fn a_dressing_lists_its_props_and_sector_skies() {
        let d = Dressing::parse(&dressing_file()).unwrap();
        assert_eq!((d.id, d.props.len()), (7, 2));
        let (a, b) = (&d.props[0], &d.props[1]);
        assert_eq!((a.id, a.path.as_str(), a.flags), (100, "Art\\A.m3", 0));
        assert!(!a.is_unqueried() && !a.is_passable() && a.sectors.is_empty() && a.details.is_empty());
        assert_eq!((b.id, b.path.as_str()), (101, "Art\\B.m3"));
        assert!(b.is_unqueried() && b.is_passable());
        assert_eq!((b.colour, b.scale), ([0.5, 0.25, 1.0, 1.0], 2.0));
        assert_eq!((b.position, b.rotation), ([1.0, 2.0, 3.0], [0.0, 0.0, 0.0, 1.0]));
        assert_eq!(b.sectors, [1, 4]);
        assert_eq!(b.details, [Detail { kind: 5, key: 0, value: 1118 }]);
        assert_eq!(d.sector_skies, [SectorSky { sector: 0x04EC_49A9, sky: 0 }, SectorSky { sector: 0x19C4_23FB, sky: 89 }]);
    }

    #[test]
    fn a_dressings_props_stand_in_the_buildings_frame() {
        let half = std::f32::consts::FRAC_1_SQRT_2;
        // A quarter turn about y takes +x to -z and +z to +x.
        let building = Prop {
            unique_id: 1,
            parent: 0,
            model_type: ModelType::Dgn,
            path: String::new(),
            scale: 2.0,
            rotation: [0.0, half, 0.0, half],
            position: [100.0, 10.0, -50.0],
            flags: 0,
            sunlight: 1.0,
            dressing: None,
            details: Vec::new(),
        };
        let (scale, rotation, position) = Dressing::parse(&dressing_file()).unwrap().props[0].placed(&building);
        assert_eq!((scale, rotation), (4.0, building.rotation));
        for (got, want) in position.into_iter().zip([106.0, 14.0, -52.0]) {
            assert!((got - want).abs() < 1e-4, "{position:?}");
        }
    }

    #[test]
    fn names_hash_as_the_shipped_files_have_them() {
        assert_eq!(name_hash("Sector_Exterior"), 0x04EC_49A9);
        assert_eq!(name_hash("Sector_Interior_01"), 0x19C4_23FB);
        assert_eq!(name_hash("HousingExtravaganza"), 0x3B55_F8A9);
    }

    #[test]
    fn rejects_other_files_and_overruns() {
        assert!(matches!(Dgn::parse(&dressing_file()), Err(DgnError::BadSignature)));
        let good = dgn_file(&[(0, "a", "b")]);
        let mut b = good.clone();
        put(&mut b, 4, 5);
        assert!(matches!(Dgn::parse(&b), Err(DgnError::BadVersion(5))));
        let mut b = good.clone();
        put(&mut b, 0x38, u32::MAX);
        assert!(matches!(Dgn::parse(&b), Err(DgnError::Malformed(_))));
        let mut b = good;
        put(&mut b, 0x34, u32::MAX); // the high half of the structure path's offset
        assert!(matches!(Dgn::parse(&b), Err(DgnError::Malformed(_))));

        let good = dressing_file();
        assert!(Dressing::parse(&good[..0x20]).is_err());
        assert!(Dressing::parse(&good[..good.len() - 4]).is_err());
        let mut b = good;
        put(&mut b, DRESSING_HEADER_SIZE + 0x60, 0x1000);
        assert!(Dressing::parse(&b).is_err());
    }
}
