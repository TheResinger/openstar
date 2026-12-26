//! One media file played from its start to its end, and round again in a loop.

use std::sync::Arc;

use crate::codebooks::Codebooks;
use crate::vorbis::{Position, Setup};
use crate::wem::{Codec, Wem};
use crate::{adpcm, AudioError, Result};

/// The bytes of a media file, alone or inside its bank.
#[derive(Clone)]
pub struct Media {
    bytes: Arc<Vec<u8>>,
    range: std::ops::Range<usize>,
}

impl Media {
    pub fn new(bytes: Arc<Vec<u8>>, range: std::ops::Range<usize>) -> Option<Media> {
        bytes.get(range.clone())?;
        Some(Media { bytes, range })
    }

    pub fn whole(bytes: Vec<u8>) -> Media {
        let range = 0..bytes.len();
        Media { bytes: Arc::new(bytes), range }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes[self.range.clone()]
    }

    pub fn len(&self) -> usize {
        self.range.len()
    }

    pub fn is_empty(&self) -> bool {
        self.range.is_empty()
    }
}

enum State {
    Adpcm { at: usize },
    Vorbis { setup: Box<Setup>, position: Box<Position>, loop_start: u32, loop_skip: u16 },
}

pub struct Decoder {
    media: Media,
    wem: Wem,
    state: State,
    /// Frames a playthrough has, and how many of this one came out.
    total: u64,
    done: u64,
    /// Frames to drop before the next one.
    skip: usize,
}

impl Decoder {
    pub fn new(media: Media, codebooks: Option<&Codebooks>) -> Result<Decoder> {
        let wem = Wem::parse(media.bytes())?;
        let data = &media.bytes()[wem.data.clone()];
        let (state, total) = match &wem.codec {
            Codec::Adpcm => {
                let block = usize::from(wem.block_align);
                if block < adpcm::CHANNEL_BLOCK * usize::from(wem.channels) {
                    return Err(crate::malformed(format!("ADPCM blocks of {block} bytes")));
                }
                (State::Adpcm { at: 0 }, (data.len() / block * adpcm::BLOCK_FRAMES) as u64)
            }
            Codec::Vorbis(info) => {
                let setup = Setup::new(&wem, info, data, codebooks.ok_or(AudioError::NoCodebooks)?)?;
                let state = State::Vorbis {
                    setup: Box::new(setup),
                    position: Box::new(Setup::start(info.audio_start)),
                    loop_start: info.loop_start.max(info.audio_start),
                    loop_skip: info.loop_skip,
                };
                (state, u64::from(info.total_frames))
            }
        };
        Ok(Decoder { media, wem, state, total, done: 0, skip: 0 })
    }

    pub fn channels(&self) -> usize {
        usize::from(self.wem.channels)
    }

    pub fn sample_rate(&self) -> u32 {
        self.wem.sample_rate
    }

    /// [`Wem::loudness`].
    pub fn loudness(&self) -> f32 {
        self.wem.loudness
    }

    /// Frames in one playthrough.
    pub fn total_frames(&self) -> u64 {
        self.total
    }

    /// Append the next few frames (interleaved) to `out`. False once the playthrough is over, with nothing appended.
    pub fn decode(&mut self, out: &mut Vec<f32>) -> Result<bool> {
        let channels = self.channels();
        let start = out.len();
        while out.len() == start {
            if self.done >= self.total {
                return Ok(false);
            }
            let data = &self.media.bytes()[self.wem.data.clone()];
            match &mut self.state {
                State::Adpcm { at } => {
                    let block = usize::from(self.wem.block_align);
                    let Some(bytes) = data.get(*at..*at + block) else { return Ok(false) };
                    adpcm::decode_block(bytes, channels, out);
                    *at += block;
                }
                State::Vorbis { setup, position, .. } => {
                    if !setup.decode(data, position, out)? {
                        return Ok(false);
                    }
                }
            }
            let got = (out.len() - start) / channels;
            let skip = self.skip.min(got);
            out.drain(start..start + skip * channels);
            self.skip -= skip;
            let keep = ((got - skip) as u64).min(self.total - self.done);
            out.truncate(start + keep as usize * channels);
            self.done += keep;
        }
        Ok(true)
    }

    /// Go back to play again, at the loop's start for Vorbis (which `FUN_1408ebb00` enters dropping the first frames).
    pub fn restart(&mut self) {
        self.done = 0;
        match &mut self.state {
            State::Adpcm { at } => *at = 0,
            State::Vorbis { position, loop_start, loop_skip, .. } => {
                **position = Setup::start(*loop_start);
                self.skip = usize::from(*loop_skip);
            }
        }
    }

    /// Skip the next `frames` frames. At the start of a playthrough that takes next to no time, however many.
    pub fn skip(&mut self, frames: u64) {
        let frames = frames.min(self.total - self.done);
        let data = &self.media.bytes()[self.wem.data.clone()];
        self.skip += frames as usize;
        self.skip -= match &mut self.state {
            State::Adpcm { at } => {
                let blocks = self.skip / adpcm::BLOCK_FRAMES;
                *at += blocks * usize::from(self.wem.block_align);
                blocks * adpcm::BLOCK_FRAMES
            }
            State::Vorbis { setup, position, .. } => setup.skip(data, position, self.skip),
        };
        self.done += frames;
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A mono ADPCM file of `blocks` blocks, each holding the one value given.
    pub(crate) fn flat(blocks: &[i16], rate: u32) -> Vec<u8> {
        let mut f = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x02\0\x01\0".to_vec();
        f.extend(rate.to_le_bytes());
        f.extend([0, 0, 0, 0, 36, 0, 4, 0]);
        f.extend(b"data");
        f.extend((blocks.len() as u32 * 36).to_le_bytes());
        for v in blocks {
            f.extend(v.to_le_bytes());
            f.extend([0; 34]);
        }
        f
    }

    #[test]
    fn plays_skips_and_restarts() {
        let mut d = Decoder::new(Media::whole(flat(&[3276, 6552], 48000)), None).unwrap();
        assert_eq!(d.total_frames(), 128);
        let mut out = Vec::new();
        while d.decode(&mut out).unwrap() {}
        assert_eq!(out.len(), 128);
        assert!((out[0] - 0.1).abs() < 0.01 && (out[127] - 0.2).abs() < 0.01);
        d.restart();
        d.skip(100);
        out.clear();
        while d.decode(&mut out).unwrap() {}
        assert_eq!(out.len(), 28);
        assert!((out[0] - 0.2).abs() < 0.01);
    }
}
