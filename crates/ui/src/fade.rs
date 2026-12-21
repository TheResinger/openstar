//! A window's animated opacities (`+0x260`, a 0x70-byte object built by `FUN_1400c5690` the first time one is set):
//! the background's, the frame's (non-client) and the whole window's, each moving toward its target at a rate in
//! units per second, and the auto-fade styles that move them with the mouse.
//!
//! - A channel (vtable 0x140b54e00: `+8` start time, `+0x10` value, `+0x18` target, `+0x1c` rate). `FUN_1400f9c30`
//!   sets it: nothing if the target and `|rate|` are unchanged; a rate of 0 jumps to the target; otherwise it moves
//!   from where it is at `|rate|`. `FUN_1400f9b70` reads it: the value moves toward the target by
//!   `elapsed * rate`, and snaps to it when closer than that.
//! - `SetOpacity` / `SetBGOpacity` / `SetNCOpacity` (`FUN_1400ca960` / `FUN_1400caa30` / `FUN_1400cab00`): their
//!   natives (`FUN_1400db060` / `FUN_1400db3e0` / `FUN_1400db220`) pass a rate of -1 when none is given or it is 0
//!   or less, so a script's change always moves at 1 per second at least. The object is built only for a value
//!   other than 1 or a rate other than 0.
//! - The per-frame update (`FUN_1400c88f0`), for a window shown with every ancestor: `AutoFade` (bit 9) moves the
//!   window's channel, `AutoFadeNC` (bit 10) the frame's and `AutoFadeBG` (bit 11) the background's, toward 1 at
//!   7 per second (`0x140c3c1f0`) while the mouse is inside the window (`+0x1c` bit 0x80, `FUN_1400d0f30`), and
//!   toward 0 at 3 per second (`0x140b79fa0`) otherwise. The in and out values are the object's `+0x20` / `+0x24`
//!   (background) and `+0x2c` / `+0x28` (the others), 1 and 0 from its constructor, which nothing else sets.
//!   `UseParentOpacity` (bit 12) copies the parent's current values without moving.
//!
//! **PROVISIONAL**: the update also holds every window "outside" while the window manager's `+0x9b8` object says
//! so (its vtable `+0xb8`, possibly the camera holding the mouse), and floors the out value at 0.5 while the manager's
//! `+0xb09` flag is set; neither is known, so neither is done. `UseParentOpacity` copies only the background and
//! frame values: our renderer already multiplies a window's opacity by its parent's ([`crate::render`]), so copying
//! that one too would count it twice.

/// One animated value (vtable 0x140b54e00).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FadeChannel {
    /// When the value last moved (seconds of tree time).
    start: f64,
    value: f32,
    target: f32,
    /// Units per second; 0 when still.
    rate: f32,
}

impl FadeChannel {
    pub fn new(value: f32) -> FadeChannel {
        FadeChannel { start: 0.0, value, target: value, rate: 0.0 }
    }

    /// The value at `now` (`FUN_1400f9b70`).
    pub fn value(&self, now: f64) -> f32 {
        if self.value == self.target || self.rate == 0.0 {
            return self.value;
        }
        let step = ((now - self.start).max(0.0) as f32) * self.rate;
        let d = self.target - self.value;
        if d.abs() < step { self.target } else { self.value + step.copysign(d) }
    }

    pub fn target(&self) -> f32 {
        self.target
    }

    /// Move toward `target` at `|rate|` per second, or jump to it for a rate of 0 (`FUN_1400f9c30`).
    pub fn set(&mut self, now: f64, target: f32, rate: f32) {
        if target == self.target && rate.abs() == self.rate {
            return;
        }
        // The client reads every channel each frame, so its stored value is where the channel is now.
        self.value = self.value(now);
        self.start = now;
        self.target = target;
        self.rate = if rate == 0.0 {
            self.value = target;
            0.0
        } else if target != self.value {
            rate.abs()
        } else {
            0.0
        };
    }

    /// Jump to `value` and stop (`FUN_1400c88f0`'s `UseParentOpacity` copy).
    pub fn hold(&mut self, now: f64, value: f32) {
        *self = FadeChannel { start: now, value, target: value, rate: 0.0 };
    }
}

/// Which of a window's three opacities.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opacity {
    Window,
    Background,
    Frame,
}

/// The fade object (`+0x260`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowFade {
    pub background: FadeChannel,
    pub frame: FadeChannel,
    pub window: FadeChannel,
}

impl WindowFade {
    pub fn channel_mut(&mut self, which: Opacity) -> &mut FadeChannel {
        match which {
            Opacity::Window => &mut self.window,
            Opacity::Background => &mut self.background,
            Opacity::Frame => &mut self.frame,
        }
    }
}

/// The auto-fade styles' bits in [`crate::Window::auto_fade`].
pub const AUTO_FADE: u8 = 1;
pub const AUTO_FADE_NC: u8 = 2;
pub const AUTO_FADE_BG: u8 = 4;
pub const USE_PARENT_OPACITY: u8 = 8;

/// The rate an auto-faded value comes back at with the mouse inside (`0x140c3c1f0`: 7 at both of its indices).
pub const FADE_IN_RATE: f32 = 7.0;
/// The rate it goes at with the mouse outside (`0x140b79fa0`).
pub const FADE_OUT_RATE: f32 = 3.0;

/// The rate a script's `SetOpacity` and the like move at (the natives' -1 for none or 0 or less).
pub fn script_rate(rate: Option<f32>) -> f32 {
    match rate {
        Some(r) if r > 0.0 => r,
        _ => -1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_at_its_rate_and_snaps() {
        let mut c = FadeChannel::new(1.0);
        c.set(10.0, 0.2, 1.0);
        assert_eq!(c.value(10.0), 1.0);
        assert!((c.value(10.5) - 0.5).abs() < 1e-6);
        assert_eq!(c.value(10.81), 0.2);
        assert_eq!(c.value(20.0), 0.2);
    }

    #[test]
    fn zero_rate_jumps_and_negative_rate_moves() {
        let mut c = FadeChannel::new(1.0);
        c.set(0.0, 0.3, 0.0);
        assert_eq!(c.value(0.0), 0.3);
        c.set(1.0, 1.0, -1.0);
        assert!((c.value(1.5) - 0.8).abs() < 1e-6);
    }

    #[test]
    fn a_new_target_starts_from_where_it_is() {
        let mut c = FadeChannel::new(0.0);
        c.set(0.0, 1.0, 1.0);
        c.set(0.5, 0.0, 3.0);
        assert!((c.value(0.6) - 0.2).abs() < 1e-6);
        // The same target and rate again leaves it moving.
        c.set(0.6, 0.0, 3.0);
        assert!((c.value(0.6) - 0.2).abs() < 1e-6);
    }

    #[test]
    fn script_rates_default_to_one_per_second() {
        assert_eq!(script_rate(None), -1.0);
        assert_eq!(script_rate(Some(0.0)), -1.0);
        assert_eq!(script_rate(Some(4.0)), 4.0);
    }
}
