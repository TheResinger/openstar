//! Mouse and keyboard input → window state changes and [`UiEvent`]s.
//!
//! Event names and arguments follow what the shipped addons' handlers take
//! (surveyed over every `<Event>` in the UI forms and the matching Lua
//! function signatures); the script host prepends `wndHandler, wndControl`:
//!
//! | Event | Extra arguments |
//! |---|---|
//! | `ButtonSignal`, `ButtonCheck`, `ButtonUncheck`, `ButtonDown`, `ButtonUp` | `eMouseButton` |
//! | `MouseButtonDown` | `eMouseButton, nX, nY, bDoubleClick` |
//! | `MouseButtonUp` | `eMouseButton, nX, nY` |
//! | `MouseEnter`, `MouseExit`, `MouseMove` | `nX, nY` |
//! | `MouseWheel` | `nX, nY, fDelta, eModifier` |
//! | `WindowKeyDown` | `strKeyName, nCode, eModifier` (the focused window, [`WindowTree::window_key_down`]) |
//! | `EditBoxChanged`, `EditBoxReturn`, `EditBoxTab` | `strText` |
//! | `EditBoxEscape`, `WindowKeyEscape`, `WindowKeyReturn` | none |
//! | `SpinnerChanged` | `fNewValue, fOldValue` ([`crate::spinner`]) |
//! | `SliderBarChanging`, `SliderBarChanged` | `fNewValue, fOldValue` (stored if Changing allows it) |
//! | `GridSelChanging` | `iRow, iCol, iCurrRow, iCurrCol, eMouseButton` (current first without SelectWholeRow) |
//! | `GridSelChange`, `GridDoubleClick` | `iRow, iCol, eMouseButton` |
//!
//! Coordinates are relative to the target window. **PROVISIONAL**: mouse
//! button numbers (left 0, right 1, middle 2), the double-click time, and
//! which window radio groups are scoped to (the form's top-level window).

use crate::grid::GridClick;
use crate::slider::SliderPart;
use crate::tree::{EditData, EventArg, UiEvent, WindowId, WindowTree};

/// The class that keeps its presses to itself.
const ABILITY_WINDOW: &str = "AbilityItemWindow";

/// Seconds between two clicks on one window that count as a double click.
const DOUBLE_CLICK: f64 = 0.4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left = 0,
    Right = 1,
    Middle = 2,
    /// `GameLib.CodeEnumInputMouse.Button4` / `Button5`.
    Button4 = 3,
    Button5 = 4,
}

/// What the mouse did to an ActionBarButton, for the script host to activate its shortcut with: the signals the
/// client's Button state machine gives `FUN_1406c5860` (`spec/rules/action-bar-button.md` §5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutSignal {
    /// `0x21`: a press with the mouse inside, by the left button (any, with `ProcessRightClick`).
    Pressed,
    /// `0x1f`: that button held for [`HOLD_SECS`], once (the state machine's step, `FUN_1400c4090`, which the
    /// Button's update `FUN_140131130` runs each frame).
    Held,
    /// `0x22`: that button let go with the mouse still inside.
    ReleasedInside,
    /// `0x23`: that button let go with the mouse outside.
    ReleasedOutside,
}

/// How long a Button is held before it signals `0x1f` (the state machine's `+0x18c`).
pub const HOLD_SECS: f64 = 0.25;

/// An ActionBarButton's press that has not been let go.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ShortcutPress {
    pub(crate) id: WindowId,
    button: MouseButton,
    /// The tree's clock at the press.
    at: f64,
    held: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Enter,
    Tab,
    Escape,
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
    Up,
    Down,
}

/// The events that tell a window of the mouse without its having it.
pub(crate) const HOVER_EVENTS: [&str; 2] = ["MouseEnter", "MouseExit"];

impl WindowTree {
    /// The topmost window under (x, y) that takes the mouse.
    pub fn hit_test(&self, x: f32, y: f32) -> Option<WindowId> {
        self.hit_through(x, y, &[]).0
    }

    /// What has the mouse where it is with `id` looked past.
    pub(crate) fn under(&self, id: WindowId) -> Option<WindowId> {
        self.hit_through(self.mouse.0, self.mouse.1, &[id]).0
    }

    /// [`Self::hit_test`], and what it went through on the way that listens for the mouse coming and going: a window that
    /// lets the mouse through is told of it all the same ([`Self::update_hover`]). `passed` are looked past.
    fn hit_through(&self, x: f32, y: f32, passed: &[WindowId]) -> (Option<WindowId>, Vec<WindowId>) {
        let through = std::cell::RefCell::new(Vec::new());
        let hit = self.hit_topmost(x, y, passed, &through);
        (hit, through.into_inner())
    }

    fn hit_topmost(
        &self,
        x: f32,
        y: f32,
        passed: &[WindowId],
        through: &std::cell::RefCell<Vec<WindowId>>,
    ) -> Option<WindowId> {
        for id in self.roots_topmost_first() {
            // PROVISIONAL: a matrix window takes the mouse all over although its form has `IgnoreMouse`: its nodes
            // light up under it and the stock addon works its tooltip from the window's `MouseMove`.
            //
            // A button takes it whatever the flag says: its press (`FUN_140130ce0`) asks only for the mouse to be inside,
            // where a plain window's (`FUN_1400d2120`) passes it on. The alert icons of the stock HUDAlerts are such.
            let takes = |id, w: &crate::tree::Window| {
                let whatever = w.button.is_some() || w.matrix.is_some() || self.bag_takes_mouse(w, x, y);
                let has = whatever || !w.lets_mouse_through();
                if !has && HOVER_EVENTS.iter().any(|e| w.event_function(e).is_some()) {
                    through.borrow_mut().push(id);
                }
                (has && !passed.contains(&id)).then_some(id)
            };
            // A `NewWindowDepth` window is drawn in a layer over everything drawn before it and over its later
            // siblings (`crate::render`), so the layers are tried from the last drawn to the root's own.
            //
            // PROVISIONAL: read off the drawing and the stock MiniMap form, whose buttons (`NewWindowDepth`) take
            // the mouse under a plain window laid over the whole map after them. The client's walk
            // (`FUN_1400d0f30`) goes down a window's list of children (`+0x230`), the child that last had the mouse
            // (`+0x258`) first, and the first window inside that does not ignore the mouse has it; how that list
            // is ordered is not read.
            for (layer, parent_inside) in self.layers(id, x, y).into_iter().rev() {
                if let Some(hit) = self.find_in_layer(layer, x, y, parent_inside, true, &takes) {
                    return Some(hit);
                }
            }
            if let Some(hit) = self.find_in_layer(id, x, y, true, true, &takes) {
                return Some(hit);
            }
        }
        None
    }

    /// The shown `NewWindowDepth` windows inside `root`, in the order they are drawn, each with whether the mouse
    /// is where its parent lets it have it ([`Self::child_reached`], as [`Self::find_under`] passes it down).
    fn layers(&self, root: WindowId, x: f32, y: f32) -> Vec<(WindowId, bool)> {
        fn walk(t: &WindowTree, id: WindowId, at: (f32, f32), parent_inside: bool, out: &mut Vec<(WindowId, bool)>) {
            let Some(w) = t.get(id).filter(|w| w.shown) else { return };
            if w.new_window_depth && w.parent().is_some() {
                out.push((id, parent_inside));
            }
            let inside = w.rect.contains(at.0, at.1) && (parent_inside || w.no_clip);
            let in_client = inside && w.client.contains(at.0, at.1);
            for &c in w.children() {
                walk(t, c, at, t.child_reached(c, inside, in_client), out);
            }
        }
        let mut out = Vec::new();
        walk(self, root, (x, y), true, &mut out);
        out
    }

    /// [`Self::find_under`] over one layer: `id` (`top`) and what is in it, but not the `NewWindowDepth` windows
    /// inside, which are layers of their own.
    fn find_in_layer<T>(
        &self,
        id: WindowId,
        x: f32,
        y: f32,
        parent_inside: bool,
        top: bool,
        f: &dyn Fn(WindowId, &crate::tree::Window) -> Option<T>,
    ) -> Option<T> {
        let w = self.get(id)?;
        if !w.shown || (!top && w.new_window_depth) {
            return None;
        }
        let inside = w.rect.contains(x, y) && (parent_inside || w.no_clip);
        let in_client = inside && w.client.contains(x, y);
        for &c in w.children().iter().rev() {
            if let Some(hit) = self.find_in_layer(c, x, y, self.child_reached(c, inside, in_client), false, f) {
                return Some(hit);
            }
        }
        if inside && self.solid_at(id, w, x, y) { f(id, w) } else { None }
    }

    /// Roots ordered for hit testing: topmost stratum first, last-drawn first, without the tooltip forms
    /// (FUN_140157780).
    pub(crate) fn roots_topmost_first(&self) -> Vec<WindowId> {
        let mut out = Vec::new();
        for s in self.strata_roots() {
            out.extend(s.iter().rev().copied());
        }
        out.retain(|r| self.get(*r).is_some_and(|w| !w.tooltip_form));
        out
    }

    /// Whether a parent the mouse is `inside` of, and `in_client` in its client rect, lets its child `c` have it: where the
    /// child is drawn ([`Self::draw_window`]), in the client rect with `RelativeToClient` and in the whole rect without.
    ///
    /// DELIBERATE DEVIATION, agreed with the owner on 2026-12-26: the client's code reads as asking for the client rect either
    /// way (`FUN_1400d0f30`: bit 0x40 of the parent's `+0x1c`, set at `0x1400d111d` from `+0x2cc`..`+0x2d8` and asked for at
    /// `0x1400d1011`). That leaves the lower part of the stock `TutorialForm_Large`'s buttons dead, on the form's border,
    /// and the real client has that dead part too (real-client capture of 2026-12-26): the owner wants them to work.
    pub(crate) fn child_reached(&self, c: WindowId, inside: bool, in_client: bool) -> bool {
        if self.get(c).is_some_and(|c| c.relative_to_client) { in_client } else { inside }
    }

    /// What `f` finds in the shown windows with the mouse, `id` and what is in it, the topmost first. FUN_1400d0f30:
    /// the mouse is inside a window when it is inside its rect and where its parent lets it have the mouse
    /// ([`Self::child_reached`]), unless the window is NoClip; children are tried whether or not the parent has the mouse.
    pub(crate) fn find_under<T>(
        &self,
        id: WindowId,
        x: f32,
        y: f32,
        parent_inside: bool,
        f: &dyn Fn(WindowId, &crate::tree::Window) -> Option<T>,
    ) -> Option<T> {
        let w = self.get(id)?;
        if !w.shown {
            return None;
        }
        let inside = w.rect.contains(x, y) && (parent_inside || w.no_clip);
        let in_client = inside && w.client.contains(x, y);
        for &c in w.children().iter().rev() {
            if let Some(hit) = self.find_under(c, x, y, self.child_reached(c, inside, in_client), f) {
                return Some(hit);
            }
        }
        if inside { f(id, w) } else { None }
    }

    fn local(&self, id: WindowId) -> (f32, f32) {
        let r = self.get(id).map(|w| w.rect).unwrap_or_default();
        (self.mouse.0 - r.left, self.mouse.1 - r.top)
    }

    fn xy_args(&self, id: WindowId) -> Vec<EventArg> {
        let (x, y) = self.local(id);
        vec![EventArg::Int(x as i64), EventArg::Int(y as i64)]
    }

    /// True if `id` or an ancestor maps `event` (to avoid flooding the queue
    /// with mouse moves nobody handles).
    fn handles(&self, mut id: WindowId, event: &str) -> bool {
        loop {
            let Some(w) = self.get(id) else { return false };
            if w.event_function(event).is_some() {
                return true;
            }
            match w.parent() {
                Some(p) => id = p,
                None => return false,
            }
        }
    }

    /// Look again which window has the mouse, which has not moved: one may have come up or gone under it. The client walks
    /// its windows for it once a frame, after it drew them (`FUN_14003e110` and `0x1403ebfa0`, both by `0x1400e6e80`), so a
    /// press finds what is there now: the Enter Game that shows with the characters, where it was pressed before.
    pub fn refresh_hover(&mut self) {
        self.update_hover();
    }

    pub fn mouse_move(&mut self, x: f32, y: f32) {
        self.mouse = (x, y);
        self.tip.mouse_moved();
        let hit = self.update_hover();
        self.scroll_hover = self.scroll_bar_at(x, y);
        // A held scroll bar takes the move.
        if self.scroll_drag() {
            return;
        }
        self.slider_drag();
        if let Some((held, _)) = self.pressed {
            self.color_drag(held);
        }
        self.costume_drag();
        // A window moving gets no `MouseMove` (FUN_1400d23b0).
        let moved = self.move_window(x, y);
        // Nor does a matrix window whose view is dragged (`crate::matrix`).
        let dragged = self.pressed.is_some_and(|(p, _)| self.matrix_move(p))
            || hit.filter(|h| self.pressed.is_none_or(|p| p.0 != *h)).is_some_and(|h| self.matrix_move(h));
        if !moved {
            self.drag_tab(x, y);
        }
        if let Some(h) = hit {
            self.grid_hover(h);
        }
        if let Some(h) = hit.filter(|h| !moved && !dragged && self.handles(*h, "MouseMove")) {
            let args = self.xy_args(h);
            self.push_event("MouseMove", h, args);
        }
        self.query_begin_drag();
        self.bag_drag();
        self.ability_drag();
    }

    /// The window under the mouse. When it changed, the old one and each of its ancestors the mouse is no longer
    /// over get `MouseExit`, innermost first, then the new one and each of its ancestors the mouse was not over get
    /// `MouseEnter`, outermost first.
    ///
    /// `FUN_1400d0f30`: a window the mouse comes inside gets `MouseEnter` (event 0x32) when the window that has
    /// the mouse (`mgr+0xb50`) is itself or inside it, and one the mouse was inside gets `MouseExit` (0x33) when it
    /// is no longer inside or the mouse went to a window that is not inside it. The stock MiniMap form shows its
    /// buttons from its own `MouseEnter`, with the mouse always over one of its children.
    ///
    /// A window that lets the mouse through (flag bit 14) never has it, but is walked before what is under it: it gets its
    /// `MouseEnter` if nothing over it has the mouse (`0x1400d1540`), and `MouseExit` only when the mouse leaves its rect
    /// (`0x1400d14bb`). The stock ObjectiveTracker lays such a window over the whole tracker, whose buttons are under it.
    ///
    /// **PROVISIONAL**: `MouseEnter` has a third argument, whether the window itself has the mouse, which is not
    /// sent. The client sends them as its walk leaves each window, children first; the order here is taken from that.
    pub(crate) fn update_hover(&mut self) -> Option<WindowId> {
        let (mx, my) = self.mouse;
        let (hit, through) = self.hit_through(mx, my, &[]);
        let inside = |t: &WindowTree, id| t.is_visible(id) && t.mouse_inside(id, mx, my);
        let mut over = std::mem::take(&mut self.hover_through);
        over.retain(|id| self.contains(*id));
        let mut exits: Vec<WindowId> = over.extract_if(.., |id| !inside(self, *id)).collect();
        let mut enters = Vec::new();
        if hit != self.hover {
            let old = self.with_ancestors(self.hover.filter(|o| self.contains(*o)));
            let new = self.with_ancestors(hit);
            for &id in old.iter().filter(|id| !new.contains(id)) {
                let stays = self.get(id).is_some_and(|w| w.lets_mouse_through()) && inside(self, id);
                if stays { over.push(id) } else { exits.push(id) }
            }
            enters.extend(new.iter().rev().filter(|id| !old.contains(id) && !over.contains(id)));
            over.retain(|id| !new.contains(id));
            self.hover = hit;
        }
        for id in through {
            if !over.contains(&id) {
                over.push(id);
                enters.push(id);
            }
        }
        self.hover_through = over;
        for (event, ids) in [("MouseExit", exits), ("MouseEnter", enters)] {
            for id in ids {
                let args = self.xy_args(id);
                self.push_event(event, id, args);
            }
        }
        hit
    }

    /// `id` and its ancestors, innermost first.
    fn with_ancestors(&self, id: Option<WindowId>) -> Vec<WindowId> {
        std::iter::successors(id, |i| self.get(*i).and_then(|w| w.parent())).collect()
    }

    /// A mouse button went down or up at the current position. Returns true if
    /// a window took it (so the caller should not pass it to the 3D scene).
    pub fn mouse_button(&mut self, button: MouseButton, down: bool) -> bool {
        // Each button keeps its own press (`button + 0x400`), so its release reaches it whatever else the mouse does.
        if !down {
            self.shortcut_release(button);
        }
        if let Some(consumed) = self.drag_mouse_button(button, down) {
            return consumed;
        }
        // A scroll bar's press is not the window's (`FUN_1400d2120`), nor its release.
        if self.scroll_mouse_button(button, down) {
            return true;
        }
        let b = button as i64;
        if down {
            self.drag_query_sent = false;
            let Some(target) = self.hover.filter(|h| self.contains(*h)) else {
                self.set_focus(None);
                return false;
            };
            let double = self
                .last_click
                .is_some_and(|(w, t)| w == target && self.time - t < DOUBLE_CLICK);
            self.last_click = Some((target, self.time));
            self.press_passed = (Vec::new(), button as u8, double);
            self.mini_map_press(button);
            self.press(target, button, double);
            true
        } else {
            if button == MouseButton::Left {
                self.ability_release();
            }
            // The windows the press went through are under the mouse too.
            let (mut passed, passed_button, _) = std::mem::take(&mut self.press_passed);
            passed.retain(|id| passed_button == button as u8 && self.contains(*id) && self.mouse_over(*id));
            for &id in &passed {
                let (x, y) = self.local(id);
                self.push_event("MouseButtonUp", id, vec![EventArg::Int(b), EventArg::Int(x as i64), EventArg::Int(y as i64)]);
            }
            let hover = if passed.is_empty() { self.hover } else { self.hit_through(self.mouse.0, self.mouse.1, &passed).0 };
            // The release ends a tab's hold (0x140179cc3) or a window's move (`FUN_1400ca410`); the press was the
            // tab's or the move's, so the release is too.
            if button == MouseButton::Left {
                let held = self.tab_held.take().is_some() | self.moving.take().is_some();
                if held && self.pressed.is_none() {
                    return true;
                }
            }
            self.bag_release(button);
            let Some((target, pb)) = self.pressed.take() else {
                return false;
            };
            if let Some(sl) = self.get_mut(target).and_then(|w| w.slider.as_mut()) {
                sl.grab = None;
                sl.held = None;
            }
            self.spinner_release(target);
            self.color_release(target);
            self.matrix_release(target, button);
            if pb != button as u8 || !self.contains(target) {
                return false;
            }
            // An ability's window has its own release (`crate::drag`).
            if self.get(target).is_some_and(|w| w.class == ABILITY_WINDOW) {
                return true;
            }
            let (x, y) = self.local(target);
            self.push_event(
                "MouseButtonUp",
                target,
                vec![EventArg::Int(b), EventArg::Int(x as i64), EventArg::Int(y as i64)],
            );
            let over = hover
                .is_some_and(|h| h == target || self.is_ancestor(target, h));
            let enabled = self.enabled_in_tree(target);
            let accepts = self.get(target).and_then(|w| w.button.as_ref()).is_some_and(|bd| {
                button == MouseButton::Left || (button == MouseButton::Right && bd.process_right_click)
            });
            if enabled && accepts {
                self.push_event("ButtonUp", target, vec![EventArg::Int(b)]);
                if over {
                    self.activate_button(target, b);
                }
            }
            true
        }
    }

    /// The press of `button` on `target`.
    fn press(&mut self, target: WindowId, button: MouseButton, double: bool) {
        let b = button as i64;
        let enabled = self.enabled_in_tree(target);
        let is_edit = self.get(target).is_some_and(|w| w.edit.is_some());
        self.set_focus(if is_edit && enabled { Some(target) } else { None });
        if is_edit && enabled {
            // PROVISIONAL: a click puts the caret at the end.
            if let Some(w) = self.get_mut(target) {
                let n = w.text.chars().count();
                if let Some(e) = w.edit.as_mut() {
                    e.cursor = n;
                    e.anchor = n;
                }
            }
        }
        // A left press on a tab window's strip switches tabs (FUN_140179b80, `crate::tab`).
        if enabled && button == MouseButton::Left && self.get(target).is_some_and(|w| w.tabs.is_some()) {
            let (mx, my) = self.mouse;
            if self.press_tab(target, mx, my) {
                return;
            }
        }
        // A left press that starts moving or sizing the window is not its `MouseButtonDown` (`crate::window_move`). A
        // button's own press (`FUN_140130ce0`) goes to the base window's only while it is disabled, or for another mouse
        // button: the stock Collectables' tabs are `Moveable` buttons, and they are pressed.
        let is_button = self.get(target).is_some_and(|w| w.button.is_some());
        if enabled && button == MouseButton::Left && !is_button && self.press_move(target) {
            return;
        }
        self.pressed = Some((target, button as u8));
        if self.get(target).is_some_and(|w| w.class == ABILITY_WINDOW) {
            if enabled && button == MouseButton::Left {
                self.ability_press(target);
            }
            return;
        }
        if enabled {
            self.slider_press(target, button);
            self.spinner_press(target, button);
            self.color_press(target);
            self.grid_press(target, b, double);
            self.bag_press(target, button);
            self.matrix_press(target, button);
            self.costume_press(target, button);
            self.zone_map_press(target, button);
            self.shortcut_press(target, button);
        }
        let (x, y) = self.local(target);
        self.push_event(
            "MouseButtonDown",
            target,
            vec![
                EventArg::Int(b),
                EventArg::Int(x as i64),
                EventArg::Int(y as i64),
                EventArg::Bool(double),
            ],
        );
        if let Some(check) = self.get(target).and_then(|w| w.button.as_ref()).filter(|_| enabled).map(|b| b.check) {
            if !check {
                self.sound(target, |s| &s.button_down);
            }
            self.push_event("ButtonDown", target, vec![EventArg::Int(b)]);
        }
    }

    /// After the `MouseButtonDown` of `id` was not taken: a window that lets the mouse through (flag bit 14) leaves the press
    /// to what is under it (`FUN_1400d2120`). Nothing if the button is up again.
    pub fn press_through(&mut self, id: WindowId) {
        let Some((_, button)) = self.pressed.filter(|p| p.0 == id) else { return };
        if self.get(id).is_none_or(|w| !w.passes_mouse) {
            return;
        }
        self.press_passed.0.push(id);
        self.pressed = None;
        let Some(target) = self.hit_through(self.mouse.0, self.mouse.1, &self.press_passed.0).0 else { return };
        let button = match button {
            0 => MouseButton::Left,
            1 => MouseButton::Right,
            2 => MouseButton::Middle,
            3 => MouseButton::Button4,
            _ => MouseButton::Button5,
        };
        self.press(target, button, self.press_passed.2);
    }

    /// The wheel over a MiniMapWindow (vtable `+0x150`, `FUN_1406bfb80`): with the mouse in its client rect
    /// (`FUN_140001d30`) a turn up takes 0.25 off the zoom level (`FUN_1406c0120`) and a turn down adds it
    /// (`FUN_1406c0170`), held to -1..1, and the window's `MouseWheel` is not fired.
    ///
    /// **PROVISIONAL**: how the wheel reaches the window is not traced. The stock form gives the map `IgnoreMouse`
    /// and lays a plain window over it, so it is taken to reach every shown minimap under the mouse whose form the
    /// mouse is over. `FUN_1406bcfb0`, which then holds the zoom to what the tiles allow, is not built.
    fn mini_map_wheel(&mut self, notches: f32) -> bool {
        let maps = self.mini_maps_under_mouse();
        for &id in &maps {
            if let Some(m) = self.get_mut(id).and_then(|w| w.mini_map.as_mut()) {
                let step = if notches >= 1.0 { -0.25 } else { 0.25 };
                m.zoom = (m.zoom + step).clamp(-1.0, 1.0);
            }
        }
        !maps.is_empty()
    }

    /// The shown minimaps with the mouse in their client rect whose form it is over.
    fn mini_maps_under_mouse(&self) -> Vec<WindowId> {
        let Some(root) = self.with_ancestors(self.hover).last().copied() else { return Vec::new() };
        let (x, y) = self.mouse;
        self.descendants(root)
            .into_iter()
            .filter(|id| self.get(*id).is_some_and(|w| w.mini_map.is_some() && w.client.contains(x, y)))
            .filter(|id| self.is_visible(*id))
            .collect()
    }

    /// The right button going down on a MiniMapWindow (vtable `+0x140`, `FUN_1406bfa00`), which the host acts on; the window
    /// gets its event all the same. **PROVISIONAL**: it is taken to reach the map as the wheel does.
    fn mini_map_press(&mut self, button: MouseButton) {
        if button == MouseButton::Right {
            for id in self.mini_maps_under_mouse() {
                let (x, y) = self.local(id);
                self.mini_map_presses.push((id, (x as i32, y as i32)));
            }
        }
    }

    /// Where the right button went down on minimaps since the last call.
    pub fn take_mini_map_presses(&mut self) -> Vec<(WindowId, (i32, i32))> {
        std::mem::take(&mut self.mini_map_presses)
    }

    /// The wheel over an enabled ZoneMapWindow (vtable `+0x150`, `FUN_14052e4a0`) is the host's to act on, as the
    /// map's state is its own ([`Self::take_zone_map_wheels`]); the window's `MouseWheel` is not fired.
    fn zone_map_wheel(&mut self, id: WindowId, notches: f32) -> bool {
        if !self.get(id).is_some_and(|w| w.class == "ZoneMapWindow") || !self.enabled_in_tree(id) {
            return false;
        }
        let (x, y) = self.local(id);
        self.zone_map_wheels.push((id, notches, (x as i32, y as i32)));
        true
    }

    /// The wheel's turns over zone maps since the last call: the window, the notches and the mouse in the window.
    pub fn take_zone_map_wheels(&mut self) -> Vec<(WindowId, f32, (i32, i32))> {
        std::mem::take(&mut self.zone_map_wheels)
    }

    /// The left button going down on an enabled ZoneMapWindow (`FUN_14052e790`), which the host acts on
    /// too; the window gets its event all the same.
    fn zone_map_press(&mut self, id: WindowId, button: MouseButton) {
        let map = self.get(id).is_some_and(|w| w.class == "ZoneMapWindow");
        if map && button == MouseButton::Left && self.enabled_in_tree(id) {
            let (x, y) = self.local(id);
            self.zone_map_presses.push((id, (x as i32, y as i32)));
        }
    }

    /// Where the left button went down on zone maps since the last call.
    pub fn take_zone_map_presses(&mut self) -> Vec<(WindowId, (i32, i32))> {
        std::mem::take(&mut self.zone_map_presses)
    }

    /// The ActionBarButtons' presses, holds and releases since the last call.
    pub fn take_shortcut_signals(&mut self) -> Vec<(WindowId, ShortcutSignal)> {
        std::mem::take(&mut self.shortcut_signals)
    }

    /// The Button's press (`FUN_140130ce0`) on an ActionBarButton, which sends signal `0x21`.
    fn shortcut_press(&mut self, id: WindowId, button: MouseButton) {
        let takes = self.get(id).filter(|w| w.class == "ActionBarButton").and_then(|w| w.button.as_ref());
        if takes.is_some_and(|b| button == MouseButton::Left || b.process_right_click) {
            self.shortcut_pressed.retain(|p| p.button != button);
            self.shortcut_pressed.push(ShortcutPress { id, button, at: self.time, held: false });
            self.shortcut_signals.push((id, ShortcutSignal::Pressed));
        }
    }

    /// The Button's release (`FUN_140130e00`): signal `0x22` with the mouse still inside, else `0x23`. A destroyed
    /// button hears nothing.
    fn shortcut_release(&mut self, button: MouseButton) {
        let Some(at) = self.shortcut_pressed.iter().position(|p| p.button == button) else { return };
        let id = self.shortcut_pressed.remove(at).id;
        if !self.contains(id) {
            return;
        }
        let inside = self.hover.is_some_and(|h| h == id || self.is_ancestor(id, h));
        let signal = if inside { ShortcutSignal::ReleasedInside } else { ShortcutSignal::ReleasedOutside };
        self.shortcut_signals.push((id, signal));
    }

    /// Signals `0x1f` for the presses that have lasted [`HOLD_SECS`].
    pub(crate) fn shortcut_holds(&mut self) {
        let now = self.time;
        for p in self.shortcut_pressed.iter_mut().filter(|p| !p.held && now - p.at >= HOLD_SECS) {
            p.held = true;
            self.shortcut_signals.push((p.id, ShortcutSignal::Held));
        }
    }

    /// A press on a slider (FUN_140175a00): a left press on a button steps the
    /// value by its tick, and a press on the thumb grabs it.
    fn slider_press(&mut self, id: WindowId, button: MouseButton) {
        let (mx, my) = self.mouse;
        let Some(s) = self.get(id).and_then(|w| w.slider.as_ref()) else { return };
        let Some(g) = s.geometry.get() else { return };
        let on = |r: Option<crate::geom::Rect>| r.is_some_and(|r| r.contains(mx, my));
        let step = if !s.use_buttons || button != MouseButton::Left {
            None
        } else if on(g.dec) {
            Some((SliderPart::Dec, -s.tick))
        } else if on(g.inc) {
            Some((SliderPart::Inc, s.tick))
        } else {
            None
        };
        let thumb = s.thumb_rect(&g).filter(|r| r.contains(mx, my));
        let value = s.value;
        if let Some((part, d)) = step {
            self.slider_change(id, value + d);
            if let Some(s) = self.get_mut(id).and_then(|w| w.slider.as_mut()) {
                s.held = Some(part);
            }
        }
        if let Some(r) = thumb {
            if let Some(s) = self.get_mut(id).and_then(|w| w.slider.as_mut()) {
                s.grab = Some(mx - r.left);
                s.held = Some(SliderPart::Thumb);
            }
        }
    }

    /// Drag a grabbed slider thumb to the mouse (FUN_140175bb0).
    fn slider_drag(&mut self) {
        let Some((id, _)) = self.pressed else { return };
        let mx = self.mouse.0;
        let Some(s) = self.get(id).and_then(|w| w.slider.as_ref()) else { return };
        let (Some(grab), Some(g)) = (s.grab, s.geometry.get()) else { return };
        let Some(thumb) = s.thumb_rect(&g) else { return };
        let span = g.track.width() - g.thumb_w;
        let range = s.max - s.min;
        if span <= 0.0 || range <= 0.0 {
            return;
        }
        let d = (mx - grab - thumb.left) as f64 * range / span as f64;
        if d != 0.0 {
            let v = s.value + d;
            self.slider_change(id, v);
        }
    }

    /// A user change of a slider's value (FUN_1401749f0): queues
    /// `SliderBarChanging(fNewValue, fOldValue)`. Its handler may refuse the
    /// change; the script host then calls [`WindowTree::apply_slider_change`],
    /// unless it was refused.
    pub fn slider_change(&mut self, id: WindowId, v: f64) {
        let Some(s) = self.get(id).and_then(|w| w.slider.as_ref()) else { return };
        let (new, old) = (s.user_value(v), s.value);
        self.push_event("SliderBarChanging", id, vec![EventArg::Num(new), EventArg::Num(old)]);
    }

    /// Store an allowed change (FUN_140174900) and queue
    /// `SliderBarChanged(fNewValue, fOldValue)`.
    pub fn apply_slider_change(&mut self, id: WindowId, new: f64, old: f64) {
        let Some(s) = self.get_mut(id).and_then(|w| w.slider.as_mut()) else { return };
        s.set_value(new);
        self.push_event("SliderBarChanged", id, vec![EventArg::Num(new), EventArg::Num(old)]);
    }

    /// The cell under the mouse in grid `id`, if it is one.
    pub fn grid_hit(&self, id: WindowId) -> Option<(Option<usize>, usize)> {
        let w = self.get(id)?;
        let g = w.grid.as_ref()?;
        g.hit(self.mouse.0, self.mouse.1, w.client, w.scroll_offset())
    }

    /// A mouse move over grid `id` (FUN_140163280): over a cell, with
    /// FocusOnMouseOver, the cell (or its row) takes the focus; over no cell
    /// the focus goes. The header changes nothing.
    fn grid_hover(&mut self, id: WindowId) {
        if self.get(id).is_none_or(|w| w.grid.is_none()) {
            return;
        }
        let hit = self.grid_hit(id);
        let Some(g) = self.get_mut(id).and_then(|w| w.grid.as_mut()) else { return };
        match hit {
            None => {
                g.focus_row = None;
                g.focus_col = None;
            }
            Some((Some(r), c)) if g.focus_on_mouse_over => {
                g.focus_row = Some(r);
                if !g.select_whole_row {
                    g.focus_col = Some(c);
                }
            }
            Some(_) => {}
        }
    }

    /// A press on grid `id` (FUN_140161f20). On an enabled row's cell it
    /// queues `GridSelChanging`, which its handler may refuse; the script
    /// host then calls [`WindowTree::grid_select_done`]. With SelectWholeRow
    /// its arguments are `(iRow, iCol, iCurrRow, iCurrCol, eMouseButton)`,
    /// without it the current cell comes first (as the client passes them).
    /// A press on the header would sort; not built.
    fn grid_press(&mut self, id: WindowId, button: i64, double: bool) {
        let (r, c) = match self.grid_hit(id) {
            Some((Some(r), c)) => (r, c),
            // A click on the header sorts by its column: `Who` keeps the sort the player left in `GetSortColumn`. Which
            // buttons do, and a row's own handling of it, is not read (**PROVISIONAL**: the left one).
            Some((None, c)) if button == MouseButton::Left as i64 => return self.grid_sorts.push((id, c)),
            _ => return,
        };
        let Some(g) = self.get_mut(id).and_then(|w| w.grid.as_mut()) else { return };
        if !g.row_enabled(r) || c >= g.rows[r].cells.len() {
            return;
        }
        g.pending = Some(GridClick { row: r, col: c, button, double });
        let one = |v: Option<usize>| v.map_or(0, |v| v as i64 + 1);
        let (cell, cur) = ([r as i64 + 1, c as i64 + 1], [one(g.current_row), one(g.current_col)]);
        let order = if g.select_whole_row { [cell, cur] } else { [cur, cell] };
        let mut args: Vec<EventArg> = order.iter().flatten().map(|v| EventArg::Int(*v)).collect();
        args.push(EventArg::Int(button));
        self.push_event("GridSelChanging", id, args);
    }

    /// The columns whose headers were clicked since the last call.
    pub fn take_grid_sorts(&mut self) -> Vec<(WindowId, usize)> {
        std::mem::take(&mut self.grid_sorts)
    }

    /// After `GridSelChanging`: an allowed change makes the cell current and
    /// focused and queues `GridSelChange(iRow, iCol, eMouseButton)`; a double
    /// click then queues `GridDoubleClick` with the same arguments, allowed or
    /// not.
    pub fn grid_select_done(&mut self, id: WindowId, allowed: bool) {
        let Some(g) = self.get_mut(id).and_then(|w| w.grid.as_mut()) else { return };
        let Some(click) = g.pending.take() else { return };
        let args = vec![
            EventArg::Int(click.row as i64 + 1),
            EventArg::Int(click.col as i64 + 1),
            EventArg::Int(click.button),
        ];
        if allowed && click.row < g.rows.len() {
            g.current_row = Some(click.row);
            g.focus_row = Some(click.row);
            if !g.select_whole_row {
                g.current_col = Some(click.col);
                g.focus_col = Some(click.col);
            }
            self.push_event("GridSelChange", id, args.clone());
        }
        if click.double {
            self.push_event("GridDoubleClick", id, args);
        }
    }

    /// Click a button: push buttons signal, check buttons toggle, radio
    /// buttons select within their group.
    fn activate_button(&mut self, id: WindowId, b: i64) {
        let Some(bd) = self.get(id).and_then(|w| w.button.clone()) else {
            return;
        };
        if !bd.check {
            self.sound(id, |s| &s.button_click);
            self.push_event("ButtonSignal", id, vec![EventArg::Int(b)]);
            return;
        }
        let radio = !bd.radio_group.is_empty() || !bd.global_radio_group.is_empty();
        let checked = self.is_checked(id);
        // Before the radio group has its say: one that stays checked sounds as if it did not.
        self.sound(id, |s| if checked { &s.button_uncheck } else { &s.button_check });
        let now = if radio && checked && bd.radio_disallow_none {
            true
        } else {
            !checked
        };
        if now == checked {
            return;
        }
        // The member that was checked hears of it before the new one does. The stock addons count on it: the social
        // panel's Housing and Circles tabs hide their row of sub-tabs in their `ButtonUncheck` handlers alone
        // (`SocialPanel.lua` `OnSplashNeighborUncheck`, `OnSplashCirclesUncheck`), and nothing else hides them when
        // another tab is taken. **PROVISIONAL**: the client's click handler was not read, so the order of the two
        // events and the uncheck's `eMouseButton` (taken to be the click's) are not confirmed.
        if now && radio {
            for other in self.uncheck_radio_group(id) {
                self.push_event("ButtonUncheck", other, vec![EventArg::Int(b)]);
            }
        }
        self.set_checked(id, now);
        let name = if now { "ButtonCheck" } else { "ButtonUncheck" };
        self.push_event(name, id, vec![EventArg::Int(b)]);
    }

    /// Uncheck the other members of `id`'s radio group, and say which of them were checked. Plain groups are
    /// scoped to the form's top-level window, global groups to the tree.
    pub fn uncheck_radio_group(&mut self, id: WindowId) -> Vec<WindowId> {
        let Some(bd) = self.get(id).and_then(|w| w.button.clone()) else {
            return Vec::new();
        };
        let members: Vec<WindowId> = if !bd.global_radio_group.is_empty() {
            self.all_windows()
                .into_iter()
                .filter(|w| {
                    self.get(*w)
                        .and_then(|x| x.button.as_ref())
                        .is_some_and(|x| x.global_radio_group == bd.global_radio_group)
                })
                .collect()
        } else {
            let root = self.root_of(id);
            self.descendants(root)
                .into_iter()
                .filter(|w| {
                    self.get(*w)
                        .and_then(|x| x.button.as_ref())
                        .is_some_and(|x| x.radio_group == bd.radio_group)
                })
                .collect()
        };
        let mut were = Vec::new();
        for m in members.into_iter().filter(|m| *m != id) {
            if self.is_checked(m) {
                were.push(m);
            }
            self.set_checked(m, false);
        }
        were
    }

    /// `id` and all its descendants.
    pub fn descendants(&self, id: WindowId) -> Vec<WindowId> {
        let mut out = vec![id];
        let mut i = 0;
        while i < out.len() {
            if let Some(w) = self.get(out[i]) {
                out.extend(w.children().iter().copied());
            }
            i += 1;
        }
        out
    }

    pub fn all_windows(&self) -> Vec<WindowId> {
        self.roots().into_iter().flat_map(|r| self.descendants(r)).collect()
    }

    /// Enabled, and no ancestor disabled.
    pub fn enabled_in_tree(&self, mut id: WindowId) -> bool {
        loop {
            let Some(w) = self.get(id) else { return false };
            if !w.enabled {
                return false;
            }
            match w.parent() {
                Some(p) => id = p,
                None => return true,
            }
        }
    }

    /// Mouse wheel: scroll the nearest scrollable window under the mouse ([`crate::scroll`]). `modifiers` are the
    /// Shift (1), Ctrl (2) and Alt (4) keys held, the event's `eModifier` (the Keybind addon binds the wheel with them).
    pub fn mouse_wheel(&mut self, notches: f32, modifiers: u32) -> bool {
        if self.mini_map_wheel(notches) {
            return true;
        }
        if let Some(h) = self.hover {
            if self.zone_map_wheel(h, notches) {
                return true;
            }
            if self.bag_wheel(h, notches, modifiers) {
                return true;
            }
            if self.matrix_wheel(h, notches) {
                return true;
            }
            let mut args = self.xy_args(h);
            args.push(EventArg::Num(notches as f64));
            args.push(EventArg::Int(modifiers as i64));
            self.push_event("MouseWheel", h, args);
            if self.costume_wheel(h, notches) {
                return true;
            }
            if self.enabled_in_tree(h) && self.spinner_step(h, f64::from(notches.signum())) {
                return true;
            }
        }
        self.scroll_wheel(notches) || self.hover.is_some()
    }

    /// Typed text for the focused edit box.
    pub fn text_input(&mut self, s: &str) -> bool {
        let Some(id) = self.focus.filter(|f| self.contains(*f)) else {
            return false;
        };
        let Some(w) = self.get_mut(id) else { return false };
        let Some(e) = w.edit.as_mut() else { return false };
        if e.read_only {
            return true;
        }
        self.insert_text(id, s);
        true
    }

    /// Tells of an edit box's event: its form's handlers, or the `CashInput` it is a part of ([`crate::cash_input`]).
    pub(crate) fn edit_event(&mut self, name: &str, id: WindowId, args: Vec<EventArg>) {
        match self.cash_owner(id) {
            Some(owner) if name == "EditBoxChanged" => self.cash_typed(owner),
            Some(_) => {}
            None => self.push_event(name, id, args),
        }
    }

    /// Select all of the focused edit box's text; false without one.
    pub fn select_all(&mut self) -> bool {
        let Some(w) = self.focus.and_then(|f| self.get_mut(f)) else { return false };
        let n = w.text.chars().count();
        let Some(e) = w.edit.as_mut() else { return false };
        (e.anchor, e.cursor) = (0, n);
        true
    }

    /// The focused edit box's selected text, `None` for none or a password's.
    pub fn selected_text(&self) -> Option<String> {
        let w = self.get(self.focus?)?;
        let e = w.edit.as_ref().filter(|e| !e.password)?;
        let (from, to) = (e.cursor.min(e.anchor), e.cursor.max(e.anchor));
        (from < to).then(|| w.text.chars().skip(from).take(to - from).collect())
    }

    /// A key press. Returns true if the UI used it.
    ///
    /// A focused edit box leaves on Escape, which gives the keys back to the game: the world's Escape handler offers a
    /// focused edit box the key and takes the focus from one that does not use it (`spec/rules/key-bindings.md` §6.8).
    /// The stock chat input has no handler that would let go itself. With `ClearOnEscape` the box is emptied too.
    ///
    /// With `KeepStringList` (the chat's input) Enter adds the line to the box's list, and Up and Down bring its lines
    /// back. **PROVISIONAL**: the client's edit box was not read for this: that the line is added on Enter, empty ones
    /// left out and repeats kept, that Down past the newest brings back what was typed, that a recall raises
    /// `EditBoxChanged` as typing does, and that the list has no cap.
    pub fn key_down(&mut self, key: Key) -> bool {
        let focus = self.focus.filter(|f| self.contains(*f));
        let Some(id) = focus.filter(|f| self.get(*f).is_some_and(|w| w.edit.is_some())) else {
            if key == Key::Escape {
                return self.escape_topmost();
            }
            return false;
        };
        if self.cash_key(id, key) {
            return true;
        }
        let w = self.get_mut(id).unwrap();
        let text = w.text.clone();
        let e = w.edit.as_mut().unwrap();
        e.reveal_caret = true;
        let n = text.chars().count();
        let mut changed: Option<String> = None;
        let mut event: Option<(&str, Vec<EventArg>)> = None;
        let history = e.keep_history && !e.multi_line && !e.read_only && !e.password;
        match key {
            Key::Up | Key::Down if history && e.can_recall(key == Key::Up) => {
                let t = e.recall(key == Key::Up, &text);
                e.links.clear();
                e.cursor = t.chars().count();
                e.anchor = e.cursor;
                if t != text {
                    changed = Some(t);
                }
            }
            // FUN_1401116a0, FUN_1401115f0: to the selection's end on that side, or on by one.
            Key::Left | Key::Right => {
                let (from, to) = (e.cursor.min(e.anchor), e.cursor.max(e.anchor).min(n));
                e.cursor = match (key == Key::Left, from < to) {
                    (true, true) => from,
                    (true, false) => from.saturating_sub(1),
                    (false, true) => to,
                    (false, false) => (to + 1).min(n),
                };
                e.anchor = e.cursor;
                e.keep_out_of_links();
            }
            Key::Home | Key::Up => {
                e.cursor = 0;
                e.anchor = 0;
            }
            Key::End | Key::Down => {
                e.cursor = n;
                e.anchor = n;
            }
            Key::Backspace | Key::Delete if !e.read_only => {
                let mut chars: Vec<char> = text.chars().collect();
                // FUN_1401119a0, FUN_140111b80: nothing selected selects the character on that side first.
                if e.cursor == e.anchor {
                    let at = e.cursor.min(n);
                    (e.anchor, e.cursor) =
                        if key == Key::Backspace { (at.saturating_sub(1), at) } else { (at, (at + 1).min(n)) };
                    if e.anchor != e.cursor {
                        e.keep_out_of_links();
                    }
                }
                let (lo, hi) = (e.cursor.min(e.anchor).min(n), e.cursor.max(e.anchor).min(n));
                chars.drain(lo..hi);
                e.links_after_edit(lo, hi, 0);
                (e.cursor, e.anchor) = (lo, lo);
                e.recalled = None;
                let t: String = chars.into_iter().collect();
                if t != text {
                    changed = Some(t);
                }
            }
            Key::Enter if e.multi_line && !e.read_only => {
                drop(text);
                return self.text_input("\n");
            }
            Key::Enter => {
                if history && !text.is_empty() {
                    e.history.push(text.clone());
                }
                e.recalled = None;
                event = Some(("EditBoxReturn", vec![EventArg::Str(text.clone())]));
            }
            Key::Tab => event = Some(("EditBoxTab", vec![EventArg::Str(text.clone())])),
            Key::Escape => {
                if e.clear_on_escape && !e.read_only {
                    (e.cursor, e.anchor) = (0, 0);
                    e.links.clear();
                    if !text.is_empty() {
                        changed = Some(String::new());
                    }
                }
                e.recalled = None;
                event = Some(("EditBoxEscape", vec![]));
            }
            _ => {}
        }
        if let Some(t) = changed {
            w.text = t.clone();
            self.edit_event("EditBoxChanged", id, vec![EventArg::Str(t)]);
        }
        if let Some((name, args)) = event {
            self.edit_event(name, id, args);
            match key {
                Key::Escape => self.push_event("WindowKeyEscape", id, vec![]),
                Key::Enter => self.push_event("WindowKeyReturn", id, vec![]),
                _ => {}
            }
        }
        if key == Key::Escape {
            self.set_focus(None);
        }
        true
    }

    /// A key press for the focused window when it is not an edit box: `WindowKeyDown(strKeyName, nCode, eModifier)`
    /// on it (the client's window event 10, its event-name table at `0x140c2c4d0`), delivered like the other window
    /// events to the first window from it up that binds the event. `code` is the scan code the input manager binds
    /// (`0x100` for the extended keys) and `modifiers` Shift (1), Ctrl (2) and Alt (4); the Keybind addon binds the
    /// key it gets. Returns whether a window from the focus up binds the event, so the key is the UI's.
    ///
    /// **PROVISIONAL**: the client's routing of the key to the window was not traced; the arguments are what the
    /// stock handlers take, and which window gets it (the focused one, as `SetFocus` on the Keybind addon's buttons
    /// implies) and that a bound handler keeps the key from the game are inferred from the addon.
    pub fn window_key_down(&mut self, name: &str, code: u32, modifiers: u32) -> bool {
        let Some(id) = self.focus.filter(|f| self.contains(*f) && self.is_visible(*f)) else { return false };
        if self.get(id).is_some_and(|w| w.edit.is_some()) {
            return false;
        }
        let args = vec![EventArg::Str(name.to_owned()), EventArg::Int(code as i64), EventArg::Int(modifiers as i64)];
        self.push_event("WindowKeyDown", id, args);
        let mut cur = Some(id);
        while let Some(c) = cur {
            let Some(w) = self.get(c) else { break };
            if w.event_function("WindowKeyDown").is_some() {
                return true;
            }
            cur = w.parent();
        }
        false
    }

    /// A typed Enter or `/` with no window focused, which a shown `DefaultTarget` edit box takes: it gets the focus,
    /// and a `/` is typed into it. `code` is the key's scan code as [`window_key_down`](Self::window_key_down) has it.
    /// Returns whether a box took the key, which is then the UI's.
    ///
    /// The edit box's message handler (vtable slot 25, `0x140112a60`, at `0x140112f98`) takes a `WM_CHAR` of `0x0d`
    /// whose scan code is Enter (`0x1c`, or the keypad's `0x11c`), or any `WM_CHAR` whose scan code is `0x35` (the
    /// main keyboard's `/`, not the keypad's `0x135`), when the window manager has no focus (`ui + 0xb40` null) and
    /// the box has `DefaultTarget` (its form flag bit 2, `+0x298`; the flag names at `0x140a1c350`, read by
    /// `0x140114180`): `FUN_1400e8c50` focuses it, and for the `/` `FUN_14010f120` inserts `0x2f`.
    ///
    /// **PROVISIONAL**: which box takes it when several are shown follows the order the window manager offers the
    /// message to its windows, not traced; the topmost first is assumed.
    pub fn default_target_key(&mut self, code: u32) -> bool {
        let slash = code == 0x35;
        if !(slash || code == 0x1c || code == 0x11c) || self.focus.is_some_and(|f| self.contains(f)) {
            return false;
        }
        let target = self.roots_topmost_first().into_iter().flat_map(|r| self.descendants(r)).find(|&id| {
            self.get(id).and_then(|w| w.edit.as_ref()).is_some_and(|e| e.default_target) && self.is_visible(id)
        });
        let Some(id) = target else { return false };
        self.set_focus(Some(id));
        if slash {
            self.text_input("/");
        }
        true
    }

    /// Whether an edit box has the keyboard focus (the client's `ui + 0xd38`).
    /// Whether the mouse is over something to click or type in that is enabled.
    ///
    /// **DELIBERATE DEVIATION**: for a controller, whose cursor slows down there (`docs/CONTROLLER.md`).
    pub fn over_control(&self) -> bool {
        let Some((id, w)) = self.hover.and_then(|h| Some((h, self.get(h)?))) else { return false };
        let control = w.button.is_some() || w.edit.is_some() || w.slider.is_some() || w.spinner.is_some();
        control && self.enabled_in_tree(id)
    }

    pub fn edit_focused(&self) -> bool {
        self.focus.filter(|f| self.contains(*f)).is_some_and(|f| self.get(f).is_some_and(|w| w.edit.is_some()))
    }

    /// The world's Escape (`FUN_1400ed670`): every shown escapable window closes, each stratum's roots and, through
    /// shown windows, their descendants (`FUN_1400cb050`: a window with the `Escapable` flag, `+0x290` bit 17, is
    /// closed by `FUN_1400ca0f0`, raising `WindowClosed`). Returns whether any closed.
    pub fn close_escapable(&mut self) -> bool {
        let mut closed = false;
        let roots: Vec<WindowId> = self.strata_roots().flatten().copied().collect();
        for root in roots {
            closed |= self.close_escapable_in(root);
        }
        closed
    }

    /// Whether there is a window for [`Self::close_escapable`] to close.
    pub fn shows_escapable(&self) -> bool {
        self.strata_roots().flatten().any(|&root| self.shows_escapable_in(root))
    }

    fn shows_escapable_in(&self, id: WindowId) -> bool {
        let shown = self.get(id).filter(|w| w.shown);
        shown.is_some_and(|w| w.escapable || w.children().iter().any(|&child| self.shows_escapable_in(child)))
    }

    fn close_escapable_in(&mut self, id: WindowId) -> bool {
        let Some(w) = self.get(id).filter(|w| w.shown) else { return false };
        let (children, escapable) = (w.children().to_vec(), w.escapable);
        let mut closed = false;
        for child in children {
            closed |= self.close_escapable_in(child);
        }
        if escapable {
            if let Some(w) = self.get_mut(id) {
                w.shown = false;
            }
            self.interrupt(id, false);
            self.sound(id, |s| &s.close);
            self.push_event("WindowClosed", id, vec![]);
            closed = true;
        }
        closed
    }

    /// Escape with nothing focused: tell the topmost shown escapable window.
    fn escape_topmost(&mut self) -> bool {
        let target = self
            .roots_topmost_first()
            .into_iter()
            .find(|r| self.get(*r).is_some_and(|w| w.shown && w.escapable));
        match target {
            Some(t) => {
                self.push_event("WindowKeyEscape", t, vec![]);
                true
            }
            None => false,
        }
    }

    /// Queue events for the host (e.g. from Lua `Window:SetCheck` there are
    /// none; this exists for synthetic events such as `WindowClosed`).
    pub fn queue(&mut self, ev: UiEvent) {
        self.events.push(ev);
    }
}

impl EditData {
    /// Whether Up (`older`) or Down has a line of the string list to bring up.
    fn can_recall(&self, older: bool) -> bool {
        if older { !self.history.is_empty() } else { self.recalled.is_some() }
    }

    /// The box's text after Up or Down on `text`.
    fn recall(&mut self, older: bool, text: &str) -> String {
        let n = self.history.len();
        let (at, typed) = match self.recalled.take() {
            // The list may have shrunk under the recall.
            Some((i, typed)) => (i.min(n), typed),
            None => (n, text.to_owned()),
        };
        let at = if older { at.saturating_sub(1) } else { at + 1 };
        match self.history.get(at) {
            Some(line) => {
                let line = line.clone();
                self.recalled = Some((at, typed));
                line
            }
            None => typed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::FormDoc;
    use crate::resources::UiResources;
    use crate::tree::Parent;

    const FORM: &str = r#"<Forms>
  <Form Class="Window" Name="Root" LAnchorPoint="0" TAnchorPoint="0" RAnchorPoint="1" BAnchorPoint="1">
    <Control Class="Button" Name="Go" ButtonType="PushButton" LAnchorOffset="10" TAnchorOffset="10" RAnchorOffset="110" BAnchorOffset="40">
      <Event Name="ButtonSignal" Function="OnGo"/>
    </Control>
    <Control Class="Button" Name="A" ButtonType="Check" RadioGroup="G" LAnchorOffset="10" TAnchorOffset="50" RAnchorOffset="50" BAnchorOffset="70"/>
    <Control Class="Button" Name="B" ButtonType="Check" RadioGroup="G" LAnchorOffset="60" TAnchorOffset="50" RAnchorOffset="100" BAnchorOffset="70"/>
    <Control Class="EditBox" Name="Name" MaxTextLength="5" LAnchorOffset="10" TAnchorOffset="80" RAnchorOffset="200" BAnchorOffset="100"/>
    <Control Class="SliderBar" Name="S" Min="0" Max="10" TickAmount="1" DiscreteTicks="1" UseButtons="1" LAnchorOffset="100" TAnchorOffset="200" RAnchorOffset="200" BAnchorOffset="220">
      <Event Name="SliderBarChanged" Function="OnS"/>
    </Control>
    <Control Class="Grid" Name="Grid" HeaderRow="1" HeaderHeight="20" RowHeight="30" SelectWholeRow="1" MultiColumn="1" LAnchorOffset="300" TAnchorOffset="300" RAnchorOffset="500" BAnchorOffset="420">
      <Column Name="A" Width="50"/>
      <Column Name="B" Width="50"/>
    </Control>
    <Control Class="Window" Name="Deco" IgnoreMouse="1" LAnchorOffset="0" TAnchorOffset="0" RAnchorOffset="500" BAnchorOffset="500"/>
  </Form>
</Forms>"#;

    fn setup() -> (WindowTree, WindowId, UiResources) {
        let res = UiResources::empty();
        let doc = FormDoc::parse(FORM).unwrap();
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let root = tree.create_form(&doc.form("Root").unwrap(), Parent::Default, Some(1), &res);
        tree.layout(&res);
        (tree, root, res)
    }

    fn names(tree: &mut WindowTree) -> Vec<(String, String)> {
        tree.take_events()
            .into_iter()
            .map(|e| (e.name, tree.get(e.target).unwrap().name.clone()))
            .collect()
    }

    fn click(tree: &mut WindowTree, x: f32, y: f32) {
        tree.mouse_move(x, y);
        tree.mouse_button(MouseButton::Left, true);
        tree.mouse_button(MouseButton::Left, false);
    }

    #[test]
    fn grid_clicks_select_rows_once_allowed() {
        use crate::grid::{GridCell, GridRow};
        let (mut tree, root, _) = setup();
        let g = tree.find_child(root, "Grid").unwrap();
        for _ in 0..2 {
            let cells = vec![GridCell::default(); 2];
            tree.get_mut(g).unwrap().grid.as_mut().unwrap().rows.push(GridRow::new(cells, 30.0));
        }
        let grid_events = |tree: &mut WindowTree| -> Vec<(String, Vec<EventArg>)> {
            let ev = tree.take_events().into_iter();
            ev.filter(|e| e.name.starts_with("Grid")).map(|e| (e.name, e.args)).collect()
        };
        let ints = |v: &[i64]| v.iter().map(|i| EventArg::Int(*i)).collect::<Vec<_>>();
        // Row 2, column 2 (below the 20px header and the first 30px row).
        click(&mut tree, 360.0, 360.0);
        assert_eq!(grid_events(&mut tree), vec![("GridSelChanging".into(), ints(&[2, 2, 0, 0, 0]))]);
        let data = |tree: &WindowTree| tree.get(g).unwrap().grid.clone().unwrap();
        assert_eq!(data(&tree).current_row, None);
        tree.grid_select_done(g, true);
        assert_eq!(grid_events(&mut tree), vec![("GridSelChange".into(), ints(&[2, 2, 0]))]);
        assert_eq!((data(&tree).current_row, data(&tree).focus_row), (Some(1), Some(1)));
        // A refused change keeps the selection; this second click came
        // soon enough to be a double click, which is sent all the same.
        click(&mut tree, 310.0, 330.0);
        assert_eq!(grid_events(&mut tree), vec![("GridSelChanging".into(), ints(&[1, 1, 2, 0, 0]))]);
        tree.grid_select_done(g, false);
        assert_eq!(grid_events(&mut tree), vec![("GridDoubleClick".into(), ints(&[1, 1, 0]))]);
        assert_eq!(data(&tree).current_row, Some(1));
        // The header and the empty space below the rows select nothing; a
        // move over no cell takes the focus away.
        click(&mut tree, 310.0, 305.0);
        click(&mut tree, 310.0, 400.0);
        assert!(grid_events(&mut tree).is_empty());
        assert_eq!(data(&tree).focus_row, None);
        // The header's click is a sort by its column, for the host.
        assert_eq!(tree.take_grid_sorts(), [(g, 0)]);
    }

    #[test]
    fn slider_thumb_drags_and_buttons_step() {
        use crate::geom::Rect;
        use crate::slider::SliderGeometry;
        let (mut tree, root, _) = setup();
        let s = tree.find_child(root, "S").unwrap();
        // The parts as drawn with a 10px thumb and 10px buttons.
        tree.get(s).unwrap().slider.as_ref().unwrap().geometry.set(Some(SliderGeometry {
            track: Rect::new(110.0, 200.0, 190.0, 220.0),
            dec: Some(Rect::new(100.0, 200.0, 110.0, 220.0)),
            inc: Some(Rect::new(190.0, 200.0, 200.0, 220.0)),
            thumb_w: 10.0,
        }));
        let value = |tree: &WindowTree| tree.get(s).unwrap().slider.as_ref().unwrap().value;
        tree.mouse_move(115.0, 210.0);
        tree.mouse_button(MouseButton::Left, true);
        assert!(tree.get(s).unwrap().slider.as_ref().unwrap().is_thumb_dragging());
        tree.take_events();
        // 35px of the 70px the thumb can travel: half the range.
        tree.mouse_move(150.0, 210.0);
        let slider_events = |tree: &mut WindowTree| -> Vec<(String, Vec<EventArg>)> {
            let ev = tree.take_events().into_iter();
            ev.filter(|e| e.name.starts_with("SliderBar")).map(|e| (e.name, e.args)).collect()
        };
        let ev = slider_events(&mut tree);
        assert_eq!(ev, vec![("SliderBarChanging".into(), vec![EventArg::Num(5.0), EventArg::Num(0.0)])]);
        // Nothing changes until the host allows it.
        assert_eq!(value(&tree), 0.0);
        tree.apply_slider_change(s, 5.0, 0.0);
        assert_eq!(value(&tree), 5.0);
        let ev: Vec<_> = slider_events(&mut tree).into_iter().map(|e| e.0).collect();
        assert_eq!(ev, vec!["SliderBarChanged".to_string()]);
        tree.mouse_button(MouseButton::Left, false);
        assert!(!tree.get(s).unwrap().slider.as_ref().unwrap().is_thumb_dragging());
        let step = |tree: &mut WindowTree, x: f32| {
            click(tree, x, 210.0);
            let e = tree.take_events().into_iter().find(|e| e.name == "SliderBarChanging").unwrap();
            let num = |a: &EventArg| if let EventArg::Num(n) = a { *n } else { panic!() };
            tree.apply_slider_change(s, num(&e.args[0]), num(&e.args[1]));
        };
        step(&mut tree, 195.0);
        assert_eq!(value(&tree), 6.0);
        step(&mut tree, 105.0);
        step(&mut tree, 105.0);
        assert_eq!(value(&tree), 4.0);
    }

    #[test]
    fn only_no_clip_windows_take_the_mouse_outside_their_parent() {
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="P" NoClip="1" RAnchorOffset="100" BAnchorOffset="100">
                <Control IgnoreMouse="0" Name="Inner" LAnchorOffset="0" TAnchorOffset="50" RAnchorOffset="100" BAnchorOffset="200"/>
                <Control IgnoreMouse="0" Name="Free" NoClip="1" LAnchorOffset="100" TAnchorOffset="0" RAnchorOffset="200" BAnchorOffset="100"/>
            </Form></Forms>"#,
        )
        .unwrap();
        let res = UiResources::empty();
        let mut tree = WindowTree::default();
        tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        tree.layout(&res);
        let name = |tree: &WindowTree, x, y| tree.hit_test(x, y).map(|h| tree.get(h).unwrap().name.clone());
        assert_eq!(name(&tree, 50.0, 75.0).as_deref(), Some("Inner"));
        // Inner reaches below P, but P does not have the mouse there.
        assert_eq!(name(&tree, 50.0, 150.0), None);
        assert_eq!(name(&tree, 150.0, 50.0).as_deref(), Some("Free"));
    }

    #[test]
    fn a_child_on_its_parents_border_takes_the_mouse_where_it_is_drawn() {
        // As the "Don't show any tutorials" of the stock TutorialForm_Large, whose template's margins are 40 pixels.
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="Large" Template="Holo" Border="1" LAnchorOffset="81" TAnchorOffset="132" RAnchorOffset="597" BAnchorOffset="595">
                <Control Class="Button" ButtonType="Check" DrawAsCheckbox="1" Name="HideAllBtn" LAnchorOffset="23" TAnchorPoint="1" TAnchorOffset="-50" RAnchorOffset="307" BAnchorPoint="1" BAnchorOffset="-25"/>
                <Control Class="Button" Name="InClient" RelativeToClient="1" LAnchorPoint="1" LAnchorOffset="-20" RAnchorPoint="1" RAnchorOffset="20" BAnchorOffset="50"/>
            </Form></Forms>"#,
        )
        .unwrap();
        let templates = r#"<Templates><WindowTemplate Name="Holo" UseMargins="1" TopMargin="40" LeftMargin="40" RightMargin="40" BottomMargin="40"/></Templates>"#;
        let mut res = UiResources::empty();
        res.templates.load_xml(templates).unwrap();
        let mut tree = WindowTree::default();
        tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        tree.layout(&res);
        let hit = |t: &WindowTree, x, y| t.hit_test(x, y).map(|h| t.get(h).unwrap().name.clone()).unwrap();
        // The client rect ends at 121 on the left and 555 at the bottom: the box, and the text under that.
        for at in [(115.0, 550.0), (115.0, 565.0), (200.0, 550.0), (200.0, 565.0), (380.0, 569.0)] {
            assert_eq!(hit(&tree, at.0, at.1), "HideAllBtn", "{at:?}");
        }
        // One that is laid out in the client rect is neither drawn nor has the mouse past it.
        assert_eq!([hit(&tree, 550.0, 200.0), hit(&tree, 565.0, 200.0)], ["InClient", "Large"]);
        tree.mouse_move(200.0, 565.0);
        tree.mouse_button(MouseButton::Left, true);
        tree.mouse_button(MouseButton::Left, false);
        let button = tree.hover().unwrap();
        assert!(tree.is_checked(button));
    }

    #[test]
    fn a_window_that_comes_up_under_a_resting_mouse_takes_the_press() {
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="P" RAnchorOffset="100" BAnchorOffset="100">
                <Control Class="Button" Name="Enter" Visible="0" RAnchorOffset="100" BAnchorOffset="100"/>
            </Form></Forms>"#,
        )
        .unwrap();
        let res = UiResources::empty();
        let mut tree = WindowTree::default();
        let form = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        tree.layout(&res);
        tree.mouse_move(50.0, 50.0);
        let enter = tree.find_child(form, "Enter").unwrap();
        tree.get_mut(enter).unwrap().shown = true;
        tree.layout(&res);
        assert_eq!(tree.hover(), Some(form));
        tree.refresh_hover();
        assert_eq!(tree.hover(), Some(enter));
        names(&mut tree);
        tree.mouse_button(MouseButton::Left, true);
        tree.mouse_button(MouseButton::Left, false);
        assert!(names(&mut tree).iter().any(|(e, w)| e == "ButtonSignal" && w == "Enter"));
    }

    #[test]
    fn a_form_keeps_the_mouse_while_it_goes_between_its_children() {
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="P" RAnchorOffset="200" BAnchorOffset="100">
                <Control IgnoreMouse="0" Name="A" LAnchorOffset="0" TAnchorOffset="0" RAnchorOffset="100" BAnchorOffset="100"/>
                <Control IgnoreMouse="0" Name="B" LAnchorOffset="100" TAnchorOffset="0" RAnchorOffset="200" BAnchorOffset="100"/>
            </Form></Forms>"#,
        )
        .unwrap();
        let res = UiResources::empty();
        let mut tree = WindowTree::default();
        tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        tree.layout(&res);
        let hover = |tree: &mut WindowTree| -> Vec<(String, String)> {
            names(tree).into_iter().filter(|(e, _)| e == "MouseEnter" || e == "MouseExit").collect()
        };
        let ev = |e: &str, w: &str| (e.to_owned(), w.to_owned());
        tree.mouse_move(50.0, 50.0);
        assert_eq!(hover(&mut tree), [ev("MouseEnter", "P"), ev("MouseEnter", "A")]);
        tree.mouse_move(150.0, 50.0);
        assert_eq!(hover(&mut tree), [ev("MouseExit", "A"), ev("MouseEnter", "B")]);
        tree.mouse_move(500.0, 500.0);
        assert_eq!(hover(&mut tree), [ev("MouseExit", "B"), ev("MouseExit", "P")]);
    }

    #[test]
    fn a_new_window_depth_window_takes_the_mouse_under_a_later_sibling() {
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="P" RAnchorOffset="200" BAnchorOffset="100">
                <Control IgnoreMouse="0" Name="Box" LAnchorOffset="0" TAnchorOffset="0" RAnchorOffset="100" BAnchorOffset="100">
                    <Control IgnoreMouse="0" Name="Raised" NewWindowDepth="1" LAnchorOffset="0" TAnchorOffset="0" RAnchorOffset="50" BAnchorOffset="50"/>
                    <Control IgnoreMouse="0" Name="Flat" LAnchorOffset="50" TAnchorOffset="0" RAnchorOffset="100" BAnchorOffset="50"/>
                </Control>
                <Control IgnoreMouse="0" Name="Cover" LAnchorOffset="0" TAnchorOffset="0" RAnchorOffset="200" BAnchorOffset="100"/>
            </Form></Forms>"#,
        )
        .unwrap();
        let res = UiResources::empty();
        let mut tree = WindowTree::default();
        tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        tree.layout(&res);
        let name = |tree: &WindowTree, x, y| tree.hit_test(x, y).map(|h| tree.get(h).unwrap().name.clone());
        assert_eq!(name(&tree, 25.0, 25.0).as_deref(), Some("Raised"));
        assert_eq!(name(&tree, 75.0, 25.0).as_deref(), Some("Cover"));
        assert_eq!(name(&tree, 150.0, 75.0).as_deref(), Some("Cover"));
    }

    #[test]
    fn the_wheel_over_a_zone_map_is_the_hosts() {
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="P" RAnchorOffset="200" BAnchorOffset="100">
                <Control Class="ZoneMapWindow" Name="Map" LAnchorOffset="10" TAnchorOffset="10" RAnchorOffset="200" BAnchorOffset="100"/>
            </Form></Forms>"#,
        )
        .unwrap();
        let res = UiResources::empty();
        let mut tree = WindowTree::default();
        tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        tree.layout(&res);
        tree.mouse_move(50.0, 40.0);
        names(&mut tree);
        assert!(tree.mouse_wheel(-1.0, 0));
        let wheels = tree.take_zone_map_wheels();
        assert_eq!(wheels.iter().map(|w| (w.1, w.2)).collect::<Vec<_>>(), [(-1.0, (40, 30))]);
        assert!(names(&mut tree).is_empty(), "no MouseWheel event");
        tree.mouse_button(MouseButton::Right, true);
        tree.mouse_button(MouseButton::Left, true);
        assert_eq!(tree.take_zone_map_presses().iter().map(|p| p.1).collect::<Vec<_>>(), [(40, 30)]);
    }

    #[test]
    fn a_plain_window_lets_the_mouse_through_unless_it_says_otherwise() {
        let over = |attrs: &str| {
            let doc = FormDoc::parse(&format!(
                r#"<Forms><Form Name="F" RAnchorOffset="100" BAnchorOffset="100" SwallowMouseClicks="1">
                    <Control Class="Button" Name="B" RAnchorOffset="100" BAnchorOffset="100"/>
                    <Control Class="Window" Name="Over" RAnchorOffset="100" BAnchorOffset="100" {attrs}/>
                </Form></Forms>"#
            ))
            .unwrap();
            let res = UiResources::empty();
            let mut tree = WindowTree::default();
            tree.set_screen_size(800.0, 600.0);
            tree.create_form(&doc.forms[0], Parent::Default, None, &res);
            tree.layout(&res);
            tree.get(tree.hit_test(50.0, 50.0).unwrap()).unwrap().name.clone()
        };
        assert_eq!([over(""), over(r#"SwallowMouseClicks="0""#)], ["B", "B"]);
        assert_eq!([over(r#"SwallowMouseClicks="1""#), over(r#"IgnoreMouse="0""#)], ["Over", "Over"]);
    }

    #[test]
    fn a_window_over_a_button_hears_of_the_mouse_and_leaves_it_the_press() {
        // As the stock ObjectiveTracker has it.
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="F" RAnchorOffset="200" BAnchorOffset="100" IgnoreMouse="1">
                <Control Class="Button" Name="B" RAnchorOffset="50" BAnchorOffset="100"/>
                <Control Class="Window" Name="Over" RAnchorOffset="100" BAnchorOffset="100">
                    <Event Name="MouseEnter" Function="On"/>
                    <Event Name="MouseExit" Function="On"/>
                </Control>
            </Form></Forms>"#,
        )
        .unwrap();
        let res = UiResources::empty();
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        tree.layout(&res);
        let mut to = |x: f32| {
            tree.mouse_move(x, 50.0);
            let events = tree.take_events();
            let over = events.iter().filter(|e| tree.get(e.target).is_some_and(|w| w.name == "Over"));
            let over: Vec<String> = over.map(|e| e.name.clone()).collect();
            (tree.hover.and_then(|h| tree.get(h)).map(|w| w.name.clone()), over)
        };
        let b = || Some("B".to_string());
        assert_eq!(to(25.0), (b(), vec!["MouseEnter".to_string()]));
        assert_eq!(to(75.0), (None, vec![]));
        assert_eq!(to(25.0), (b(), vec![]));
        assert_eq!(to(150.0), (None, vec!["MouseExit".to_string()]));
    }

    #[test]
    fn a_press_not_taken_goes_through_to_the_ability_under_it() {
        // As a slot of the stock ability builder has it.
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="F" RAnchorOffset="200" BAnchorOffset="100" IgnoreMouse="1">
                <Control Class="AbilityItemWindow" Name="Display" ListItem="1" IgnoreMouse="0" RAnchorOffset="50" BAnchorOffset="50"/>
                <Control Class="Window" Name="Catcher" RAnchorOffset="50" BAnchorOffset="50">
                    <Event Name="MouseButtonDown" Function="On"/>
                </Control>
            </Form></Forms>"#,
        )
        .unwrap();
        let res = UiResources::empty();
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let form = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        tree.layout(&res);
        let [display, catcher] = ["Display", "Catcher"].map(|n| tree.find_child(form, n).unwrap());
        tree.get_mut(display).unwrap().ability_id = 7;
        let press = |tree: &mut WindowTree| {
            tree.mouse_move(10.0, 10.0);
            tree.mouse_button(MouseButton::Left, true);
            let down: Vec<_> = tree.take_events().into_iter().filter(|e| e.name == "MouseButtonDown").map(|e| e.target).collect();
            assert_eq!(down, [catcher]);
        };
        use crate::drag::AbilityAction::*;
        // The handler took it: nothing under the window hears of it.
        press(&mut tree);
        tree.mouse_move(30.0, 10.0);
        tree.mouse_button(MouseButton::Left, false);
        assert!(tree.take_ability_actions().is_empty());
        // It did not: the ability is selected, and dragged once the mouse is 7 pixels away.
        press(&mut tree);
        tree.press_through(catcher);
        assert_eq!(tree.take_ability_actions(), [Selected(display)]);
        tree.mouse_move(16.0, 10.0);
        assert!(tree.take_ability_actions().is_empty());
        tree.mouse_move(17.0, 10.0);
        tree.mouse_move(18.0, 10.0);
        assert_eq!(tree.take_ability_actions(), [Drag(display)]);
        tree.take_events();
        tree.mouse_button(MouseButton::Left, false);
        let up: Vec<_> = tree.take_events().into_iter().filter(|e| e.name == "MouseButtonUp").map(|e| e.target).collect();
        assert_eq!(up, [catcher]);
        // A drag asks both of them, and what they are in.
        tree.begin_drag(display, "DDSpellbookItem", "", 0, "", false);
        assert_eq!(tree.drag_query_chain(), [catcher, display, form]);
    }

    #[test]
    fn an_edit_boxes_text_is_selected_and_replaced() {
        let doc = FormDoc::parse(r#"<Forms><Form Class="EditBox" Name="E" Text="one two"/></Forms>"#).unwrap();
        let res = UiResources::empty();
        let mut tree = WindowTree::default();
        let id = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        assert!(!tree.select_all());
        tree.set_focus(Some(id));
        assert_eq!(tree.selected_text(), None);
        assert!(tree.select_all());
        assert_eq!(tree.selected_text().as_deref(), Some("one two"));
        tree.text_input("three");
        assert_eq!(tree.get(id).unwrap().text, "three");
        tree.select_all();
        tree.get_mut(id).unwrap().edit.as_mut().unwrap().password = true;
        assert_eq!(tree.selected_text(), None);
    }

    #[test]
    fn push_button_signals_through_ignore_mouse_overlay() {
        let (mut tree, _, _) = setup();
        click(&mut tree, 20.0, 20.0);
        let ev = names(&mut tree);
        assert!(ev.contains(&("ButtonSignal".into(), "Go".into())), "{ev:?}");
        assert!(ev.contains(&("MouseEnter".into(), "Go".into())));
        // Releasing off the button does not signal.
        tree.mouse_move(20.0, 20.0);
        tree.mouse_button(MouseButton::Left, true);
        tree.mouse_move(300.0, 300.0);
        tree.mouse_button(MouseButton::Left, false);
        assert!(!names(&mut tree).iter().any(|(e, _)| e == "ButtonSignal"));
    }

    #[test]
    fn a_button_that_ignores_the_mouse_takes_a_press_all_the_same() {
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="Alert" IgnoreMouse="1" RAnchorOffset="100" BAnchorOffset="100">
                <Control Class="Button" Name="Icon" ButtonType="PushButton" IgnoreMouse="1" RAnchorOffset="50" BAnchorOffset="50">
                    <Event Name="ButtonSignal" Function="OnIcon"/>
                </Control>
                <Control Class="Window" Name="Art" IgnoreMouse="1" RAnchorOffset="50" BAnchorOffset="50"/>
            </Form></Forms>"#,
        )
        .unwrap();
        let res = UiResources::empty();
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let form = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        tree.layout(&res);
        let icon = tree.find_child(form, "Icon").unwrap();
        assert_eq!(tree.hit_test(20.0, 20.0), Some(icon));
        // Beside it the form lets the mouse through.
        assert_eq!(tree.hit_test(80.0, 80.0), None);
        click(&mut tree, 20.0, 20.0);
        assert!(names(&mut tree).contains(&("ButtonSignal".into(), "Icon".into())));
    }

    #[test]
    fn an_action_bar_button_signals_its_press_and_release() {
        use ShortcutSignal::{Pressed, ReleasedInside, ReleasedOutside};
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="Bar" RAnchorOffset="300" BAnchorOffset="100">
                <Control Class="ActionBarButton" Name="A" RAnchorOffset="50" BAnchorOffset="50">
                    <Event Name="ButtonSignal" Function="OnA"/>
                </Control>
                <Control Class="ActionBarButton" Name="Right" ProcessRightClick="1" LAnchorOffset="50" RAnchorOffset="100" BAnchorOffset="50"/>
                <Control Class="Button" Name="Plain" LAnchorOffset="100" RAnchorOffset="150" BAnchorOffset="50"/>
            </Form></Forms>"#,
        )
        .unwrap();
        let res = UiResources::empty();
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let root = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        tree.layout(&res);
        let [a, right] = ["A", "Right"].map(|n| tree.find_child(root, n).unwrap());
        // Press and let go inside: the press, then the release, and the button signals as any push button does.
        tree.mouse_move(20.0, 20.0);
        tree.mouse_button(MouseButton::Left, true);
        assert_eq!(tree.take_shortcut_signals(), [(a, Pressed)]);
        tree.mouse_button(MouseButton::Left, false);
        assert_eq!(tree.take_shortcut_signals(), [(a, ReleasedInside)]);
        assert!(names(&mut tree).contains(&("ButtonSignal".into(), "A".into())));
        // Let go outside, on nothing or on another button.
        for x in [700.0, 70.0] {
            tree.mouse_move(20.0, 20.0);
            tree.mouse_button(MouseButton::Left, true);
            tree.mouse_move(x, 20.0);
            tree.mouse_button(MouseButton::Left, false);
            assert_eq!(tree.take_shortcut_signals(), [(a, Pressed), (a, ReleasedOutside)]);
        }
        // Out and back before letting go is inside.
        tree.mouse_move(20.0, 20.0);
        tree.mouse_button(MouseButton::Left, true);
        tree.mouse_move(700.0, 20.0);
        tree.mouse_move(30.0, 30.0);
        tree.mouse_button(MouseButton::Left, false);
        assert_eq!(tree.take_shortcut_signals(), [(a, Pressed), (a, ReleasedInside)]);
        // Held a quarter of a second, once, wherever the mouse has gone.
        tree.mouse_move(20.0, 20.0);
        tree.mouse_button(MouseButton::Left, true);
        tree.advance(0.2);
        assert_eq!(tree.take_shortcut_signals(), [(a, Pressed)]);
        tree.advance(0.1);
        assert_eq!(tree.take_shortcut_signals(), [(a, ShortcutSignal::Held)]);
        tree.advance(1.0);
        tree.mouse_button(MouseButton::Left, false);
        assert_eq!(tree.take_shortcut_signals(), [(a, ReleasedInside)]);
        // Another mouse button in between does not lose the release.
        tree.mouse_button(MouseButton::Left, true);
        tree.mouse_button(MouseButton::Right, true);
        tree.mouse_button(MouseButton::Right, false);
        tree.mouse_button(MouseButton::Left, false);
        assert_eq!(tree.take_shortcut_signals(), [(a, Pressed), (a, ReleasedInside)]);
        // Only the left button, except with ProcessRightClick; a plain button has no shortcut to signal.
        click_with(&mut tree, 20.0, 20.0, MouseButton::Right);
        click_with(&mut tree, 120.0, 20.0, MouseButton::Left);
        assert_eq!(tree.take_shortcut_signals(), []);
        click_with(&mut tree, 70.0, 20.0, MouseButton::Right);
        assert_eq!(tree.take_shortcut_signals(), [(right, Pressed), (right, ReleasedInside)]);
        // A disabled button takes no press.
        tree.get_mut(a).unwrap().enabled = false;
        click_with(&mut tree, 20.0, 20.0, MouseButton::Left);
        assert_eq!(tree.take_shortcut_signals(), []);
    }

    fn click_with(tree: &mut WindowTree, x: f32, y: f32, button: MouseButton) {
        tree.mouse_move(x, y);
        tree.mouse_button(button, true);
        tree.mouse_button(button, false);
    }

    #[test]
    fn disabled_button_does_not_signal() {
        let (mut tree, root, _) = setup();
        let go = tree.find_child(root, "Go").unwrap();
        tree.get_mut(go).unwrap().enabled = false;
        click(&mut tree, 20.0, 20.0);
        assert!(!names(&mut tree).iter().any(|(e, _)| e == "ButtonSignal"));
    }

    #[test]
    fn radio_group_is_exclusive() {
        let (mut tree, root, _) = setup();
        let a = tree.find_child(root, "A").unwrap();
        let b = tree.find_child(root, "B").unwrap();
        click(&mut tree, 20.0, 60.0);
        click(&mut tree, 70.0, 60.0);
        let checked = |t: &WindowTree, id| t.get(id).unwrap().button.as_ref().unwrap().checked;
        assert!(!checked(&tree, a) && checked(&tree, b));
        let ev = names(&mut tree);
        assert_eq!(ev.iter().filter(|(e, _)| e == "ButtonCheck").count(), 2);
        // The one that was checked is told, before the new one: the social panel's tabs hide their sub-tabs on it.
        let order: Vec<&str> = ev.iter().map(|(e, _)| e.as_str()).filter(|e| e.starts_with("Button") && e.contains("heck")).collect();
        assert_eq!(order, ["ButtonCheck", "ButtonUncheck", "ButtonCheck"]);
    }

    #[test]
    fn a_tab_is_checked_while_its_page_is_shown() {
        // Shaped like the Social window: attached pages, one shown, and no check state set.
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="Social" RAnchorOffset="300" BAnchorOffset="300">
                <Control Class="Button" Name="A" ButtonType="Check" RadioGroup="g" RadioDisallowNonSelection="1" RAnchorOffset="50" BAnchorOffset="20"/>
                <Control Class="Button" Name="B" ButtonType="Check" RadioGroup="g" RadioDisallowNonSelection="1" LAnchorOffset="50" RAnchorOffset="100" BAnchorOffset="20"/>
                <Control Name="PageA" TAnchorOffset="20" RAnchorOffset="300" BAnchorOffset="300"/>
                <Control Name="PageB" Visible="0" TAnchorOffset="20" RAnchorOffset="300" BAnchorOffset="300"/>
            </Form></Forms>"#,
        )
        .unwrap();
        let mut tree = WindowTree::default();
        let res = UiResources::empty();
        tree.set_screen_size(800.0, 600.0);
        let root = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        tree.layout(&res);
        let [a, b, page_a, page_b] = ["A", "B", "PageA", "PageB"].map(|n| tree.find_child(root, n).unwrap());
        for (button, page) in [(a, page_a), (b, page_b)] {
            tree.get_mut(button).unwrap().button.as_mut().unwrap().attached = Some(page);
        }
        let checked = |t: &WindowTree| (t.is_checked(a), t.is_checked(b));
        assert_eq!(checked(&tree), (true, false));
        // A script that swaps the pages moves the lit tab, with no event.
        tree.get_mut(page_a).unwrap().shown = false;
        tree.get_mut(page_b).unwrap().shown = true;
        assert_eq!(checked(&tree), (false, true));
        assert!(!names(&mut tree).iter().any(|(e, _)| e.starts_with("ButtonCheck") || e.starts_with("ButtonUncheck")));
        // The lit tab stays; the other one takes over and swaps the pages.
        click(&mut tree, 70.0, 10.0);
        assert_eq!(checked(&tree), (false, true));
        click(&mut tree, 20.0, 10.0);
        assert_eq!(checked(&tree), (true, false));
        assert!(tree.get(page_a).unwrap().shown && !tree.get(page_b).unwrap().shown);
        let checks = names(&mut tree).into_iter().filter(|(e, _)| e == "ButtonCheck").collect::<Vec<_>>();
        assert_eq!(checks, [("ButtonCheck".to_owned(), "A".to_owned())]);
    }

    /// A box as the chat's input is flagged, and one with neither flag.
    const LINES: &str = r#"<Forms>
  <Form Class="Window" Name="Root" LAnchorPoint="0" TAnchorPoint="0" RAnchorPoint="1" BAnchorPoint="1">
    <Control Class="EditBox" Name="Chat" DefaultTarget="1" KeepStringList="1" ClearOnEscape="1" LAnchorOffset="10" TAnchorOffset="10" RAnchorOffset="200" BAnchorOffset="30"/>
    <Control Class="EditBox" Name="Search" ClearOnEscape="0" LAnchorOffset="10" TAnchorOffset="50" RAnchorOffset="200" BAnchorOffset="70"/>
  </Form>
</Forms>"#;

    fn edit_boxes() -> (WindowTree, WindowId, WindowId) {
        let res = UiResources::empty();
        let doc = FormDoc::parse(LINES).unwrap();
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let root = tree.create_form(&doc.form("Root").unwrap(), Parent::Default, Some(1), &res);
        tree.layout(&res);
        let chat = tree.find_child(root, "Chat").unwrap();
        let search = tree.find_child(root, "Search").unwrap();
        (tree, chat, search)
    }

    #[test]
    fn escape_leaves_an_edit_box() {
        let (mut tree, chat, search) = edit_boxes();
        for (edit, left) in [(chat, ""), (search, "abc")] {
            tree.set_focus(Some(edit));
            tree.text_input("abc");
            tree.take_events();
            assert!(tree.key_down(Key::Escape), "the box's press, not the world's");
            assert!(tree.focus().is_none() && !tree.edit_focused());
            assert_eq!(tree.get(edit).unwrap().text, left);
            let ev: Vec<String> = tree.take_events().into_iter().map(|e| e.name).collect();
            let changed: &[&str] = if left.is_empty() { &["EditBoxChanged"] } else { &[] };
            let want = [changed, &["EditBoxEscape", "WindowKeyEscape", "WindowLostFocus"]].concat();
            assert_eq!(ev, want);
            // The keys are the game's again, and Enter goes back to the chat.
            assert!(!tree.key_down(Key::Up) && !tree.text_input("w"));
        }
        assert!(tree.default_target_key(0x1c));
        assert_eq!(tree.focus(), Some(chat));
    }

    #[test]
    fn up_and_down_recall_the_lines_entered() {
        let (mut tree, chat, search) = edit_boxes();
        let text = |tree: &WindowTree, id| tree.get(id).unwrap().text.clone();
        let send = |tree: &mut WindowTree, id, line: &str| {
            tree.set_focus(Some(id));
            tree.text_input(line);
            tree.key_down(Key::Enter);
            // As the chat's handler does.
            tree.get_mut(id).unwrap().text.clear();
            let e = tree.get_mut(id).unwrap().edit.as_mut().unwrap();
            (e.cursor, e.anchor) = (0, 0);
        };
        send(&mut tree, chat, "one");
        send(&mut tree, chat, "");
        send(&mut tree, chat, "two");
        tree.text_input("half");
        tree.take_events();
        for (key, want) in [
            (Key::Up, "two"),
            (Key::Up, "one"),
            (Key::Up, "one"),
            (Key::Down, "two"),
            (Key::Down, "half"),
            (Key::Down, "half"),
        ] {
            assert!(tree.key_down(key));
            assert_eq!(text(&tree, chat), want, "{key:?}");
        }
        let changed: Vec<EventArg> =
            tree.take_events().into_iter().filter(|e| e.name == "EditBoxChanged").flat_map(|e| e.args).collect();
        assert_eq!(changed, ["two", "one", "two", "half"].map(|s| EventArg::Str(s.into())));
        // The caret is at the end of a recalled line; editing it starts over from the newest.
        tree.key_down(Key::Up);
        tree.key_down(Key::Up);
        tree.text_input("!");
        assert_eq!(text(&tree, chat), "one!");
        tree.key_down(Key::Up);
        assert_eq!(text(&tree, chat), "two");
        // Without `KeepStringList` the arrows only move the caret.
        send(&mut tree, search, "find");
        tree.key_down(Key::Up);
        assert_eq!(text(&tree, search), "");
        assert!(tree.get(search).unwrap().edit.as_ref().unwrap().history.is_empty());
    }

    #[test]
    fn edit_box_typing() {
        let (mut tree, root, _) = setup();
        let edit = tree.find_child(root, "Name").unwrap();
        click(&mut tree, 20.0, 90.0);
        assert_eq!(tree.focus(), Some(edit));
        tree.text_input("abcdefg");
        assert_eq!(tree.get(edit).unwrap().text, "abcde", "MaxTextLength");
        tree.key_down(Key::Backspace);
        tree.key_down(Key::Home);
        tree.text_input("x");
        assert_eq!(tree.get(edit).unwrap().text, "xabcd");
        tree.key_down(Key::Enter);
        let ev = tree.take_events();
        let ret = ev.iter().find(|e| e.name == "EditBoxReturn").unwrap();
        assert_eq!(ret.args, [EventArg::Str("xabcd".into())]);
        assert!(ev.iter().any(|e| e.name == "EditBoxChanged"));
        tree.key_down(Key::Tab);
        let tab = tree.take_events().into_iter().find(|e| e.name == "EditBoxTab").unwrap();
        assert_eq!(tab.args, [EventArg::Str("xabcd".into())]);
        // Clicking elsewhere drops focus.
        click(&mut tree, 700.0, 590.0);
        assert_eq!(tree.focus(), None);
        assert!(!tree.text_input("z"));
    }

    #[test]
    fn enter_or_slash_with_no_focus_goes_to_the_default_target() {
        let (mut tree, root, _) = setup();
        let (go, edit) = (tree.find_child(root, "Go").unwrap(), tree.find_child(root, "Name").unwrap());
        // Not a DefaultTarget box: nothing takes it.
        assert!(!tree.default_target_key(0x1c));
        tree.get_mut(edit).unwrap().edit.as_mut().unwrap().default_target = true;
        // Other keys, or a focused window, keep it from the box.
        assert!(!tree.default_target_key(0x21));
        tree.set_focus(Some(go));
        assert!(!tree.default_target_key(0x1c));
        tree.set_focus(None);
        tree.take_events();
        // Enter focuses the box and types nothing.
        assert!(tree.default_target_key(0x1c));
        assert_eq!(tree.focus(), Some(edit));
        assert_eq!(tree.get(edit).unwrap().text, "");
        // `/` focuses it and types the slash.
        tree.set_focus(None);
        assert!(tree.default_target_key(0x35));
        assert_eq!((tree.focus(), tree.get(edit).unwrap().text.as_str()), (Some(edit), "/"));
        // A hidden box takes nothing.
        tree.set_focus(None);
        tree.get_mut(edit).unwrap().shown = false;
        assert!(!tree.default_target_key(0x1c));
    }

    #[test]
    fn buttons_make_the_sounds_of_their_template() {
        let mut res = UiResources::empty();
        res.templates
            .load_xml(
                r#"<T><WindowSoundTemplate Name="Push" ButtonDown="Down" ButtonClick="Click"/>
                <WindowSoundTemplate Name="Toggle" ButtonDown="Down" ButtonCheck="On" ButtonUncheck="Off"/></T>"#,
            )
            .unwrap();
        let mut tree = WindowTree::default();
        let button = |x: i32, sounds: &str, more: &str| {
            format!(
                r#"<Forms><Form Class="Button" Name="B" LAnchorOffset="{x}" RAnchorOffset="{}" BAnchorOffset="20"
                    WindowSoundTemplate="{sounds}" {more}/></Forms>"#,
                x + 20
            )
        };
        for xml in [
            button(0, "Push", r#"ButtonType="PushButton""#),
            button(20, "Toggle", r#"ButtonType="Check""#),
            button(40, "Toggle", r#"ButtonType="Check" RadioGroup="G" RadioDisallowNonSelection="1""#),
        ] {
            let form = FormDoc::parse(&xml).unwrap().form("B").unwrap();
            tree.create_form(&form, Parent::Default, None, &res);
        }
        tree.layout(&res);
        let mut click = |x: f32, up: f32| {
            tree.mouse_move(x, 10.0);
            tree.mouse_button(MouseButton::Left, true);
            tree.mouse_move(up, 10.0);
            tree.mouse_button(MouseButton::Left, false);
            tree.take_sounds()
        };
        assert_eq!(click(10.0, 10.0), ["Down", "Click"]);
        // Let go beside it.
        assert_eq!(click(10.0, 200.0), ["Down"]);
        assert_eq!(click(30.0, 30.0), ["On"]);
        assert_eq!(click(30.0, 30.0), ["Off"]);
        assert_eq!(click(50.0, 50.0), ["On"]);
    }

    #[test]
    fn escape_closes_every_shown_escapable_window() {
        let (mut tree, root, _) = setup();
        let (a, b, deco) = (
            tree.find_child(root, "A").unwrap(),
            tree.find_child(root, "B").unwrap(),
            tree.find_child(root, "Deco").unwrap(),
        );
        tree.get_mut(a).unwrap().escapable = true;
        tree.get_mut(b).unwrap().escapable = true;
        tree.get_mut(b).unwrap().shown = false;
        tree.get_mut(deco).unwrap().escapable = true;
        tree.take_events();
        tree.interrupt(a, true);
        assert!(tree.interrupts());
        assert!(tree.shows_escapable() && tree.close_escapable());
        assert!(!tree.interrupts(), "a closed window wants the mouse no more");
        let closed: Vec<_> = names(&mut tree).into_iter().filter(|(e, _)| e == "WindowClosed").map(|(_, n)| n).collect();
        // The hidden one stays as it was and raises nothing; the root, not escapable, stays shown.
        assert_eq!(closed, ["A", "Deco"]);
        assert!(!tree.get(a).unwrap().shown && tree.get(root).unwrap().shown);
        assert!(!tree.shows_escapable() && !tree.close_escapable());
    }

    #[test]
    fn a_key_goes_to_the_focused_window_as_window_key_down() {
        let (mut tree, root, _) = setup();
        let (go, edit) = (tree.find_child(root, "Go").unwrap(), tree.find_child(root, "Name").unwrap());
        // No focus: nothing.
        assert!(!tree.window_key_down("F", 0x21, 0));
        // A focused button gets it with its scan code and modifiers; nothing binds it, so the key stays the game's.
        tree.set_focus(Some(go));
        tree.take_events();
        assert!(!tree.window_key_down("F", 0x21, 2));
        let ev = tree.take_events();
        assert_eq!(ev.len(), 1);
        assert_eq!((ev[0].name.as_str(), ev[0].target), ("WindowKeyDown", go));
        assert_eq!(ev[0].args, [EventArg::Str("F".into()), EventArg::Int(0x21), EventArg::Int(2)]);
        // A window up the chain binding it makes the key the UI's.
        tree.get_mut(root).unwrap().events.push(("WindowKeyDown".into(), "OnKey".into()));
        assert!(tree.window_key_down("F", 0x21, 0));
        // An edit box takes keys its own way; a hidden focus takes none.
        tree.set_focus(Some(edit));
        tree.take_events();
        assert!(!tree.window_key_down("F", 0x21, 0));
        tree.set_focus(Some(go));
        tree.get_mut(go).unwrap().shown = false;
        tree.take_events();
        assert!(!tree.window_key_down("F", 0x21, 0));
        assert!(tree.take_events().is_empty());
    }

    #[test]
    fn the_wheel_event_carries_the_modifiers() {
        let (mut tree, _root, _) = setup();
        tree.mouse_move(20.0, 20.0);
        tree.take_events();
        assert!(tree.mouse_wheel(-1.0, 4));
        let ev = tree.take_events();
        assert_eq!(ev[0].name, "MouseWheel");
        assert_eq!(ev[0].args[2..], [EventArg::Num(-1.0), EventArg::Int(4)]);
    }
}
