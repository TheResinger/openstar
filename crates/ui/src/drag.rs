//! Drag and drop: the window manager's drag state (`mgr + 0xd28`) and what
//! the mouse does to it.
//!
//! `Apollo.BeginDragDrop` / `BeginClickStick` (`FUN_1400e9500` /
//! `FUN_1400e9780`) start a drag from a source window with a type string, a
//! sprite, an integer and a text; the target starts as the source with the
//! result `Invalid` (3), and a click-stick drag starts stuck (`+8`). The script
//! host asks the hovered windows (`FUN_1400d0f30`, deepest first) for their
//! `QueryDragDrop` result and sets the target with [`WindowTree::set_drag_target`].
//!
//! With a drag active the mouse (`FUN_1400e67a0`) gives [`DragAction`]s:
//! - left down: the drag sticks; with no target it is cancelled
//!   (`ClickedOnWorld`, 3), on an `Ignore` target the click is processed as
//!   usual, otherwise it drops on the target;
//! - left up on a drag not stuck: with no target it is cancelled
//!   (`DroppedOnNothing`, 1), on an `Ignore` target it sticks, otherwise it
//!   drops; on a stuck drag it is processed as usual;
//! - right down on a stuck drag cancels it (`ClickedOnNothing`, 2).
//!
//! An AbilityItemWindow starts its own drag (`FUN_1406da4c0`, `FUN_1406da7b0`, `FUN_1406da570`): a left press held on it
//! and moved [`ABILITY_DRAG_DISTANCE`] away, or held longer than [`ABILITY_DRAG_DELAY`] when it moves, drags its ability;
//! let go before that, one without `ListItem` has it stick to the mouse. It gets no `MouseButtonDown` or `MouseButtonUp`.
//!
//! **PROVISIONAL**:
//! - The client cancels only when the UI's own processing of the click took
//!   it, and otherwise makes the drag stick; here it always cancels.
//! - Where the client queues `QueryBeginDragDrop` is not traced: here it is
//!   queued once per left press, on the pressed window, at the first move.
//! - The Escape key's cancel (`EscapeKey`, 0) is not traced and not built.
//! - The window and manager flags `FUN_1400e9500` checks before starting
//!   (`window + 0x1d & 0x78`, `mgr + 0xb48`) are not modelled.
//! - The dragged sprite is drawn centred on the mouse at the source window's
//!   size; the cursor sprites by result are named but not drawn.

use crate::draw::DrawList;
use crate::font::TextStyle;
use crate::geom::Rect;
use crate::input::MouseButton;
use crate::render::{draw_sprite, draw_text};
use crate::resources::UiResources;
use crate::tree::{EventArg, TextFlags, WindowId, WindowTree};
use crate::Color;

/// `Apollo.DragDropQueryResult`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragResult {
    PassOn = 0,
    Ignore = 1,
    Accept = 2,
    Invalid = 3,
}

impl DragResult {
    /// The result a query handler returned (a number), if it is one of the four.
    pub fn from_i64(n: i64) -> Option<DragResult> {
        Some(match n {
            0 => DragResult::PassOn,
            1 => DragResult::Ignore,
            2 => DragResult::Accept,
            3 => DragResult::Invalid,
            _ => return None,
        })
    }

    /// The cursor sprite `FUN_1400e9500` / `FUN_1400e9780` load for this result (`mgr + 0xd48`; the click-stick
    /// one's `Invalid` is its own copy of the name, `DAT_140a17800`).
    pub fn cursor(self) -> &'static str {
        match self {
            DragResult::PassOn | DragResult::Invalid => "DragDropInvalid",
            DragResult::Ignore => "DragDropIgnore",
            DragResult::Accept => "DragDropValid",
        }
    }
}

/// How far (its square, `FUN_1406da7b0`) or how long the mouse is held on an AbilityItemWindow before its ability is dragged.
const ABILITY_DRAG_DISTANCE: f32 = 49.0;
const ABILITY_DRAG_DELAY: f64 = 0.125;

/// A left press on an AbilityItemWindow (`+0x401`).
#[derive(Debug, Clone, Copy)]
pub(crate) struct AbilityPress {
    window: WindowId,
    at: (f32, f32),
    time: f64,
}

/// What the mouse did to an AbilityItemWindow's ability, for the script host to deliver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbilityAction {
    /// A press on a `ListItem` one: its `AbilitySelected` event.
    Selected(WindowId),
    /// `FUN_1400e9500`.
    Drag(WindowId),
    /// `FUN_1400e9780`.
    Stick(WindowId),
}

/// The drag in progress.
#[derive(Debug, Clone, PartialEq)]
pub struct DragDrop {
    /// `+0x10`.
    pub source: WindowId,
    /// `+0x40`: the type string (`"DDBagItem"`, `"DDNonCombat"`, ...).
    pub kind: String,
    /// `+0x88`: the sprite drawn at the mouse.
    pub sprite: String,
    /// `+0x78`: the integer the handlers get as `iData`.
    pub data: i64,
    /// The optional text (argument 5).
    pub text: String,
    /// Started by `BeginClickStick`.
    pub click_stick: bool,
    /// `+8`: the drag stays after the button is released.
    pub stuck: bool,
    /// `+0x18`: the window the drag is over, `None` for none.
    pub target: Option<WindowId>,
    /// `+0xc`: the target's query result.
    pub result: DragResult,
    /// The mouse position and hovered window the target was last queried for.
    pub queried: Option<((f32, f32), Option<WindowId>)>,
}

/// What the mouse did to the drag, for the script host to deliver.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DragAction {
    /// Drop on `target` (its `DragDrop` event, then the source's `DragDropEnd` when that returns false);
    /// `x, y` relative to the target.
    Drop { target: WindowId, x: f32, y: f32 },
    /// Cancel (the source's `DragDropCancel` with `Apollo.DragDropCancelReason` `reason`).
    Cancel { reason: i64 },
}

impl WindowTree {
    /// Start a drag (the caller ends any current one first). False when the source window does not exist.
    pub fn begin_drag(
        &mut self,
        source: WindowId,
        kind: &str,
        sprite: &str,
        data: i64,
        text: &str,
        click_stick: bool,
    ) -> bool {
        if !self.contains(source) {
            return false;
        }
        self.drag = Some(DragDrop {
            source,
            kind: kind.to_owned(),
            sprite: sprite.to_owned(),
            data,
            text: text.to_owned(),
            click_stick,
            stuck: click_stick,
            target: Some(source),
            result: DragResult::Invalid,
            queried: None,
        });
        // A bag's empty cells take the mouse only during a drag.
        self.update_hover();
        true
    }

    /// Give the drag in progress another integer and text (a split stack's count, `FUN_1406d4370`).
    pub fn set_drag_data(&mut self, data: i64, text: &str) {
        if let Some(d) = self.drag.as_mut() {
            d.data = data;
            d.text = text.to_owned();
        }
    }

    /// The drag in progress.
    pub fn drag(&self) -> Option<&DragDrop> {
        self.drag.as_ref()
    }

    /// Clear the drag state, returning it.
    pub fn end_drag(&mut self) -> Option<DragDrop> {
        self.drag_actions.clear();
        self.drag.take()
    }

    /// `FUN_1400e9b50`: the drag's target and its result.
    pub fn set_drag_target(&mut self, target: Option<WindowId>, result: DragResult) {
        if let Some(d) = self.drag.as_mut() {
            d.target = target;
            d.result = result;
        }
    }

    /// A left press on AbilityItemWindow `id`.
    pub(crate) fn ability_press(&mut self, id: WindowId) {
        let Some(w) = self.get(id) else { return };
        if w.attrs.get("ListItem").is_some_and(|v| v.trim() == "1") && w.ability_id != 0 {
            self.ability_actions.push(AbilityAction::Selected(id));
        }
        self.ability_pressed = Some(AbilityPress { window: id, at: self.mouse, time: self.time });
    }

    /// `FUN_1406da7b0`: the mouse moves with the left button held on an ability.
    pub(crate) fn ability_drag(&mut self) {
        let Some(p) = self.ability_pressed else { return };
        let (dx, dy) = (self.mouse.0 - p.at.0, self.mouse.1 - p.at.1);
        let far = dx * dx + dy * dy >= ABILITY_DRAG_DISTANCE || self.time - p.time > ABILITY_DRAG_DELAY;
        if far && self.drag.is_none() && self.get(p.window).is_some_and(|w| w.ability_id != 0) {
            self.ability_pressed = None;
            self.ability_actions.push(AbilityAction::Drag(p.window));
        }
    }

    /// `FUN_1406da570`: the left button goes up.
    pub(crate) fn ability_release(&mut self) {
        // A drag not begun yet has nothing left to drop.
        self.ability_actions.retain(|a| !matches!(a, AbilityAction::Drag(_)));
        let Some(p) = self.ability_pressed.take().filter(|p| self.mouse_over(p.window)) else { return };
        let sticks = |w: &crate::tree::Window| w.ability_id != 0 && w.attrs.get("ListItem").is_none_or(|v| v.trim() != "1");
        if self.get(p.window).is_some_and(sticks) {
            self.ability_actions.push(AbilityAction::Stick(p.window));
        }
    }

    /// The ability actions queued since the last call.
    pub fn take_ability_actions(&mut self) -> Vec<AbilityAction> {
        std::mem::take(&mut self.ability_actions)
    }

    /// The windows a drag asks: every one under the mouse, topmost first and children before their parent
    /// (`FUN_1400d0f30`), also those that let the mouse through. Empty when the target was already asked at this mouse
    /// position and hover (it is then marked asked).
    pub fn drag_query_chain(&mut self) -> Vec<WindowId> {
        let key = (self.mouse, self.hover);
        let Some(d) = self.drag.as_mut() else { return Vec::new() };
        if d.queried == Some(key) {
            return Vec::new();
        }
        d.queried = Some(key);
        let mut out = self.hovered_windows();
        out.retain(|&id| self.get(id).is_some_and(|w| self.solid_at(id, w, key.0 .0, key.0 .1)));
        if out.is_empty() {
            // Nothing hovered: no target.
            if let Some(d) = self.drag.as_mut() {
                d.target = None;
                d.result = DragResult::Invalid;
            }
        }
        out
    }

    /// The mouse position relative to window `id`.
    pub fn mouse_in(&self, id: WindowId) -> (f32, f32) {
        let r = self.get(id).map(|w| w.rect).unwrap_or_default();
        (self.mouse.0 - r.left, self.mouse.1 - r.top)
    }

    /// Whether the mouse is inside window `id`'s rect.
    pub fn mouse_over(&self, id: WindowId) -> bool {
        self.get(id).is_some_and(|w| w.rect.contains(self.mouse.0, self.mouse.1))
    }

    /// The drag actions queued since the last call.
    pub fn take_drag_actions(&mut self) -> Vec<DragAction> {
        std::mem::take(&mut self.drag_actions)
    }

    /// `FUN_1400e67a0` with a drag active: `Some(consumed)` when the drag took the button, `None` to process it as
    /// usual.
    pub(crate) fn drag_mouse_button(&mut self, button: MouseButton, down: bool) -> Option<bool> {
        let d = self.drag.as_mut()?;
        let action = match (button, down) {
            (MouseButton::Left, true) => {
                d.stuck = true;
                match d.target {
                    None => DragAction::Cancel { reason: 3 },
                    Some(_) if d.result == DragResult::Ignore => return None,
                    Some(t) => self.drop_on(t),
                }
            }
            (MouseButton::Left, false) if !d.stuck => {
                self.pressed = None;
                match d.target {
                    None => DragAction::Cancel { reason: 1 },
                    Some(_) if d.result == DragResult::Ignore => {
                        d.stuck = true;
                        return Some(true);
                    }
                    Some(t) => self.drop_on(t),
                }
            }
            (MouseButton::Right, true) if d.stuck => DragAction::Cancel { reason: 2 },
            _ => return None,
        };
        self.drag_actions.push(action);
        Some(true)
    }

    fn drop_on(&self, target: WindowId) -> DragAction {
        let (x, y) = self.mouse_in(target);
        DragAction::Drop { target, x, y }
    }

    /// Queue `QueryBeginDragDrop(nX, nY)` on the window the left button is held on, once per press, when the mouse
    /// moves with no drag active (**PROVISIONAL**, see the module docs).
    pub(crate) fn query_begin_drag(&mut self) {
        if self.drag.is_some() || self.drag_query_sent {
            return;
        }
        let Some((w, 0)) = self.pressed else { return };
        if !self.contains(w) {
            return;
        }
        self.drag_query_sent = true;
        let (x, y) = self.mouse_in(w);
        self.push_event("QueryBeginDragDrop", w, vec![EventArg::Int(x as i64), EventArg::Int(y as i64)]);
    }

    /// Draw the dragged sprite at the mouse, and its text at its bottom right (`mgr + 0xd90`, flags 10 at `+0xd98`)
    /// in the source's font.
    pub(crate) fn draw_drag(&self, res: &mut UiResources, out: &mut DrawList) {
        let Some(d) = self.drag.as_ref().filter(|d| !d.sprite.is_empty()) else { return };
        let source = self.get(d.source);
        let size = self
            .bag_cell_size(d.source)
            .or(source.map(|w| (w.rect.width(), w.rect.height())))
            .unwrap_or((32.0, 32.0));
        let (x, y) = self.mouse;
        let dst = Rect::new(x - size.0 / 2.0, y - size.1 / 2.0, x + size.0 / 2.0, y + size.1 / 2.0);
        draw_sprite(res, &d.sprite, dst, Color::WHITE, 1.0, self.time as f32, None, &self.screen, out);
        if !d.text.is_empty() {
            let font = res.fonts.table.resolve(source.map_or("Default", |w| &w.font));
            let flags = TextFlags { right: true, bottom: true, ..TextFlags::default() };
            draw_text(res, &[(&d.text, &TextStyle { font, color: Color::WHITE })], dst, flags, 1.0, &self.screen, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::FormDoc;
    use crate::tree::Parent;

    const FORM: &str = r#"<Forms>
  <Form Class="Window" Name="Root" LAnchorPoint="0" TAnchorPoint="0" RAnchorPoint="1" BAnchorPoint="1">
    <Control Class="Window" Name="Src" LAnchorOffset="10" TAnchorOffset="10" RAnchorOffset="50" BAnchorOffset="50">
      <Event Name="QueryBeginDragDrop" Function="OnBegin"/>
    </Control>
    <Control IgnoreMouse="0" Class="Window" Name="Dst" LAnchorOffset="100" TAnchorOffset="10" RAnchorOffset="150" BAnchorOffset="50"/>
  </Form>
</Forms>"#;

    fn setup() -> (WindowTree, WindowId, WindowId) {
        let res = UiResources::empty();
        let doc = FormDoc::parse(FORM).unwrap();
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let root = tree.create_form(&doc.form("Root").unwrap(), Parent::Default, Some(1), &res);
        tree.layout(&res);
        let (src, dst) = (tree.find_child(root, "Src").unwrap(), tree.find_child(root, "Dst").unwrap());
        (tree, src, dst)
    }

    #[test]
    fn query_begin_once_per_press() {
        let (mut tree, src, _) = setup();
        tree.mouse_move(20.0, 20.0);
        tree.mouse_button(MouseButton::Left, true);
        tree.take_events();
        tree.mouse_move(22.0, 20.0);
        tree.mouse_move(24.0, 20.0);
        let ev: Vec<_> = tree.take_events().into_iter().filter(|e| e.name == "QueryBeginDragDrop").collect();
        assert_eq!(ev.len(), 1);
        assert_eq!(ev[0].target, src);
        assert_eq!(ev[0].args, [EventArg::Int(12), EventArg::Int(10)]);
    }

    #[test]
    fn drop_cancel_and_stick() {
        let (mut tree, src, dst) = setup();
        tree.mouse_move(20.0, 20.0);
        tree.mouse_button(MouseButton::Left, true);
        assert!(tree.begin_drag(src, "DDBagItem", "Icon", 7, "", false));
        assert_eq!(tree.drag().unwrap().target, Some(src));
        assert_eq!(tree.drag().unwrap().result, DragResult::Invalid);
        // Over the target, accepted: release drops there.
        tree.mouse_move(110.0, 20.0);
        assert_eq!(tree.drag_query_chain().first(), Some(&dst));
        assert!(tree.drag_query_chain().is_empty(), "asked once per position");
        tree.set_drag_target(Some(dst), DragResult::Accept);
        assert!(tree.mouse_button(MouseButton::Left, false));
        assert_eq!(tree.take_drag_actions(), [DragAction::Drop { target: dst, x: 10.0, y: 10.0 }]);
        // An ignoring target: release sticks; a right click then cancels.
        tree.set_drag_target(Some(dst), DragResult::Ignore);
        let mut d = tree.drag().unwrap().clone();
        d.stuck = false;
        tree.drag = Some(d);
        assert!(tree.mouse_button(MouseButton::Left, false));
        assert!(tree.drag().unwrap().stuck && tree.take_drag_actions().is_empty());
        // A left click on an ignoring target goes to the window as usual.
        assert_eq!(tree.drag_mouse_button(MouseButton::Left, true), None);
        assert!(tree.mouse_button(MouseButton::Right, true));
        assert_eq!(tree.take_drag_actions(), [DragAction::Cancel { reason: 2 }]);
        // No target: a click cancels as clicked on the world.
        tree.set_drag_target(None, DragResult::Invalid);
        assert!(tree.mouse_button(MouseButton::Left, true));
        assert_eq!(tree.take_drag_actions(), [DragAction::Cancel { reason: 3 }]);
        assert!(tree.end_drag().is_some() && tree.drag().is_none());
        // No drag: the mouse is processed as usual.
        assert_eq!(tree.drag_mouse_button(MouseButton::Left, true), None);
    }
}
