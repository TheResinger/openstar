//! The sound device: a ring of samples the audio thread fills and the device's callback empties.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::Arc;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, SampleFormat, SizedSample, StreamConfig};

use crate::engine::RATE;
use crate::voice::hermite;

/// Interleaved stereo samples between one writer and one reader, neither ever waiting on the other.
pub(crate) struct Ring {
    samples: Box<[AtomicU32]>,
    /// Samples read and written since the start (wrapping).
    read: AtomicUsize,
    write: AtomicUsize,
}

impl Ring {
    /// `size` is a power of two, so that the counters may wrap.
    pub fn new(size: usize) -> Ring {
        assert!(size.is_power_of_two());
        Ring {
            samples: (0..size).map(|_| AtomicU32::new(0)).collect(),
            read: AtomicUsize::new(0),
            write: AtomicUsize::new(0),
        }
    }

    pub fn len(&self) -> usize {
        self.write.load(Ordering::Acquire).wrapping_sub(self.read.load(Ordering::Acquire))
    }

    /// Add as many of the samples as fit.
    pub fn push(&self, samples: &[f32]) {
        let write = self.write.load(Ordering::Relaxed);
        let count = samples.len().min(self.samples.len() - self.len());
        for (i, v) in samples[..count].iter().enumerate() {
            self.samples[write.wrapping_add(i) % self.samples.len()].store(v.to_bits(), Ordering::Relaxed);
        }
        self.write.store(write.wrapping_add(count), Ordering::Release);
    }

    fn pop_frame(&self) -> Option<[f32; 2]> {
        let read = self.read.load(Ordering::Relaxed);
        if self.write.load(Ordering::Acquire).wrapping_sub(read) < 2 {
            return None;
        }
        let sample = |i| f32::from_bits(self.samples[read.wrapping_add(i) % self.samples.len()].load(Ordering::Relaxed));
        let frame = [sample(0), sample(1)];
        self.read.store(read.wrapping_add(2), Ordering::Release);
        Some(frame)
    }
}

/// The default device's open stream. It plays until dropped.
pub(crate) struct Output {
    _stream: cpal::Stream,
    pub ring: Arc<Ring>,
    /// Its frames per second.
    pub rate: u32,
    pub channels: usize,
    /// Set once the stream stopped for good, for a new one to be opened.
    pub lost: Arc<AtomicBool>,
}

impl Output {
    /// How many channels the default device has, without opening it.
    pub fn default_channels() -> Option<usize> {
        let device = cpal::default_host().default_output_device()?;
        device.default_output_config().ok().map(|config| config.channels().into())
    }

    pub fn open() -> Result<Output, cpal::Error> {
        let device = cpal::default_host().default_output_device().ok_or(ErrorKind::DeviceNotAvailable)?;
        let config = device.default_output_config()?;
        let (format, config) = (config.sample_format(), config.config());
        let (rate, channels) = (config.sample_rate, usize::from(config.channels));
        let ring = Arc::new(Ring::new(32768));
        let lost = Arc::new(AtomicBool::new(false));
        let open = match format {
            SampleFormat::F32 => stream::<f32>,
            SampleFormat::I16 => stream::<i16>,
            SampleFormat::I32 => stream::<i32>,
            SampleFormat::U8 => stream::<u8>,
            _ => return Err(ErrorKind::UnsupportedConfig.into()),
        };
        let stream = open(&device, config, Arc::clone(&ring), Arc::clone(&lost))?;
        stream.play()?;
        log::info!("sound device open: {} channels at {rate} Hz, {format}", config.channels);
        Ok(Output { _stream: stream, ring, rate, channels, lost })
    }
}

fn stream<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
    ring: Arc<Ring>,
    lost: Arc<AtomicBool>,
) -> Result<cpal::Stream, cpal::Error> {
    let channels = usize::from(config.channels);
    device.build_output_stream(
        config,
        move |out: &mut [T], _| {
            for frame in out.chunks_mut(channels) {
                let [left, right] = ring.pop_frame().unwrap_or_default();
                // The first two channels are the front pair in every layout.
                match frame {
                    [only] => *only = T::from_sample((left + right) * 0.5),
                    [l, r, rest @ ..] => {
                        (*l, *r) = (T::from_sample(left), T::from_sample(right));
                        rest.fill(T::from_sample(0.0));
                    }
                    [] => {}
                }
            }
        },
        move |error| match error.kind() {
            ErrorKind::DeviceChanged | ErrorKind::Xrun | ErrorKind::RealtimeDenied => log::debug!("sound: {error}"),
            _ => {
                log::warn!("sound device lost: {error}");
                lost.store(true, Ordering::Relaxed);
            }
        },
        None,
    )
}

/// The mix at another rate, for devices that do not run at [`RATE`].
pub(crate) struct Resampler {
    step: f64,
    /// The last four frames, and how far between the middle two the next one is.
    last: [[f32; 2]; 4],
    at: f64,
}

impl Resampler {
    pub fn new(rate: u32) -> Resampler {
        Resampler { step: f64::from(RATE) / f64::from(rate), last: [[0.0; 2]; 4], at: 0.0 }
    }

    pub fn run(&mut self, input: &[f32], out: &mut Vec<f32>) {
        for frame in input.chunks_exact(2) {
            self.last.rotate_left(1);
            self.last[3] = [frame[0], frame[1]];
            while self.at < 1.0 {
                let [a, b, c, d] = self.last;
                out.extend([0, 1].map(|i| hermite(a[i], b[i], c[i], d[i], self.at as f32)));
                self.at += self.step;
            }
            self.at -= 1.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ring_keeps_order_across_threads() {
        let ring = Arc::new(Ring::new(64));
        let writer = Arc::clone(&ring);
        let thread = std::thread::spawn(move || {
            let mut next = 0;
            while next < 10_000 {
                if writer.len() <= 60 {
                    writer.push(&[next as f32, -(next as f32)]);
                    next += 1;
                }
                std::thread::yield_now();
            }
        });
        let mut want = 0;
        while want < 10_000 {
            if let Some(frame) = ring.pop_frame() {
                assert_eq!(frame, [want as f32, -(want as f32)]);
                want += 1;
            }
            std::thread::yield_now();
        }
        thread.join().unwrap();
        assert!(ring.pop_frame().is_none());
    }

    #[test]
    fn a_full_ring_takes_no_more() {
        let ring = Ring::new(4);
        ring.push(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!((ring.len(), ring.pop_frame(), ring.pop_frame(), ring.pop_frame()), (4, Some([1.0, 2.0]), Some([3.0, 4.0]), None));
    }

    #[test]
    fn resamples_a_line_to_a_line() {
        let input: Vec<f32> = (0..4800).flat_map(|i| [i as f32, 1.0]).collect();
        let mut out = Vec::new();
        Resampler::new(44_100).run(&input, &mut out);
        assert!((out.len() / 2).abs_diff(4410) <= 1);
        let step = RATE as f32 / 44_100.0;
        assert!(out.chunks_exact(2).skip(10).zip(out.chunks_exact(2).skip(11)).all(|(a, b)| (b[0] - a[0] - step).abs() < 1e-2));
    }
}
