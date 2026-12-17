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
//! | `MouseWheel` | `nX, nY, fDelta` |
//! | `EditBoxChanged`, `EditBoxReturn` | `strText` |
//! | `EditBoxTab`, `EditBoxEscape`, `WindowKeyEscape`, `WindowKeyReturn` | none |
//!
//! Coordinates are relative to the target window. **PROVISIONAL**: mouse
//! button numbers (left 0, right 1, middle 2), the double-click time, and
//! which window radio groups are scoped to (the form's top-level window).

use crate::tree::{EventArg, UiEvent, WindowId, WindowTree};

/// Seconds between two clicks on one window that count as a double click.
const DOUBLE_CLICK: f64 = 0.4;
/// Pixels scrolled per wheel notch.
const WHEEL_STEP: f32 = 30.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left = 0,
    Right = 1,
    Middle = 2,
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

impl WindowTree {
    /// The topmost window under (x, y) that takes the mouse.
    pub fn hit_test(&self, x: f32, y: f32) -> Option<WindowId> {
        for id in self.roots_topmost_first() {
            if let Some(hit) = self.hit_window(id, x, y) {
                return Some(hit);
            }
        }
        None
    }

    /// Roots ordered for hit testing: topmost stratum first, last-drawn first.
    fn roots_topmost_first(&self) -> Vec<WindowId> {
        let mut out = Vec::new();
        for s in self.strata_roots() {
            out.extend(s.iter().rev().copied());
        }
        out
    }

    fn hit_window(&self, id: WindowId, x: f32, y: f32) -> Option<WindowId> {
        let w = self.get(id)?;
        if !w.shown {
            return None;
        }
        let inside = w.rect.contains(x, y);
        if !inside && !w.no_clip {
            return None;
        }
        for &c in w.children().iter().rev() {
            if let Some(hit) = self.hit_window(c, x, y) {
                return Some(hit);
            }
        }
        (inside && !w.ignore_mouse).then_some(id)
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

    pub fn mouse_move(&mut self, x: f32, y: f32) {
        self.mouse = (x, y);
        let hit = self.hit_test(x, y);
        if hit != self.hover {
            if let Some(old) = self.hover.filter(|o| self.contains(*o)) {
                let args = self.xy_args(old);
                self.push_event("MouseExit", old, args);
            }
            self.hover = hit;
            if let Some(new) = hit {
                let args = self.xy_args(new);
                self.push_event("MouseEnter", new, args);
            }
        }
        if let Some(h) = hit.filter(|h| self.handles(*h, "MouseMove")) {
            let args = self.xy_args(h);
            self.push_event("MouseMove", h, args);
        }
        self.query_begin_drag();
    }

    /// A mouse button went down or up at the current position. Returns true if
    /// a window took it (so the caller should not pass it to the 3D scene).
    pub fn mouse_button(&mut self, button: MouseButton, down: bool) -> bool {
        if let Some(consumed) = self.drag_mouse_button(button, down) {
            return consumed;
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
            self.pressed = Some((target, button as u8));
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
            if enabled && self.get(target).is_some_and(|w| w.button.is_some()) {
                self.push_event("ButtonDown", target, vec![EventArg::Int(b)]);
            }
            true
        } else {
            let Some((target, pb)) = self.pressed.take() else {
                return false;
            };
            if pb != button as u8 || !self.contains(target) {
                return false;
            }
            let (x, y) = self.local(target);
            self.push_event(
                "MouseButtonUp",
                target,
                vec![EventArg::Int(b), EventArg::Int(x as i64), EventArg::Int(y as i64)],
            );
            let over = self
                .hover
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

    /// Click a button: push buttons signal, check buttons toggle, radio
    /// buttons select within their group.
    fn activate_button(&mut self, id: WindowId, b: i64) {
        let Some(bd) = self.get(id).and_then(|w| w.button.clone()) else {
            return;
        };
        if !bd.check {
            self.push_event("ButtonSignal", id, vec![EventArg::Int(b)]);
            return;
        }
        let radio = !bd.radio_group.is_empty() || !bd.global_radio_group.is_empty();
        let now = if radio && bd.checked && bd.radio_disallow_none {
            true
        } else {
            !bd.checked
        };
        if now == bd.checked {
            return;
        }
        if now && radio {
            self.uncheck_radio_group(id);
        }
        if let Some(btn) = self.get_mut(id).and_then(|w| w.button.as_mut()) {
            btn.checked = now;
        }
        let name = if now { "ButtonCheck" } else { "ButtonUncheck" };
        self.push_event(name, id, vec![EventArg::Int(b)]);
    }

    /// Uncheck the other members of `id`'s radio group. Plain groups are
    /// scoped to the form's top-level window, global groups to the tree.
    pub fn uncheck_radio_group(&mut self, id: WindowId) {
        let Some(bd) = self.get(id).and_then(|w| w.button.clone()) else {
            return;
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
        for m in members.into_iter().filter(|m| *m != id) {
            if let Some(btn) = self.get_mut(m).and_then(|w| w.button.as_mut()) {
                btn.checked = false;
            }
        }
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

    /// Mouse wheel: scroll the nearest scrollable window under the mouse.
    pub fn mouse_wheel(&mut self, notches: f32) -> bool {
        let Some(h) = self.hover else { return false };
        let mut args = self.xy_args(h);
        args.push(EventArg::Num(notches as f64));
        self.push_event("MouseWheel", h, args);
        let mut cur = Some(h);
        while let Some(c) = cur {
            let Some(w) = self.get(c) else { break };
            if w.vscroll_enabled {
                let max = (w.content.1 - w.client.height()).max(0.0);
                let v = (w.vscroll - notches * WHEEL_STEP).clamp(0.0, max);
                self.get_mut(c).unwrap().vscroll = v;
                break;
            }
            cur = w.parent();
        }
        true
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
        let mut chars: Vec<char> = w.text.chars().collect();
        let (lo, hi) = (e.cursor.min(e.anchor), e.cursor.max(e.anchor));
        let (lo, hi) = (lo.min(chars.len()), hi.min(chars.len()));
        chars.drain(lo..hi);
        let mut at = lo;
        for c in s.chars().filter(|c| !c.is_control() || (*c == '\n' && e.multi_line)) {
            if e.max_len.is_some_and(|m| chars.len() >= m) {
                break;
            }
            chars.insert(at, c);
            at += 1;
        }
        e.cursor = at;
        e.anchor = at;
        let text: String = chars.into_iter().collect();
        if text != w.text {
            w.text = text.clone();
            self.push_event("EditBoxChanged", id, vec![EventArg::Str(text)]);
        }
        true
    }

    /// A key press. Returns true if the UI used it.
    pub fn key_down(&mut self, key: Key) -> bool {
        let focus = self.focus.filter(|f| self.contains(*f));
        let Some(id) = focus.filter(|f| self.get(*f).is_some_and(|w| w.edit.is_some())) else {
            if key == Key::Escape {
                return self.escape_topmost();
            }
            return false;
        };
        let w = self.get_mut(id).unwrap();
        let text = w.text.clone();
        let e = w.edit.as_mut().unwrap();
        let n = text.chars().count();
        let mut changed: Option<String> = None;
        let mut event: Option<(&str, Vec<EventArg>)> = None;
        match key {
            Key::Left => {
                e.cursor = e.cursor.saturating_sub(1);
                e.anchor = e.cursor;
            }
            Key::Right => {
                e.cursor = (e.cursor + 1).min(n);
                e.anchor = e.cursor;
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
                let (lo, hi) = (e.cursor.min(e.anchor).min(n), e.cursor.max(e.anchor).min(n));
                if lo != hi {
                    chars.drain(lo..hi);
                    e.cursor = lo;
                } else if key == Key::Backspace && lo > 0 {
                    chars.remove(lo - 1);
                    e.cursor = lo - 1;
                } else if key == Key::Delete && lo < n {
                    chars.remove(lo);
                }
                e.anchor = e.cursor;
                let t: String = chars.into_iter().collect();
                if t != text {
                    changed = Some(t);
                }
            }
            Key::Enter if e.multi_line && !e.read_only => {
                drop(text);
                return self.text_input("\n");
            }
            Key::Enter => event = Some(("EditBoxReturn", vec![EventArg::Str(text.clone())])),
            Key::Tab => event = Some(("EditBoxTab", vec![])),
            Key::Escape => event = Some(("EditBoxEscape", vec![])),
            _ => {}
        }
        if let Some(t) = changed {
            w.text = t.clone();
            self.push_event("EditBoxChanged", id, vec![EventArg::Str(t)]);
        }
        if let Some((name, args)) = event {
            self.push_event(name, id, args);
            match key {
                Key::Escape => self.push_event("WindowKeyEscape", id, vec![]),
                Key::Enter => self.push_event("WindowKeyReturn", id, vec![]),
                _ => {}
            }
        }
        true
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
        // Clicking elsewhere drops focus.
        click(&mut tree, 700.0, 590.0);
        assert_eq!(tree.focus(), None);
        assert!(!tree.text_input("z"));
    }
}
