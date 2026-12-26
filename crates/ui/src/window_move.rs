//! Moving and sizing windows with the mouse: the `Moveable`, `Sizable` and `RequireMetaKeyToMove` flags.
//!
//! - A left press on a window (`FUN_1400d2120`, the base window's press, when it is enabled) first tries the sizing
//!   handles of a `Sizable` window, in the order top-left, top, top-right, right, bottom-right, bottom, bottom-left,
//!   left (`FUN_1400df5a0`): the rect of its template's adornment with that `ResizeHandle` (`+0x138`, filled from the
//!   template at `0x1400c7323`), else an 8 px square inside its rect (`FUN_1400e73b0`), each one only while its bit of
//!   `+0x1f` is set (all of them at first, `0x1400c5d95`; `Window:SetCanResize(nHandle, bCan)`, `FUN_1400dfa90`, with
//!   `nHandle` 1..8). A press on a handle moves the edges it touches: the left edge for 0, 6 and 7, the top for 0..2,
//!   the right for 2..4, the bottom for 4..6.
//! - Otherwise a `Moveable` window moves whole, unless it has `RequireMetaKeyToMove` and the meta key is not held
//!   (`mgr+0x6c & mgr+0xb3c`). The meta key is Ctrl (`mgr+0x6c = 2`, `0x1400e2fde`); `Apollo.SetMoveMetaKey`, which no
//!   stock addon calls, is the only thing that changes it.
//! - A button's own press (`FUN_140130ce0`) calls the base window's only while the button is disabled, or for another
//!   mouse button without its flag `+0x298` bit 7: a left press on an enabled button neither sizes nor moves it.
//! - Either way the press starts the move (`FUN_1400ca2d0`: the manager's capture `+0xb48`, the mouse kept at
//!   `+0x358`, the edges in `+0x1d`), and the window gets no `MouseButtonDown`.
//! - While it moves, each mouse move shifts the moving edges' offsets by how far the mouse went since the last one
//!   (`FUN_1400d23b0` -> `FUN_1400cbe10`) and the window gets no `MouseMove`. When one edge of a pair moves alone, the
//!   width or height is kept within `SetSizingMinimum` / `SetSizingMaximum` (`+0x100`, `+0x108`, 0 and 32000 at
//!   first) by moving that edge back. Then the window gets `WindowMove` (event 5) with its new rect, in its parent's
//!   coordinates (`FUN_1400cb890`).
//! - The button going up ends it (`FUN_1400ca410`).
//!
//! A tab torn out of its group moves in the same way ([`crate::tab`]).
//!
//! **PROVISIONAL**: `MaintainAspectRatio` (`+0x3a8`) and the manager's `TopLevelWindowMove` (`FUN_1400eaa10`) are not
//! built. The hover cursor the handles set (`FUN_1400d1710`, the template's `Resize*Cursor`) is not drawn.
//!
//! The chat (`CRB_ChatWindow`) has an adornment for handle 5, a 15 px square in its bottom-right corner, which
//! moves the bottom edge alone, but the default square of handle 4 in the corner is tested first and moves both:
//! the real client's chat sizes both ways from its corner and only up and down along the bottom (2026-12-20).

use crate::geom::Rect;
use crate::tree::{WindowId, WindowTree};
use crate::EventArg;

/// The side of a sizing handle (`FUN_1400e73b0`).
pub const HANDLE_SIZE: f32 = 8.0;
/// The meta key that lets a `RequireMetaKeyToMove` window move: Ctrl (`mgr+0x6c`).
pub const MOVE_META_KEY: u32 = 2;
/// The sizing maximum a window starts with (`0x1400c5a8e`).
pub const SIZING_MAX: f32 = 32000.0;

/// A window the mouse is moving.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct WindowMove {
    pub id: WindowId,
    /// Where the mouse last moved it from (`+0x358`).
    pub last: (f32, f32),
    /// The edges that move: left, top, right, bottom (`+0x1d` bits 0x8, 0x10, 0x20, 0x40).
    pub edges: [bool; 4],
    /// A tab torn out of its group (`0x140c63690`), which a tab strip can take ([`crate::tab`]).
    pub torn_tab: bool,
}

/// The edges sizing handle `i` moves.
fn handle_edges(i: usize) -> [bool; 4] {
    [matches!(i, 0 | 6 | 7), i <= 2, matches!(i, 2..=4), matches!(i, 4..=6)]
}

impl WindowTree {
    /// The modifier keys held: Shift 1, Ctrl 2, Alt 4 (`mgr+0xb3c`, read on each mouse message in `FUN_1400e6960`).
    pub fn set_meta_keys(&mut self, keys: u32) {
        self.meta_keys = keys;
    }

    /// Sizing handle `i` (0..8) of `id`, in screen space, or `None` while it is off (`FUN_1400df5a0`).
    pub fn sizing_handle(&self, id: WindowId, i: usize) -> Option<Rect> {
        let w = self.get(id)?;
        if i >= 8 || w.sizing_handles & (1 << i) == 0 {
            return None;
        }
        let r = w.rect;
        let (wd, ht) = (r.width().trunc(), r.height().trunc());
        // A template's adornment for the handle: its anchors in the window (FUN_14014e8d0).
        if let Some((p, o)) = w.sizing_rects[i] {
            let at = |k: usize, len: f32, origin: f32| origin + p[k] * len + o[k];
            return Some(Rect::new(at(0, wd, r.left), at(1, ht, r.top), at(2, wd, r.left), at(3, ht, r.top)));
        }
        // Otherwise FUN_1400e73b0, in whole pixels, halving with the sign's rounding.
        let mid = |len: f32| ((len - HANDLE_SIZE) / 2.0).trunc();
        let (x, y) = match i {
            0 => (0.0, 0.0),
            1 => (mid(wd), 0.0),
            2 => (wd - HANDLE_SIZE, 0.0),
            3 => (wd - HANDLE_SIZE, mid(ht)),
            4 => (wd - HANDLE_SIZE, ht - HANDLE_SIZE),
            5 => (mid(wd), ht - HANDLE_SIZE),
            6 => (0.0, ht - HANDLE_SIZE),
            _ => (0.0, mid(ht)),
        };
        let (l, t) = (r.left + x, r.top + y);
        Some(Rect::new(l, t, l + HANDLE_SIZE, t + HANDLE_SIZE))
    }

    /// A left press on `id`: it, or else the window it lies in, starts sizing or moving ([`Self::press_move_one`]).
    ///
    /// **PROVISIONAL**: that the press goes on to the parent is seen on the real client and not read in it: its
    /// minimap moves from a Ctrl press anywhere on it and sizes from its resize art (2026-12-23), though a plain
    /// window lies over the whole form. Here it goes up through plain windows that handle no mouse button.
    pub(crate) fn press_move(&mut self, id: WindowId) -> bool {
        let mut at = id;
        loop {
            if self.press_move_one(at) {
                return true;
            }
            let Some(w) = self.get(at) else { return false };
            let handles = w.events.iter().any(|(e, _)| e == "MouseButtonDown" || e == "MouseButtonUp");
            if w.class != "Window" || handles {
                return false;
            }
            match w.parent() {
                Some(p) => at = p,
                None => return false,
            }
        }
    }

    /// A left press on `id`, which is enabled (`FUN_1400d2120`): starts sizing it from a handle, or moving it.
    /// Returns whether it did, in which case the press is not the window's `MouseButtonDown`.
    fn press_move_one(&mut self, id: WindowId) -> bool {
        let Some(w) = self.get(id) else { return false };
        let (mx, my) = self.mouse;
        if w.sizable {
            if let Some(i) = (0..8).find(|&i| self.sizing_handle(id, i).is_some_and(|r| r.contains(mx, my))) {
                self.begin_move(id, handle_edges(i), false);
                return true;
            }
        }
        if w.moveable && (!w.require_meta_key_to_move || self.meta_keys & MOVE_META_KEY != 0) {
            self.begin_move(id, [true; 4], false);
            return true;
        }
        false
    }

    /// The mouse starts moving `edges` of `id` (`FUN_1400ca2d0`).
    pub(crate) fn begin_move(&mut self, id: WindowId, edges: [bool; 4], torn_tab: bool) {
        self.moving = Some(WindowMove { id, last: self.mouse, edges, torn_tab });
    }

    /// The mouse moved to (x, y) with a window moving: its edges follow (`FUN_1400d23b0`, `FUN_1400cbe10`), and a
    /// torn-out tab may join the strip under the mouse. Returns whether a window was moving.
    pub(crate) fn move_window(&mut self, x: f32, y: f32) -> bool {
        let Some(m) = self.moving else { return false };
        if m.torn_tab {
            // The tab window sends message 0x402 before it moves (0x140179eb8).
            if self.take_torn_tab(m.id, x, y) {
                return true;
            }
        }
        let (dx, dy) = (x - m.last.0, y - m.last.1);
        self.moving = Some(WindowMove { last: (x, y), ..m });
        let parent_origin = self
            .get(m.id)
            .and_then(|w| w.parent())
            .and_then(|p| self.get(p))
            .map(|p| (p.rect.left, p.rect.top))
            .unwrap_or_default();
        let Some(w) = self.get_mut(m.id) else {
            self.moving = None;
            return false;
        };
        let [l, t, r, b] = m.edges;
        let mut d = [if l { dx } else { 0.0 }, if t { dy } else { 0.0 }, if r { dx } else { 0.0 }, if b { dy } else { 0.0 }];
        // One edge of a pair moving alone: the size is kept within the sizing limits, the smallest first.
        let sizes = [(w.rect.width(), w.sizing_min.0, w.sizing_max.0), (w.rect.height(), w.sizing_min.1, w.sizing_max.1)];
        for (lo, (now, min, max)) in sizes.into_iter().enumerate() {
            let delta = if lo == 0 { dx } else { dy };
            let (near, far) = (m.edges[lo], m.edges[lo + 2]);
            let (shrink, grow) = match (near, far) {
                (true, false) => (delta > 0.0, delta < 0.0),
                (false, true) => (delta < 0.0, delta > 0.0),
                _ => (false, false),
            };
            let size = |d: &[f32; 4]| now + d[lo + 2] - d[lo];
            for (on, limit, past) in [(shrink, min, (|s: f32, l: f32| s < l) as fn(f32, f32) -> bool), (grow, max, |s, l| s > l)] {
                if on && past(size(&d), limit) {
                    let fix = limit - size(&d);
                    if near {
                        d[lo] -= fix;
                    }
                    if far {
                        d[lo + 2] += fix;
                    }
                }
            }
        }
        // `MaintainAspectRatio` (`+0x3a8`). **PROVISIONAL**: not read; when the width alone changes, the bottom edge
        // is moved to change the height by as much, and the top edge when the height alone changes the width.
        if w.attrs.get("MaintainAspectRatio").is_some_and(|v| v.trim() == "1") {
            let (dw, dh) = (d[2] - d[0], d[3] - d[1]);
            if (l != r) && !t && !b {
                d[3] += dw;
            } else if (t != b) && !l && !r {
                d[2] += dh;
            }
        }
        for (o, d) in w.anchor_offsets.iter_mut().zip(d) {
            *o += d;
        }
        let r = &mut w.rect;
        *r = Rect::new(r.left + d[0], r.top + d[1], r.right + d[2], r.bottom + d[3]);
        let (px, py) = parent_origin;
        let rect = [r.left - px, r.top - py, r.right - px, r.bottom - py];
        self.push_event("WindowMove", m.id, rect.iter().map(|v| EventArg::Int(*v as i64)).collect());
        true
    }

    /// The window the mouse is moving, if any.
    pub fn moving_window(&self) -> Option<WindowId> {
        self.moving.map(|m| m.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::{Parent, Window};
    use crate::MouseButton;

    fn window(tree: &mut WindowTree, flags: &[&str]) -> WindowId {
        let mut w = Window::new("Window", "W");
        w.anchor_offsets = [100.0, 100.0, 400.0, 300.0];
        w.events = vec![("WindowMove".into(), "OnWindowMove".into()), ("MouseButtonDown".into(), "OnDown".into())];
        w.moveable = flags.contains(&"Moveable");
        w.sizable = flags.contains(&"Sizable");
        w.require_meta_key_to_move = flags.contains(&"RequireMetaKeyToMove");
        let id = tree.insert(w, Parent::Default);
        tree.layout(&crate::resources::UiResources::empty());
        id
    }

    fn press_at(tree: &mut WindowTree, x: f32, y: f32) -> bool {
        tree.mouse_move(x, y);
        tree.mouse_button(MouseButton::Left, true)
    }

    fn events(tree: &mut WindowTree) -> Vec<(String, Vec<EventArg>)> {
        tree.take_events().into_iter().map(|e| (e.name, e.args)).collect()
    }

    #[test]
    fn a_moveable_window_moves_with_the_mouse_and_reports_it() {
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let id = window(&mut tree, &["Moveable"]);
        assert!(press_at(&mut tree, 200.0, 200.0));
        assert_eq!(tree.moving_window(), Some(id));
        events(&mut tree);
        tree.mouse_move(230.0, 190.0);
        assert_eq!(tree.get(id).unwrap().anchor_offsets, [130.0, 90.0, 430.0, 290.0]);
        let ev = events(&mut tree);
        assert!(ev.iter().all(|(e, _)| e != "MouseButtonDown"));
        let moved: Vec<_> = ev.iter().filter(|(e, _)| e == "WindowMove").collect();
        assert_eq!(moved.len(), 1);
        assert_eq!(moved[0].1, [130, 90, 430, 290].map(EventArg::Int));
        // Off the screen is fine.
        tree.mouse_move(-500.0, 190.0);
        assert_eq!(tree.get(id).unwrap().anchor_offsets[0], -600.0);
        assert!(tree.mouse_button(MouseButton::Left, false));
        assert_eq!(tree.moving_window(), None);
        tree.mouse_move(0.0, 0.0);
        assert_eq!(tree.get(id).unwrap().anchor_offsets[0], -600.0);
    }

    #[test]
    fn a_moveable_button_is_pressed_and_does_not_move() {
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let id = window(&mut tree, &["Moveable"]);
        tree.get_mut(id).unwrap().button = Some(Default::default());
        press_at(&mut tree, 200.0, 200.0);
        assert_eq!(tree.moving_window(), None);
        assert!(events(&mut tree).iter().any(|(e, _)| e == "ButtonDown"));
    }

    #[test]
    fn a_meta_key_window_moves_only_with_ctrl() {
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let id = window(&mut tree, &["Moveable", "RequireMetaKeyToMove"]);
        assert!(press_at(&mut tree, 200.0, 200.0));
        assert_eq!(tree.moving_window(), None);
        assert!(events(&mut tree).iter().any(|(e, _)| e == "MouseButtonDown"));
        tree.mouse_button(MouseButton::Left, false);
        // Alt is not the meta key; Ctrl is.
        tree.set_meta_keys(4);
        press_at(&mut tree, 200.0, 200.0);
        assert_eq!(tree.moving_window(), None);
        tree.mouse_button(MouseButton::Left, false);
        tree.set_meta_keys(2 | 1);
        press_at(&mut tree, 200.0, 200.0);
        assert_eq!(tree.moving_window(), Some(id));
    }

    #[test]
    fn a_sizable_window_sizes_from_its_handles_within_its_limits() {
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let id = window(&mut tree, &["Sizable"]);
        // 300 x 200 at (100, 100): handle 3 (right) is at (392, 196)..(400, 204).
        assert_eq!(tree.sizing_handle(id, 3), Some(Rect::new(392.0, 196.0, 400.0, 204.0)));
        assert_eq!(tree.sizing_handle(id, 6), Some(Rect::new(100.0, 292.0, 108.0, 300.0)));
        // Not Moveable: the body takes the press as usual.
        press_at(&mut tree, 200.0, 200.0);
        assert_eq!(tree.moving_window(), None);
        tree.mouse_button(MouseButton::Left, false);
        // The bottom-left handle moves the left and bottom edges.
        tree.get_mut(id).unwrap().sizing_min = (240.0, 150.0);
        assert!(press_at(&mut tree, 104.0, 296.0));
        tree.mouse_move(124.0, 316.0);
        assert_eq!(tree.get(id).unwrap().anchor_offsets, [120.0, 100.0, 400.0, 320.0]);
        // Narrower than the minimum: the left edge stops at 240 wide.
        tree.mouse_move(184.0, 256.0);
        assert_eq!(tree.get(id).unwrap().anchor_offsets, [160.0, 100.0, 400.0, 260.0]);
        tree.mouse_button(MouseButton::Left, false);
        // A handle turned off is not there.
        tree.get_mut(id).unwrap().sizing_handles &= !(1 << 6);
        assert_eq!(tree.sizing_handle(id, 6), None);
    }

    #[test]
    fn a_template_handle_rect_stands_for_its_handle() {
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let id = window(&mut tree, &["Sizable"]);
        // CRB_ChatWindow's adornment: a 15 px square in the bottom-right corner for handle 5.
        tree.get_mut(id).unwrap().sizing_rects[5] = Some(([1.0; 4], [-15.0, -15.0, 0.0, 0.0]));
        assert_eq!(tree.sizing_handle(id, 5), Some(Rect::new(385.0, 285.0, 400.0, 300.0)));
        // The corner is handle 4's default square, tried first: both edges.
        press_at(&mut tree, 396.0, 296.0);
        tree.mouse_move(406.0, 306.0);
        assert_eq!(tree.get(id).unwrap().anchor_offsets, [100.0, 100.0, 410.0, 310.0]);
        tree.mouse_button(MouseButton::Left, false);
        // Elsewhere in the square: the bottom edge alone.
        tree.layout(&crate::resources::UiResources::empty());
        press_at(&mut tree, 400.0, 306.0);
        tree.mouse_move(410.0, 316.0);
        assert_eq!(tree.get(id).unwrap().anchor_offsets, [100.0, 100.0, 410.0, 320.0]);
    }
}
