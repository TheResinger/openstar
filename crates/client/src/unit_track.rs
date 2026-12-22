//! How the client moves a server-driven unit between the positions it is sent (`spec/rules/locomotion.md` §1,
//! `spec/protocol/0x0638-UnitCommands.md`): each command's time is put on the client's clock, and the unit's
//! position is a timed track it plays back, eased so a new point never makes it jump.
//!
//! - **The clock** (`FUN_14079ab90`, unit `+0xd5c`): each 0x0638's server `time` is paired with the client's
//!   millisecond clock when it arrives, at most every half of `DAT_140c3a004` (125 ms), up to 16 pairs. A
//!   least-squares line through them, relative to the oldest pair, maps server times to client times. A
//!   `SetTime` command (type 0) puts the commands after it at its time so mapped (`FUN_1405b4ab0`); without one
//!   they are at the packet's arrival. 0x0262 seeds the clock with its `spawn_server_time_ms` (`unknown_90`,
//!   `FUN_1404586e0`), and `reset_commands` restarts it.
//! - **The position track** (channel 1, unit `+0xf60`): `SetPosition` (type 2) with `blend` set appends a key
//!   at the command's time to the newest track (`FUN_1407138f0`, `FUN_1407834b0`, a key never earlier than the
//!   last); without `blend` it starts a new track. The track's value at a time is its keys linearly
//!   interpolated, the first key before them and the last after (`FUN_140787150`), keys already passed
//!   dropped while more than two remain.
//! - **The shown position** (`FUN_140783690`): each frame, `shown = (shown − track(previous frame)) ·
//!   2^(−6.024 s⁻¹ · dt) + track(now)`. The track is evaluated at the previous frame's time with the keys it
//!   has now, so a key that has just arrived moves the unit only by the part of its segment already due,
//!   and what is left of a correction halves every 0.166 s. A new track's first key is shown at once.
//!
//! **PROVISIONAL**: a new track replaces the old one at once (the client keeps a list per channel); the unit's
//! `+0xd54` flag (which evaluates the track with no easing) is taken as clear; rotation, velocity, move, state
//! and the other position kinds (keys, paths, splines, ballistic) are not tracked here: the facing is eased
//! toward the last `SetRotation` at the same rate.

use std::collections::VecDeque;

use glam::Vec3;

/// Not the client's: a sample this far (ms) from where the fit puts it starts the fit afresh. The client trusts
/// the server to keep 0x0262's spawn time and 0x0638's times on one clock; the test server sends its own clock in
/// the first and relays the moving client's in the second, which would pin the fit to the spawn's pair forever.
const CLOCK_RESYNC_MS: i32 = 10_000;

/// `DAT_140c3a004`: a new clock pair is taken once the server time has moved on by half of it.
const CLOCK_SPACING_MS: u32 = 125;
/// The clock keeps this many pairs.
const CLOCK_PAIRS: usize = 16;
/// The easing rate, in halvings per second (`FUN_140783690`: `-0.6931472 * 6.0240965`).
const EASE_RATE: f32 = 6.024_096_5;

/// A unit's server-to-client clock (`FUN_14079ab90`).
#[derive(Debug, Default, Clone)]
pub struct ClockFit {
    /// `(server, client)` millisecond pairs, oldest first.
    pairs: VecDeque<(u32, u32)>,
    slope: f32,
    intercept: i32,
}

impl ClockFit {
    /// Forget every pair (`reset_commands`, or `unit_flags_80 & 2` on 0x0262).
    pub fn reset(&mut self) {
        *self = ClockFit::default();
    }

    /// Pair a server time with the client time it arrived at.
    pub fn sample(&mut self, server: u32, client: u32) {
        if self.to_client(server).is_some_and(|c| since(c, client).abs() > CLOCK_RESYNC_MS) {
            log::debug!(target: "entities::commands", "clock: server time {server} is off the fit; starting afresh");
            self.reset();
        }
        let Some(&(last, _)) = self.pairs.back() else {
            self.pairs.push_back((server, client));
            self.slope = 1.0;
            self.intercept = 0;
            return;
        };
        if since(server, last) < (CLOCK_SPACING_MS / 2) as i32 {
            return;
        }
        if self.pairs.len() == CLOCK_PAIRS {
            self.pairs.pop_front();
        }
        self.pairs.push_back((server, client));
        // Least squares through the pairs, each relative to the oldest.
        let (s0, c0) = self.pairs[0];
        let n = self.pairs.len() as f32;
        let rel = |&(s, c): &(u32, u32)| (s.wrapping_sub(s0) as f32, c.wrapping_sub(c0) as f32);
        let (sum_s, sum_c) = self.pairs.iter().map(rel).fold((0.0, 0.0), |(a, b), (s, c)| (a + s, b + c));
        let (mean_s, mean_c) = (sum_s / n, sum_c / n);
        let (mut var, mut cov) = (0.0, 0.0);
        for p in &self.pairs {
            let (s, c) = rel(p);
            var += (s - mean_s) * (s - mean_s);
            cov += (s - mean_s) * (c - mean_c);
        }
        if var > 0.0 {
            self.slope = cov / var;
            self.intercept = (mean_c - self.slope * mean_s + 0.5) as i32;
        }
    }

    /// A server time on the client's clock, or `None` before the first pair.
    pub fn to_client(&self, server: u32) -> Option<u32> {
        let &(s0, c0) = self.pairs.front()?;
        let rel = (server.wrapping_sub(s0) as f32 * self.slope) as i64 as i32 + self.intercept;
        Some(c0.wrapping_add(rel as u32))
    }
}

/// A unit's position track and the position shown (`FUN_140783690`).
#[derive(Debug, Default, Clone)]
pub struct PositionTrack {
    keys: VecDeque<(u32, Vec3)>,
    /// The time of the last evaluation (track `+0x20`).
    last: u32,
    /// The position shown (track `+0x24`).
    shown: Vec3,
    /// A `SetPositionPath` in place of the keys.
    path: Option<Path>,
}

/// A `SetPositionPath` (`FUN_140781300`, evaluated by `FUN_1407813d0`; `spec/protocol/_STRUCTS.md`
/// CommandPositionPath): waypoints walked at one speed from a start time, stopping at the last.
/// **PROVISIONAL**: only straight segments played once (`interp_mode` 0, `path_mode` 0); the curved and looping
/// modes are walked the same way.
#[derive(Debug, Clone)]
struct Path {
    /// The client time the path is at its first point, less the command's elapsed offset.
    start: u32,
    points: Vec<Vec3>,
    /// Metres a second.
    speed: f32,
}

impl Path {
    fn at(&self, time: u32) -> Vec3 {
        let mut left = since(time, self.start).max(0) as f32 * 0.001 * self.speed;
        for pair in self.points.windows(2) {
            let length = pair[0].distance(pair[1]);
            if left < length {
                return pair[0] + (pair[1] - pair[0]) * (left / length);
            }
            left -= length;
        }
        *self.points.last().expect("a path has points")
    }
}

/// `a - b` on the wrapping millisecond clock, signed.
fn since(a: u32, b: u32) -> i32 {
    a.wrapping_sub(b) as i32
}

impl PositionTrack {
    /// A `SetPositionPath` at client time `time`, `elapsed_ms` into it: the track becomes the path. Unblended, or
    /// with nothing shown yet, the unit is put on it; blended, the position shown eases onto it. A path with no
    /// point or no speed is refused (`FUN_140781300` refuses speeds under 1e-5).
    pub fn set_path(&mut self, time: u32, points: Vec<Vec3>, speed: f32, elapsed_ms: u32, blend: bool) {
        if points.is_empty() || !(speed >= 1e-5) {
            return;
        }
        let path = Path { start: time.wrapping_sub(elapsed_ms), points, speed };
        if !blend || !self.is_set() {
            self.shown = path.at(time);
            self.last = time;
        }
        self.keys.clear();
        self.path = Some(path);
    }

    /// A `SetPosition` at client time `time`: a key on this track when `blend`, else a new track.
    pub fn set(&mut self, time: u32, position: Vec3, blend: bool) {
        // A key after a path starts from where the path has the unit (**PROVISIONAL**: the client's track kinds
        // replace each other; what a blended key keeps of a path was not read).
        if let Some(path) = self.path.take() {
            self.keys.clear();
            if blend {
                self.keys.push_back((self.last, path.at(self.last)));
            }
        }
        if !blend {
            self.keys.clear();
        }
        let time = match self.keys.back() {
            Some(&(t, _)) if since(time, t) < 0 => t,
            _ => time,
        };
        if self.keys.is_empty() {
            self.last = time;
            self.shown = position;
        }
        self.keys.push_back((time, position));
    }

    /// Whether the track has a position yet.
    pub fn is_set(&self) -> bool {
        !self.keys.is_empty() || self.path.is_some()
    }

    /// The track's own value at `time` (`FUN_140787150`), dropping the keys already passed.
    fn value(&mut self, time: u32) -> Vec3 {
        if let Some(path) = &self.path {
            return path.at(time);
        }
        while self.keys.len() > 2 && since(time, self.keys[1].0) >= 0 {
            self.keys.pop_front();
        }
        match (self.keys.front(), self.keys.get(1)) {
            (None, _) => self.shown,
            (Some(&(_, p)), None) => p,
            (Some(&(t0, p0)), Some(&(t1, p1))) => {
                if since(time, t0) < 0 {
                    p0
                } else if since(time, t1) < 0 {
                    let f = since(time, t0) as f32 / since(t1, t0) as f32;
                    p0 + (p1 - p0) * f
                } else {
                    p1
                }
            }
        }
    }

    /// The position shown at client time `now`.
    pub fn eval(&mut self, now: u32) -> Vec3 {
        if !self.is_set() {
            return self.shown;
        }
        let before = self.value(self.last);
        let target = self.value(now);
        let dt = since(now, self.last).max(0) as f32 * 0.001;
        let ease = (-dt * EASE_RATE * std::f32::consts::LN_2).exp();
        self.shown = (self.shown - before) * ease + target;
        self.last = now;
        self.shown
    }
}

/// The facing eased toward `target` over `dt` seconds at the track's rate, the short way round.
pub fn ease_yaw(shown: f32, target: f32, dt: f32) -> f32 {
    ease_angle(shown, target, dt, EASE_RATE)
}

/// Turns angle `shown` toward `target` the short way, `rate` halvings of the gap a second.
pub fn ease_angle(shown: f32, target: f32, dt: f32, rate: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let diff = (target - shown + std::f32::consts::PI).rem_euclid(tau) - std::f32::consts::PI;
    let ease = (-dt * rate * std::f32::consts::LN_2).exp();
    target - diff * ease
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_maps_a_steady_offset() {
        let mut fit = ClockFit::default();
        for i in 0..10u32 {
            fit.sample(50_000 + i * 125, 1_000 + i * 125);
        }
        assert_eq!(fit.to_client(50_000 + 2_000), Some(3_000));
        // Pairs closer than half the spacing are not taken.
        let n = fit.pairs.len();
        // A sample on another clock starts the fit afresh.
        let mut other = fit.clone();
        other.sample(3_000_000, 10_000);
        assert_eq!(other.pairs.len(), 1);
        assert_eq!(other.to_client(3_000_100), Some(10_100));
        fit.sample(50_000 + 9 * 125 + 10, 9_999);
        assert_eq!(fit.pairs.len(), n);
    }

    #[test]
    fn a_new_key_moves_the_unit_smoothly() {
        let mut track = PositionTrack::default();
        track.set(0, Vec3::ZERO, false);
        assert_eq!(track.eval(0), Vec3::ZERO);
        // Keys arrive every 125 ms, each at its arrival, as a walking unit's do; frames are 16 ms.
        let mut shown = Vec3::ZERO;
        let mut worst: f32 = 0.0;
        for frame in 1..200u32 {
            let now = frame * 16;
            if now % 125 < 16 {
                track.set(now, Vec3::new(now as f32 * 0.008, 0.0, 0.0), true);
            }
            let next = track.eval(now);
            worst = worst.max((next - shown).length());
            shown = next;
        }
        // At 8 m/s a 125 ms step is a metre; the shown unit never moves half of that in one frame.
        assert!(worst < 0.5, "{worst}");
        // 3.2 s at 8 m/s, trailing the newest key a little.
        assert!((shown.x - 24.5).abs() < 1.5, "{shown}");
    }

    #[test]
    fn a_new_track_snaps() {
        let mut track = PositionTrack::default();
        track.set(0, Vec3::ZERO, false);
        track.eval(100);
        track.set(100, Vec3::new(50.0, 0.0, 0.0), false);
        assert_eq!(track.eval(116), Vec3::new(50.0, 0.0, 0.0));
    }

    #[test]
    fn a_path_is_walked_at_its_speed_and_stops_at_the_end() {
        let mut track = PositionTrack::default();
        let points = vec![Vec3::ZERO, Vec3::new(8.0, 0.0, 0.0), Vec3::new(8.0, 0.0, 8.0)];
        track.set_path(1_000, points, 8.0, 0, false);
        assert!(track.is_set());
        assert_eq!(track.eval(1_000), Vec3::ZERO);
        // Frame by frame the unit never jumps: 16 ms at 8 m/s is 0.128 m.
        let (mut before, mut worst) = (Vec3::ZERO, 0.0f32);
        for now in (1_016..=3_500).step_by(16) {
            let shown = track.eval(now);
            worst = worst.max(shown.distance(before));
            before = shown;
        }
        assert!(worst < 0.14, "{worst}");
        assert!(before.distance(Vec3::new(8.0, 0.0, 8.0)) < 1e-3, "{before}");
    }

    #[test]
    fn a_path_sent_again_does_not_jump() {
        // The server resends a chase's path every 250 ms, each from where the unit should be by then.
        let mut track = PositionTrack::default();
        track.set_path(0, vec![Vec3::ZERO, Vec3::new(100.0, 0.0, 0.0)], 8.0, 0, false);
        let (mut before, mut worst) = (Vec3::ZERO, 0.0f32);
        for now in (16..=2_000u32).step_by(16) {
            if now % 250 < 16 {
                let from = Vec3::new(now as f32 * 0.008, 0.0, 0.0);
                track.set_path(now, vec![from, Vec3::new(100.0, 0.0, 0.0)], 8.0, 0, false);
            }
            let shown = track.eval(now);
            worst = worst.max(shown.distance(before));
            before = shown;
        }
        assert!(worst < 0.14, "{worst}");
    }

    #[test]
    fn a_path_starts_part_way_and_refuses_no_speed() {
        let mut track = PositionTrack::default();
        track.set_path(0, vec![Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0)], 0.0, 0, false);
        assert!(!track.is_set());
        track.set_path(1_000, vec![Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0)], 4.0, 500, false);
        assert_eq!(track.eval(1_000), Vec3::new(2.0, 0.0, 0.0));
        // A position after it replaces the path.
        track.set(1_100, Vec3::new(50.0, 0.0, 0.0), false);
        assert_eq!(track.eval(1_116), Vec3::new(50.0, 0.0, 0.0));
    }

    #[test]
    fn yaw_eases_the_short_way() {
        let y = ease_yaw(3.0, -3.0, 0.166);
        assert!(y > 3.0 || y < -3.0, "{y}");
    }
}
