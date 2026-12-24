//! The window's keys and mouse buttons as the input manager's window messages (`spec/rules/key-bindings.md` §6.1),
//! through the bindings to the input actions they start and end.

use std::time::Instant;

use openstar_lua::input_dispatch::ActionEvent;
use openstar_lua::keybinding::{KeyBindings, DEVICE_KEYBOARD, DEVICE_MOUSE, MOD_ALT, MOD_CTRL, MOD_SHIFT};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::PhysicalKey;

use crate::scancode::scan_code;

/// The held modifiers, the clock the press times are read from, and the world's context bits.
pub struct WorldInput {
    held: u32,
    epoch: Instant,
    /// A fraction of a wheel notch left over from pixel scrolling.
    wheel: f32,
    /// The context the world hands the input manager each frame (`world + 0x75d0`, `FUN_1404d7600`).
    pub context: u32,
    /// The cursor at the last move, for the mouse look's movement.
    cursor: CursorTrack,
}

/// The cursor's last place, and the place it was put back to while that has not been heard of yet.
///
/// Putting the cursor back is asked of the window, and its move comes as a message like any other, behind the moves
/// the mouse made before it. Taking the put-back place as the last one at once counted those earlier moves from the
/// wrong place. Nor does the put-back come as a move to exactly that place: Windows reports one move for wherever
/// the cursor is by then, so it already holds what the mouse did since, and waiting for a move onto the place itself
/// counted the whole way back as the mouse's. That turned the view back to where the drag began, a snap.
///
/// So the trail goes on from where it was, and the first move that lies nearer the put-back place than the trail's
/// end is taken as the put-back with the mouse's movement since: only its distance from that place counts.
#[derive(Clone, Copy, Default)]
pub(crate) struct CursorTrack {
    pub last: Option<(f64, f64)>,
    /// Where the cursor was put, and how many moves have come since.
    put: Option<((f64, f64), u32)>,
}

impl CursorTrack {
    /// How many moves a put-back is waited for: the ones queued before it are few.
    const WAIT: u32 = 16;

    /// The cursor is at `now`: how far the mouse moved it.
    pub fn moved(&mut self, now: (f64, f64)) -> (f32, f32) {
        let far = |a: (f64, f64)| (now.0 - a.0).hypot(now.1 - a.1);
        if let Some((at, n)) = self.put {
            if self.last.is_none_or(|last| far(at) < far(last)) {
                (self.put, self.last) = (None, Some(now));
                return ((now.0 - at.0) as f32, (now.1 - at.1) as f32);
            }
            self.put = (n < Self::WAIT).then_some((at, n + 1));
        }
        let step = self.last.map_or((0.0, 0.0), |last| ((now.0 - last.0) as f32, (now.1 - last.1) as f32));
        self.last = Some(now);
        step
    }

    /// The window was asked to put the cursor at `at`.
    pub fn put_back(&mut self, at: (f64, f64)) {
        self.put = Some((at, 0));
    }

    /// Whether a put-back is still on its way.
    pub fn waiting(&self) -> bool {
        self.put.is_some()
    }
}

impl WorldInput {
    pub fn new() -> WorldInput {
        WorldInput { held: 0, epoch: Instant::now(), wheel: 0.0, context: 0, cursor: CursorTrack::default() }
    }

    /// The cursor was put at `at`, which is no movement of the mouse.
    pub fn cursor_put_back(&mut self, at: (f64, f64)) {
        self.cursor.put_back(at);
    }

    /// Milliseconds since the input started, the clock press times are read from.
    pub fn now_ms(&self) -> u64 {
        self.epoch.elapsed().as_millis() as u64
    }

    /// The actions a window event starts and ends. `ui_took`: an in-game window used the event, so a press goes no
    /// further (releases always do, so what went down comes up).
    pub fn route(&mut self, event: &WindowEvent, ui_took: bool, b: &KeyBindings) -> Vec<ActionEvent> {
        let now = self.epoch.elapsed().as_millis() as u32;
        let context = self.context;
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                let (dx, dy) = self.cursor.moved((position.x, position.y));
                if (dx, dy) != (0.0, 0.0) {
                    b.mouse_moved(dx, dy);
                }
                Vec::new()
            }
            WindowEvent::ModifiersChanged(m) => {
                let s = m.state();
                self.held = (s.shift_key() as u32 * MOD_SHIFT)
                    | (s.control_key() as u32 * MOD_CTRL)
                    | (s.alt_key() as u32 * MOD_ALT);
                Vec::new()
            }
            // `WM_ACTIVATEAPP` going inactive.
            WindowEvent::Focused(false) => {
                self.held = 0;
                b.release_all();
                Vec::new()
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(k) = event.physical_key else { return Vec::new() };
                let Some(code) = scan_code(k) else { return Vec::new() };
                match event.state {
                    // Auto-repeat is dropped (lParam bit 30).
                    ElementState::Pressed if !ui_took && !event.repeat => {
                        b.press(DEVICE_KEYBOARD, code, self.held, context, now)
                    }
                    ElementState::Pressed => Vec::new(),
                    ElementState::Released => b.release(DEVICE_KEYBOARD, code, now),
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let code = match button {
                    MouseButton::Left => 0,
                    MouseButton::Right => 1,
                    MouseButton::Middle => 2,
                    MouseButton::Back => 3,
                    MouseButton::Forward => 4,
                    MouseButton::Other(_) => return Vec::new(),
                };
                match state {
                    ElementState::Pressed if !ui_took => b.press(DEVICE_MOUSE, code, self.held, context, now),
                    ElementState::Pressed => Vec::new(),
                    ElementState::Released => b.release(DEVICE_MOUSE, code, now),
                }
            }
            // `WM_MOUSEWHEEL`: button 5 (up) or 6 (down) once per notch, which cannot be held. PROVISIONAL: pressed
            // and released at once.
            WindowEvent::MouseWheel { delta, .. } if !ui_took => {
                self.wheel += match delta {
                    MouseScrollDelta::LineDelta(_, y) => *y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
                };
                let notches = self.wheel.trunc();
                self.wheel -= notches;
                let code = if notches > 0.0 { 5 } else { 6 };
                let mut out = Vec::new();
                for _ in 0..notches.abs() as u32 {
                    out.extend(b.press(DEVICE_MOUSE, code, self.held, context, now));
                    out.extend(b.release(DEVICE_MOUSE, code, now));
                }
                out
            }
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_queued_before_a_put_back_are_counted_from_the_trail() {
        let mut c = CursorTrack::default();
        assert_eq!(c.moved((500.0, 300.0)), (0.0, 0.0));
        assert_eq!(c.moved((550.0, 300.0)), (50.0, 0.0));
        // Put back to (500, 300); two moves made before it are still on their way.
        c.put_back((500.0, 300.0));
        assert!(c.waiting());
        assert_eq!(c.moved((560.0, 300.0)), (10.0, 0.0));
        assert_eq!(c.moved((575.0, 302.0)), (15.0, 2.0));
        // The put-back comes with what the mouse did since: 6 right and 1 up of the place, not 69 left.
        assert_eq!(c.moved((506.0, 299.0)), (6.0, -1.0));
        assert!(!c.waiting());
        assert_eq!(c.moved((510.0, 299.0)), (4.0, 0.0));
    }

    #[test]
    fn a_drag_across_many_put_backs_adds_up_to_the_mouse() {
        // 12 px a move to the right, put back whenever 40 px off: the sum is the mouse's own way.
        let (hold, mut at, mut sum) = ((500.0, 300.0), 500.0, 0.0);
        let mut c = CursorTrack::default();
        c.moved(hold);
        for _ in 0..100 {
            at += 12.0;
            sum += c.moved((at, 300.0)).0;
            if !c.waiting() && at - hold.0 > 40.0 {
                c.put_back(hold);
                // One more move was queued before it; the next is reported from the place.
                at += 12.0;
                sum += c.moved((at, 300.0)).0;
                at = hold.0;
            }
        }
        assert!(sum > 100.0 * 12.0, "{sum}");
    }

    #[test]
    fn a_put_back_never_heard_of_is_given_up() {
        let mut c = CursorTrack::default();
        c.moved((100.0, 100.0));
        c.put_back((0.0, 0.0));
        for i in 0..=CursorTrack::WAIT {
            c.moved((100.0 + i as f64, 100.0));
        }
        assert!(!c.waiting());
    }
}
