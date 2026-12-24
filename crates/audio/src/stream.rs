//! Samples from outside the banks, mixed in with what the engine plays: the movies' sound.
//!
//! Whoever decodes them pushes them into a [`Stream`] and may hold it, go on, and set how loud it is; the mixing thread
//! takes them out at the rate the device plays them. The stream counts what was taken, which says how far the sound is.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};

use crate::engine::RATE;

/// One stream. Its clones are the same stream, which ends when the last one is dropped.
#[derive(Clone)]
pub struct Stream(Arc<Mutex<State>>);

struct State {
    rate: u32,
    channels: usize,
    /// Interleaved samples.
    queue: VecDeque<i16>,
    volume: f32,
    paused: bool,
    /// Frames (a sample for each channel) taken by the mixer, and the part of one past them.
    played: u64,
    part: f64,
    /// Frames of the mix there was nothing for.
    missed: u64,
}

impl Stream {
    /// A held stream, for samples of `channels` channels (1 or 2) at `rate` a second.
    pub(crate) fn new(rate: u32, channels: u16) -> Stream {
        Stream(Arc::new(Mutex::new(State {
            rate,
            channels: usize::from(channels.clamp(1, 2)),
            queue: VecDeque::new(),
            volume: 1.0,
            paused: true,
            played: 0,
            part: 0.0,
            missed: 0,
        })))
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Add interleaved samples to what is to be played.
    pub fn push(&self, samples: &[i16]) {
        self.state().queue.extend(samples);
    }

    pub fn set_volume(&self, volume: f32) {
        self.state().volume = volume;
    }

    pub fn set_paused(&self, paused: bool) {
        self.state().paused = paused;
    }

    /// Seconds of sound taken by the mixer, which is ahead of what is heard.
    pub fn played(&self) -> f64 {
        let s = self.state();
        s.played as f64 / f64::from(s.rate)
    }

    /// Seconds of sound waiting to be played.
    pub fn queued(&self) -> f64 {
        let s = self.state();
        (s.queue.len() / s.channels) as f64 / f64::from(s.rate)
    }

    /// Seconds of silence there were because nothing was waiting.
    pub fn missed(&self) -> f64 {
        self.state().missed as f64 / f64::from(RATE)
    }

    /// Whether only the mixer still has it.
    pub(crate) fn is_over(&self) -> bool {
        Arc::strong_count(&self.0) == 1
    }

    /// Mix the next samples into stereo `out` at [`RATE`].
    pub(crate) fn mix(&self, out: &mut [f32]) {
        let mut s = self.state();
        let s = &mut *s;
        if s.paused {
            return;
        }
        // The movies' sound is at our rate already; another one goes through straight lines between the samples.
        let step = f64::from(s.rate) / f64::from(RATE);
        let gain = s.volume / 32_768.0;
        for frame in out.as_chunks_mut::<2>().0 {
            if s.queue.len() < s.channels {
                s.missed += 1;
                continue;
            }
            for (side, v) in frame.iter_mut().enumerate() {
                let channel = side.min(s.channels - 1);
                let now = f32::from(s.queue[channel]);
                let next = s.queue.get(s.channels + channel).map_or(now, |v| f32::from(*v));
                *v += (now + (next - now) * s.part as f32) * gain;
            }
            s.part += step;
            let whole = (s.part as usize).min(s.queue.len() / s.channels);
            s.part = s.part.fract();
            s.queue.drain(..whole * s.channels);
            s.played += whole as u64;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_are_taken_at_their_rate_and_counted() {
        let s = Stream::new(RATE, 2);
        s.push(&[16_384, -16_384, 8_192, 0]);
        let mut out = [0.0; 6];
        s.mix(&mut out);
        assert_eq!((out, s.played()), ([0.0; 6], 0.0), "held");
        s.set_paused(false);
        s.set_volume(0.5);
        s.mix(&mut out);
        assert_eq!(out, [0.25, -0.25, 0.125, 0.0, 0.0, 0.0]);
        let one = 1.0 / f64::from(RATE);
        assert_eq!((s.played(), s.missed(), s.queued()), (2.0 * one, one, 0.0));
    }

    #[test]
    fn half_the_rate_lasts_twice_as_long_and_one_channel_is_heard_on_both_sides() {
        let s = Stream::new(RATE / 2, 1);
        s.set_paused(false);
        s.push(&[0, 16_384]);
        let mut out = [0.0; 8];
        s.mix(&mut out);
        assert_eq!(out, [0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.5, 0.5]);
        assert_eq!(s.played(), 2.0 / f64::from(RATE / 2));
    }

    #[test]
    fn it_is_over_when_its_owners_are_gone() {
        let s = Stream::new(RATE, 2);
        let mixer = s.clone();
        assert!(!mixer.is_over());
        drop(s);
        assert!(mixer.is_over());
    }
}
