//! Per-phase frame timings for the window client (`OPENSTAR_FRAME_PROFILE`).
//!
//! `OPENSTAR_FRAME_PROFILE=<frames>` logs (target `perf`) the average and
//! worst time of each named phase of the frame every `<frames>` frames, with
//! the whole frame's time from one `RedrawRequested` to the next. Without the
//! variable every call is a cheap no-op. Phases are timed on the main thread
//! only; nested spans each count their own full time.
//!
//! `OPENSTAR_FRAME_SLOW_MS=<ms>` also logs every frame that took longer than that, with the phases that took
//! 1 ms or more of it, to find what a hitch was made of.

use std::cell::RefCell;
use std::time::{Duration, Instant};

struct Phase {
    name: &'static str,
    total: Duration,
    max: Duration,
}

struct Profile {
    every: u32,
    frames: u32,
    last_frame: Option<Instant>,
    frame: Phase,
    phases: Vec<Phase>,
    /// A frame longer than this is logged by itself, with this frame's own phase times.
    slow: Option<Duration>,
    current: Vec<(&'static str, Duration)>,
    frame_no: u64,
}

thread_local! {
    static PROFILE: RefCell<Option<Profile>> = RefCell::new(
        std::env::var("OPENSTAR_FRAME_PROFILE")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .filter(|&n| n > 0)
            .map(|every| Profile {
                every,
                frames: 0,
                last_frame: None,
                frame: Phase { name: "frame", total: Duration::ZERO, max: Duration::ZERO },
                phases: Vec::new(),
                slow: std::env::var("OPENSTAR_FRAME_SLOW_MS")
                    .ok()
                    .and_then(|v| v.parse::<f64>().ok())
                    .filter(|&ms| ms > 0.0)
                    .map(|ms| Duration::from_secs_f64(ms / 1000.0)),
                current: Vec::new(),
                frame_no: 0,
            }),
    );
}

pub fn enabled() -> bool {
    PROFILE.with(|p| p.borrow().is_some())
}

/// Add `took` to the phase `name` (a no-op when profiling is off): for times measured elsewhere, such as the
/// GPU's.
pub fn record(name: &'static str, took: Duration) {
    PROFILE.with(|p| {
        if let Some(p) = p.borrow_mut().as_mut() {
            let phase = match p.phases.iter_mut().position(|ph| ph.name == name) {
                Some(i) => &mut p.phases[i],
                None => {
                    p.phases.push(Phase { name, total: Duration::ZERO, max: Duration::ZERO });
                    p.phases.last_mut().unwrap()
                }
            };
            phase.total += took;
            phase.max = phase.max.max(took);
            if p.slow.is_some() {
                match p.current.iter_mut().find(|(n, _)| *n == name) {
                    Some((_, d)) => *d += took,
                    None => p.current.push((name, took)),
                }
            }
        }
    });
}

/// GPU time of each part of a frame, from timestamp queries: one block of queries per frame slot, read back
/// once that slot's fence has been waited on, so reading never stalls. Built only when profiling is on.
pub struct GpuTimer {
    pool: ash::vk::QueryPool,
    /// Nanoseconds per timestamp tick.
    period: f64,
    /// Valid bits of a timestamp (the rest are masked off).
    mask: u64,
    /// Per slot: the label of each query written after the first, in order.
    labels: Vec<Vec<&'static str>>,
}

/// Queries per frame slot: the start and up to this many labelled marks after it.
const GPU_QUERIES: u32 = 16;

impl GpuTimer {
    /// `None` when profiling is off or the queue cannot write timestamps.
    pub fn new(device: &ash::Device, period: f32, valid_bits: u32, slots: usize) -> Option<Self> {
        if !enabled() || valid_bits == 0 || period <= 0.0 {
            return None;
        }
        let info = ash::vk::QueryPoolCreateInfo::default()
            .query_type(ash::vk::QueryType::TIMESTAMP)
            .query_count(GPU_QUERIES * slots as u32);
        let pool = unsafe { device.create_query_pool(&info, None) }.ok()?;
        let mask = if valid_bits >= 64 { u64::MAX } else { (1u64 << valid_bits) - 1 };
        Some(Self { pool, period: f64::from(period), mask, labels: vec![Vec::new(); slots] })
    }

    /// Read `slot`'s last frame's times into the profile. Call after its fence has been waited on.
    pub fn collect(&mut self, device: &ash::Device, slot: usize) {
        let labels = std::mem::take(&mut self.labels[slot]);
        if labels.is_empty() {
            return;
        }
        let mut ticks = vec![0u64; labels.len() + 1];
        let got = unsafe {
            device.get_query_pool_results(
                self.pool,
                slot as u32 * GPU_QUERIES,
                &mut ticks,
                ash::vk::QueryResultFlags::TYPE_64,
            )
        };
        if got.is_err() {
            return;
        }
        let at = |i: usize| Duration::from_nanos(((ticks[i] & self.mask) as f64 * self.period) as u64);
        for (i, label) in labels.iter().enumerate() {
            record(label, at(i + 1).saturating_sub(at(i)));
        }
        record("gpu total", at(labels.len()).saturating_sub(at(0)));
    }

    /// Reset `slot`'s queries and write the frame's start. First thing in its command buffer.
    pub fn begin(&mut self, device: &ash::Device, cb: ash::vk::CommandBuffer, slot: usize) {
        self.labels[slot].clear();
        unsafe {
            device.cmd_reset_query_pool(cb, self.pool, slot as u32 * GPU_QUERIES, GPU_QUERIES);
            device.cmd_write_timestamp(cb, ash::vk::PipelineStageFlags::TOP_OF_PIPE, self.pool, slot as u32 * GPU_QUERIES);
        }
    }

    /// Mark the end of the part `label`, which ran since the last mark (or the start).
    pub fn mark(&mut self, device: &ash::Device, cb: ash::vk::CommandBuffer, slot: usize, label: &'static str) {
        let n = self.labels[slot].len() as u32 + 1;
        if n >= GPU_QUERIES {
            return;
        }
        self.labels[slot].push(label);
        unsafe {
            device.cmd_write_timestamp(
                cb,
                ash::vk::PipelineStageFlags::BOTTOM_OF_PIPE,
                self.pool,
                slot as u32 * GPU_QUERIES + n,
            );
        }
    }

    pub fn destroy(&self, device: &ash::Device) {
        unsafe { device.destroy_query_pool(self.pool, None) };
    }
}

/// Times its phase until dropped.
pub struct Span {
    name: &'static str,
    start: Option<Instant>,
}

impl Drop for Span {
    fn drop(&mut self) {
        let Some(start) = self.start else { return };
        record(self.name, start.elapsed());
    }
}

/// Start timing `name` (a no-op when profiling is off).
pub fn span(name: &'static str) -> Span {
    Span { name, start: enabled().then(Instant::now) }
}

/// Mark the start of a frame; logs the report every `<frames>` frames.
pub fn frame_start() {
    PROFILE.with(|p| {
        let mut p = p.borrow_mut();
        let Some(p) = p.as_mut() else { return };
        let now = Instant::now();
        if let Some(last) = p.last_frame.replace(now) {
            let took = now - last;
            p.frame.total += took;
            p.frame.max = p.frame.max.max(took);
            p.frames += 1;
            p.frame_no += 1;
            if p.slow.is_some_and(|slow| took > slow) {
                let ms = |d: Duration| d.as_secs_f64() * 1000.0;
                let parts: Vec<String> = p
                    .current
                    .iter()
                    .filter(|(_, d)| d.as_micros() >= 1000)
                    .map(|(n, d)| format!("{} {:.1}", n.trim(), ms(*d)))
                    .collect();
                log::info!(target: "perf", "slow frame {}: {:.1} ms: {}", p.frame_no, ms(took), parts.join(", "));
            }
        }
        p.current.clear();
        if p.frames < p.every {
            return;
        }
        let n = p.frames as f64;
        let ms = |d: Duration| d.as_secs_f64() * 1000.0;
        let avg = ms(p.frame.total) / n;
        let mut report = format!(
            "{} frames: {:.1} fps, frame avg {:.2} ms max {:.2} ms",
            p.frames,
            1000.0 / avg.max(1e-6),
            avg,
            ms(p.frame.max)
        );
        for ph in &p.phases {
            report.push_str(&format!("\n  {:<18} avg {:>7.2} ms  max {:>7.2} ms", ph.name, ms(ph.total) / n, ms(ph.max)));
        }
        log::info!(target: "perf", "{report}");
        p.frames = 0;
        p.frame.total = Duration::ZERO;
        p.frame.max = Duration::ZERO;
        p.phases.clear();
    });
}
