//! Loader for WildStar map tiles (`.area`): the **props** placed in a map.
//!
//! A map (`World.tbl` `assetPath`, e.g. `Map\CharacterSelectionLighting`) is a
//! 128 × 128 grid of 512-unit tiles. Each tile that has content is a file
//! `<Map>/<Stem>.<zz><xx>.area`: two lowercase hex bytes, the Z tile first, then
//! the X tile, where tile = `floor(coord / 512) + 64` (see [`tile_index`]).
//!
//! An `.area` file is the magic `aera` (`0x61726561` LE), a version `u32`, then
//! blocks `[tag u32][size u32][data]`. Tags read as four characters with the
//! bytes reversed (`CHNK`, `PROp`, `CURT`). This module reads only `PROp`, the
//! prop placement list; `CHNK` (terrain chunks, sky ids) is left for later.
//!
//! `PROp` is `count u32`, then `count` records of 104 bytes, then a UTF-16 string
//! heap. Offsets into the heap are relative to the start of the block (the
//! `count` field). The record layout was reconstructed from the shipped data and
//! checked on 2 654 props across 74 tiles of several maps (every path offset
//! lands in the heap). The login map's placements also fall inside their own
//! tiles, which is how the tile naming was confirmed:
//!
//! | Offset | Type | Field |
//! |---|---|---|
//! | 0x00 | u32 | unique id (a prop spanning tiles is repeated in each with the same id) |
//! | 0x04, 0x08, 0x0C | u32 | ids of other props (**PROVISIONAL**: links/groups; not read) |
//! | 0x10 | u32 | model type: 0 `.m3`, 1 `.i3`, 3 `.dgn`, 4 no model |
//! | 0x14 | u32 | model path offset (0 = none) |
//! | 0x1C | f32 | uniform scale |
//! | 0x20 | f32×4 | rotation quaternion (x, y, z, w) |
//! | 0x30 | f32×3 | world position |
//! | 0x3C | u16×4 | bounds in 32-unit chunks (**PROVISIONAL**; not read) |
//! | 0x50 | u32 | colour, `0xAARRGGBB` (**PROVISIONAL**: `ff7f7f7f` on 95 % of props) |

use std::collections::HashSet;
use std::convert::TryInto;

use crate::FileSystem;

/// Size of one map tile in world units.
pub const TILE_SIZE: f32 = 512.0;
/// Tile index of the world origin: tiles run `0..128`, centred on 64.
pub const TILE_ORIGIN: i32 = 64;

const MAGIC: u32 = 0x6172_6561; // "aera"
const HEADER_SIZE: usize = 8;
const TAG_PROP: u32 = 0x5052_4F70; // "PROp"
const PROP_RECORD_SIZE: usize = 104;

/// What kind of model a prop places.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelType {
    /// An animated/skinned model (`.m3`).
    M3,
    /// A static structure model (`.i3`).
    I3,
    /// A dungeon piece (`.dgn`).
    Dgn,
    /// No model: the record only groups or links other props (**PROVISIONAL**).
    None,
    /// A value not seen in the data yet.
    Other(u32),
}

impl ModelType {
    fn from_u32(value: u32) -> Self {
        match value {
            0 => ModelType::M3,
            1 => ModelType::I3,
            3 => ModelType::Dgn,
            4 => ModelType::None,
            other => ModelType::Other(other),
        }
    }
}

/// One prop placed in a map tile.
#[derive(Debug, Clone, PartialEq)]
pub struct Prop {
    /// Map-wide unique id. The same prop appears in every tile it overlaps.
    pub unique_id: u32,
    pub model_type: ModelType,
    /// Model path as stored (`Art\Prop\...\Foo.m3`: backslashes, no archive
    /// prefix). Empty when the record has no model.
    pub path: String,
    /// Uniform scale.
    pub scale: f32,
    /// Rotation quaternion `(x, y, z, w)`.
    pub rotation: [f32; 4],
    /// World-space position.
    pub position: [f32; 3],
}

impl Prop {
    /// The model path as an archive-qualified path
    /// (`ClientData://Art/Prop/.../Foo.m3`), or `None` if the prop has no model.
    pub fn qualified_path(&self) -> Option<String> {
        if self.path.is_empty() {
            return None;
        }
        Some(format!("ClientData://{}", self.path.replace('\\', "/")))
    }
}

/// The parsed parts of an `.area` file this module understands.
#[derive(Debug, Clone, Default)]
pub struct Area {
    pub props: Vec<Prop>,
}

/// Errors produced while parsing an `.area` file.
#[derive(Debug, thiserror::Error)]
pub enum AreaError {
    #[error("too short to be an area file ({0} bytes)")]
    TooShort(usize),
    #[error("not an area file (missing aera signature)")]
    BadSignature,
    #[error("{0}")]
    Malformed(String),
}

type Result<T> = std::result::Result<T, AreaError>;

impl Area {
    /// Parse an `.area` file's bytes. Every `PROp` block is read; other blocks
    /// are skipped.
    pub fn parse(bytes: &[u8]) -> Result<Area> {
        if bytes.len() < HEADER_SIZE {
            return Err(AreaError::TooShort(bytes.len()));
        }
        if u32_at(bytes, 0)? != MAGIC {
            return Err(AreaError::BadSignature);
        }

        let mut props = Vec::new();
        let mut at = HEADER_SIZE;
        while at < bytes.len() {
            let tag = u32_at(bytes, at)?;
            let size = u32_at(bytes, at + 4)? as usize;
            let start = at + 8;
            let end = start
                .checked_add(size)
                .filter(|&end| end <= bytes.len())
                .ok_or_else(|| {
                    AreaError::Malformed(format!("block at 0x{at:X} runs past the end"))
                })?;
            if tag == TAG_PROP {
                read_props(&bytes[start..end], &mut props)?;
            }
            at = end;
        }
        Ok(Area { props })
    }
}

fn read_props(block: &[u8], out: &mut Vec<Prop>) -> Result<()> {
    let count = u32_at(block, 0)? as usize;
    let table_end = count
        .checked_mul(PROP_RECORD_SIZE)
        .and_then(|len| len.checked_add(4))
        .filter(|&end| end <= block.len())
        .ok_or_else(|| AreaError::Malformed(format!("{count} props overrun the block")))?;
    out.reserve(count);
    for i in 0..count {
        let r = 4 + i * PROP_RECORD_SIZE;
        let path_offset = u32_at(block, r + 0x14)? as usize;
        let path = if path_offset == 0 {
            String::new()
        } else if path_offset < table_end {
            return Err(AreaError::Malformed(format!(
                "prop {i}: path offset 0x{path_offset:X} points into the record table"
            )));
        } else {
            read_utf16z(block, path_offset)?
        };
        out.push(Prop {
            unique_id: u32_at(block, r)?,
            model_type: ModelType::from_u32(u32_at(block, r + 0x10)?),
            path,
            scale: f32_at(block, r + 0x1C)?,
            rotation: [
                f32_at(block, r + 0x20)?,
                f32_at(block, r + 0x24)?,
                f32_at(block, r + 0x28)?,
                f32_at(block, r + 0x2C)?,
            ],
            position: [
                f32_at(block, r + 0x30)?,
                f32_at(block, r + 0x34)?,
                f32_at(block, r + 0x38)?,
            ],
        });
    }
    Ok(())
}

/// The tile index that contains world coordinate `coord` (X or Z).
pub fn tile_index(coord: f32) -> i32 {
    (coord / TILE_SIZE).floor() as i32 + TILE_ORIGIN
}

/// The `.area` file name for tile `(tile_x, tile_z)` of a map whose files are
/// named `stem` (e.g. `CharacterSelectionLighting.3a37.area`).
pub fn tile_file_name(stem: &str, tile_x: u8, tile_z: u8) -> String {
    format!("{stem}.{tile_z:02x}{tile_x:02x}.area")
}

/// Parse a tile file name (`<stem>.<zz><xx>.area`, case-insensitive) back into
/// `(tile_x, tile_z)`. Returns `None` for other files, including the
/// low-detail `<stem>_Low.*.area` tiles.
pub fn parse_tile_file_name(stem: &str, name: &str) -> Option<(u8, u8)> {
    let lower = name.to_ascii_lowercase();
    let rest = lower.strip_prefix(&stem.to_ascii_lowercase())?;
    let hex = rest.strip_prefix('.')?.strip_suffix(".area")?;
    if hex.len() != 4 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let tile_z = u8::from_str_radix(&hex[..2], 16).ok()?;
    let tile_x = u8::from_str_radix(&hex[2..], 16).ok()?;
    Some((tile_x, tile_z))
}

/// Every prop placed in a map, read from all of its tiles in `ClientData`.
///
/// `map_asset` is the `World.tbl` `assetPath` (`Map\CharacterSelectionLighting`,
/// either slash). Props repeated across tiles are kept once, in tile order. A
/// tile that fails to read or parse is skipped with a warning, so one bad
/// tile does not hide the rest of the map. Returns an empty list if the map's
/// directory does not exist.
pub fn load_map_props(fs: &FileSystem, map_asset: &str) -> Vec<Prop> {
    let dir = map_asset.replace('\\', "/");
    let dir = dir.trim_matches('/');
    let stem = dir.rsplit('/').next().unwrap_or(dir);
    let Some(archive) = fs.archive("ClientData") else {
        log::warn!("area: no ClientData archive mounted");
        return Vec::new();
    };
    let Some(files) = archive.list_dir(dir) else {
        log::warn!("area: map directory {dir} not found");
        return Vec::new();
    };

    let mut tiles: Vec<_> = files
        .into_iter()
        .filter_map(|f| parse_tile_file_name(stem, &f.name).map(|tile| (tile, f)))
        .collect();
    tiles.sort_by_key(|&((x, z), _)| (z, x));

    let mut seen = HashSet::new();
    let mut props = Vec::new();
    for (_, file) in tiles {
        let area = match archive.read(&file).map_err(|e| e.to_string()).and_then(|bytes| {
            Area::parse(&bytes).map_err(|e| e.to_string())
        }) {
            Ok(area) => area,
            Err(e) => {
                log::warn!("area: {dir}/{}: {e}", file.name);
                continue;
            }
        };
        props.extend(area.props.into_iter().filter(|p| seen.insert(p.unique_id)));
    }
    props
}

/// Read a NUL-terminated UTF-16LE string starting at `at`.
fn read_utf16z(b: &[u8], at: usize) -> Result<String> {
    let mut units = Vec::new();
    let mut i = at;
    loop {
        let u = u16_at(b, i)?;
        if u == 0 {
            break;
        }
        units.push(u);
        i += 2;
    }
    Ok(String::from_utf16_lossy(&units))
}

fn u16_at(b: &[u8], at: usize) -> Result<u16> {
    b.get(at..at + 2)
        .map(|s| u16::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| AreaError::Malformed(format!("read past end at 0x{at:X}")))
}

fn u32_at(b: &[u8], at: usize) -> Result<u32> {
    b.get(at..at + 4)
        .map(|s| u32::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| AreaError::Malformed(format!("read past end at 0x{at:X}")))
}

fn f32_at(b: &[u8], at: usize) -> Result<f32> {
    u32_at(b, at).map(f32::from_bits)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A prop record's fields for building a synthetic `PROp` block.
    struct Rec {
        id: u32,
        model_type: u32,
        path: &'static str,
        scale: f32,
        rotation: [f32; 4],
        position: [f32; 3],
    }

    fn prop_block(recs: &[Rec]) -> Vec<u8> {
        let mut heap = Vec::new();
        let heap_start = 4 + recs.len() * PROP_RECORD_SIZE;
        let mut block = (recs.len() as u32).to_le_bytes().to_vec();
        for rec in recs {
            let mut r = vec![0u8; PROP_RECORD_SIZE];
            let path_offset = if rec.path.is_empty() {
                0
            } else {
                let offset = heap_start + heap.len();
                for unit in rec.path.encode_utf16().chain([0]) {
                    heap.extend_from_slice(&unit.to_le_bytes());
                }
                offset as u32
            };
            r[0..4].copy_from_slice(&rec.id.to_le_bytes());
            r[0x10..0x14].copy_from_slice(&rec.model_type.to_le_bytes());
            r[0x14..0x18].copy_from_slice(&path_offset.to_le_bytes());
            r[0x1C..0x20].copy_from_slice(&rec.scale.to_le_bytes());
            for (i, v) in rec.rotation.iter().enumerate() {
                r[0x20 + i * 4..0x24 + i * 4].copy_from_slice(&v.to_le_bytes());
            }
            for (i, v) in rec.position.iter().enumerate() {
                r[0x30 + i * 4..0x34 + i * 4].copy_from_slice(&v.to_le_bytes());
            }
            r[0x50..0x54].copy_from_slice(&0xFF7F_7F7Fu32.to_le_bytes());
            block.extend_from_slice(&r);
        }
        block.extend_from_slice(&heap);
        block
    }

    fn area_file(blocks: &[(u32, Vec<u8>)]) -> Vec<u8> {
        let mut out = MAGIC.to_le_bytes().to_vec();
        out.extend_from_slice(&0u32.to_le_bytes());
        for (tag, data) in blocks {
            out.extend_from_slice(&tag.to_le_bytes());
            out.extend_from_slice(&(data.len() as u32).to_le_bytes());
            out.extend_from_slice(data);
        }
        out
    }

    const TAG_CHNK: u32 = 0x434E_484B; // "CHNK"

    #[test]
    fn rejects_short_and_bad_signature() {
        assert!(matches!(Area::parse(&[0u8; 4]), Err(AreaError::TooShort(4))));
        assert!(matches!(Area::parse(&[0u8; 8]), Err(AreaError::BadSignature)));
    }

    #[test]
    fn reads_props_and_skips_other_blocks() {
        // Mirrors the login planet tile (CharacterSelectionLighting.3a37.area).
        let props = prop_block(&[
            Rec {
                id: 0xDD37,
                model_type: 0,
                path: r"Art\Sky\NightSky\Sky_Night_StarBase_000.m3",
                scale: 4.809,
                rotation: [0.0, 0.0, 0.0, 1.0],
                position: [-4369.383, -879.691, -2812.369],
            },
            Rec {
                id: 0x1_5D37,
                model_type: 0,
                path: r"Art\Prop\Natural\Planet\PRP_Planet_All_000.m3",
                scale: 1.0,
                rotation: [0.0, 0.0, -0.1175, 0.993],
                position: [-4369.481, -879.248, -2812.365],
            },
            Rec {
                id: 7,
                model_type: 4,
                path: "",
                scale: 1.0,
                rotation: [0.0, 0.0, 0.0, 1.0],
                position: [0.0; 3],
            },
        ]);
        let bytes = area_file(&[(TAG_CHNK, vec![1, 2, 3]), (TAG_PROP, props)]);
        let area = Area::parse(&bytes).expect("parses");
        assert_eq!(area.props.len(), 3);

        let planet = &area.props[1];
        assert_eq!(planet.unique_id, 0x1_5D37);
        assert_eq!(planet.model_type, ModelType::M3);
        assert_eq!(planet.path, r"Art\Prop\Natural\Planet\PRP_Planet_All_000.m3");
        assert_eq!(
            planet.qualified_path().as_deref(),
            Some("ClientData://Art/Prop/Natural/Planet/PRP_Planet_All_000.m3")
        );
        assert_eq!(planet.rotation, [0.0, 0.0, -0.1175, 0.993]);
        assert_eq!(planet.position, [-4369.481, -879.248, -2812.365]);
        assert_eq!(area.props[0].scale, 4.809);

        let group = &area.props[2];
        assert_eq!(group.model_type, ModelType::None);
        assert!(group.path.is_empty());
        assert_eq!(group.qualified_path(), None);
    }

    #[test]
    fn rejects_overrunning_blocks_and_tables() {
        let mut bytes = area_file(&[(TAG_PROP, vec![0; 8])]);
        bytes[12..16].copy_from_slice(&100u32.to_le_bytes()); // block size past the end
        assert!(matches!(Area::parse(&bytes), Err(AreaError::Malformed(_))));

        let mut block = 5u32.to_le_bytes().to_vec(); // 5 records claimed, none present
        block.extend_from_slice(&[0; 16]);
        let bytes = area_file(&[(TAG_PROP, block)]);
        assert!(matches!(Area::parse(&bytes), Err(AreaError::Malformed(_))));
    }

    #[test]
    fn rejects_path_offset_inside_the_table() {
        let mut block = prop_block(&[Rec {
            id: 1,
            model_type: 0,
            path: "a.m3",
            scale: 1.0,
            rotation: [0.0, 0.0, 0.0, 1.0],
            position: [0.0; 3],
        }]);
        block[4 + 0x14..4 + 0x18].copy_from_slice(&8u32.to_le_bytes());
        let bytes = area_file(&[(TAG_PROP, block)]);
        assert!(matches!(Area::parse(&bytes), Err(AreaError::Malformed(_))));
    }

    #[test]
    fn tile_indices_match_the_login_map() {
        // Login.lua's tPlanetPosition lies in tile file 3a37 (Z 0x3a, X 0x37).
        assert_eq!(tile_index(-4369.47), 0x37);
        assert_eq!(tile_index(-2812.23), 0x3A);
        // The origin sits on the corner of tiles 0x3f and 0x40.
        assert_eq!(tile_index(0.0), 0x40);
        assert_eq!(tile_index(-0.1), 0x3F);
        assert_eq!(
            tile_file_name("CharacterSelectionLighting", 0x37, 0x3A),
            "CharacterSelectionLighting.3a37.area"
        );
    }

    #[test]
    fn parses_tile_file_names() {
        let stem = "CharacterSelectionLighting";
        assert_eq!(
            parse_tile_file_name(stem, "CharacterSelectionLighting.3a37.area"),
            Some((0x37, 0x3A))
        );
        assert_eq!(parse_tile_file_name("Western", "western.2443.area"), Some((0x43, 0x24)));
        assert_eq!(
            parse_tile_file_name(stem, "CharacterSelectionLighting_Low.0606.area"),
            None
        );
        assert_eq!(parse_tile_file_name(stem, "CharacterSelectionLighting.3a37.tex"), None);
        assert_eq!(parse_tile_file_name(stem, "CharacterSelectionLighting.3g37.area"), None);
    }
}
