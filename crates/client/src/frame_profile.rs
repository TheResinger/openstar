//! Per-phase frame timings for the window client (`OPENSTAR_FRAME_PROFILE`).
//!
//! `OPENSTAR_FRAME_PROFILE=<frames>` logs (target `perf`) the average and
//! worst time of each named phase of the frame every `<frames>` frames, with
//! the whole frame's time from one `RedrawRequested` to the next. Without the
//! variable every call is a cheap no-op. Phases are timed on the main thread
//! only; nested spans each count their own full time.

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
            }),
    );
}

fn enabled() -> bool {
    PROFILE.with(|p| p.borrow().is_some())
}

/// Times its phase until dropped.
pub struct Span {
    name: &'static str,
    start: Option<Instant>,
}

impl Drop for Span {
    fn drop(&mut self) {
        let Some(start) = self.start else { return };
        let took = start.elapsed();
        PROFILE.with(|p| {
            if let Some(p) = p.borrow_mut().as_mut() {
                let phase = match p.phases.iter_mut().position(|ph| ph.name == self.name) {
                    Some(i) => &mut p.phases[i],
                    None => {
                        p.phases.push(Phase { name: self.name, total: Duration::ZERO, max: Duration::ZERO });
                        p.phases.last_mut().unwrap()
                    }
                };
                phase.total += took;
                phase.max = phase.max.max(took);
            }
        });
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
        }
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
