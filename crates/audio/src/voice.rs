//! One playing media file: decoded ahead, resampled to the mix's rate and added to it.

use std::sync::Arc;

use crate::buses::Buses;
use crate::decoder::{Decoder, Media};
use crate::effects::Effect;
use crate::engine::{World, RATE};
use crate::limits::Admitted;
use crate::place::{LowPass, MAX_CHANNELS};

/// A media file by the bank that holds it (0 when it is a file of its own) and its ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MediaRef {
    pub bank: u32,
    pub id: u32,
}

/// The mix being rendered.
pub(crate) struct Block<'a> {
    pub mix: &'a mut Buses,
    /// The gain of what is playing at the block's start and its end.
    pub fade: (f32, f32),
    /// Whether that is to end it.
    pub stopping: bool,
}

impl Block<'_> {
    pub fn frames(&self) -> usize {
        self.mix.frames()
    }
}

/// An effect on a voice, with the node that has it and its slot there.
struct Insert {
    node: u32,
    slot: u8,
    effect: Effect,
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
    /// Each channel's gain to the left and the right in the last block, to slide from.
    gains: Option<[(f32, f32); MAX_CHANNELS]>,
    inserts: Vec<Insert>,
    /// The gain that brings the media to the loudness of the others.
    loudness: f32,
    low_pass: [LowPass; MAX_CHANNELS],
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
    /// Random offsets picked when it started: a gain, cents, and of the low-pass value.
    random: (f32, f32, f32),
    /// Whether it is under the banks' limits: a sound is, and music is not.
    limited: bool,
    /// Since it was let in.
    admitted: Option<Arc<Admitted>>,
    state: State,
}

impl Voice {
    pub fn new(world: &mut World, node: u32, media: MediaRef, stretch: Stretch, loops: u32) -> Voice {
        world.media(media);
        let random = world.random_offsets(node);
        Voice { node, media, stretch, loops, random, limited: false, admitted: None, state: State::Waiting }
    }

    /// The same under the banks' limits, which it is held to from when it first runs.
    pub fn limited(self) -> Voice {
        Voice { limited: true, ..self }
    }

    /// What a limit made of it, for tests.
    #[cfg(test)]
    pub fn is_silent(&self) -> Option<bool> {
        self.admitted.as_ref().map(|a| a.is_silent())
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
        let channels = decoder.channels();
        let inserts = world.inserts(self.node).filter_map(|(node, slot, settings)| {
            Some(Insert { node, slot, effect: Effect::new(settings, channels, channels)? })
        });
        State::Playing(Box::new(Stream {
            inserts: inserts.collect(),
            loudness: if world.is_normalised(self.node) { decoder.loudness() } else { 1.0 },
            decoder,
            buffer: Vec::new(),
            at: 0.0,
            left: self.stretch.length.map(|ms| (ms.max(0.0) * rate).round() as usize),
            repeats: self.loops.checked_sub(1),
            ended: false,
            gains: None,
            low_pass: Default::default(),
        }))
    }

    /// Add it to the block from frame `from` on. Returns the frame it ended at, if it did.
    pub fn run(&mut self, world: &mut World, block: &mut Block, from: usize) -> Option<usize> {
        if self.limited && self.admitted.is_none() {
            self.admitted = world.admit(self.node);
            if self.admitted.is_none() {
                log::debug!("{} is one too many", self.node);
                self.state = State::Over;
            }
        }
        if matches!(self.state, State::Waiting) {
            self.state = match world.media(self.media) {
                None => return None,
                Some(None) => State::Over,
                Some(Some(media)) => self.open(world, media),
            };
        }
        let State::Playing(stream) = &mut self.state else { return Some(from) };

        let channels = stream.decoder.channels();
        let mix = world.mix(self.node);
        world.plays(self.node);
        let admitted = self.admitted.as_deref();
        if let Some(admitted) = admitted.filter(|_| block.stopping) {
            admitted.stopping();
        }
        let (silent, ended) = admitted.map_or((false, false), |a| (a.is_silent(), a.is_ended()));
        let pans = mix.panning.gains(channels);
        let faded = |fade: f32| {
            let gain = mix.gain * self.random.0 * stream.loudness * fade;
            pans.map(|(l, r)| (l * gain, r * gain))
        };
        let ends = faded(if silent || ended { 0.0 } else { block.fade.1 });
        let starts = stream.gains.replace(ends).unwrap_or_else(|| faded(if silent { 0.0 } else { block.fade.0 }));
        stream.low_pass.iter_mut().for_each(|filter| filter.set(mix.low_pass + self.random.2));
        let pitch = ((mix.cents + self.random.1) / 1200.0).clamp(-4.0, 4.0).exp2();
        let step = f64::from(stream.decoder.sample_rate()) / f64::from(RATE) * f64::from(pitch);

        let frames = block.frames();
        // All the block needs, with the two frames after that the last one is drawn from.
        stream.fill((stream.at + (frames - from.min(frames)) as f64 * step) as usize + 3);
        let buffered = stream.buffer.len() / channels;
        let Stream { inserts, low_pass, buffer, at: at_frame, .. } = &mut **stream;
        let on = inserts.iter_mut().filter(|insert| !world.is_bypassed(insert.node, insert.slot));
        let mut inserts: Vec<&mut Effect> = on.map(|insert| &mut insert.effect).collect();
        let mut finished = None;
        let heard = channels.min(MAX_CHANNELS);
        for (i, out) in block.mix.into(mix.bus).as_chunks_mut::<2>().0.iter_mut().enumerate().skip(from) {
            let at = *at_frame as usize;
            if at >= buffered {
                finished = Some(i);
                break;
            }
            let t = (*at_frame - at as f64) as f32;
            let along = i as f32 / frames.max(1) as f32;
            let mut values = [0.0; MAX_CHANNELS];
            for (channel, value) in values[..heard].iter_mut().enumerate() {
                let sample = |frame: usize| buffer.get(frame * channels + channel).copied().unwrap_or(0.0);
                let before = if at == 0 { 0.0 } else { sample(at - 1) };
                *value = hermite(before, sample(at), sample(at + 1), sample(at + 2), t);
            }
            inserts.iter_mut().for_each(|effect| effect.run(&mut values[..heard]));
            for (channel, &value) in values[..heard].iter().enumerate() {
                let value = low_pass[channel].run(value);
                let (start, end) = (starts[channel], ends[channel]);
                out[0] += value * (start.0 + (end.0 - start.0) * along);
                out[1] += value * (start.1 + (end.1 - start.1) * along);
            }
            *at_frame += step;
        }
        let played = (stream.at as usize).saturating_sub(1).min(buffered);
        stream.buffer.drain(..played * channels);
        stream.at -= played as f64;
        if ended {
            finished = finished.or(Some(frames));
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hermite_goes_through_its_points_and_along_lines() {
        assert_eq!((hermite(9.0, 1.0, 2.0, 5.0, 0.0), hermite(9.0, 1.0, 2.0, 5.0, 1.0)), (1.0, 2.0));
        assert!((hermite(0.0, 1.0, 2.0, 3.0, 0.25) - 1.25).abs() < 1e-6);
    }
}
