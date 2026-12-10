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

/// One sampled value from a [`SkyModel`]'s time-of-day track: where the model
/// sits on the sky dome (a direction) and the colour it is tinted.
#[derive(Debug, Clone, Copy)]
pub struct SkyModelValue {
    /// Elevation above the horizon, in degrees.
    pub elevation: f32,
    /// Azimuth around the horizon, in degrees.
    pub azimuth: f32,
    /// RGBA tint multiplied into the model's material.
    pub tint: [f32; 4],
}

/// A per-model time-of-day track: direction + tint keyed by second-of-day.
///
/// Times (`keys`) run `0..86400` and wrap, exactly like the game clock. An
/// empty track means the model is placed at identity with a white tint.
#[derive(Debug, Clone, Default)]
pub struct SkyTrack {
    /// Key times in seconds-of-day, ascending.
    pub keys: Vec<u32>,
    /// One value per key.
    pub values: Vec<SkyModelValue>,
}

/// A skybox model reference resolved from a `.sky`.
#[derive(Debug, Clone)]
pub struct SkyModel {
    /// Draw/sort order within the skybox (lower drawn first).
    pub sort_order: u16,
    /// Kind flags (bit `0x1` = celestial billboard sprite, bit `0x2` =
    /// animates with time of day).
    pub kind: u16,
    /// Archive path to the model (`Art\Sky\...\Foo.m3`, backslashes, no prefix).
    pub path: String,
    /// Direction/tint track sampled by time of day.
    pub track: SkyTrack,
}

/// Seconds in a game day; track key times wrap at this value.
pub const SECONDS_PER_DAY: u32 = 86_400;

impl SkyModel {
    /// Sample the track at `time` (seconds-of-day), wrapping across midnight the
    /// way the game clock does. Returns `None` for an empty track (the caller
    /// should leave the model at identity with a white tint).
    pub fn sample(&self, time: u32) -> Option<SkyModelValue> {
        let keys = &self.track.keys;
        let values = &self.track.values;
        match keys.len() {
            0 => None,
            1 => values.first().copied(),
            count => {
                // Mirror of the reference's `SkyTrack.SampleWrapped`.
                let mut passed = 0usize;
                while passed < count && keys[passed] <= time {
                    passed += 1;
                }
                let (previous, now) = if passed > 0 {
                    (passed - 1, time)
                } else {
                    (count - 1, time + SECONDS_PER_DAY)
                };
                let next = if passed == count { 0 } else { passed };
                let numerator = now.wrapping_sub(keys[previous]) as i64;
                let mut denominator = keys[next] as i64 - keys[previous] as i64;
                if previous > next {
                    denominator += SECONDS_PER_DAY as i64;
                }
                let t = if denominator == 0 {
                    0.0
                } else {
                    numerator as f32 / denominator as f32
                };
                Some(lerp_value(values[previous], values[next], t))
            }
        }
    }
}

fn lerp_value(a: SkyModelValue, b: SkyModelValue, t: f32) -> SkyModelValue {
    let l = |x: f32, y: f32| x + (y - x) * t;
    SkyModelValue {
        elevation: l(a.elevation, b.elevation),
        azimuth: l(a.azimuth, b.azimuth),
        tint: [
            l(a.tint[0], b.tint[0]),
            l(a.tint[1], b.tint[1]),
            l(a.tint[2], b.tint[2]),
            l(a.tint[3], b.tint[3]),
        ],
    }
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
/// Offset of the track descriptor within a 48-byte model record.
const MODEL_TRACK_OFFSET: usize = 24;
/// Size of one track value: Direction (elev f32, azim f32, 8 reserved) + Tint rgba.
const MODEL_VALUE_SIZE: usize = 32;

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
            let track = read_track(bytes, nested, r + MODEL_TRACK_OFFSET)?;
            models.push(SkyModel {
                sort_order,
                kind,
                path,
                track,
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

/// Read a model's direction/tint track from the descriptor at `at`
/// (count `u32` at `at`, keys `u64` at `at+8`, values `u64` at `at+16`, both
/// offsets relative to `nested`). An out-of-bounds or empty track yields an
/// empty [`SkyTrack`] rather than an error, so the model still renders.
fn read_track(bytes: &[u8], nested: usize, at: usize) -> Result<SkyTrack> {
    let count = u32_at(bytes, at)? as usize;
    if count == 0 {
        return Ok(SkyTrack::default());
    }
    let keys_off = u64_at(bytes, at + 8)? as usize;
    let values_off = u64_at(bytes, at + 16)? as usize;
    let keys_start = match nested.checked_add(keys_off) {
        Some(v) => v,
        None => return Ok(SkyTrack::default()),
    };
    let values_start = match nested.checked_add(values_off) {
        Some(v) => v,
        None => return Ok(SkyTrack::default()),
    };
    if keys_start + count * 4 > bytes.len()
        || values_start + count * MODEL_VALUE_SIZE > bytes.len()
    {
        return Ok(SkyTrack::default());
    }

    let mut keys = Vec::with_capacity(count);
    let mut values = Vec::with_capacity(count);
    for i in 0..count {
        keys.push(u32_at(bytes, keys_start + i * 4)?);
        let v = values_start + i * MODEL_VALUE_SIZE;
        values.push(SkyModelValue {
            elevation: f32_at(bytes, v)?,
            azimuth: f32_at(bytes, v + 4)?,
            tint: [
                f32_at(bytes, v + 16)?,
                f32_at(bytes, v + 20)?,
                f32_at(bytes, v + 24)?,
                f32_at(bytes, v + 28)?,
            ],
        });
    }
    Ok(SkyTrack { keys, values })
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

fn f32_at(b: &[u8], at: usize) -> Result<f32> {
    b.get(at..at + 4)
        .map(|s| f32::from_le_bytes(s.try_into().unwrap()))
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

    fn model_with(keys: Vec<u32>, elevs: Vec<f32>) -> SkyModel {
        let values = elevs
            .into_iter()
            .map(|e| SkyModelValue {
                elevation: e,
                azimuth: 0.0,
                tint: [1.0, 1.0, 1.0, 1.0],
            })
            .collect();
        SkyModel {
            sort_order: 0,
            kind: 0,
            path: "x".into(),
            track: SkyTrack { keys, values },
        }
    }

    #[test]
    fn single_key_track_samples_constant() {
        let m = model_with(vec![0], vec![42.0]);
        assert_eq!(m.sample(10_000).unwrap().elevation, 42.0);
    }

    #[test]
    fn track_interpolates_and_wraps() {
        // Keys at 06:00 (elev 0) and 18:00 (elev 90).
        let m = model_with(vec![21_600, 64_800], vec![0.0, 90.0]);
        // Noon is halfway between the two keys.
        let noon = m.sample(43_200).unwrap().elevation;
        assert!((noon - 45.0).abs() < 1e-3, "noon elevation {noon}");
        // Midnight wraps from the last key (90) back to the first (0): 06:00 of
        // 24h span means a 12h gap plus 6h = t = 0.5 → 45 between 90 and 0.
        let midnight = m.sample(0).unwrap().elevation;
        assert!((midnight - 45.0).abs() < 1e-3, "midnight elevation {midnight}");
    }
}
