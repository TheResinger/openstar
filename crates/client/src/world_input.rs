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
    cursor: Option<(f64, f64)>,
}

impl WorldInput {
    pub fn new() -> WorldInput {
        WorldInput { held: 0, epoch: Instant::now(), wheel: 0.0, context: 0, cursor: None }
    }

    /// The cursor was put at `at`, which is no movement of the mouse.
    pub fn cursor_put_back(&mut self, at: (f64, f64)) {
        self.cursor = Some(at);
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
                if let Some((x, y)) = self.cursor {
                    b.mouse_moved((position.x - x) as f32, (position.y - y) as f32);
                }
                self.cursor = Some((position.x, position.y));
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
