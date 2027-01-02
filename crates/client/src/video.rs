//! The window and display settings the Options screen's Video page sets: the window mode, the full-screen display
//! mode, vertical sync and the frame cap, read from the console variables and applied to the window, the
//! swapchain and the frame loop, and the window's own size and position written back to them.
//!
//! The Options addon (`ProtectedAddons/Options`) picks one of three modes through two variables: windowed
//! (`video.fullscreen` false), full screen in a borderless window (`video.fullscreen` true, `video.exclusive`
//! false) and exclusive full screen (both true) at `video.exclusiveDisplayMode`'s `(width, height, refresh)`. A
//! change applies as soon as it is set, which is when the client calls the variable's change callback
//! (`openstar_lua::cvars`); the addon reverts it after 15 seconds unless the player keeps it.
//!
//! `EnumerateDisplayModes` (`FUN_140042c70`) lists the renderer's display modes as `"%dx%d@%d"` and marks the one
//! that matches the current display mode; here they are the window's monitor's video modes, one per size and
//! refresh rate, in ascending order. **PROVISIONAL**: the renderer's own enumeration and its order are not traced.
//!
//! **PROVISIONAL**: `video.windowSize` and `video.windowPos` are taken as the window's outer rectangle (the real
//! client's `User.ini` has `windowPos=-7,0` beside a 1447-pixel-high size on a 1440-pixel monitor, the invisible
//! resize borders included), and they are written whenever the window moves or is resized while windowed; where
//! the client writes them is not traced. `video.framerateMax` caps the frame rate in every mode, and vertical sync
//! off presents through the mailbox mode, or immediately when the surface has no mailbox mode.

use std::time::{Duration, Instant};

use openstar_lua::cvars::{EXCLUSIVE_DISPLAY_MODE, WINDOW_POS, WINDOW_SIZE};
use openstar_lua::options::DisplayMode;
use openstar_lua::{CVar, ConsoleVariables};
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::monitor::{MonitorHandle, VideoModeHandle};
use winit::window::{Fullscreen, Window};

pub const FULLSCREEN: &str = "video.fullscreen";
pub const EXCLUSIVE: &str = "video.exclusive";
pub const VERTICAL_SYNC: &str = "video.verticalSync";
pub const FRAMERATE_MAX: &str = "video.framerateMax";
pub const WINDOW_MAXIMIZED: &str = "video.windowMaximized";

/// The variables whose change re-applies the window mode.
const MODE_VARS: [&str; 3] = [FULLSCREEN, EXCLUSIVE, EXCLUSIVE_DISPLAY_MODE];

/// How long before a frame is due the frame loop wakes to wait for it.
const SLEEP_MARGIN: Duration = Duration::from_micros(1500);

/// The window mode the variables ask for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WindowMode {
    Windowed,
    Borderless,
    /// `(width, height, refresh)`; all zero for the monitor's current mode.
    Exclusive(u32, u32, u32),
}

/// The video settings, read from the console variables.
#[derive(Debug, Clone, PartialEq)]
pub struct VideoSettings {
    pub mode: WindowMode,
    pub vsync: bool,
    /// Frames per second, at least 15 (the variable's range).
    pub framerate_max: u32,
    /// The window's outer size and position; `None` until set.
    pub window_size: Option<(i32, i32)>,
    pub window_pos: Option<(i32, i32)>,
    pub maximized: bool,
}

fn get_bool(cvars: &ConsoleVariables, name: &str, default: bool) -> bool {
    match cvars.borrow().value(name) {
        Some(CVar::Bool(b)) => *b,
        _ => default,
    }
}

fn get_pair(cvars: &ConsoleVariables, name: &str) -> Option<(i32, i32)> {
    match cvars.borrow().value(name) {
        Some(CVar::Vector([x, y, _])) => Some((*x as i32, *y as i32)),
        _ => None,
    }
}

impl VideoSettings {
    pub fn read(cvars: &ConsoleVariables) -> VideoSettings {
        let mode = match (get_bool(cvars, FULLSCREEN, true), get_bool(cvars, EXCLUSIVE, true)) {
            _ if in_gamescope() => WindowMode::Borderless,
            (false, _) => WindowMode::Windowed,
            (true, false) => WindowMode::Borderless,
            (true, true) => {
                let (w, h, r) = match cvars.borrow().value(EXCLUSIVE_DISPLAY_MODE) {
                    Some(CVar::Vector([w, h, r])) => (*w as u32, *h as u32, *r as u32),
                    _ => (0, 0, 0),
                };
                WindowMode::Exclusive(w, h, r)
            }
        };
        let framerate_max = match cvars.borrow().value(FRAMERATE_MAX) {
            Some(CVar::Number(n)) => *n as u32,
            _ => 120,
        };
        let size = get_pair(cvars, WINDOW_SIZE).filter(|&(w, h)| w > 0 && h > 0);
        VideoSettings {
            mode,
            vsync: get_bool(cvars, VERTICAL_SYNC, false),
            framerate_max: framerate_max.max(1),
            window_size: size,
            window_pos: size.and(get_pair(cvars, WINDOW_POS)),
            maximized: get_bool(cvars, WINDOW_MAXIMIZED, false),
        }
    }
}

/// Whether the window is shown by gamescope, as in the Steam Deck's Gaming Mode. There is no desktop there: a window larger
/// than the screen it gives is shrunk to fit, but the mouse only reaches as much of it as the screen's own size, so the
/// window is always as large as the screen.
///
/// **DELIBERATE DEVIATION** (`docs/CONTROLLER.md`): the window mode of the settings is not followed there. It is
/// known by the variables gamescope and its session set, as tried in Gaming Mode on a Steam Deck.
pub fn in_gamescope() -> bool {
    std::env::var_os("GAMESCOPE_WAYLAND_DISPLAY").is_some()
        || std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.eq_ignore_ascii_case("gamescope"))
}

/// Whether a dev switch fixes the window (`OPENSTAR_WINDOW_SIZE`, `OPENSTAR_CAPTURE`): then it stays a window of
/// that size and the player's window settings are neither applied nor written.
pub fn window_fixed() -> bool {
    std::env::var_os("OPENSTAR_WINDOW_SIZE").is_some() || std::env::var_os("OPENSTAR_CAPTURE").is_some()
}

/// `EnumerateDisplayModes`' list for `monitor`: one entry per size and refresh rate (in whole hertz), ascending,
/// the monitor's current mode marked.
pub fn display_modes(monitor: Option<&MonitorHandle>) -> Vec<DisplayMode> {
    let Some(monitor) = monitor else {
        return vec![DisplayMode { width: 1920, height: 1080, refresh: 60, current: true }];
    };
    let current = (monitor.size(), monitor.refresh_rate_millihertz().map(hertz));
    let mut modes: Vec<DisplayMode> = monitor
        .video_modes()
        .map(|m| {
            let (size, refresh) = (m.size(), hertz(m.refresh_rate_millihertz()));
            let current = current.0 == size && current.1 == Some(refresh);
            DisplayMode { width: size.width, height: size.height, refresh, current }
        })
        .collect();
    modes.sort_by_key(|m| (m.width, m.height, m.refresh, !m.current));
    modes.dedup_by_key(|m| (m.width, m.height, m.refresh));
    modes
}

fn hertz(millihertz: u32) -> u32 {
    (millihertz + 500) / 1000
}

/// The monitor's video mode for `(width, height, refresh)`, the largest bit depth; its current mode for zeros or a
/// mode it does not have.
fn video_mode(monitor: &MonitorHandle, (w, h, r): (u32, u32, u32)) -> Option<VideoModeHandle> {
    let size = if w == 0 { monitor.size() } else { PhysicalSize::new(w, h) };
    let refresh = if r == 0 { monitor.refresh_rate_millihertz().map(hertz) } else { Some(r) };
    let pick = |want: Option<u32>| {
        monitor
            .video_modes()
            .filter(|m| m.size() == size && want.is_none_or(|r| hertz(m.refresh_rate_millihertz()) == r))
            .max_by_key(|m| (m.bit_depth(), m.refresh_rate_millihertz()))
    };
    pick(refresh).or_else(|| pick(None)).or_else(|| {
        let size = monitor.size();
        monitor.video_modes().filter(|m| m.size() == size).max_by_key(|m| (m.bit_depth(), m.refresh_rate_millihertz()))
    })
}

/// The window's mode and size for `settings`, as the window is made: the attributes' fullscreen and size.
pub fn initial_fullscreen(settings: &VideoSettings, monitor: Option<&MonitorHandle>) -> Option<Fullscreen> {
    match settings.mode {
        WindowMode::Windowed => None,
        WindowMode::Borderless => Some(Fullscreen::Borderless(monitor.cloned())),
        WindowMode::Exclusive(w, h, r) => match monitor.and_then(|m| video_mode(m, (w, h, r))) {
            Some(mode) => Some(Fullscreen::Exclusive(mode)),
            None => Some(Fullscreen::Borderless(monitor.cloned())),
        },
    }
}

/// Keeps the window, the swapchain and the frame loop in step with the video settings.
pub struct Video {
    pub settings: VideoSettings,
    /// No settings applied or written (a dev switch fixed the window).
    fixed: bool,
    /// When the next frame may start.
    next_frame: Instant,
}

impl Video {
    pub fn new(cvars: &ConsoleVariables) -> Video {
        Video { settings: VideoSettings::read(cvars), fixed: window_fixed(), next_frame: Instant::now() }
    }

    pub fn fixed(&self) -> bool {
        self.fixed
    }

    /// Restore the windowed size and position after the window is made (winit sets the inner size; the variables
    /// hold the outer one).
    pub fn restore_window(&self, window: &Window) {
        if self.fixed || self.settings.mode != WindowMode::Windowed {
            return;
        }
        if let Some((w, h)) = self.settings.window_size {
            let (outer, inner) = (window.outer_size(), window.inner_size());
            let dw = outer.width.saturating_sub(inner.width) as i32;
            let dh = outer.height.saturating_sub(inner.height) as i32;
            let _ = window.request_inner_size(PhysicalSize::new((w - dw).max(1) as u32, (h - dh).max(1) as u32));
        }
        if let Some((x, y)) = self.settings.window_pos {
            window.set_outer_position(PhysicalPosition::new(x, y));
        }
        if self.settings.maximized {
            window.set_maximized(true);
        }
    }

    /// The variables that changed this frame: re-apply the window mode when one of its variables moved, and
    /// return whether vertical sync changed (the swapchain is to be rebuilt).
    pub fn on_changed(&mut self, changed: &[String], cvars: &ConsoleVariables, window: &Window) -> bool {
        if changed.is_empty() {
            return false;
        }
        let new = VideoSettings::read(cvars);
        // A dev switch fixes the window, not the frame cap or vertical sync.
        let mode_changed =
            !self.fixed && changed.iter().any(|c| MODE_VARS.iter().any(|v| v.eq_ignore_ascii_case(c)));
        let vsync_changed = new.vsync != self.settings.vsync;
        if mode_changed && new.mode != self.settings.mode {
            log::info!(target: "video", "window mode {:?} -> {:?}", self.settings.mode, new.mode);
            window.set_fullscreen(initial_fullscreen(&new, window.current_monitor().as_ref()));
            if new.mode == WindowMode::Windowed {
                let restore = Video { settings: new.clone(), fixed: false, next_frame: self.next_frame };
                restore.restore_window(window);
            }
        }
        self.settings = new;
        vsync_changed
    }

    /// The window moved or was resized: while windowed, record its outer rectangle and whether it is maximized.
    pub fn record_window(&self, window: &Window, cvars: &ConsoleVariables) {
        if self.fixed || self.settings.mode != WindowMode::Windowed || window.is_minimized() == Some(true) {
            return;
        }
        let maximized = window.is_maximized();
        let mut cvars = cvars.borrow_mut();
        cvars.set(WINDOW_MAXIMIZED, CVar::Bool(maximized));
        if maximized {
            return;
        }
        let size = window.outer_size();
        cvars.set(WINDOW_SIZE, CVar::Vector([f64::from(size.width), f64::from(size.height), 0.0]));
        if let Ok(pos) = window.outer_position() {
            cvars.set(WINDOW_POS, CVar::Vector([f64::from(pos.x), f64::from(pos.y), 0.0]));
        }
    }

    /// Wait out the rest of the frame `video.framerateMax` allows, then start the next one.
    pub fn limit_frame(&mut self) {
        // `OPENSTAR_NO_FRAME_CAP=1` leaves the cap out, to measure past the 180 frames a second the setting ends at.
        static NO_CAP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *NO_CAP.get_or_init(|| std::env::var_os("OPENSTAR_NO_FRAME_CAP").is_some()) {
            return;
        }
        let period = Duration::from_secs_f64(1.0 / f64::from(self.settings.framerate_max));
        // A sleep wakes up to a millisecond late, which made the frame times, and every step of what moves by them,
        // uneven by a tenth at 120 frames a second: the last part is waited out awake.
        let left = self.next_frame.saturating_duration_since(Instant::now());
        if left > SLEEP_MARGIN {
            std::thread::sleep(left - SLEEP_MARGIN);
        }
        while Instant::now() < self.next_frame {
            std::hint::spin_loop();
        }
        // A frame that ran long starts the schedule again rather than rushing the next ones.
        let start = Instant::now();
        self.next_frame = if start > self.next_frame + period { start + period } else { self.next_frame + period };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_read_the_three_modes() {
        let cvars = openstar_lua::new_console_variables();
        // The client's defaults: exclusive full screen at the current mode, no vsync, 120 fps.
        let s = VideoSettings::read(&cvars);
        assert_eq!(s.mode, WindowMode::Exclusive(0, 0, 0));
        assert!(!s.vsync);
        assert_eq!(s.framerate_max, 120);
        assert_eq!(s.window_size, None);
        cvars.borrow_mut().set(FULLSCREEN, CVar::Bool(false));
        assert_eq!(VideoSettings::read(&cvars).mode, WindowMode::Windowed);
        cvars.borrow_mut().set(FULLSCREEN, CVar::Bool(true));
        cvars.borrow_mut().set(EXCLUSIVE, CVar::Bool(false));
        assert_eq!(VideoSettings::read(&cvars).mode, WindowMode::Borderless);
        cvars.borrow_mut().set(EXCLUSIVE, CVar::Bool(true));
        cvars.borrow_mut().set(EXCLUSIVE_DISPLAY_MODE, CVar::Vector([2560.0, 1440.0, 144.0]));
        assert_eq!(VideoSettings::read(&cvars).mode, WindowMode::Exclusive(2560, 1440, 144));
        let ini = "video.windowSize=2272,1447\r\nvideo.windowPos=-7,0\r\n";
        cvars.borrow_mut().load_ini(openstar_lua::cvars::Layer::User, ini);
        let s = VideoSettings::read(&cvars);
        assert_eq!((s.window_size, s.window_pos), (Some((2272, 1447)), Some((-7, 0))));
    }
}
