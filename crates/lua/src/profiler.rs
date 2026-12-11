//! Per-addon performance tracking for the Lua host.
//!
//! Mirrors what the real client reports per addon through `GetAddonInfo` /
//! `GetAddons` (read by `UI/ProtectedAddons/Options/Options.lua`,
//! `OptionsAddon:UpdateAddonGridRow`): `nMemoryUsage` (bytes), `nTotalCalls`,
//! `fTotalTime` (s), `fLongestCall` (s) and `fCallTimePerFrame` (s). The real
//! client gates live updates behind the console variable
//! `ui.enableAddonProfiling`. [`AddonStats`] keeps the same quantities so it
//! can back those API calls later.
//!
//! On top of that it keeps a short per-frame history, warns when Lua work
//! blows the frame budget, and runs a watchdog that catches runaway scripts.
//! The watchdog defaults are the client's (hook FUN_1400f45f0: a count hook
//! every 100 instructions that raises "Lua event handler has exceeded %d ms."
//! after 15000 ms, or 2500 ms in a strict mode whose trigger is not yet known).
//! The frame budget, slow-call and early-warning thresholds are our own debug
//! values.
//!
//! **PROVISIONAL** (not yet confirmed by RE):
//! - time is attributed *exclusively*: when addon A calls into addon B, B's time
//!   is not also counted for A. `longest_call` is the inclusive wall time.
//! - memory is attributed as the change in Lua heap size while the addon runs
//!   (children excluded). Garbage collected during a call reduces the running
//!   addon's figure, so this is an estimate, clamped at zero.
//! - `call_time_per_frame` is the time of the last completed frame, not an
//!   average.

use std::collections::{BTreeMap, VecDeque};
use std::time::{Duration, Instant};

/// The client's watchdog limit (FUN_1400f45f0). Its strict mode uses
/// [`CLIENT_WATCHDOG_STRICT_LIMIT`] when the UI manager flag at +0x188 is set.
pub const CLIENT_WATCHDOG_LIMIT: Duration = Duration::from_millis(15_000);
/// The client's strict-mode watchdog limit (0x9c4 ms).
pub const CLIENT_WATCHDOG_STRICT_LIMIT: Duration = Duration::from_millis(2_500);
/// The client's count-hook interval, in VM instructions.
pub const CLIENT_WATCHDOG_INTERVAL: u32 = 100;

/// Thresholds and switches. Defaults suit a 60 fps client.
#[derive(Debug, Clone)]
pub struct ProfilerConfig {
    /// Warn when all Lua work in one frame takes longer than this.
    pub frame_budget: Duration,
    /// Warn when a single call takes longer than this.
    pub slow_call: Duration,
    /// Watchdog: warn (once per call) while a call is still running after this.
    pub runaway_warn: Duration,
    /// Watchdog: abort the call with a Lua error after this. `None` never aborts.
    pub runaway_abort: Option<Duration>,
    /// Lua VM instructions between watchdog checks. 0 disables the watchdog.
    pub watchdog_interval: u32,
    /// Number of completed frames kept in [`Profiler::history`].
    pub history_frames: usize,
    /// Log a per-addon report every this many frames. 0 disables it.
    pub report_every_frames: u64,
}

impl Default for ProfilerConfig {
    fn default() -> Self {
        Self {
            frame_budget: Duration::from_millis(4),
            slow_call: Duration::from_millis(16),
            runaway_warn: Duration::from_secs(1),
            runaway_abort: Some(CLIENT_WATCHDOG_LIMIT),
            watchdog_interval: CLIENT_WATCHDOG_INTERVAL,
            history_frames: 240,
            report_every_frames: 0,
        }
    }
}

impl ProfilerConfig {
    /// Defaults, overridden by debug environment variables:
    /// - `OPENSTAR_LUA_PROFILE=<frames>`: log a per-addon report every N frames.
    /// - `OPENSTAR_LUA_FRAME_BUDGET_MS=<ms>`: frame budget warning threshold.
    /// - `OPENSTAR_LUA_SLOW_CALL_MS=<ms>`: slow call warning threshold.
    /// - `OPENSTAR_LUA_WATCHDOG_ABORT_MS=<ms>`: abort calls running longer.
    pub fn from_env() -> Self {
        fn var<T: std::str::FromStr>(name: &str) -> Option<T> {
            std::env::var(name).ok()?.trim().parse().ok()
        }
        fn ms(v: f64) -> Duration {
            Duration::from_secs_f64(v.max(0.0) / 1000.0)
        }
        let mut c = Self::default();
        if let Some(n) = var("OPENSTAR_LUA_PROFILE") {
            c.report_every_frames = n;
        }
        if let Some(v) = var("OPENSTAR_LUA_FRAME_BUDGET_MS") {
            c.frame_budget = ms(v);
        }
        if let Some(v) = var("OPENSTAR_LUA_SLOW_CALL_MS") {
            c.slow_call = ms(v);
        }
        if let Some(v) = var("OPENSTAR_LUA_WATCHDOG_ABORT_MS") {
            c.runaway_abort = Some(ms(v));
        }
        c
    }
}

/// Cumulative statistics for one addon (field names follow `GetAddonInfo`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AddonStats {
    /// `nTotalCalls`: entries from native code into this addon.
    pub total_calls: u64,
    /// `fTotalTime`: exclusive time spent in this addon.
    pub total_time: Duration,
    /// `fLongestCall`: longest single call (inclusive).
    pub longest_call: Duration,
    /// `nMemoryUsage`: estimated bytes of Lua heap owned by this addon.
    pub memory_bytes: u64,
    /// `fCallTimePerFrame`: time spent in the last completed frame.
    pub call_time_per_frame: Duration,
    /// Worst `call_time_per_frame` seen.
    pub peak_frame_time: Duration,
    /// Calls that ended in a Lua error.
    pub errors: u64,
    /// Time accumulated in the frame in progress.
    pub time_this_frame: Duration,
    /// Signed heap delta behind `memory_bytes` (before clamping).
    memory_delta: i64,
}

/// One completed frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FrameSample {
    pub index: u64,
    /// All Lua time in the frame.
    pub lua_time: Duration,
    pub calls: u64,
    /// Total Lua heap at the end of the frame.
    pub memory_bytes: usize,
}

/// A watchdog verdict for a call that is still running.
#[derive(Debug, Clone, PartialEq)]
pub enum Runaway {
    /// Over the warning threshold; logged once per call.
    Warn {
        addon: String,
        label: String,
        elapsed: Duration,
    },
    /// Over the abort threshold: the call should be stopped.
    Abort {
        addon: String,
        label: String,
        elapsed: Duration,
        /// The configured limit, reported in the error message.
        limit: Duration,
    },
}

#[derive(Debug)]
struct ActiveCall {
    addon: String,
    label: String,
    start: Instant,
    mem_start: usize,
    child_time: Duration,
    child_mem: i64,
    warned: bool,
}

#[derive(Debug)]
pub struct Profiler {
    config: ProfilerConfig,
    addons: BTreeMap<String, AddonStats>,
    stack: Vec<ActiveCall>,
    frame_index: u64,
    frame_time: Duration,
    frame_calls: u64,
    history: VecDeque<FrameSample>,
    over_budget_frames: u64,
    last_budget_warn_frame: Option<u64>,
}

/// Minimum number of frames between two frame budget warnings.
const BUDGET_WARN_INTERVAL: u64 = 60;

impl Profiler {
    pub fn new(config: ProfilerConfig) -> Self {
        Self {
            history: VecDeque::with_capacity(config.history_frames),
            config,
            addons: BTreeMap::new(),
            stack: Vec::new(),
            frame_index: 0,
            frame_time: Duration::ZERO,
            frame_calls: 0,
            over_budget_frames: 0,
            last_budget_warn_frame: None,
        }
    }

    pub fn config(&self) -> &ProfilerConfig {
        &self.config
    }

    pub fn addon(&self, name: &str) -> Option<&AddonStats> {
        self.addons.get(name)
    }

    pub fn addons(&self) -> impl Iterator<Item = (&str, &AddonStats)> {
        self.addons.iter().map(|(k, v)| (k.as_str(), v))
    }

    /// Completed frames, oldest first.
    pub fn history(&self) -> impl Iterator<Item = &FrameSample> {
        self.history.iter()
    }

    /// Number of calls currently executing (nesting depth).
    pub fn depth(&self) -> usize {
        self.stack.len()
    }

    /// Clear cumulative stats (the counters, not the memory estimate).
    pub fn reset_counters(&mut self) {
        for s in self.addons.values_mut() {
            *s = AddonStats {
                memory_bytes: s.memory_bytes,
                memory_delta: s.memory_delta,
                ..AddonStats::default()
            };
        }
        self.history.clear();
        self.over_budget_frames = 0;
    }

    /// Native code is about to call into `addon`. `mem` is the current heap size.
    pub fn enter(&mut self, addon: &str, label: &str, now: Instant, mem: usize) {
        self.addons.entry(addon.to_owned()).or_default();
        self.stack.push(ActiveCall {
            addon: addon.to_owned(),
            label: label.to_owned(),
            start: now,
            mem_start: mem,
            child_time: Duration::ZERO,
            child_mem: 0,
            warned: false,
        });
    }

    /// The call opened by the matching [`enter`](Self::enter) returned.
    pub fn exit(&mut self, now: Instant, mem: usize, ok: bool) {
        let Some(call) = self.stack.pop() else {
            log::error!(target: "lua::perf", "profiler exit without matching enter");
            return;
        };
        let inclusive = now.saturating_duration_since(call.start);
        let exclusive = inclusive.saturating_sub(call.child_time);
        let mem_inclusive = mem as i64 - call.mem_start as i64;
        let mem_exclusive = mem_inclusive - call.child_mem;

        if let Some(parent) = self.stack.last_mut() {
            parent.child_time += inclusive;
            parent.child_mem += mem_inclusive;
        }

        let s = self.addons.entry(call.addon.clone()).or_default();
        s.total_calls += 1;
        s.total_time += exclusive;
        s.time_this_frame += exclusive;
        s.longest_call = s.longest_call.max(inclusive);
        s.memory_delta += mem_exclusive;
        s.memory_bytes = s.memory_delta.max(0) as u64;
        if !ok {
            s.errors += 1;
        }

        self.frame_time += exclusive;
        self.frame_calls += 1;

        if inclusive >= self.config.slow_call {
            log::warn!(
                target: "lua::perf",
                "slow call: {}:{} took {:.2} ms",
                call.addon,
                call.label,
                ms(inclusive)
            );
        }
    }

    /// Close the current frame. `mem` is the current heap size.
    pub fn end_frame(&mut self, mem: usize) -> FrameSample {
        if !self.stack.is_empty() {
            log::warn!(
                target: "lua::perf",
                "end_frame with {} Lua call(s) still open",
                self.stack.len()
            );
        }

        let sample = FrameSample {
            index: self.frame_index,
            lua_time: self.frame_time,
            calls: self.frame_calls,
            memory_bytes: mem,
        };

        for s in self.addons.values_mut() {
            s.call_time_per_frame = s.time_this_frame;
            s.peak_frame_time = s.peak_frame_time.max(s.time_this_frame);
            s.time_this_frame = Duration::ZERO;
        }

        if self.config.history_frames > 0 {
            if self.history.len() == self.config.history_frames {
                self.history.pop_front();
            }
            self.history.push_back(sample);
        }

        if sample.lua_time > self.config.frame_budget {
            self.over_budget_frames += 1;
            let due = self
                .last_budget_warn_frame
                .is_none_or(|f| sample.index >= f + BUDGET_WARN_INTERVAL);
            if due {
                log::warn!(
                    target: "lua::perf",
                    "frame {}: Lua took {:.2} ms (budget {:.2} ms), {} frame(s) over budget so far; worst: {}",
                    sample.index,
                    ms(sample.lua_time),
                    ms(self.config.frame_budget),
                    self.over_budget_frames,
                    self.worst_addon_last_frame().unwrap_or("-"),
                );
                self.last_budget_warn_frame = Some(sample.index);
            }
        }

        let every = self.config.report_every_frames;
        if every > 0 && (sample.index + 1).is_multiple_of(every) {
            log::info!(target: "lua::perf", "{}", self.report());
        }

        self.frame_index += 1;
        self.frame_time = Duration::ZERO;
        self.frame_calls = 0;
        sample
    }

    /// Watchdog check for the outermost running call. Runs from the VM hook
    /// (every [`ProfilerConfig::watchdog_interval`] instructions), so the
    /// common no-verdict path does not allocate.
    pub fn check_runaway(&mut self, now: Instant) -> Option<Runaway> {
        let outer = self.stack.first_mut()?;
        let elapsed = now.saturating_duration_since(outer.start);
        let abort = self.config.runaway_abort.filter(|&a| elapsed >= a);
        let warn = !outer.warned && elapsed >= self.config.runaway_warn;
        if abort.is_none() && !warn {
            return None;
        }
        if abort.is_none() {
            outer.warned = true;
        }
        // Name the innermost call: that is where the time is going.
        let inner = self.stack.last()?;
        let (addon, label) = (inner.addon.clone(), inner.label.clone());
        Some(match abort {
            Some(limit) => Runaway::Abort {
                addon,
                label,
                elapsed,
                limit,
            },
            None => Runaway::Warn {
                addon,
                label,
                elapsed,
            },
        })
    }

    /// The addon that used the most time in the last completed frame.
    pub fn worst_addon_last_frame(&self) -> Option<&str> {
        self.addons
            .iter()
            .filter(|(_, s)| !s.call_time_per_frame.is_zero())
            .max_by_key(|(_, s)| s.call_time_per_frame)
            .map(|(k, _)| k.as_str())
    }

    /// Average and worst Lua time per frame over the history.
    pub fn frame_time_summary(&self) -> (Duration, Duration) {
        let n = self.history.len() as u32;
        if n == 0 {
            return (Duration::ZERO, Duration::ZERO);
        }
        let total: Duration = self.history.iter().map(|f| f.lua_time).sum();
        let worst = self
            .history
            .iter()
            .map(|f| f.lua_time)
            .max()
            .unwrap_or_default();
        (total / n, worst)
    }

    /// A human-readable table of every addon, busiest first.
    pub fn report(&self) -> String {
        use std::fmt::Write;
        let (avg, worst) = self.frame_time_summary();
        let mem = self.history.back().map_or(0, |f| f.memory_bytes);
        let mut out = format!(
            "Lua frame {}: avg {:.3} ms, worst {:.3} ms over {} frames, heap {:.1} KiB",
            self.frame_index,
            ms(avg),
            ms(worst),
            self.history.len(),
            mem as f64 / 1024.0,
        );
        let mut rows: Vec<_> = self.addons.iter().collect();
        rows.sort_by_key(|(_, s)| std::cmp::Reverse(s.total_time));
        let _ = write!(
            out,
            "\n  {:<28} {:>8} {:>10} {:>10} {:>10} {:>11} {:>6}",
            "addon", "calls", "total s", "max ms", "ms/frame", "mem KiB", "errs"
        );
        for (name, s) in rows {
            let _ = write!(
                out,
                "\n  {:<28} {:>8} {:>10.3} {:>10.3} {:>10.3} {:>11.1} {:>6}",
                name,
                s.total_calls,
                s.total_time.as_secs_f64(),
                ms(s.longest_call),
                ms(s.call_time_per_frame),
                s.memory_bytes as f64 / 1024.0,
                s.errors,
            );
        }
        out
    }
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(base: Instant, ms: u64) -> Instant {
        base + Duration::from_millis(ms)
    }

    #[test]
    fn nested_calls_use_exclusive_time_and_memory() {
        let mut p = Profiler::new(ProfilerConfig::default());
        let t = Instant::now();
        p.enter("A", "OnLoad", at(t, 0), 1000);
        p.enter("B", "OnEvent", at(t, 2), 1100);
        p.exit(at(t, 5), 1300, true);
        p.exit(at(t, 10), 1500, true);

        let a = p.addon("A").unwrap();
        let b = p.addon("B").unwrap();
        assert_eq!(a.total_time, Duration::from_millis(7));
        assert_eq!(a.longest_call, Duration::from_millis(10));
        assert_eq!(b.total_time, Duration::from_millis(3));
        assert_eq!((a.total_calls, b.total_calls), (1, 1));
        assert_eq!((a.memory_bytes, b.memory_bytes), (300, 200));
        assert_eq!(p.depth(), 0);
    }

    #[test]
    fn memory_estimate_clamps_at_zero() {
        let mut p = Profiler::new(ProfilerConfig::default());
        let t = Instant::now();
        p.enter("A", "x", t, 5000);
        p.exit(t, 4000, true);
        assert_eq!(p.addon("A").unwrap().memory_bytes, 0);
    }

    #[test]
    fn end_frame_rolls_per_frame_time_and_caps_history() {
        let mut p = Profiler::new(ProfilerConfig {
            history_frames: 2,
            ..ProfilerConfig::default()
        });
        let t = Instant::now();
        p.enter("A", "x", at(t, 0), 0);
        p.exit(at(t, 3), 0, false);
        let f = p.end_frame(64);
        assert_eq!(f.lua_time, Duration::from_millis(3));
        assert_eq!(f.calls, 1);

        let a = p.addon("A").unwrap();
        assert_eq!(a.call_time_per_frame, Duration::from_millis(3));
        assert_eq!(a.time_this_frame, Duration::ZERO);
        assert_eq!(a.errors, 1);

        p.end_frame(64);
        p.end_frame(64);
        assert_eq!(p.history().count(), 2);
        assert_eq!(p.addon("A").unwrap().call_time_per_frame, Duration::ZERO);
        assert_eq!(
            p.addon("A").unwrap().peak_frame_time,
            Duration::from_millis(3)
        );
    }

    #[test]
    fn watchdog_warns_once_then_aborts() {
        let mut p = Profiler::new(ProfilerConfig {
            runaway_warn: Duration::from_millis(10),
            runaway_abort: Some(Duration::from_millis(50)),
            ..ProfilerConfig::default()
        });
        let t = Instant::now();
        assert_eq!(p.check_runaway(t), None);
        p.enter("A", "loop", t, 0);
        assert_eq!(p.check_runaway(at(t, 5)), None);
        assert!(matches!(
            p.check_runaway(at(t, 20)),
            Some(Runaway::Warn { .. })
        ));
        assert_eq!(p.check_runaway(at(t, 30)), None);
        assert!(matches!(
            p.check_runaway(at(t, 60)),
            Some(Runaway::Abort { .. })
        ));
    }
}
