//! One playing media file: decoded ahead, resampled to the mix's rate and added to it.

use crate::decoder::{Decoder, Media};
use crate::engine::{World, RATE};

/// A media file by the bank that holds it (0 when it is a file of its own) and its ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MediaRef {
    pub bank: u32,
    pub id: u32,
}

/// The mix being rendered: interleaved stereo.
pub(crate) struct Block<'a> {
    pub out: &'a mut [f32],
    /// The gain of what is playing at the block's start and its end.
    pub fade: (f32, f32),
}

impl Block<'_> {
    pub fn frames(&self) -> usize {
        self.out.len() / 2
    }
}

struct Stream {
    decoder: Decoder,
    /// Decoded frames, interleaved, from the one before `at` on.
    buffer: Vec<f32>,
    /// The next frame to play, in `buffer`.
    at: f64,
    /// Frames left of the stretch to play, when it has an end of its own.
    left: Option<usize>,
    /// Playthroughs left after this one, `None` for ever.
    repeats: Option<u32>,
    ended: bool,
    /// The last block's gain, to slide from.
    gain: Option<f32>,
}

impl Stream {
    /// Decode until the buffer has `frames` frames or the sound is over.
    fn fill(&mut self, frames: usize) {
        let channels = self.decoder.channels();
        let mut restarted = false;
        while !self.ended && self.buffer.len() < frames * channels {
            let start = self.buffer.len();
            match self.decoder.decode(&mut self.buffer) {
                Ok(true) => {
                    restarted = false;
                    if let Some(left) = &mut self.left {
                        let keep = ((self.buffer.len() - start) / channels).min(*left);
                        self.buffer.truncate(start + keep * channels);
                        *left -= keep;
                        self.ended = *left == 0;
                    }
                }
                // A playthrough with nothing in it would repeat for ever.
                Ok(false) if restarted || self.repeats == Some(0) => self.ended = true,
                Ok(false) => {
                    self.repeats = self.repeats.map(|n| n - 1);
                    self.decoder.restart();
                    restarted = true;
                }
                Err(e) => {
                    log::warn!("a sound stopped: {e}");
                    self.ended = true;
                }
            }
        }
    }
}

enum State {
    /// Until its media arrives.
    Waiting,
    Playing(Box<Stream>),
    Over,
}

/// The stretch of a media file to play, in milliseconds.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Stretch {
    pub start: f64,
    pub length: Option<f64>,
}

pub(crate) struct Voice {
    /// The sound or the music track whose volume and pitch it has.
    node: u32,
    media: MediaRef,
    stretch: Stretch,
    /// Times to play, 0 for ever.
    loops: u32,
    /// Random offsets picked when it started: a gain, and cents.
    random: (f32, f32),
    state: State,
}

impl Voice {
    pub fn new(world: &mut World, node: u32, media: MediaRef, stretch: Stretch, loops: u32) -> Voice {
        world.media(media);
        let random = world.random_offsets(node);
        Voice { node, media, stretch, loops, random, state: State::Waiting }
    }

    /// Whether its media is here (or never will be).
    pub fn ready(&self, world: &mut World) -> bool {
        !matches!(self.state, State::Waiting) || world.media(self.media).is_some()
    }

    fn open(&self, world: &World, media: Media) -> State {
        let mut decoder = match Decoder::new(media, world.codebooks.as_deref()) {
            Ok(decoder) => decoder,
            Err(e) => {
                log::warn!("media {}: {e}", self.media.id);
                return State::Over;
            }
        };
        let rate = f64::from(decoder.sample_rate()) / 1000.0;
        let total = decoder.total_frames().max(1);
        decoder.skip((self.stretch.start.max(0.0) * rate).round() as u64 % total);
        State::Playing(Box::new(Stream {
            decoder,
            buffer: Vec::new(),
            at: 0.0,
            left: self.stretch.length.map(|ms| (ms.max(0.0) * rate).round() as usize),
            repeats: self.loops.checked_sub(1),
            ended: false,
            gain: None,
        }))
    }

    /// Add it to the block from frame `from` on. Returns the frame it ended at, if it did.
    pub fn run(&mut self, world: &mut World, block: &mut Block, from: usize) -> Option<usize> {
        if matches!(self.state, State::Waiting) {
            self.state = match world.media(self.media) {
                None => return None,
                Some(None) => State::Over,
                Some(Some(media)) => self.open(world, media),
            };
        }
        let State::Playing(stream) = &mut self.state else { return Some(from) };

        let (gain, cents) = world.gain_and_pitch(self.node);
        let gain = gain * self.random.0;
        let end = gain * block.fade.1;
        let start = stream.gain.replace(end).unwrap_or(gain * block.fade.0);
        let pitch = ((cents + self.random.1) / 1200.0).clamp(-4.0, 4.0).exp2();
        let step = f64::from(stream.decoder.sample_rate()) / f64::from(RATE) * f64::from(pitch);

        let channels = stream.decoder.channels();
        let frames = block.frames();
        // All the block needs, with the two frames after that the last one is drawn from.
        stream.fill((stream.at + (frames - from.min(frames)) as f64 * step) as usize + 3);
        let buffered = stream.buffer.len() / channels;
        let slope = (end - start) / frames.max(1) as f32;
        let mut finished = None;
        for (i, out) in block.out.chunks_exact_mut(2).enumerate().skip(from) {
            let at = stream.at as usize;
            if at >= buffered {
                finished = Some(i);
                break;
            }
            let t = (stream.at - at as f64) as f32;
            let gain = start + slope * i as f32;
            for channel in 0..channels {
                let sample = |frame: usize| stream.buffer.get(frame * channels + channel).copied().unwrap_or(0.0);
                let before = if at == 0 { 0.0 } else { sample(at - 1) };
                let value = gain * hermite(before, sample(at), sample(at + 1), sample(at + 2), t);
                let (left, right) = pan(channel, channels);
                out[0] += value * left;
                out[1] += value * right;
            }
            stream.at += step;
        }
        let played = (stream.at as usize).saturating_sub(1).min(buffered);
        stream.buffer.drain(..played * channels);
        stream.at -= played as f64;
        if finished.is_some() {
            self.state = State::Over;
        }
        finished
    }
}

/// The value `t` of the way from `b` to `c`, on the cubic through both with the slopes of their neighbours.
pub(crate) fn hermite(a: f32, b: f32, c: f32, d: f32, t: f32) -> f32 {
    let (m, n) = ((c - a) * 0.5, (d - b) * 0.5);
    let k = b - c;
    (((2.0 * k + m + n) * t - 3.0 * k - 2.0 * m - n) * t + m) * t + b
}

/// A channel's gain to the left and the right.
///
/// **PROVISIONAL**: the centre and mono go to both sides at equal power, the surrounds to theirs at the same gain, and
/// the low-frequency channel nowhere. The client's own panning has not been read yet.
fn pan(channel: usize, channels: usize) -> (f32, f32) {
    const HALF: f32 = std::f32::consts::FRAC_1_SQRT_2;
    match (channel, channels) {
        (_, 1) => (HALF, HALF),
        (0, _) => (1.0, 0.0),
        (1, _) => (0.0, 1.0),
        // Quadraphonic has no centre; from 5.1 on they are centre, low, then the surrounds in pairs.
        (2, 4) => (HALF, 0.0),
        (3, 4) => (0.0, HALF),
        (2, _) => (HALF, HALF),
        (3, 6..) => (0.0, 0.0),
        (c, 6..) if c % 2 == 0 => (HALF, 0.0),
        (c, ..6) if c % 2 == 1 => (HALF, 0.0),
        _ => (0.0, HALF),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hermite_goes_through_its_points_and_along_lines() {
        assert_eq!((hermite(9.0, 1.0, 2.0, 5.0, 0.0), hermite(9.0, 1.0, 2.0, 5.0, 1.0)), (1.0, 2.0));
        assert!((hermite(0.0, 1.0, 2.0, 3.0, 0.25) - 1.25).abs() < 1e-6);
    }
}
