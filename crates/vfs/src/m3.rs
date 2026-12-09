//! Loader for WildStar's **M3** model format (`.m3`).
//!
//! An M3 file is a fixed `0x630`-byte header of *slot descriptors* followed by
//! packed record tables. Each slot descriptor is a `u32` count at the slot
//! offset and an `i64` byte offset at `slot + 8`, measured from a *nested* base
//! (usually the end of the header, or the end of a record table for data that
//! records point at). This loader extracts the pieces a renderer needs — the
//! vertex/index geometry, the submeshes, and the material-to-texture links —
//! and skips the skeleton, animation, particle and lighting tables.
//!
//! The on-disk magic is the four bytes `LDOM` (`0x4D4F444C` read little-endian)
//! and the only supported version is `100`.
//!
//! Format knowledge was reconstructed from WildStar's own files; see
//! `ARCHIVE_FORMAT.md` for the container the models live in.

use std::convert::TryInto;

/// A decoded M3 model: one shared vertex/index buffer carved into submeshes,
/// each pointing at a material, each material pointing at textures by path.
#[derive(Debug, Clone)]
pub struct Model {
    /// Interleaved, fully decoded vertices (position / normal / uv).
    pub vertices: Vec<Vertex>,
    /// Triangle indices into [`vertices`](Self::vertices), as stored in the file
    /// (counter-clockwise front faces; three per triangle).
    pub indices: Vec<u32>,
    /// Draw ranges, one per submesh.
    pub submeshes: Vec<Submesh>,
    /// Materials, referenced by [`Submesh::material`].
    pub materials: Vec<Material>,
    /// Textures, referenced by [`MaterialLayer`] texture indices.
    pub textures: Vec<TextureRef>,
    /// Axis-aligned bounding box minimum (model space), if the file carries one.
    pub aabb_min: [f32; 3],
    /// Axis-aligned bounding box maximum (model space), if the file carries one.
    pub aabb_max: [f32; 3],
}

/// A single decoded vertex.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv0: [f32; 2],
    pub uv1: [f32; 2],
}

/// A contiguous slice of the index buffer drawn with one material.
#[derive(Debug, Clone, Copy)]
pub struct Submesh {
    pub start_index: u32,
    pub index_count: u32,
    pub start_vertex: u32,
    pub vertex_count: u32,
    /// Index into [`Model::materials`], or `None` when out of range.
    pub material: Option<usize>,
}

/// A material: an ordered list of layers. Layer 0 carries the diffuse texture.
#[derive(Debug, Clone)]
pub struct Material {
    pub layers: Vec<MaterialLayer>,
    pub type_id: u32,
    pub flags: u32,
    pub blend: u32,
}

impl Material {
    /// Index into [`Model::textures`] for this material's diffuse (albedo) map.
    pub fn diffuse_texture(&self) -> Option<usize> {
        self.layers.first().and_then(|l| l.texture_a)
    }
}

/// One layer of a material. `texture_a` is the colour/albedo map, `texture_b`
/// the normal map, each an index into [`Model::textures`] or `None`.
#[derive(Debug, Clone, Copy)]
pub struct MaterialLayer {
    pub texture_a: Option<usize>,
    pub texture_b: Option<usize>,
}

/// A texture reference: an archive-qualified path and an optional substitution
/// slot (`0xFFFF` means "not substitutable", surfaced here as `None`).
#[derive(Debug, Clone)]
pub struct TextureRef {
    pub slot: Option<u16>,
    pub path: String,
}

/// Errors produced while parsing an M3 file.
#[derive(Debug, thiserror::Error)]
pub enum M3Error {
    #[error("too short to be an M3 file ({0} bytes)")]
    TooShort(usize),
    #[error("not an M3 model (missing LDOM signature)")]
    BadSignature,
    #[error("unsupported M3 version {0}")]
    BadVersion(u32),
    #[error("{0}")]
    Malformed(String),
}

type Result<T> = std::result::Result<T, M3Error>;

const HEADER_SIZE: usize = 0x630;
const MAGIC: u32 = 0x4D4F_444C; // "LDOM"
const VERSION: u32 = 100;
const SLOT_COUNT: usize = 11;

// Vertex slot indices (mask bit positions / field array indices).
const SLOT_POSITION: usize = 0;
const SLOT_NORMAL: usize = 2;
const SLOT_UV0: usize = 8;
const SLOT_UV1: usize = 9;

// Header slot offsets.
const SLOT_TEXTURES: usize = 0x1C0;
const SLOT_MATERIALS: usize = 0x1F0;
const SLOT_GEOMETRY: usize = 0x250;
const HEADER_AABB_MIN: usize = 0x390;
const HEADER_AABB_MAX: usize = 0x3A0;

// Record sizes.
const GEOMETRY_RECORD_SIZE: usize = 200;
const SUBMESH_RECORD_SIZE: usize = 112;
const TEXTURE_RECORD_SIZE: usize = 32;
const MATERIAL_RECORD_SIZE: usize = 48;
const MATERIAL_LAYER_SIZE: usize = 296;

// Field offsets inside a geometry record.
const GEO_VERTEX_COUNT: usize = 0x18;
const GEO_STRIDE: usize = 0x1C;
const GEO_SLOT_MASK: usize = 0x1E;
const GEO_TYPES: usize = 0x20;
const GEO_OFFSETS: usize = 0x2B;
const GEO_VERTEX_BLOB: usize = 0x38;
const GEO_INDEX_COUNT: usize = 0x68;
const GEO_INDEX_SIZE: usize = 0x6C;
const GEO_INDEX_BLOB: usize = 0x70;
const GEO_SUBMESHES: usize = 0x80;

const NO_TEXTURE_SLOT: u16 = 0xFFFF;

/// Vertex field encodings (`M3FieldType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FieldType {
    Float3,
    Fixed3,
    PackedOct2,
    Bytes4,
    Half2,
    Other(u8),
}

impl FieldType {
    fn from_u8(v: u8) -> Self {
        match v {
            1 => FieldType::Float3,
            2 => FieldType::Fixed3,
            3 => FieldType::PackedOct2,
            4 => FieldType::Bytes4,
            5 => FieldType::Half2,
            other => FieldType::Other(other),
        }
    }
}

#[derive(Clone, Copy)]
struct Field {
    ty: FieldType,
    /// Byte offset within a vertex, or `None` when the field is absent.
    offset: Option<usize>,
}

const POSITION_SCALE: f32 = 1.0 / 1024.0;
const WEIGHT_SCALE: f32 = 1.0 / 255.0;

impl Model {
    /// Parse an M3 model from its raw file bytes.
    pub fn parse(bytes: &[u8]) -> Result<Model> {
        if bytes.len() < HEADER_SIZE {
            return Err(M3Error::TooShort(bytes.len()));
        }
        if u32_at(bytes, 0)? != MAGIC {
            return Err(M3Error::BadSignature);
        }
        let version = u32_at(bytes, 4)?;
        if version != VERSION {
            return Err(M3Error::BadVersion(version));
        }

        let textures = read_textures(bytes)?;
        let materials = read_materials(bytes)?;

        let mut aabb_min = [0.0f32; 3];
        let mut aabb_max = [0.0f32; 3];
        for c in 0..3 {
            aabb_min[c] = f32_at(bytes, HEADER_AABB_MIN + c * 4)?;
            aabb_max[c] = f32_at(bytes, HEADER_AABB_MAX + c * 4)?;
        }

        let geometry_count = u32_at(bytes, SLOT_GEOMETRY)? as usize;
        let (vertices, indices, submeshes) = if geometry_count == 0 {
            (Vec::new(), Vec::new(), Vec::new())
        } else {
            read_geometry(bytes, materials.len())?
        };

        Ok(Model {
            vertices,
            indices,
            submeshes,
            materials,
            textures,
            aabb_min,
            aabb_max,
        })
    }

    /// Triangle count across every submesh.
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }
}

/// Resolve a slot descriptor at `descriptor` relative to `nested`, returning
/// `(count, data_start)` and verifying `count * element_size` stays in bounds.
fn resolve_array(
    bytes: &[u8],
    descriptor: usize,
    nested: usize,
    element_size: usize,
) -> Result<(usize, usize)> {
    let raw_count = u32_at(bytes, descriptor)? as usize;
    let relative = i64_at(bytes, descriptor + 8)?;
    if relative < 0 {
        return Err(M3Error::Malformed(format!(
            "negative array offset at 0x{descriptor:X}"
        )));
    }
    let start = nested
        .checked_add(relative as usize)
        .ok_or_else(|| M3Error::Malformed("array offset overflow".into()))?;
    let byte_count = raw_count
        .checked_mul(element_size)
        .ok_or_else(|| M3Error::Malformed("array size overflow".into()))?;
    if start > bytes.len() || byte_count > bytes.len() - start {
        return Err(M3Error::Malformed(format!(
            "array at 0x{descriptor:X} runs past end of file"
        )));
    }
    Ok((raw_count, start))
}

fn align_up_16(v: usize) -> usize {
    (v + 15) & !15
}

fn read_textures(bytes: &[u8]) -> Result<Vec<TextureRef>> {
    let count = u32_at(bytes, SLOT_TEXTURES)? as usize;
    if count == 0 {
        return Ok(Vec::new());
    }
    let offset = i64_at(bytes, SLOT_TEXTURES + 8)?;
    if offset < 0 {
        return Ok(Vec::new());
    }
    let data = HEADER_SIZE + offset as usize;
    if data + count * TEXTURE_RECORD_SIZE > bytes.len() {
        return Err(M3Error::Malformed("texture table out of bounds".into()));
    }
    let nested = data + align_up_16(count * TEXTURE_RECORD_SIZE);

    let mut textures = Vec::with_capacity(count);
    for i in 0..count {
        let r = data + i * TEXTURE_RECORD_SIZE;
        let slot = u16_at(bytes, r)?;
        let path = read_utf16(bytes, nested, r + 0x10)?;
        textures.push(TextureRef {
            slot: (slot != NO_TEXTURE_SLOT).then_some(slot),
            path,
        });
    }
    Ok(textures)
}

fn read_materials(bytes: &[u8]) -> Result<Vec<Material>> {
    let count = u32_at(bytes, SLOT_MATERIALS)? as usize;
    if count == 0 {
        return Ok(Vec::new());
    }
    let offset = i64_at(bytes, SLOT_MATERIALS + 8)?;
    if offset < 0 {
        return Ok(Vec::new());
    }
    let data = HEADER_SIZE + offset as usize;
    if data + count * MATERIAL_RECORD_SIZE > bytes.len() {
        return Err(M3Error::Malformed("material table out of bounds".into()));
    }
    let nested = data + align_up_16(count * MATERIAL_RECORD_SIZE);

    let mut materials = Vec::with_capacity(count);
    for i in 0..count {
        let r = data + i * MATERIAL_RECORD_SIZE;
        let type_id = u32_at(bytes, r + 0x08)?;
        let flags = u32_at(bytes, r + 0x0C)?;
        let blend = u32_at(bytes, r + 0x14)?;

        let layer_count = u32_at(bytes, r + 0x20)? as usize;
        let layer_offset = i64_at(bytes, r + 0x28)?;
        let mut layers = Vec::new();
        if layer_count > 0 && layer_offset >= 0 {
            let layers_at = nested + layer_offset as usize;
            if layers_at + layer_count * MATERIAL_LAYER_SIZE <= bytes.len() {
                for k in 0..layer_count {
                    let l = layers_at + k * MATERIAL_LAYER_SIZE;
                    let a = u16_at(bytes, l)?;
                    let b = u16_at(bytes, l + 2)?;
                    layers.push(MaterialLayer {
                        texture_a: texture_index(a),
                        texture_b: texture_index(b),
                    });
                }
            }
        }

        materials.push(Material {
            layers,
            type_id,
            flags,
            blend,
        });
    }
    Ok(materials)
}

/// A layer's texture reference is a `u16` index; `0xFFFF` means "none".
fn texture_index(v: u16) -> Option<usize> {
    (v != NO_TEXTURE_SLOT).then_some(v as usize)
}

fn read_geometry(
    bytes: &[u8],
    material_count: usize,
) -> Result<(Vec<Vertex>, Vec<u32>, Vec<Submesh>)> {
    let (geometry_count, geometry) =
        resolve_array(bytes, SLOT_GEOMETRY, HEADER_SIZE, GEOMETRY_RECORD_SIZE)?;
    if geometry_count == 0 {
        return Ok((Vec::new(), Vec::new(), Vec::new()));
    }
    // WildStar models used here carry a single geometry record.
    let nested = geometry + align_up_16(GEOMETRY_RECORD_SIZE * geometry_count);
    if nested > bytes.len() {
        return Err(M3Error::Malformed("geometry nested base out of bounds".into()));
    }

    let vertex_count = u32_at(bytes, geometry + GEO_VERTEX_COUNT)? as usize;
    let index_count = u32_at(bytes, geometry + GEO_INDEX_COUNT)? as usize;
    let stride = bytes[geometry + GEO_STRIDE] as usize;
    let index_width = bytes[geometry + GEO_INDEX_SIZE] as usize;
    let mask = u16_at(bytes, geometry + GEO_SLOT_MASK)? as usize;

    // Some models (sky placeholders, metadata-only props) carry a geometry
    // record with no vertices. That's a valid empty mesh, not a parse error.
    if vertex_count == 0 || stride == 0 || mask == 0 {
        return Ok((Vec::new(), Vec::new(), Vec::new()));
    }

    // Decode the vertex field table from the slot mask.
    let mut fields = [Field {
        ty: FieldType::Other(0),
        offset: None,
    }; SLOT_COUNT];
    for slot in 0..SLOT_COUNT {
        if mask & (1 << slot) != 0 {
            fields[slot] = Field {
                ty: FieldType::from_u8(bytes[geometry + GEO_TYPES + slot]),
                offset: Some(bytes[geometry + GEO_OFFSETS + slot] as usize),
            };
        }
    }
    // When only one UV stream is present but two are requested, alias UV1 to UV0.
    if mask & 0x300 == 0x100 {
        fields[SLOT_UV1] = fields[SLOT_UV0];
    }

    if fields[SLOT_POSITION].offset.is_none() {
        return Err(M3Error::Malformed("vertex format declares no position".into()));
    }

    let (vertex_bytes, vertex_data) = resolve_array(bytes, geometry + GEO_VERTEX_BLOB, nested, 1)?;
    let (index_bytes, index_data) = resolve_array(bytes, geometry + GEO_INDEX_BLOB, nested, 1)?;

    if stride == 0 || vertex_count * stride > vertex_bytes {
        return Err(M3Error::Malformed("vertices do not fit the vertex blob".into()));
    }
    if index_count != 0 && index_width != 2 && index_width != 4 {
        return Err(M3Error::Malformed("index width is neither 2 nor 4".into()));
    }
    if index_count * index_width > index_bytes {
        return Err(M3Error::Malformed("indices do not fit the index blob".into()));
    }

    // Decode every vertex once into the shared buffer.
    let pos = fields[SLOT_POSITION];
    let normal = fields[SLOT_NORMAL];
    let uv0 = fields[SLOT_UV0];
    let uv1 = fields[SLOT_UV1];

    let mut vertices = Vec::with_capacity(vertex_count);
    for i in 0..vertex_count {
        let v = &bytes[vertex_data + i * stride..vertex_data + (i + 1) * stride];
        let position = read_position(v, pos)?;
        let n = match normal.offset {
            Some(o) => decode_oct(v, o),
            None => [0.0, 1.0, 0.0],
        };
        let t0 = match uv0.offset {
            Some(o) => read_half2(v, o),
            None => [0.0, 0.0],
        };
        let t1 = match uv1.offset {
            Some(o) => read_half2(v, o),
            None => t0,
        };
        vertices.push(Vertex {
            position,
            normal: n,
            uv0: t0,
            uv1: t1,
        });
    }

    // Decode the index buffer.
    let mut indices = Vec::with_capacity(index_count);
    for i in 0..index_count {
        let at = index_data + i * index_width;
        let idx = if index_width == 2 {
            u16_at(bytes, at)? as u32
        } else {
            u32_at(bytes, at)?
        };
        indices.push(idx);
    }

    // Decode submeshes (draw ranges + material link).
    let (submesh_count, submesh_data) =
        resolve_array(bytes, geometry + GEO_SUBMESHES, nested, SUBMESH_RECORD_SIZE)?;
    let mut submeshes = Vec::with_capacity(submesh_count);
    for i in 0..submesh_count {
        let r = submesh_data + i * SUBMESH_RECORD_SIZE;
        let material_raw = i16_at(bytes, r + 0x16)?;
        let material = if material_raw >= 0 && (material_raw as usize) < material_count {
            Some(material_raw as usize)
        } else {
            None
        };
        submeshes.push(Submesh {
            start_index: u32_at(bytes, r)?,
            start_vertex: u32_at(bytes, r + 0x04)?,
            index_count: u32_at(bytes, r + 0x08)?,
            vertex_count: u32_at(bytes, r + 0x0C)?,
            material,
        });
    }

    // Fall back to a single whole-buffer submesh if the file declares none.
    if submeshes.is_empty() && index_count >= 3 {
        submeshes.push(Submesh {
            start_index: 0,
            index_count: index_count as u32,
            start_vertex: 0,
            vertex_count: vertex_count as u32,
            material: None,
        });
    }

    Ok((vertices, indices, submeshes))
}

fn read_position(vertex: &[u8], field: Field) -> Result<[f32; 3]> {
    let at = field
        .offset
        .ok_or_else(|| M3Error::Malformed("missing position offset".into()))?;
    match field.ty {
        FieldType::Float3 => Ok([
            f32_at(vertex, at)?,
            f32_at(vertex, at + 4)?,
            f32_at(vertex, at + 8)?,
        ]),
        // Fixed3 (and any other encoding we treat as fixed): int16 * 1/1024.
        _ => Ok([
            i16_at(vertex, at)? as f32 * POSITION_SCALE,
            i16_at(vertex, at + 2)? as f32 * POSITION_SCALE,
            i16_at(vertex, at + 4)? as f32 * POSITION_SCALE,
        ]),
    }
}

fn read_half2(vertex: &[u8], at: usize) -> [f32; 2] {
    [
        half_to_f32(u16_le(vertex, at)),
        half_to_f32(u16_le(vertex, at + 2)),
    ]
}

/// Decode an octahedron-packed unit normal (two bytes).
fn decode_oct(vertex: &[u8], at: usize) -> [f32; 3] {
    let mut u = vertex[at] as f32 * WEIGHT_SCALE * 2.0 - 1.0;
    let mut v = vertex[at + 1] as f32 * WEIGHT_SCALE * 2.0 - 1.0;
    let z = 1.0 - (u.abs() + v.abs());
    if z < 0.0 {
        let su = if u >= 0.0 { 1.0 } else { -1.0 };
        let sv = if v >= 0.0 { 1.0 } else { -1.0 };
        let folded = su * (1.0 - v.abs());
        v = sv * (1.0 - u.abs());
        u = folded;
    }
    let len = (u * u + v * v + z * z).sqrt();
    if len > 0.0 {
        [u / len, v / len, z / len]
    } else {
        [0.0, 1.0, 0.0]
    }
}

/// Read a UTF-16LE string from a slot descriptor at `array_at` relative to
/// `nested`, trimming at the first NUL.
fn read_utf16(bytes: &[u8], nested: usize, array_at: usize) -> Result<String> {
    let count = u32_at(bytes, array_at)? as usize;
    let offset = i64_at(bytes, array_at + 8)?;
    if count == 0 || offset < 0 {
        return Ok(String::new());
    }
    let data = nested + offset as usize;
    if data + count * 2 > bytes.len() {
        return Ok(String::new());
    }
    let mut units = Vec::with_capacity(count);
    for i in 0..count {
        let u = u16_le(bytes, data + i * 2);
        if u == 0 {
            break;
        }
        units.push(u);
    }
    Ok(String::from_utf16_lossy(&units))
}

// --- IEEE-754 half-precision -> single ---------------------------------------

fn half_to_f32(h: u16) -> f32 {
    let sign = (h >> 15) & 1;
    let exp = (h >> 10) & 0x1F;
    let mant = h & 0x3FF;
    let sign_f = if sign == 1 { -1.0 } else { 1.0 };
    match exp {
        0 => sign_f * (mant as f32) * 2f32.powi(-24),
        0x1F => {
            if mant == 0 {
                sign_f * f32::INFINITY
            } else {
                f32::NAN
            }
        }
        _ => sign_f * (1.0 + mant as f32 / 1024.0) * 2f32.powi(exp as i32 - 15),
    }
}

// --- little-endian readers ----------------------------------------------------

fn u16_le(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn u16_at(b: &[u8], at: usize) -> Result<u16> {
    b.get(at..at + 2)
        .map(|s| u16::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| M3Error::Malformed(format!("read past end at 0x{at:X}")))
}

fn i16_at(b: &[u8], at: usize) -> Result<i16> {
    b.get(at..at + 2)
        .map(|s| i16::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| M3Error::Malformed(format!("read past end at 0x{at:X}")))
}

fn u32_at(b: &[u8], at: usize) -> Result<u32> {
    b.get(at..at + 4)
        .map(|s| u32::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| M3Error::Malformed(format!("read past end at 0x{at:X}")))
}

fn i64_at(b: &[u8], at: usize) -> Result<i64> {
    b.get(at..at + 8)
        .map(|s| i64::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| M3Error::Malformed(format!("read past end at 0x{at:X}")))
}

fn f32_at(b: &[u8], at: usize) -> Result<f32> {
    b.get(at..at + 4)
        .map(|s| f32::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| M3Error::Malformed(format!("read past end at 0x{at:X}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_decode_matches_known_values() {
        assert_eq!(half_to_f32(0x0000), 0.0);
        assert_eq!(half_to_f32(0x3C00), 1.0);
        assert_eq!(half_to_f32(0x4000), 2.0);
        assert_eq!(half_to_f32(0xC000), -2.0);
        assert_eq!(half_to_f32(0x3800), 0.5);
    }

    #[test]
    fn oct_decode_cardinal_directions() {
        // (128,128) -> near +Z up
        let n = decode_oct(&[128, 128], 0);
        assert!(n[2] > 0.99, "expected +Z, got {n:?}");
    }

    #[test]
    fn rejects_short_and_bad_signature() {
        assert!(matches!(Model::parse(&[0u8; 8]), Err(M3Error::TooShort(_))));
        let mut buf = vec![0u8; HEADER_SIZE];
        buf[0] = b'X';
        assert!(matches!(Model::parse(&buf), Err(M3Error::BadSignature)));
    }

    #[test]
    fn accepts_empty_geometry_header() {
        // Valid signature + version, all tables empty -> an empty model.
        let mut buf = vec![0u8; HEADER_SIZE];
        buf[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        buf[4..8].copy_from_slice(&VERSION.to_le_bytes());
        let model = Model::parse(&buf).expect("empty model parses");
        assert!(model.vertices.is_empty());
        assert!(model.submeshes.is_empty());
    }
}
