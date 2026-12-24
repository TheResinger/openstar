//! What a `.sky` says of its clouds (`spec/rules/clouds.md`): which set of cloud models drifts over (rows of
//! `SkyCloudSet.tbl`), how much of them shows, and the colours their shader looks up.

use super::fog::{GRADIENT_VALUE_SIZE, FOG_BANDS};
use super::*;

/// Header offset of the track of cloud sets: counts and offsets like the others', a `u32` a key.
const SETS_DESCRIPTOR: usize = 0x310;
/// Header offset of the clouds' opacity.
const OPACITY_DESCRIPTOR: usize = 0x328;
/// Header offset of the fourth lighting block's gradient (the block's `+0x80`), whose bands are the clouds' ramp.
const RAMP_DESCRIPTOR: usize = 0x270;

/// Colours in a ramp.
pub const RAMP_COLOURS: usize = FOG_BANDS;

/// A sky's cloud tracks.
#[derive(Debug, Clone, Default)]
pub struct CloudTracks {
    /// Seconds of the day, ascending.
    pub set_keys: Vec<u32>,
    /// A `SkyCloudSet.tbl` id for each, 0 for no clouds.
    pub sets: Vec<u32>,
    pub opacity: FloatTrack,
    pub ramp: FloatTrack,
}

/// The cloud sets a sky draws from at one time of day.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CloudSets {
    pub from: u32,
    /// The next one, which a cloud is taken from with probability `turn`.
    pub to: u32,
    pub turn: f32,
}

/// How the clouds are lit and coloured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CloudLight {
    /// The fourth lighting block's SH.
    pub sh: ShRgb,
    /// The colours their textures' red channel looks up.
    pub ramp: [[f32; 4]; RAMP_COLOURS],
    pub opacity: f32,
}

impl CloudTracks {
    pub(super) fn read(bytes: &[u8]) -> Result<CloudTracks> {
        let count = u32_at(bytes, SETS_DESCRIPTOR)? as usize;
        let column = |at: usize| -> Result<Vec<u32>> {
            if count == 0 {
                return Ok(Vec::new());
            }
            let start = HEADER_SIZE + u64_at(bytes, at)? as usize;
            (0..count).map(|i| u32_at(bytes, start + 4 * i)).collect()
        };
        Ok(CloudTracks {
            set_keys: column(SETS_DESCRIPTOR + 8)?,
            sets: column(SETS_DESCRIPTOR + 16)?,
            opacity: read_float_track(bytes, HEADER_SIZE, OPACITY_DESCRIPTOR, 4)?,
            ramp: read_float_track(bytes, HEADER_SIZE, RAMP_DESCRIPTOR, GRADIENT_VALUE_SIZE)?,
        })
    }

    /// The sets at `time` (seconds of day), wrapping across midnight (`FUN_1407d5f20`); `None` without the track.
    pub fn sets(&self, time: u32) -> Option<CloudSets> {
        let (previous, next, turn) = wrapped_segment(&self.set_keys, time)?;
        Some(CloudSets { from: self.sets[previous], to: self.sets[next], turn })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sets_change_over_the_day_and_across_midnight() {
        let mut buf = vec![0u8; HEADER_SIZE];
        buf[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        buf[4..8].copy_from_slice(&VERSION.to_le_bytes());
        assert_eq!(Sky::parse(&buf).unwrap().clouds.sets(0), None);
        buf[SETS_DESCRIPTOR..SETS_DESCRIPTOR + 4].copy_from_slice(&2u32.to_le_bytes());
        buf[SETS_DESCRIPTOR + 16..SETS_DESCRIPTOR + 24].copy_from_slice(&8u64.to_le_bytes());
        for v in [21_600u32, 64_800, 1, 2] {
            buf.extend(v.to_le_bytes());
        }
        let clouds = Sky::parse(&buf).unwrap().clouds;
        assert_eq!(clouds.sets(43_200), Some(CloudSets { from: 1, to: 2, turn: 0.5 }));
        assert_eq!(clouds.sets(0), Some(CloudSets { from: 2, to: 1, turn: 0.5 }));
        assert_eq!(clouds.sets(64_800), Some(CloudSets { from: 2, to: 1, turn: 0.0 }));
    }
}
