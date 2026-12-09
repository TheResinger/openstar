//! Minimal loader for WildStar's **sky** format (`.sky`).
//!
//! A `.sky` describes a skybox: a set of model references (dome/box/planet/
//! nebula meshes drawn around the camera) plus time-of-day lighting, fog and
//! cloud tracks. This loader reads just the part the renderer needs right now —
//! the **model list** — where each entry is an archive path to an `.m3` plus a
//! sort order and kind. The rest of the header (lighting, tracks) is left for
//! later.
//!
//! On-disk magic is the four bytes `YKSX` (`0x58534B59` read little-endian),
//! version 16, with a fixed `0x4C0`-byte header. Ported from the Ham Sandwich
//! reference (`WildStar/Sky/SkyFile.cs`); only the format knowledge is reused.

use std::convert::TryInto;

/// A skybox model reference resolved from a `.sky`.
#[derive(Debug, Clone)]
pub struct SkyModel {
    /// Draw/sort order within the skybox (lower drawn first).
    pub sort_order: u16,
    /// Kind flags (bit `0x2` = animates with time of day).
    pub kind: u16,
    /// Archive path to the model (`Art\Sky\...\Foo.m3`, backslashes, no prefix).
    pub path: String,
}

/// The parsed parts of a `.sky` this crate understands.
#[derive(Debug, Clone)]
pub struct Sky {
    pub models: Vec<SkyModel>,
}

/// Errors produced while parsing a `.sky` file.
#[derive(Debug, thiserror::Error)]
pub enum SkyError {
    #[error("too short to be a sky file ({0} bytes)")]
    TooShort(usize),
    #[error("not a sky file (missing YKSX signature)")]
    BadSignature,
    #[error("unsupported sky version {0}")]
    BadVersion(u32),
    #[error("{0}")]
    Malformed(String),
}

type Result<T> = std::result::Result<T, SkyError>;

const MAGIC: u32 = 0x5853_4B59; // "YKSX"
const VERSION: u32 = 16;
const HEADER_SIZE: usize = 0x4C0;
const MODELS_DESCRIPTOR: usize = 744;
const MODEL_RECORD_SIZE: usize = 48;

impl Sky {
    /// Parse the model list from a `.sky` file's bytes.
    pub fn parse(bytes: &[u8]) -> Result<Sky> {
        if bytes.len() < HEADER_SIZE {
            return Err(SkyError::TooShort(bytes.len()));
        }
        if u32_at(bytes, 0)? != MAGIC {
            return Err(SkyError::BadSignature);
        }
        let version = u32_at(bytes, 4)?;
        if version != VERSION {
            return Err(SkyError::BadVersion(version));
        }

        let models = read_models(bytes)?;
        Ok(Sky { models })
    }
}

fn read_models(bytes: &[u8]) -> Result<Vec<SkyModel>> {
    let count = u32_at(bytes, MODELS_DESCRIPTOR)? as usize;
    if count == 0 {
        return Ok(Vec::new());
    }
    let offset = u64_at(bytes, MODELS_DESCRIPTOR + 8)? as usize;
    let start = HEADER_SIZE
        .checked_add(offset)
        .ok_or_else(|| SkyError::Malformed("model offset overflow".into()))?;
    let table_len = count
        .checked_mul(MODEL_RECORD_SIZE)
        .ok_or_else(|| SkyError::Malformed("model table overflow".into()))?;
    if start + table_len > bytes.len() {
        return Err(SkyError::Malformed("model table out of bounds".into()));
    }
    // Strings referenced by the records live after the (16-aligned) table.
    let nested = start + align_up_16(table_len);

    let mut models = Vec::with_capacity(count);
    for i in 0..count {
        let r = start + i * MODEL_RECORD_SIZE;
        let sort_order = u16_at(bytes, r)?;
        let kind = u16_at(bytes, r + 2)?;
        let path = read_utf16(bytes, nested, r + 8)?;
        if !path.is_empty() {
            models.push(SkyModel {
                sort_order,
                kind,
                path,
            });
        }
    }
    // Draw back-to-front: lower sort order first.
    models.sort_by_key(|m| m.sort_order);
    Ok(models)
}

fn align_up_16(v: usize) -> usize {
    (v + 15) & !15
}

/// Read a UTF-16LE string from an array descriptor at `at` (count `u32` at `at`,
/// `u64` offset at `at + 8`) relative to `nested`, trimmed at the first NUL.
fn read_utf16(bytes: &[u8], nested: usize, at: usize) -> Result<String> {
    let count = u32_at(bytes, at)? as usize;
    if count == 0 {
        return Ok(String::new());
    }
    let offset = u64_at(bytes, at + 8)? as usize;
    let data = nested
        .checked_add(offset)
        .ok_or_else(|| SkyError::Malformed("string offset overflow".into()))?;
    if data + count * 2 > bytes.len() {
        return Ok(String::new());
    }
    let mut units = Vec::with_capacity(count);
    for i in 0..count {
        let u = u16::from_le_bytes([bytes[data + i * 2], bytes[data + i * 2 + 1]]);
        if u == 0 {
            break;
        }
        units.push(u);
    }
    Ok(String::from_utf16_lossy(&units))
}

fn u16_at(b: &[u8], at: usize) -> Result<u16> {
    b.get(at..at + 2)
        .map(|s| u16::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| SkyError::Malformed(format!("read past end at 0x{at:X}")))
}

fn u32_at(b: &[u8], at: usize) -> Result<u32> {
    b.get(at..at + 4)
        .map(|s| u32::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| SkyError::Malformed(format!("read past end at 0x{at:X}")))
}

fn u64_at(b: &[u8], at: usize) -> Result<u64> {
    b.get(at..at + 8)
        .map(|s| u64::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| SkyError::Malformed(format!("read past end at 0x{at:X}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_short_and_bad_signature() {
        assert!(matches!(Sky::parse(&[0u8; 8]), Err(SkyError::TooShort(_))));
        let mut buf = vec![0u8; HEADER_SIZE];
        buf[0] = b'X';
        assert!(matches!(Sky::parse(&buf), Err(SkyError::BadSignature)));
    }

    #[test]
    fn accepts_empty_model_list() {
        let mut buf = vec![0u8; HEADER_SIZE];
        buf[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        buf[4..8].copy_from_slice(&VERSION.to_le_bytes());
        // models count at 744 left zero
        let sky = Sky::parse(&buf).expect("empty sky parses");
        assert!(sky.models.is_empty());
    }
}
