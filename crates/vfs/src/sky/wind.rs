//! The winds of a `.sky` (`spec/rules/clutter.md` §6): what gusts blow over the ground under it, and how often.
//!
//! The header's descriptor at `0x4A0` (count `u32`, offset `u64`) lists the tracks, whose own offsets count from the
//! 16-aligned end of the list. A key's value is a `WindSpawn.tbl` id and a `Wind.tbl` id (`FUN_1407d27cb`,
//! `FUN_1407d3e5d`).

use super::{align_up_16, u32_at, u64_at, Result, SkyError, HEADER_SIZE};

const WINDS_DESCRIPTOR: usize = 0x4A0;
const TRACK_DESCRIPTOR_SIZE: usize = 24;

/// One kind of gust: `WindSpawn.tbl` says how often it comes and from where, `Wind.tbl` what it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindIds {
    pub spawn: u32,
    pub wind: u32,
}

/// The gusts over the day: from one key's kind to the next's.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WindTrack {
    /// Seconds of the day, ascending.
    pub keys: Vec<u32>,
    pub values: Vec<WindIds>,
}

impl WindTrack {
    /// The kinds at `time`, by their index in [`values`](Self::values), and how strong each blows: the two keys around
    /// it, or one. **PROVISIONAL**: held before the first key and after the last, as the fog's are.
    pub fn at(&self, time: u32) -> Vec<(usize, f32)> {
        let after = self.keys.partition_point(|&k| k <= time);
        match (after.checked_sub(1), self.keys.get(after)) {
            (Some(a), Some(&next)) => {
                let from = self.keys[a];
                let share = (time - from) as f32 / (next - from).max(1) as f32;
                [(a, 1.0 - share), (after, share)].into_iter().filter(|w| w.1 > 0.0).collect()
            }
            (Some(last), None) => vec![(last, 1.0)],
            (None, Some(_)) => vec![(0, 1.0)],
            (None, None) => Vec::new(),
        }
    }
}

pub(super) fn read(bytes: &[u8]) -> Result<Vec<WindTrack>> {
    let count = u32_at(bytes, WINDS_DESCRIPTOR)? as usize;
    if count == 0 {
        return Ok(Vec::new());
    }
    let malformed = || SkyError::Malformed("wind tracks out of bounds".into());
    let add = |a: usize, b: u64| usize::try_from(b).ok().and_then(|b| a.checked_add(b)).ok_or_else(malformed);
    let start = add(HEADER_SIZE, u64_at(bytes, WINDS_DESCRIPTOR + 8)?)?;
    let nested = count
        .checked_mul(TRACK_DESCRIPTOR_SIZE)
        .and_then(|n| start.checked_add(align_up_16(n)))
        .filter(|&end| end <= bytes.len())
        .ok_or_else(malformed)?;
    (0..count)
        .map(|i| {
            let at = start + i * TRACK_DESCRIPTOR_SIZE;
            let keys = u32_at(bytes, at)? as usize;
            let (keys_at, values_at) = (add(nested, u64_at(bytes, at + 8)?)?, add(nested, u64_at(bytes, at + 16)?)?);
            if keys_at.saturating_add(keys.saturating_mul(4)) > bytes.len() {
                return Err(malformed());
            }
            Ok(WindTrack {
                keys: (0..keys).map(|k| u32_at(bytes, keys_at + 4 * k)).collect::<Result<_>>()?,
                values: (0..keys)
                    .map(|k| {
                        let at = add(values_at, 8 * k as u64)?;
                        Ok(WindIds { spawn: u32_at(bytes, at)?, wind: u32_at(bytes, add(at, 4)?)? })
                    })
                    .collect::<Result<_>>()?,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sky(count: u32, offset: u64, tail: &[u32]) -> Vec<u8> {
        let mut b = vec![0u8; HEADER_SIZE];
        b[WINDS_DESCRIPTOR..WINDS_DESCRIPTOR + 4].copy_from_slice(&count.to_le_bytes());
        b[WINDS_DESCRIPTOR + 8..WINDS_DESCRIPTOR + 16].copy_from_slice(&offset.to_le_bytes());
        b.extend(tail.iter().flat_map(|v| v.to_le_bytes()));
        b
    }

    #[test]
    fn tracks_are_read_and_blend_between_their_keys() {
        // One descriptor (24 bytes, padded to 32): two keys at 0, the values at 8.
        let tail = [2, 0, 0, 0, 8, 0, 0, 0, 0, 1000, 1, 2, 3, 4];
        let tracks = read(&sky(1, 0, &tail)).unwrap();
        let ids = |spawn, wind| WindIds { spawn, wind };
        assert_eq!(tracks, [WindTrack { keys: vec![0, 1000], values: vec![ids(1, 2), ids(3, 4)] }]);
        assert_eq!(tracks[0].at(250), [(0, 0.75), (1, 0.25)]);
        assert_eq!(tracks[0].at(0), [(0, 1.0)]);
        assert_eq!(tracks[0].at(5000), [(1, 1.0)]);
        assert!(WindTrack::default().at(5).is_empty());
    }

    #[test]
    fn a_bad_list_is_an_error() {
        assert!(read(&sky(0, u64::MAX, &[])).unwrap().is_empty());
        assert!(read(&sky(1, u64::MAX, &[])).is_err());
        assert!(read(&sky(1000, 0, &[0; 16])).is_err());
        assert!(read(&sky(1, 0, &[u32::MAX, 0, 0, 0, 0, 0, 0, 0])).is_err());
    }
}
