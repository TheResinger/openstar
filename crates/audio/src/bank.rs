//! A sound bank (`.bnk`): tagged chunks (`FUN_14083f1f0`). `BKHD` has the version and the bank's ID, `DIDX` and `DATA`
//! the media inside it, `HIRC` its objects ([`crate::hirc`]), and `STMG` (only in `Init.bnk`) the global settings.

use std::collections::HashMap;

use crate::hirc::{Object, Reader};
use crate::{malformed, Result};

/// The version the client's banks have.
const VERSION: u32 = 88;

/// What `STMG` sets (`FUN_140841040`), as far as we use it.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct GlobalSettings {
    /// The game parameters' values until the game sets them.
    pub parameters: HashMap<u32, f32>,
    /// How long each state group takes from one state to another.
    pub state_times: HashMap<u32, StateTimes>,
    /// The switch groups a game parameter sets.
    pub followers: HashMap<u32, Follower>,
}

/// A switch group that follows a game parameter: its switch goes by where the parameter's value is.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Follower {
    pub parameter: u32,
    /// From which value on each switch is set, rising.
    pub steps: Vec<(f32, u32)>,
}

impl Follower {
    pub fn switch(&self, value: f32) -> Option<u32> {
        self.steps.iter().rfind(|s| s.0 <= value).or(self.steps.first()).map(|s| s.1)
    }
}

/// How long a state group takes to change, in milliseconds.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct StateTimes {
    pub default: u32,
    /// From one state, to another, and the time that takes.
    pub between: Vec<(u32, u32, u32)>,
}

impl StateTimes {
    pub fn time(&self, from: u32, to: u32) -> u32 {
        self.between.iter().find(|t| (t.0, t.1) == (from, to)).map_or(self.default, |t| t.2)
    }
}

#[derive(Default)]
pub struct Bank {
    pub id: u32,
    /// Media ID to its range of the file.
    pub media: HashMap<u32, std::ops::Range<usize>>,
    pub objects: Vec<(u32, Object)>,
    /// Objects that could not be read (each logged).
    pub bad_objects: usize,
    pub settings: Option<GlobalSettings>,
}

impl Bank {
    pub fn parse(file: &[u8]) -> Result<Bank> {
        let mut bank = Bank::default();
        let mut index: Vec<[u32; 3]> = Vec::new();
        let mut version = None;
        let mut r = Reader::new(file);
        while r.remaining() >= 8 {
            let tag = r.u32().unwrap_or_default().to_le_bytes();
            let size = r.u32().unwrap_or_default() as usize;
            let start = r.position();
            let bytes = r.bytes(size).ok_or_else(|| malformed("a chunk runs past the bank's end"))?;
            let mut chunk = Reader::new(bytes);
            let short = || malformed(format!("short {} chunk", String::from_utf8_lossy(&tag)));
            match &tag {
                b"BKHD" => {
                    version = chunk.u32();
                    if version != Some(VERSION) {
                        return Err(malformed(format!("bank version {version:?}, not {VERSION}")));
                    }
                    bank.id = chunk.u32().ok_or_else(short)?;
                }
                b"DIDX" => {
                    while let (Some(id), Some(offset), Some(length)) = (chunk.u32(), chunk.u32(), chunk.u32()) {
                        index.push([id, offset, length]);
                    }
                }
                b"DATA" => {
                    for [id, offset, length] in index.drain(..) {
                        let (offset, length) = (offset as usize, length as usize);
                        if offset + length > size {
                            return Err(malformed(format!("media {id} runs past the DATA chunk")));
                        }
                        bank.media.insert(id, start + offset..start + offset + length);
                    }
                }
                b"HIRC" => {
                    for _ in 0..chunk.u32().ok_or_else(short)? {
                        let kind = chunk.u8().ok_or_else(short)?;
                        let size = chunk.u32().ok_or_else(short)? as usize;
                        let body = chunk.bytes(size).ok_or_else(short)?;
                        let id = Reader::new(body).u32().ok_or_else(short)?;
                        match Object::parse(kind, body) {
                            Ok(Some(object)) => bank.objects.push((id, object)),
                            Ok(None) => {}
                            Err(e) => {
                                log::warn!("bank {}: object {id}: {e}", bank.id);
                                bank.bad_objects += 1;
                            }
                        }
                    }
                }
                b"STMG" => bank.settings = Some(global_settings(&mut chunk).ok_or_else(short)?),
                _ => {}
            }
        }
        version.map(|_| bank).ok_or_else(|| malformed("not a sound bank"))
    }
}

fn global_settings(r: &mut Reader) -> Option<GlobalSettings> {
    r.f32()?; // volume threshold
    r.u16()?; // most voices
    // State groups with the transition times between their states.
    let mut state_times = HashMap::new();
    for _ in 0..r.u32()? {
        let (group, default) = (r.u32()?, r.u32()?);
        let between = (0..r.u32()?).map(|_| Some((r.u32()?, r.u32()?, r.u32()?))).collect::<Option<_>>()?;
        state_times.insert(group, StateTimes { default, between });
    }
    // Switch groups that follow a game parameter. The third word of a step is its curve, constant.
    let mut followers = HashMap::new();
    for _ in 0..r.u32()? {
        let (group, parameter) = (r.u32()?, r.u32()?);
        let step = |r: &mut Reader| -> Option<(f32, u32)> { Some((r.f32()?, r.u32()?, r.u32()?)).map(|(from, to, _)| (from, to)) };
        let steps = (0..r.u32()?).map(|_| step(r)).collect::<Option<Vec<_>>>()?;
        if !steps.is_empty() {
            followers.insert(group, Follower { parameter, steps });
        }
    }
    let parameters = (0..r.u32()?).map(|_| Some((r.u32()?, r.f32()?))).collect::<Option<_>>()?;
    (r.remaining() == 0).then_some(GlobalSettings { parameters, state_times, followers })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunk(tag: &[u8; 4], body: &[u32]) -> Vec<u8> {
        let mut c = tag.to_vec();
        c.extend((body.len() as u32 * 4).to_le_bytes());
        c.extend(body.iter().flat_map(|v| v.to_le_bytes()));
        c
    }

    #[test]
    fn indexes_the_media() {
        let mut f = chunk(b"BKHD", &[88, 1234]);
        f.extend(chunk(b"DIDX", &[7, 0, 4, 9, 4, 8]));
        f.extend(chunk(b"DATA", &[0xa, 0xb, 0xc]));
        let bank = Bank::parse(&f).unwrap();
        assert_eq!(bank.id, 1234);
        assert_eq!(&f[bank.media[&9].clone()][..4], [0xb, 0, 0, 0]);
        assert_eq!(bank.media[&7].len(), 4);
    }

    #[test]
    fn a_switch_group_follows_a_parameter() {
        // The splash's, as `Init.bnk` has it.
        let steps = [0.0f32, 0.272, 0.807].iter().zip([1, 2, 3]).flat_map(|(x, to)| [x.to_bits(), to, 9]);
        let words: Vec<u32> = [0, 1, 5, 30, 3].into_iter().chain(steps).chain([1, 30, 1.0f32.to_bits()]).collect();
        let mut body = [0u8; 6].to_vec();
        body.extend(words.iter().flat_map(|w| w.to_le_bytes()));
        let settings = global_settings(&mut Reader::new(&body)).unwrap();
        assert_eq!((settings.followers.len(), settings.parameters[&30]), (1, 1.0));
        let follower = &settings.followers[&5];
        assert_eq!(follower.parameter, 30);
        assert_eq!([-1.0, 0.0, 0.3, 0.8, 1.0].map(|v| follower.switch(v)), [1, 1, 2, 2, 3].map(Some));
    }

    #[test]
    fn rejects_other_versions_and_bad_offsets() {
        assert!(Bank::parse(&chunk(b"BKHD", &[89, 1])).is_err());
        let mut f = chunk(b"BKHD", &[88, 1]);
        f.extend(chunk(b"DIDX", &[7, 0, 400]));
        f.extend(chunk(b"DATA", &[0]));
        assert!(Bank::parse(&f).is_err());
        assert!(Bank::parse(b"").is_err());
    }
}
