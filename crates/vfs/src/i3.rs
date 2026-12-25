//! Loader for WildStar's **structures** (`.i3`): buildings, caves, dungeon halls and other large static geometry.
//!
//! A structure is one *index* file (`FEDI`, version 41, [`Structure`]) and, beside it, one file for each of its
//! *sectors* (`FEDS`, version 30, [`Sector`]), its rooms and its outside. The index holds the materials, the sectors'
//! names and bounds, the portals between them, the lights and the props that stand in them; a sector holds geometry.
//! Everything is in the structure's own frame: metres, y up.
//!
//! The layouts are in `spec/rules/structure-i3.md`, from the fix-ups `FUN_1402c9270` (index) and `FUN_1402d2e30`
//! (sector) and what reads the loaded data. The arrays are the `.m3` ones (a `u32` count and an `i64` offset from the
//! end of the header or of the table that holds the record), and so are the materials' layers and the textures.

use crate::m3::{
    align_up_16, decode_oct, f32_at, read_half2, read_layers, read_texture_records, read_utf16, resolve_array, u16_at,
    u16_le, u32_at, M3Error, Material, TextureRef, Vertex, MATERIAL_LAYER_SIZE,
};

const INDEX_MAGIC: u32 = 0x4944_4546; // "FEDI"
const INDEX_VERSION: u32 = 41;
const INDEX_HEADER: usize = 0x170;
const SECTOR_MAGIC: u32 = 0x5344_4546; // "FEDS"
const SECTOR_VERSION: u32 = 30;
const SECTOR_HEADER: usize = 0x1B0;

const VERTEX_ATTRIBUTES_SIZE: usize = 0x14;
const RANGE_SIZE: usize = 0x1C;
/// A range's material when it has none: it is not drawn (`FUN_1402d3720`).
const NO_MATERIAL: u8 = 0xFF;

/// Errors produced while parsing an `.i3` file.
#[derive(Debug, thiserror::Error)]
pub enum I3Error {
    #[error("too short to be an .i3 file ({0} bytes)")]
    TooShort(usize),
    #[error("not an .i3 {0} (bad signature)")]
    BadSignature(&'static str),
    #[error("unsupported .i3 version {0}")]
    BadVersion(u32),
    #[error("{0}")]
    Malformed(String),
}

impl From<M3Error> for I3Error {
    fn from(e: M3Error) -> Self {
        I3Error::Malformed(e.to_string())
    }
}

type Result<T> = std::result::Result<T, I3Error>;

fn malformed<T>(what: impl Into<String>) -> Result<T> {
    Err(I3Error::Malformed(what.into()))
}

/// A structure's index file.
#[derive(Debug, Clone)]
pub struct Structure {
    /// Bounds of the whole structure (`+0x140`, `+0x150`).
    pub min: [f32; 3],
    pub max: [f32; 3],
    /// The looks the structure can have (`+0x40`): each has materials of its own in the same places, which the sectors'
    /// ranges index. The first is `Default_Pass`; the others go by a dressing's name.
    pub looks: Vec<Look>,
    /// The sectors (`+0x20`). [`Structure::sector_path`] gives their files.
    pub sectors: Vec<SectorRef>,
    /// The openings between sectors (`+0x30`), one record for each way through.
    pub portals: Vec<Portal>,
    /// The props the structure brings itself (`+0x60`). Each sector lists its own ([`Sector::prop_sets`]).
    pub props: Vec<Prop>,
    /// The prop dressings (`+0x70`): a name (always `Default`) and indices into [`props`](Self::props).
    pub prop_sets: Vec<(String, Vec<u16>)>,
    pub lights: Vec<Light>,
    /// Points other models attach to (`+0xA0`).
    pub attachments: Vec<Attachment>,
    /// Where housing plugs and decor go (`+0xC0`).
    pub hooks: Vec<Hook>,
}

/// One look of a structure: a set of materials and the textures they use.
#[derive(Debug, Clone, Default)]
pub struct Look {
    pub name: String,
    pub materials: Vec<Material>,
    pub textures: Vec<TextureRef>,
}

/// What the index says of a sector.
#[derive(Debug, Clone, PartialEq)]
pub struct SectorRef {
    pub name: String,
    pub min: [f32; 3],
    pub max: [f32; 3],
    /// The structure's outside, as the sector's own flag says too ([`Sector::exterior`]).
    pub exterior: bool,
}

/// Where a record stands in its structure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub position: [f32; 3],
    pub scale: [f32; 3],
    /// Quaternion, x, y, z, w.
    pub rotation: [f32; 4],
}

/// One way through an opening between two sectors: a flat polygon in its own frame (z = 0).
#[derive(Debug, Clone, PartialEq)]
pub struct Portal {
    pub name: String,
    /// The sector it is seen from and the one behind it (indices into [`Structure::sectors`]).
    pub from: usize,
    pub to: usize,
    pub placement: Placement,
    pub points: Vec<[f32; 3]>,
    /// Triangles into [`points`](Self::points).
    pub indices: Vec<u16>,
    /// The points' bounds.
    pub min: [f32; 3],
    pub max: [f32; 3],
    /// The polygon's plane (`x, y, z, d`, the portal's frame).
    pub plane: [f32; 4],
}

/// A model that stands in the structure.
#[derive(Debug, Clone, PartialEq)]
pub struct Prop {
    pub name: String,
    /// The `.m3` file.
    pub path: String,
    pub placement: Placement,
}

/// A light in a sector (`FUN_1402d2550`, `FUN_1402d28b0`).
#[derive(Debug, Clone, PartialEq)]
pub struct Light {
    pub name: String,
    pub placement: Placement,
    pub sector: usize,
    /// The portal a light of kind 5 shines through.
    pub portal: Option<usize>,
    /// 0 to 5. **PROVISIONAL**: 0 a point light, 2 a spot light, the others not worked out.
    pub kind: u16,
    /// `+0x60` and `+0x6C`, each multiplied by the structure's colour. **PROVISIONAL**: ambient and direct.
    pub ambient: [f32; 3],
    pub colour: [f32; 3],
    pub intensity: f32,
    /// `+0x7C`: the shape. For kind 2 two pairs of angles in radians; for kinds 1 and 3 only the first two are read.
    pub shape: [f32; 4],
    /// `+0x8C`: **PROVISIONAL**: how it falls off, the last two being where it starts to and where it ends.
    pub falloff: [f32; 4],
}

/// A point other models attach to, by `ModelAttachment.tbl` id.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Attachment {
    pub id: u16,
    pub sector: usize,
    pub placement: Placement,
}

/// A housing hook: a place something of its type can be put.
#[derive(Debug, Clone, PartialEq)]
pub struct Hook {
    pub name: String,
    pub id: u16,
    /// `HookType.tbl` id.
    pub hook_type: u16,
    pub sector: usize,
    pub placements: Vec<Placement>,
}

impl Structure {
    pub fn parse(bytes: &[u8]) -> Result<Structure> {
        check_header(bytes, INDEX_HEADER, INDEX_MAGIC, INDEX_VERSION, "index")?;
        let names = Names::read(bytes)?;
        let (sector_count, at) = array(bytes, 0x20, INDEX_HEADER, 0x40)?;
        let sectors = records(at, sector_count, 0x40, |r| {
            Ok(SectorRef {
                name: names.get(bytes, u32_at(bytes, r)?)?,
                min: vec3(bytes, r + 0x10)?,
                max: vec3(bytes, r + 0x20)?,
                exterior: u32_at(bytes, r + 0x30)? & 1 != 0,
            })
        })?;
        let sector = |i: usize| if i < sector_count { Ok(i) } else { malformed(format!("no sector {i}")) };

        let (portal_count, at) = array(bytes, 0x30, INDEX_HEADER, 0x90)?;
        let nested = at + portal_count * 0x90;
        let portals = records(at, portal_count, 0x90, |r| {
            let (points, points_at) = array(bytes, r + 0x40, nested, 0x10)?;
            let (indices, indices_at) = array(bytes, r + 0x50, nested, 2)?;
            Ok(Portal {
                name: names.get(bytes, u32_at(bytes, r)?)?,
                from: sector(u16_at(bytes, r + 4)? as usize)?,
                to: sector(u16_at(bytes, r + 6)? as usize)?,
                placement: placement(bytes, r + 0x10)?,
                points: records(points_at, points, 0x10, |p| vec3(bytes, p))?,
                indices: u16s(bytes, indices_at, indices),
                min: vec3(bytes, r + 0x60)?,
                max: vec3(bytes, r + 0x70)?,
                plane: vec4(bytes, r + 0x80)?,
            })
        })?;
        if portals.iter().any(|p| p.indices.iter().any(|&i| i as usize >= p.points.len())) {
            return malformed("a portal's index is past its points");
        }

        let (prop_count, at) = array(bytes, 0x60, INDEX_HEADER, 0x40)?;
        let props = records(at, prop_count, 0x40, |r| {
            Ok(Prop {
                name: names.get(bytes, u32_at(bytes, r)?)?,
                path: names.get(bytes, u32_at(bytes, r + 4)?)?,
                placement: placement(bytes, r + 0x10)?,
            })
        })?;
        let (n, at) = array(bytes, 0x70, INDEX_HEADER, 0x28)?;
        let nested = at + align_up_16(n * 0x28);
        let prop_sets = records(at, n, 0x28, |r| {
            let (members, members_at) = array(bytes, r + 0x18, nested, 2)?;
            let members = u16s(bytes, members_at, members);
            if members.iter().any(|&p| p as usize >= prop_count) {
                return malformed("a dressing names a prop past the end");
            }
            Ok((read_utf16(bytes, nested, r + 8)?, members))
        })?;

        let (n, at) = array(bytes, 0x80, INDEX_HEADER, 0xB0)?;
        let lights = records(at, n, 0xB0, |r| {
            let portal = u32_at(bytes, r + 0x44)? as usize;
            Ok(Light {
                name: names.get(bytes, u32_at(bytes, r)?)?,
                placement: placement(bytes, r + 0x10)?,
                sector: sector(u32_at(bytes, r + 0x40)? as usize)?,
                portal: (portal < portal_count).then_some(portal),
                kind: u16_at(bytes, r + 0x48)?,
                ambient: vec3(bytes, r + 0x60)?,
                colour: vec3(bytes, r + 0x6C)?,
                intensity: f32_at(bytes, r + 0x78)?,
                shape: vec4(bytes, r + 0x7C)?,
                falloff: vec4(bytes, r + 0x8C)?,
            })
        })?;

        let (n, at) = array(bytes, 0xA0, INDEX_HEADER, 0x40)?;
        let attachments = records(at, n, 0x40, |r| {
            Ok(Attachment {
                id: u16_at(bytes, r)?,
                sector: sector(u16_at(bytes, r + 2)? as usize)?,
                placement: placement(bytes, r + 0x10)?,
            })
        })?;

        let (n, at) = array(bytes, 0xC0, INDEX_HEADER, 0x38)?;
        let nested = at + align_up_16(n * 0x38);
        let hooks = records(at, n, 0x38, |r| {
            let (places, places_at) = array(bytes, r + 0x18, nested, 0x30)?;
            Ok(Hook {
                name: names.get(bytes, u32_at(bytes, r)?)?,
                id: u16_at(bytes, r + 4)?,
                hook_type: u16_at(bytes, r + 8)?,
                sector: sector(u16_at(bytes, r + 0xA)? as usize)?,
                placements: records(places_at, places, 0x30, |p| placement(bytes, p))?,
            })
        })?;

        Ok(Structure {
            min: vec3(bytes, 0x140)?,
            max: vec3(bytes, 0x150)?,
            looks: read_looks(bytes)?,
            sectors,
            portals,
            props,
            prop_sets,
            lights,
            attachments,
            hooks,
        })
    }

    /// The file of sector `sector`, given the index's own path: `<index's name>.<sector's name>.i3` beside it
    /// (`FUN_1402c9db0`). `None` past the sectors.
    pub fn sector_path(&self, index_path: &str, sector: usize) -> Option<String> {
        let name = &self.sectors.get(sector)?.name;
        let folder = index_path.rfind(['/', '\\', ':']).map_or(0, |i| i + 1);
        let dot = index_path[folder..].rfind('.').map_or(index_path.len(), |i| folder + i);
        Some(format!("{}.{name}{}", &index_path[..dot], &index_path[dot..]))
    }

    /// The look called `name`, by its index, or the first when there is none of that name (`FUN_1402cb820`).
    pub fn look(&self, name: &str) -> usize {
        self.looks.iter().position(|l| l.name == name).unwrap_or(0)
    }
}

/// The index's strings: offsets (`+0x130`) into one run of NUL-ended text (`+0x120`), both in UTF-16 units.
struct Names {
    offsets: Vec<u32>,
    text: usize,
    len: usize,
}

impl Names {
    fn read(bytes: &[u8]) -> Result<Names> {
        let (len, text) = array(bytes, 0x120, INDEX_HEADER, 2)?;
        let (count, at) = array(bytes, 0x130, INDEX_HEADER, 4)?;
        Ok(Names { offsets: u32s(bytes, at, count), text, len })
    }

    fn get(&self, bytes: &[u8], index: u32) -> Result<String> {
        let start = match self.offsets.get(index as usize) {
            Some(&o) if (o as usize) < self.len => o as usize,
            _ => return malformed(format!("no string {index}")),
        };
        let units: Vec<u16> =
            (start..self.len).map(|i| u16_le(bytes, self.text + i * 2)).take_while(|&u| u != 0).collect();
        Ok(String::from_utf16_lossy(&units))
    }
}

fn read_looks(bytes: &[u8]) -> Result<Vec<Look>> {
    let (count, at) = array(bytes, 0x40, INDEX_HEADER, 0x58)?;
    let nested = at + align_up_16(count * 0x58);
    records(at, count, 0x58, |r| {
        let (textures, textures_at) = array(bytes, r + 0x38, nested, 0x20)?;
        let textures = read_texture_records(bytes, textures_at, textures)?;
        let (materials, materials_at) = array(bytes, r + 0x18, nested, 0x28)?;
        let layers_nested = materials_at + align_up_16(materials * 0x28);
        let materials = records(materials_at, materials, 0x28, |m| {
            let (layers, layers_at) = array(bytes, m + 0x18, layers_nested, MATERIAL_LAYER_SIZE)?;
            let layers = read_layers(bytes, layers_at, layers)?;
            if layers.iter().any(|l| [l.texture_a, l.texture_b].iter().flatten().any(|&t| t >= textures.len())) {
                return malformed("a material names a texture past the end");
            }
            Ok(Material {
                layers,
                type_id: u32_at(bytes, m)?,
                flags: u32_at(bytes, m + 4)?,
                combine: u32_at(bytes, m + 8)?,
                blend: u32_at(bytes, m + 0xC)?,
                light_ids: [bytes[m + 0x10], bytes[m + 0x14]],
            })
        })?;
        Ok(Look { name: read_utf16(bytes, nested, r + 8)?, materials, textures })
    })
}

/// One sector's geometry.
#[derive(Debug, Clone)]
pub struct Sector {
    pub name: String,
    /// `WorldSky.tbl` id of the sky inside it (`+0x08`), 0 when it names none.
    pub world_sky: u32,
    /// `WorldZone.tbl` id (`+0x18`), 0 when it names none.
    pub world_zone: u32,
    pub exterior: bool,
    pub min: [f32; 3],
    pub max: [f32; 3],
    /// As an `.m3`'s, so both can be drawn alike: colour 128 is neutral, the blend weights are the layers'. The bones
    /// are unused.
    pub vertices: Vec<Vertex>,
    /// Three to a triangle, into [`vertices`](Self::vertices) for the whole sector (not from a range's first vertex).
    pub indices: Vec<u32>,
    /// What each triangle is for ([`TriangleFlags`]).
    pub triangles: Vec<TriangleFlags>,
    /// The draw ranges. Not all of them are drawn, or drawn in every look: go by [`looks`](Self::looks).
    pub ranges: Vec<Range>,
    /// For each of [`Structure::looks`], the ranges drawn (indices into [`ranges`](Self::ranges)).
    pub looks: Vec<Vec<usize>>,
    /// Portals out of the sector and into it (indices into [`Structure::portals`]).
    pub portals_out: Vec<u32>,
    pub portals_in: Vec<u32>,
    /// Its members of [`Structure::attachments`], [`Structure::lights`] and [`Structure::hooks`].
    pub attachments: Vec<u32>,
    pub lights: Vec<u32>,
    pub hooks: Vec<u32>,
    /// For each of [`Structure::prop_sets`], the props that stand in this sector (into [`Structure::props`]).
    pub prop_sets: Vec<Vec<u16>>,
    pub tree: TriangleTree,
}

/// A triangle's `u16` (`+0x68`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TriangleFlags(pub u16);

impl TriangleFlags {
    /// Drawn in the colour pass, as its range is.
    pub const DRAWN: u16 = 0x01;
    /// What moves collides with it: the mover's query (`0x4041`) asks a placed structure for its collision (4,
    /// `FUN_140379200`), which a sector's box query turns into this bit (`FUN_1402d4550`).
    pub const SOLID: u16 = 0x02;
    /// What the queries for the drawn triangles of props take (their 2, `FUN_1402d4550`): the camera's, which is
    /// kept out of these. Nearly always with [`SOLID`](Self::SOLID).
    pub const SEEN_SOLID: u16 = 0x04;
    /// **PROVISIONAL**, from the data: the shell around an inside sector, which says what is in it.
    pub const SHELL: u16 = 0x08;
    /// Drawn into the shadow map.
    pub const SHADOW: u16 = 0x10;

    pub fn collides(self) -> bool {
        self.0 & Self::SOLID != 0
    }

    /// Whether the camera is kept out of it: its query (`0x4011`, `FUN_1405d0300`) asks a placed structure for 2.
    pub fn blocks_view(self) -> bool {
        self.0 & Self::SEEN_SOLID != 0
    }

    /// The material it is made of, into a look's materials: what a hit on it reports (`FUN_1402d4020`). Also set on
    /// triangles that are not drawn.
    pub fn material(self) -> usize {
        (self.0 >> 8) as usize
    }
}

/// A run of triangles drawn at once (`+0x78`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub flags: u32,
    pub start_index: u32,
    pub index_count: u32,
    pub start_vertex: u32,
    pub vertex_count: u32,
    /// Into a [`Look`]'s materials. `None` is never drawn: invisible walls and the shells around sectors.
    pub material: Option<usize>,
    /// All its vertices show this one layer of the material, so a material of [`Material::combine`] 6 is drawn with it
    /// alone, without blending by height (`FUN_1402d8010`). `None`: they are mixed.
    pub only_layer: Option<usize>,
    /// Per layer, whether it takes the second texture coordinates.
    pub layer_uses_uv1: [bool; 4],
}

impl Range {
    /// Drawn over what it lies on: later, with the depth pulled forward.
    pub const DECAL: u32 = 1;
    /// Drawn in the colour pass.
    pub const COLOUR: u32 = 2;
    /// Drawn into the shadow map.
    pub const SHADOW: u32 = 4;

    /// Whether it is drawn in the colour pass. Some ranges are only simple stand-ins that cast the shadows
    /// (`FUN_1402d3720`).
    pub fn in_colour_pass(&self) -> bool {
        self.in_pass(Self::COLOUR)
    }

    /// Whether it is drawn into the shadow map.
    pub fn in_shadow_pass(&self) -> bool {
        self.in_pass(Self::SHADOW)
    }

    pub fn is_decal(&self) -> bool {
        self.flags & Self::DECAL != 0
    }

    /// A range with neither pass's flag would be drawn in both; the shipped ones have no material.
    fn in_pass(&self, pass: u32) -> bool {
        let passes = self.flags & (Self::COLOUR | Self::SHADOW);
        self.material.is_some() && (passes == 0 || passes & pass != 0)
    }
}

impl Sector {
    pub fn parse(bytes: &[u8]) -> Result<Sector> {
        check_header(bytes, SECTOR_HEADER, SECTOR_MAGIC, SECTOR_VERSION, "sector")?;
        let (vertex_count, positions) = array(bytes, 0x38, SECTOR_HEADER, 12)?;
        let (attribute_count, attributes) = array(bytes, 0x48, SECTOR_HEADER, VERTEX_ATTRIBUTES_SIZE)?;
        let (index_count, at) = array(bytes, 0x58, SECTOR_HEADER, 4)?;
        let indices = u32s(bytes, at, index_count);
        let (triangle_count, at) = array(bytes, 0x68, SECTOR_HEADER, 2)?;
        let triangles: Vec<_> = u16s(bytes, at, triangle_count).into_iter().map(TriangleFlags).collect();
        if attribute_count != vertex_count || index_count != triangle_count * 3 {
            return malformed(format!(
                "{vertex_count} positions, {attribute_count} attributes, {index_count} indices, {triangle_count} triangles"
            ));
        }
        if indices.iter().any(|&i| i as usize >= vertex_count) {
            return malformed("an index is past the vertices");
        }
        let vertices = records(0, vertex_count, 1, |i| {
            Ok(vertex(vec3(bytes, positions + i * 12)?, &bytes[attributes + i * VERTEX_ATTRIBUTES_SIZE..]))
        })?;

        let (range_count, at) = array(bytes, 0x78, SECTOR_HEADER, RANGE_SIZE)?;
        let ranges = records(at, range_count, RANGE_SIZE, |r| {
            let ends = |at: usize, len: usize| -> Result<(u32, u32)> {
                let (first, last) = (u32_at(bytes, at)?, u32_at(bytes, at + 4)?);
                if first > last || last as usize >= len {
                    return malformed(format!("a range covers {first}..={last} of {len}"));
                }
                Ok((first, last - first + 1))
            };
            let (start_index, index_count) = ends(r + 4, index_count)?;
            let (start_vertex, vertex_count) = ends(r + 0xC, vertex_count)?;
            Ok(Range {
                flags: u32_at(bytes, r)?,
                start_index,
                index_count,
                start_vertex,
                vertex_count,
                material: (bytes[r + 0x14] != NO_MATERIAL).then_some(bytes[r + 0x14] as usize),
                only_layer: (bytes[r + 0x15] as usize).checked_sub(1),
                layer_uses_uv1: std::array::from_fn(|k| bytes[r + 0x18 + k] != 0),
            })
        })?;
        let (n, at) = array(bytes, 0x190, SECTOR_HEADER, 2)?;
        let look_ranges = u16s(bytes, at, n);
        let (n, at) = array(bytes, 0x180, SECTOR_HEADER, 0x20)?;
        let looks = records(at, n, 0x20, |r| {
            let (first, count) = (u32_at(bytes, r + 0x18)? as usize, u32_at(bytes, r + 0x1C)? as usize);
            match look_ranges.get(first..first.saturating_add(count)) {
                Some(s) if s.iter().all(|&i| (i as usize) < range_count) => Ok(s.iter().map(|&i| i as usize).collect()),
                _ => malformed("a look's ranges are out of bounds"),
            }
        })?;

        let (n, at) = array(bytes, 0xD8, SECTOR_HEADER, 0x10)?;
        let nested = at + n * 0x10;
        let prop_sets = records(at, n, 0x10, |r| {
            let (count, at) = array(bytes, r, nested, 2)?;
            Ok(u16s(bytes, at, count))
        })?;
        let list = |slot: usize| array(bytes, slot, SECTOR_HEADER, 4).map(|(n, at)| u32s(bytes, at, n));

        Ok(Sector {
            name: read_utf16(bytes, SECTOR_HEADER, 0x20)?,
            world_sky: u32_at(bytes, 0x08)?,
            world_zone: u32_at(bytes, 0x18)?,
            exterior: u32_at(bytes, 0x30)? & 1 != 0,
            min: vec3(bytes, 0x120)?,
            max: vec3(bytes, 0x130)?,
            vertices,
            indices,
            triangles,
            ranges,
            looks,
            portals_out: list(0xB8)?,
            portals_in: list(0xC8)?,
            attachments: list(0xE8)?,
            lights: list(0xF8)?,
            hooks: list(0x108)?,
            prop_sets,
            tree: TriangleTree::read(bytes, triangle_count)?,
        })
    }

    /// The corners of triangle `t`.
    pub fn triangle(&self, t: usize) -> [[f32; 3]; 3] {
        [0, 1, 2].map(|k| self.vertices[self.indices[t * 3 + k] as usize].position)
    }
}

/// A vertex from its position and its 20 bytes at `+0x48`: `COLOR0`, `COLOR1`, `TEXCOORD0`, `TEXCOORD1` and `COLOR2`
/// of `InteriorVS` (vertex class 14 of `PTR_DAT_140c38350`). The `COLOR`s are `B8G8R8A8`, so the shader's x, y, z, w
/// are bytes 2, 1, 0, 3.
fn vertex(position: [f32; 3], a: &[u8]) -> Vertex {
    let five = |v: u16, shift: u16| (((v >> shift & 31) as u32 * 255 + 15) / 31) as u8;
    let six = |v: u16, shift: u16| (((v >> shift & 63) as u32 * 255 + 31) / 63) as u8;
    // Packed 1-5-5-5 (the shader's z and w) and 5-6-5 (its x and y).
    let weights = u16::from_le_bytes([a[4], a[7]]);
    let colour = u16::from_le_bytes([a[18], a[17]]);
    Vertex {
        position,
        tangent: decode_oct(&[a[2], a[1]], 0),
        bitangent: decode_oct(&[a[0], a[3]], 0),
        normal: decode_oct(&[a[6], a[5]], 0),
        uv0: read_half2(a, 8),
        uv1: read_half2(a, 12),
        bone_indices: [0; 4],
        bone_weights: [1.0, 0.0, 0.0, 0.0],
        colour: [five(colour, 11), six(colour, 5), five(colour, 0), a[19]],
        blend_weights: [five(weights, 10), five(weights, 5), five(weights, 0), a[16]],
        sway: 0,
    }
}

/// The kd-tree over a sector's triangles (`+0x88`, `+0x98`, `+0xA8`), walked by `FUN_1402d4f90` for a ray and
/// `FUN_1402d51c0` for a box.
#[derive(Debug, Clone, Default)]
pub struct TriangleTree {
    nodes: Vec<TreeNode>,
    /// First entry and count into `triangles`.
    leaves: Vec<(u32, u32)>,
    triangles: Vec<u32>,
}

#[derive(Debug, Clone, Copy)]
enum TreeNode {
    Leaf(usize),
    /// `children` is the node above the split; the one below it follows.
    Split { axis: usize, at: f32, children: usize },
}

impl TriangleTree {
    /// The first `count` triangles, all in one leaf.
    pub fn flat(count: u32) -> TriangleTree {
        TriangleTree { nodes: vec![TreeNode::Leaf(0)], leaves: vec![(0, count)], triangles: (0..count).collect() }
    }

    fn read(bytes: &[u8], triangle_count: usize) -> Result<TriangleTree> {
        let (n, at) = array(bytes, 0x88, SECTOR_HEADER, 8)?;
        let (leaf_count, leaves_at) = array(bytes, 0x98, SECTOR_HEADER, 8)?;
        let (member_count, members_at) = array(bytes, 0xA8, SECTOR_HEADER, 4)?;
        let nodes = records(at, n, 8, |r| {
            let link = u32_at(bytes, r + 4)?;
            let to = (link & 0x7FFF_FFF8) as usize / 8;
            if link >> 31 != 0 {
                return if to < leaf_count { Ok(TreeNode::Leaf(to)) } else { malformed("no such tree leaf") };
            }
            let axis = (link & 3) as usize;
            if axis > 2 || to + 1 >= n {
                return malformed("a tree node is out of range");
            }
            Ok(TreeNode::Split { axis, at: f32_at(bytes, r)?, children: to })
        })?;
        let leaves = records(leaves_at, leaf_count, 8, |r| {
            let (first, count) = (u32_at(bytes, r)?, u32_at(bytes, r + 4)?);
            if first as usize + count as usize > member_count {
                return malformed("a tree leaf is out of range");
            }
            Ok((first, count))
        })?;
        let triangles = u32s(bytes, members_at, member_count);
        if triangles.iter().any(|&t| t as usize >= triangle_count) {
            return malformed("the tree names a triangle past the end");
        }
        Ok(TriangleTree { nodes, leaves, triangles })
    }

    /// Call `f` with every triangle in the leaves the box reaches. A triangle in several of them comes as often, and
    /// it need not touch the box.
    pub fn for_each_triangle_near(&self, min: [f32; 3], max: [f32; 3], mut f: impl FnMut(usize)) {
        let mut stack = if self.nodes.is_empty() { vec![] } else { vec![0] };
        let mut visited = 0;
        while let Some(node) = stack.pop() {
            visited += 1;
            if visited > self.nodes.len() {
                break; // a cycle in a damaged file
            }
            match self.nodes[node] {
                TreeNode::Leaf(leaf) => {
                    let (first, count) = self.leaves[leaf];
                    self.triangles[first as usize..(first + count) as usize].iter().for_each(|&t| f(t as usize));
                }
                TreeNode::Split { axis, at, children } => {
                    if at >= min[axis] {
                        stack.push(children + 1);
                    }
                    if at <= max[axis] {
                        stack.push(children);
                    }
                }
            }
        }
    }
}

fn check_header(bytes: &[u8], size: usize, magic: u32, version: u32, what: &'static str) -> Result<()> {
    if bytes.len() < size {
        return Err(I3Error::TooShort(bytes.len()));
    }
    if u32_at(bytes, 0)? != magic {
        return Err(I3Error::BadSignature(what));
    }
    match u32_at(bytes, 4)? {
        v if v == version => Ok(()),
        v => Err(I3Error::BadVersion(v)),
    }
}

/// The array described at `slot`: its count and where it starts, checked to lie in the file.
fn array(bytes: &[u8], slot: usize, nested: usize, element: usize) -> Result<(usize, usize)> {
    Ok(resolve_array(bytes, slot, nested, element)?)
}

/// `read` on each of the `count` records at `at`.
fn records<T>(at: usize, count: usize, size: usize, read: impl FnMut(usize) -> Result<T>) -> Result<Vec<T>> {
    (0..count).map(|i| at + i * size).map(read).collect()
}

fn u16s(bytes: &[u8], at: usize, count: usize) -> Vec<u16> {
    (0..count).map(|i| u16_le(bytes, at + i * 2)).collect()
}

fn u32s(bytes: &[u8], at: usize, count: usize) -> Vec<u32> {
    bytes[at..at + count * 4].chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
}

fn vec3(bytes: &[u8], at: usize) -> Result<[f32; 3]> {
    Ok([f32_at(bytes, at)?, f32_at(bytes, at + 4)?, f32_at(bytes, at + 8)?])
}

fn vec4(bytes: &[u8], at: usize) -> Result<[f32; 4]> {
    let [x, y, z] = vec3(bytes, at)?;
    Ok([x, y, z, f32_at(bytes, at + 12)?])
}

/// Position, scale and rotation, 16 bytes each (`FUN_1402cf690`).
fn placement(bytes: &[u8], at: usize) -> Result<Placement> {
    Ok(Placement {
        position: vec3(bytes, at)?,
        scale: vec3(bytes, at + 0x10)?,
        rotation: vec4(bytes, at + 0x20)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a file: a header, then each array's records, padded to 16 bytes, with what they point at after them.
    struct File {
        bytes: Vec<u8>,
        header: usize,
    }

    impl File {
        fn new(magic: u32, version: u32, header: usize) -> File {
            let mut bytes = vec![0; header];
            bytes[..4].copy_from_slice(&magic.to_le_bytes());
            bytes[4..8].copy_from_slice(&version.to_le_bytes());
            File { bytes, header }
        }

        fn put(&mut self, at: usize, data: &[u8]) {
            self.bytes[at..at + data.len()].copy_from_slice(data);
        }

        /// Appends `data` as the array described at `slot`, its offset from `nested`; where it starts.
        fn array(&mut self, slot: usize, nested: usize, count: usize, data: &[u8]) -> usize {
            self.bytes.resize(self.bytes.len().next_multiple_of(16), 0);
            let at = self.bytes.len();
            self.bytes.extend_from_slice(data);
            self.bytes.resize(self.bytes.len().next_multiple_of(16), 0);
            self.put(slot, &(count as u32).to_le_bytes());
            self.put(slot + 8, &((at - nested) as i64).to_le_bytes());
            at
        }

        fn top(&mut self, slot: usize, count: usize, data: &[u8]) -> usize {
            self.array(slot, self.header, count, data)
        }
    }

    fn f(v: &[f32]) -> Vec<u8> {
        v.iter().flat_map(|v| v.to_le_bytes()).collect()
    }

    fn w(v: &[u32]) -> Vec<u8> {
        v.iter().flat_map(|v| v.to_le_bytes()).collect()
    }

    fn h(v: &[u16]) -> Vec<u8> {
        v.iter().flat_map(|v| v.to_le_bytes()).collect()
    }

    fn text(s: &str) -> Vec<u8> {
        h(&s.encode_utf16().chain([0]).collect::<Vec<_>>())
    }

    /// One look with one material of one layer, two sectors with a portal between them, and a prop.
    fn index() -> File {
        let mut d = File::new(INDEX_MAGIC, INDEX_VERSION, INDEX_HEADER);
        d.put(0x140, &f(&[-10.0, 0.0, -10.0, 0.0, 10.0, 5.0, 10.0]));
        let strings = ["House", "Out", "Hall", "Door", "Chair", "Art\\Chair.m3"];
        let (mut pool, mut offsets) = (Vec::new(), Vec::new());
        for s in strings {
            offsets.push(pool.len() as u32 / 2);
            pool.extend(text(s));
        }
        d.top(0x120, pool.len() / 2, &pool);
        d.top(0x130, offsets.len(), &w(&offsets));

        let mut sectors = vec![0; 0x80];
        sectors[..4].copy_from_slice(&w(&[1]));
        sectors[0x30] = 1;
        sectors[0x40..0x44].copy_from_slice(&w(&[2]));
        sectors[0x60..0x6C].copy_from_slice(&f(&[4.0, 3.0, 4.0]));
        d.top(0x20, 2, &sectors);

        let r = d.top(0x30, 1, &[0; 0x90]);
        d.put(r, &w(&[3, 1 << 16]));
        d.put(r + 0x10, &f(&[0.0, 1.0, 4.0, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]));
        d.put(r + 0x80, &f(&[0.0, 0.0, -1.0, 0.0]));
        let nested = r + 0x90;
        d.array(r + 0x40, nested, 3, &f(&[0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0]));
        d.array(r + 0x50, nested, 3, &h(&[0, 1, 2]));

        let r = d.top(0x40, 1, &[0; 0x58]);
        let nested = r + 0x60;
        d.array(r + 8, nested, 13, &text("Default_Pass"));
        let m = d.array(r + 0x18, nested, 1, &[0; 0x28]);
        d.put(m, &w(&[0, 4, 6, 1, 11, 19]));
        let l = d.array(m + 0x18, m + 0x30, 1, &[0; MATERIAL_LAYER_SIZE]);
        d.put(l, &h(&[0, 1]));
        d.put(l + 0x120, &w(&[3]));
        let t = d.array(r + 0x38, nested, 2, &[0; 0x40]);
        d.put(t, &w(&[0xFFFF, 5]));
        d.put(t + 0x20, &w(&[0x1_FFFF, 5]));
        d.array(t + 0x10, t + 0x40, 10, &text("Color.tex"));
        d.array(t + 0x30, t + 0x40, 11, &text("Normal.tex"));

        let r = d.top(0x60, 1, &[0; 0x40]);
        d.put(r, &w(&[4, 5]));
        d.put(r + 0x10, &f(&[1.0, 0.0, 2.0]));
        let r = d.top(0x70, 1, &[0; 0x28]);
        d.array(r + 8, r + 0x30, 8, &text("Default"));
        d.array(r + 0x18, r + 0x30, 1, &h(&[0]));
        d
    }

    #[test]
    fn reads_an_index() {
        let s = Structure::parse(&index().bytes).unwrap();
        assert_eq!((s.min, s.max), ([-10.0, 0.0, -10.0], [10.0, 5.0, 10.0]));
        let look = &s.looks[0];
        assert_eq!(look.name, "Default_Pass");
        assert_eq!(look.textures.iter().map(|t| t.path.as_str()).collect::<Vec<_>>(), ["Color.tex", "Normal.tex"]);
        let m = &look.materials[0];
        assert_eq!((m.flags, m.combine, m.blend, m.light_ids), (4, 6, 1, [11, 19]));
        assert!(m.is_two_sided());
        assert_eq!((m.layers[0].texture_a, m.layers[0].texture_b, m.layers[0].uv_mode), (Some(0), Some(1), 3));
        assert_eq!((s.sectors[0].name.as_str(), s.sectors[0].exterior), ("Out", true));
        assert_eq!((s.sectors[1].name.as_str(), s.sectors[1].max), ("Hall", [4.0, 3.0, 4.0]));
        let p = &s.portals[0];
        assert_eq!((p.name.as_str(), p.from, p.to, p.points.len()), ("Door", 0, 1, 3));
        assert_eq!((p.placement.position, p.placement.rotation[3], p.plane[2]), ([0.0, 1.0, 4.0], 1.0, -1.0));
        assert_eq!((s.props[0].name.as_str(), s.props[0].path.as_str()), ("Chair", "Art\\Chair.m3"));
        assert_eq!(s.prop_sets, [("Default".to_string(), vec![0])]);
        assert_eq!((s.look("Default_Pass"), s.look("Winterfest")), (0, 0));
    }

    #[test]
    fn a_sector_file_stands_beside_its_index() {
        let s = Structure::parse(&index().bytes).unwrap();
        assert_eq!(s.sector_path("ClientData://Art/A.b/House.i3", 1).unwrap(), "ClientData://Art/A.b/House.Hall.i3");
        assert_eq!(s.sector_path("Art\\House.i3", 0).unwrap(), "Art\\House.Out.i3");
        assert_eq!(s.sector_path("House.i3", 2), None);
    }

    /// Two triangles of a square: the first drawn with material 1, the second an invisible wall.
    fn sector() -> File {
        let mut d = File::new(SECTOR_MAGIC, SECTOR_VERSION, SECTOR_HEADER);
        d.put(0x08, &w(&[177]));
        d.put(0x18, &w(&[319]));
        d.put(0x120, &f(&[0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0]));
        d.top(0x20, 5, &text("Hall"));
        d.top(0x38, 4, &f(&[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0]));
        // Tangent +X, bitangent +Y, normal +Z; all of layer 0; neutral colour; uv (1, 0) and (0, 1).
        let v = [0x80, 0x80, 0xFF, 0xFF, 0x00, 0x80, 0x80, 0x7C, 0x00, 0x3C, 0, 0, 0, 0, 0x00, 0x3C, 7, 0x84, 0x10, 200];
        d.top(0x48, 4, &v.repeat(4));
        d.top(0x58, 6, &w(&[0, 1, 2, 0, 2, 3]));
        d.top(0x68, 2, &h(&[0x117, 0x206]));
        let mut ranges = w(&[6, 0, 2, 0, 2]);
        ranges.extend([1, 1, 0, 0, 0, 1, 0, 0]);
        ranges.extend(w(&[0, 3, 5, 0, 3]));
        ranges.extend([0xFF, 0, 0, 0, 0, 0, 0, 0]);
        d.top(0x78, 2, &ranges);
        // x splits at 0.5: triangle 0 above it, triangle 1 below.
        let mut nodes = f(&[0.5]);
        nodes.extend(w(&[8]));
        nodes.extend(w(&[0, 1 << 31, 0, 1 << 31 | 8]));
        d.top(0x88, 3, &nodes);
        d.top(0x98, 2, &w(&[0, 1, 1, 1]));
        d.top(0xA8, 2, &w(&[0, 1]));
        d.top(0xB8, 1, &w(&[4]));
        let r = d.top(0xD8, 1, &[0; 0x10]);
        d.array(r, r + 0x10, 2, &h(&[3, 5]));
        let r = d.top(0x180, 1, &[0; 0x20]);
        d.put(r + 0x18, &w(&[0, 2]));
        d.top(0x190, 2, &h(&[0, 1]));
        d
    }

    #[test]
    fn reads_a_sector() {
        let s = Sector::parse(&sector().bytes).unwrap();
        assert_eq!((s.name.as_str(), s.world_sky, s.world_zone, s.exterior), ("Hall", 177, 319, false));
        assert_eq!(s.triangle(1), [[0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]);
        let v = s.vertices[1];
        let near = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.02);
        assert!(near(v.tangent, [1.0, 0.0, 0.0]), "{:?}", v.tangent);
        assert!(near(v.bitangent, [0.0, 1.0, 0.0]), "{:?}", v.bitangent);
        assert!(near(v.normal, [0.0, 0.0, 1.0]), "{:?}", v.normal);
        assert_eq!((v.uv0, v.uv1), ([1.0, 0.0], [0.0, 1.0]));
        assert_eq!((v.blend_weights, v.colour), ([255, 0, 0, 7], [132, 130, 132, 200]));
        assert_eq!((s.looks.clone(), s.portals_out.clone(), s.prop_sets.clone()), (vec![vec![0, 1]], vec![4], vec![vec![3, 5]]));
        assert!(s.triangles[0].collides() && s.triangles[1].collides());
        assert_eq!((s.triangles[0].material(), s.triangles[1].0 & TriangleFlags::DRAWN), (1, 0));
    }

    #[test]
    fn a_range_is_drawn_in_its_passes() {
        let s = Sector::parse(&sector().bytes).unwrap();
        let r = s.ranges[0];
        assert_eq!((r.start_index, r.index_count, r.start_vertex, r.vertex_count), (0, 3, 0, 3));
        assert_eq!((r.material, r.only_layer, r.layer_uses_uv1), (Some(1), Some(0), [false, true, false, false]));
        assert!(r.in_colour_pass() && r.in_shadow_pass() && !r.is_decal());
        let stand_in = Range { flags: Range::SHADOW, ..r };
        assert!(!stand_in.in_colour_pass() && stand_in.in_shadow_pass());
        let wall = s.ranges[1];
        assert_eq!((wall.material, wall.only_layer), (None, None));
        assert!(!wall.in_colour_pass() && !wall.in_shadow_pass());
    }

    #[test]
    fn the_tree_gives_the_sides_a_box_reaches() {
        let s = Sector::parse(&sector().bytes).unwrap();
        let near = |min: f32, max: f32| {
            let mut out = Vec::new();
            s.tree.for_each_triangle_near([min, 0.0, 0.0], [max, 1.0, 1.0], |t| out.push(t));
            out
        };
        assert_eq!((near(0.6, 0.9), near(0.1, 0.4), near(0.1, 0.9)), (vec![0], vec![1], vec![0, 1]));
    }

    #[test]
    fn refuses_what_is_not_well_formed() {
        assert!(matches!(Structure::parse(&[0; 8]), Err(I3Error::TooShort(8))));
        assert!(matches!(Structure::parse(&sector().bytes), Err(I3Error::BadSignature("index"))));
        let mut d = sector();
        d.put(4, &w(&[31]));
        assert!(matches!(Sector::parse(&d.bytes), Err(I3Error::BadVersion(31))));
        let mut d = sector();
        let indices = SECTOR_HEADER + u32_at(&d.bytes, 0x60).unwrap() as usize;
        d.put(indices, &w(&[4]));
        assert!(matches!(Sector::parse(&d.bytes), Err(I3Error::Malformed(_))));
        let whole = index().bytes;
        assert!((0..whole.len() - 16).step_by(16).all(|n| Structure::parse(&whole[..n]).is_err()));
    }

    /// Every structure in the archives: how many files load, and whether an index and its sectors agree. Needs the game
    /// data: `OPENSTAR_DATA_PATH=<Patch dir> cargo test -p openstar-vfs -- --ignored --nocapture structures`.
    #[test]
    #[ignore]
    fn real_structures_load() {
        let Ok(patch) = std::env::var("OPENSTAR_DATA_PATH") else { return };
        let fs = crate::FileSystem::mount(&patch).unwrap();
        let (mut files, mut indexes, mut sectors, mut vertices, mut triangles) = (0, 0, 0, 0, 0);
        let (mut drawn, mut looks, mut failed) = (0, 0, Vec::new());
        for archive in fs.archives() {
            for (path, file) in archive.walk() {
                let lower = path.to_ascii_lowercase();
                if !lower.ends_with(".i3") || !lower.starts_with("art/structure") {
                    continue;
                }
                files += 1;
                let bytes = archive.read(&file).unwrap();
                if bytes.starts_with(b"FEDS") {
                    if let Err(e) = Sector::parse(&bytes) {
                        failed.push(format!("{path}: {e}"));
                    }
                    continue;
                }
                let structure = match Structure::parse(&bytes) {
                    Ok(s) => s,
                    Err(e) => {
                        failed.push(format!("{path}: {e}"));
                        continue;
                    }
                };
                indexes += 1;
                looks += structure.looks.len();
                for (i, info) in structure.sectors.iter().enumerate() {
                    let of = structure.sector_path(&path, i).unwrap();
                    let bytes = archive.read(&archive.find_file(&of).unwrap()).unwrap();
                    let Ok(sector) = Sector::parse(&bytes) else { continue };
                    sectors += 1;
                    vertices += sector.vertices.len();
                    triangles += sector.triangles.len();
                    assert_eq!((&sector.name, sector.min, sector.max), (&info.name, info.min, info.max), "{of}");
                    assert_eq!(sector.looks.len(), structure.looks.len(), "{of}");
                    assert_eq!(sector.prop_sets.len(), structure.prop_sets.len(), "{of}");
                    let inside = |v: &Vertex| {
                        (0..3).all(|k| v.position[k] > info.min[k] - 0.01 && v.position[k] < info.max[k] + 0.01)
                    };
                    assert!(sector.vertices.iter().all(inside), "{of}");
                    let materials = structure.looks.iter().map(|l| l.materials.len()).min().unwrap();
                    assert!(sector.ranges.iter().flat_map(|r| r.material).all(|m| m < materials), "{of}");
                    let first = sector.looks[0].iter().map(|&r| &sector.ranges[r]).filter(|r| r.in_colour_pass());
                    drawn += first.map(|r| r.index_count as usize / 3).sum::<usize>();
                    assert!(sector.portals_out.iter().all(|&p| structure.portals[p as usize].from == i), "{of}");
                    assert!(sector.portals_in.iter().all(|&p| structure.portals[p as usize].to == i), "{of}");
                    assert!(sector.lights.iter().all(|&l| structure.lights[l as usize].sector == i), "{of}");
                }
            }
        }
        eprintln!("{files} files, {} failed; {indexes} structures with {looks} looks, {sectors} sectors", failed.len());
        eprintln!("{vertices} vertices, {triangles} triangles, {drawn} drawn in the colour pass of the first look");
        assert!(failed.is_empty(), "{failed:#?}");
        assert!(indexes > 0);
    }
}
