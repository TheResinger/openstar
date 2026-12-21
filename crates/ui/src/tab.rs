//! `TabWindow`: windows grouped as the tabs of one frame (the chat log's Chat and Combat).
//!
//! Each tab window keeps the whole group in tab order (`+0x4b8`), itself included; a new one is a group of one
//! (`FUN_140178b10`). Only the selected tab's window is shown; the others are hidden at the same place, and the
//! shown one draws a tab per member across the top of its frame.
//!
//! - `A:AttachTab(B, bSelect)` (`0x14017ad90` -> `FUN_14017a290`): only when B is in a group of one, B takes A's
//!   group, each member adds B at the end, B moves onto A's position (`FUN_1400cc680` with A's anchors) and then A
//!   is hidden when `bSelect` is true, B otherwise. A missing `bSelect` is false.
//! - `Detach()` (`FUN_14017a3d0`): out of a group of more than one, every other member drops the window, the first
//!   of them is shown, and the window is a group of one again.
//! - `IsAttached()` (`0x14017abb0`): whether the group is not empty, which it never is.
//! - `IsAttachedToTab(wnd)` (`0x14017ac60`): whether both have the same group, in the same order.
//! - The tabs (`FUN_1401795d0`): a strip from the frame's left border to its right border, as tall as its top
//!   border: the template's border thicknesses (`FUN_14010cf80`, `FUN_14010d0a0`, `FUN_14010d1c0`) when the window
//!   has `Border`, none otherwise ([`tab_frame`]). Each tab wants 100 px (`+0x468`, never changed);
//!   when they do not all fit they share the width, the selected one keeping what it can.
//! - Drawing (`FUN_140178e80`): `CRB_ChatLogSprites:sprChatTabSelected` under the selected tab,
//!   `sprChatTabUnselected` under the others (the sprites `FUN_140178b10` sets), then each member's text inset by
//!   the `TabTextMargin*` attributes, in the window's font and text flags: in its text colour on the selected tab,
//!   `#397FA7` (`0x140b7b650`) on the others.
//! - A left press on another tab (`FUN_140179b80`, the hit test `FUN_140179450`) hides the window, shows that tab's
//!   window and moves it onto the window's position. Then, unless the pressed tab's window is locked (`+0x464`,
//!   `Lock`), the tab is held (`+0x47c`) until the button goes up (`0x140179cc3`); a locked one gets the window's
//!   ordinary press (`FUN_1400d2120`).
//! - Moving the mouse with a tab held (`FUN_140179ce0`): over another tab of the strip whose window is not locked,
//!   the two swap places in the group, and every member takes the new order (`FUN_14017b020`).
//!
//! - Out of the strip, or in a group of one, the held tab is let go: its window detaches from the group
//!   (`FUN_14017a3d0`, a no-op for a group of one) and the mouse starts moving it (`FUN_1400ca2d0` with all four
//!   edges, the window kept in `0x140c63690`). Each mouse move shifts its edges by how far the mouse went since the
//!   last one (`FUN_1400d23b0` -> `FUN_1400cbe10`), and sends message 0x402 to the windows (`0x140179eb8`).
//! - A shown tab window takes that message (`FUN_140179f00`) when the mouse is on its strip: the moving window
//!   attaches to its group, selected (`FUN_14017a290` with `bSelect`), stops moving (`FUN_1400ca410`), and its tab
//!   is held again, so the same drag goes on along the new strip. The two must share a tab type (`+0x460`, which
//!   nothing in the client sets but the constructor's 0).
//! - The button going up ends the move.
//!
//! The windows get message 0x402 topmost first, the first to take it winning, and a moved window can go anywhere,
//! off the screen too (both checked against the real client, 2026-12-20).
//!
//! **PROVISIONAL**: the client's other tests of `FUN_140179f00` (the windows' opacity at `+0x288` above 0, the
//! parent's `FUN_1400d1a60`) are taken to be "shown".

use crate::color::Color;
use crate::geom::Rect;
use crate::tree::{WindowId, WindowTree};

/// The selected tab's sprite (`FUN_140178b10`).
pub const SELECTED_SPRITE: &str = "CRB_ChatLogSprites:sprChatTabSelected";
/// The other tabs' sprite.
pub const UNSELECTED_SPRITE: &str = "CRB_ChatLogSprites:sprChatTabUnselected";
/// The text colour of the tabs not selected (`0x140b7b650`, `ff397fa7`).
pub const UNSELECTED_TEXT: Color = Color::rgba(0x39 as f32 / 255.0, 0x7f as f32 / 255.0, 0xa7 as f32 / 255.0, 1.0);
/// The width each tab wants (`+0x468`).
const TAB_WIDTH: f32 = 100.0;

#[derive(Debug, Clone, Default)]
pub struct TabData {
    /// The group in tab order; empty means the window alone.
    pub(crate) group: Vec<WindowId>,
    /// `TabTextMarginLeft`, `Top`, `Right`, `Bottom` (`+0x480`, read by `FUN_14017a650`).
    pub text_margins: [f32; 4],
    pub locked: bool,
    /// The frame the strip sits in ([`tab_frame`]), kept by the layout.
    pub(crate) frame: [f32; 4],
}

impl TabData {
    pub fn from_attrs<'a>(a: impl Fn(&str) -> Option<&'a str>) -> Self {
        let m = |k: &str| a(k).and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(0.0);
        Self {
            group: Vec::new(),
            text_margins: [m("TabTextMarginLeft"), m("TabTextMarginTop"), m("TabTextMarginRight"), m("TabTextMarginBottom")],
            locked: false,
            frame: [0.0; 4],
        }
    }
}

/// The border thicknesses the tab strip sits between (left, top, right, bottom).
pub fn tab_frame(w: &crate::tree::Window, res: &crate::resources::UiResources) -> [f32; 4] {
    match res.templates.get(&w.template) {
        Some(t) if w.border => res.border_size(t),
        _ => [0.0; 4],
    }
}

impl WindowTree {
    /// The tab group `id` belongs to, in tab order, or `None` when it is not a `TabWindow`.
    pub fn tab_group(&self, id: WindowId) -> Option<Vec<WindowId>> {
        let t = self.get(id)?.tabs.as_ref()?;
        Some(if t.group.is_empty() { vec![id] } else { t.group.clone() })
    }

    fn set_tab_group(&mut self, id: WindowId, group: Vec<WindowId>) {
        if let Some(t) = self.get_mut(id).and_then(|w| w.tabs.as_mut()) {
            t.group = group;
        }
    }

    /// `host:AttachTab(new, select)`.
    pub fn attach_tab(&mut self, host: WindowId, new: WindowId, select: bool) {
        let (Some(group), Some(own)) = (self.tab_group(host), self.tab_group(new)) else { return };
        if own.len() >= 2 {
            return;
        }
        for &m in &group {
            let mut g = self.tab_group(m).unwrap_or_default();
            g.push(new);
            self.set_tab_group(m, g);
        }
        let mut g = group;
        g.push(new);
        self.set_tab_group(new, g);
        self.take_place(new, host);
        let hide = if select { host } else { new };
        if let Some(w) = self.get_mut(hide) {
            w.shown = false;
        }
        if select {
            if let Some(w) = self.get_mut(new) {
                w.shown = true;
            }
        }
    }

    /// `Window:Detach()` on a tab window.
    pub fn detach_tab(&mut self, id: WindowId) {
        let Some(group) = self.tab_group(id) else { return };
        if group.len() == 1 {
            return;
        }
        let mut shown_other = false;
        for &m in group.iter().filter(|&&m| m != id) {
            if !shown_other {
                if let Some(w) = self.get_mut(m) {
                    w.shown = true;
                }
                shown_other = true;
            }
            let mut g = self.tab_group(m).unwrap_or_default();
            g.retain(|&x| x != id);
            self.set_tab_group(m, g);
        }
        self.set_tab_group(id, vec![id]);
    }

    /// `a:IsAttachedToTab(b)`: `None` unless both are tab windows.
    pub fn is_attached_to_tab(&self, a: WindowId, b: WindowId) -> Option<bool> {
        Some(self.tab_group(a)? == self.tab_group(b)?)
    }

    /// `to` takes `from`'s position (`FUN_1400cc680`): its anchors.
    fn take_place(&mut self, to: WindowId, from: WindowId) {
        let Some(f) = self.get(from) else { return };
        let (points, offsets) = (f.anchor_points, f.anchor_offsets);
        if let Some(w) = self.get_mut(to) {
            w.anchor_points = points;
            w.anchor_offsets = offsets;
        }
    }

    /// The tab rects of a tab window, one per group member, in screen space (`FUN_1401795d0`), and the strip they
    /// are in.
    pub fn tab_rects(&self, id: WindowId) -> Option<(Rect, Vec<Rect>)> {
        let w = self.get(id)?;
        let group = self.tab_group(id)?;
        let [ml, mt, mr, _] = w.tabs.as_ref()?.frame;
        let r = w.rect;
        let strip = Rect::new(r.left + ml, r.top, r.right - mr, r.top + mt);
        let avail = strip.width().floor();
        let n = group.len();
        // The selected tab is the shown one, the window drawing them.
        let sel = group.iter().position(|&m| m == id).unwrap_or(0);
        let mut widths = vec![TAB_WIDTH; n];
        if avail < TAB_WIDTH * n as f32 {
            if n < 2 {
                widths[0] = avail;
            } else {
                let min = (w.tabs.as_ref()?.text_margins[0] + w.tabs.as_ref()?.text_margins[2]).max(0.0);
                let nf = n as f32;
                if avail < min * nf {
                    widths.fill((avail / nf).floor());
                    widths[sel] += avail - (avail / nf).floor() * nf;
                } else if avail < (nf - 1.0) * min + TAB_WIDTH {
                    widths.fill(min);
                    widths[sel] += avail - min * nf;
                } else {
                    widths.fill(((avail - TAB_WIDTH) / (nf - 1.0)).floor());
                    widths[sel] = TAB_WIDTH;
                }
            }
        }
        let mut x = strip.left;
        let rects = widths
            .iter()
            .map(|&tw| {
                let right = (x + tw).min(strip.right);
                let rect = Rect::new(x, strip.top, right, strip.bottom);
                x = right;
                rect
            })
            .collect();
        Some((strip, rects))
    }

    /// A left press at (x, y) on a tab window's strip (`FUN_140179b80`): another tab's window takes this one's
    /// place and is shown. Returns whether the press was on a tab.
    ///
    /// The pressed tab is then held, unless its window is locked: then the press is the window's own, and this
    /// returns false so that the caller goes on with it.
    pub fn press_tab(&mut self, id: WindowId, x: f32, y: f32) -> bool {
        let Some((_, rects)) = self.tab_rects(id) else { return false };
        let Some(i) = rects.iter().position(|r| r.contains(x, y)) else { return false };
        let target = self.tab_group(id).unwrap_or_default()[i];
        if target != id {
            if let Some(w) = self.get_mut(id) {
                w.shown = false;
            }
            if let Some(w) = self.get_mut(target) {
                w.shown = true;
            }
            self.take_place(target, id);
        }
        if self.tab_locked(target) {
            return false;
        }
        self.tab_held = Some(target);
        true
    }

    /// A torn-out tab's window moving at (x, y): the first shown tab window whose strip is under the mouse takes it
    /// into its group (message 0x402, `FUN_140179f00`), and its tab is held again. Returns whether one did; the held
    /// tab waits for the next move.
    pub(crate) fn take_torn_tab(&mut self, id: WindowId, x: f32, y: f32) -> bool {
        let Some(host) = self.tab_drop_target(id, x, y) else { return false };
        self.attach_tab(host, id, true);
        self.moving = None;
        self.tab_held = Some(id);
        true
    }

    /// The tab window under (x, y) whose strip would take `moving` (`FUN_140179f00`'s tests).
    fn tab_drop_target(&self, moving: WindowId, x: f32, y: f32) -> Option<WindowId> {
        let mut stack: Vec<WindowId> = self.roots_topmost_first();
        stack.reverse();
        // Depth first, topmost first: children after their parent, the last child first.
        let mut order = Vec::new();
        while let Some(id) = stack.pop() {
            let Some(w) = self.get(id) else { continue };
            if !w.shown {
                continue;
            }
            order.push(id);
            stack.extend(w.children().iter().copied());
        }
        order.into_iter().find(|&id| {
            id != moving
                && self.is_visible(id)
                && self.get(id).is_some_and(|w| w.tabs.is_some())
                && self.tab_rects(id).is_some_and(|(strip, _)| strip.contains(x, y))
        })
    }

    fn tab_locked(&self, id: WindowId) -> bool {
        self.get(id).and_then(|w| w.tabs.as_ref()).is_some_and(|t| t.locked)
    }

    /// The mouse moved to (x, y) with a tab held (`FUN_140179ce0`): over another tab of the strip whose window is
    /// not locked, the held tab and that one swap places, in every member's group.
    pub(crate) fn drag_tab(&mut self, x: f32, y: f32) {
        let Some(id) = self.tab_held else { return };
        let (Some((strip, rects)), Some(mut group)) = (self.tab_rects(id), self.tab_group(id)) else {
            self.tab_held = None;
            return;
        };
        if !strip.contains(x, y) || group.len() < 2 {
            // Torn out (0x140179da0): the window leaves the group and the mouse moves it.
            self.detach_tab(id);
            self.tab_held = None;
            self.mouse = (x, y);
            self.begin_move(id, [true; 4], true);
            return;
        }
        let (Some(hit), Some(cur)) = (rects.iter().position(|r| r.contains(x, y)), group.iter().position(|&m| m == id))
        else {
            return;
        };
        if hit == cur || self.tab_locked(group[hit]) {
            return;
        }
        group.swap(hit, cur);
        for &m in &group {
            self.set_tab_group(m, group.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::{Parent, Window};

    fn tab_window(tree: &mut WindowTree, name: &str, right: f32) -> WindowId {
        let mut w = Window::new("TabWindow", name);
        w.text = name.into();
        w.anchor_offsets = [10.0, 10.0, right, 200.0];
        w.tabs = Some(TabData { text_margins: [8.0, 0.0, 8.0, 0.0], ..Default::default() });
        tree.insert(w, Parent::Default)
    }

    #[test]
    fn attach_groups_hides_and_detach_splits() {
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let chat = tab_window(&mut tree, "Chat", 300.0);
        let combat = tab_window(&mut tree, "Combat", 500.0);
        assert_eq!(tree.is_attached_to_tab(chat, combat), Some(false));
        // ChatLog's `wndChat:AttachTab(wndCombat, false)`: Combat joins, takes Chat's place and is hidden.
        tree.attach_tab(chat, combat, false);
        assert_eq!(tree.tab_group(chat), Some(vec![chat, combat]));
        assert_eq!(tree.is_attached_to_tab(combat, chat), Some(true));
        assert_eq!(tree.get(combat).unwrap().anchor_offsets[2], 300.0);
        assert!(tree.get(chat).unwrap().shown && !tree.get(combat).unwrap().shown);
        // Attaching a window already grouped does nothing.
        let third = tab_window(&mut tree, "Third", 300.0);
        tree.attach_tab(third, combat, true);
        assert_eq!(tree.tab_group(third), Some(vec![third]));
        // Detaching shows the first other member and leaves the window alone.
        tree.get_mut(chat).unwrap().shown = false;
        tree.detach_tab(combat);
        assert_eq!(tree.tab_group(combat), Some(vec![combat]));
        assert_eq!(tree.tab_group(chat), Some(vec![chat]));
        assert!(tree.get(chat).unwrap().shown);
    }

    #[test]
    fn tabs_share_the_strip_and_a_press_switches() {
        let res = crate::resources::UiResources::empty();
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let chat = tab_window(&mut tree, "Chat", 300.0);
        let combat = tab_window(&mut tree, "Combat", 300.0);
        tree.attach_tab(chat, combat, false);
        // The frame the layout takes from a `Border` window's template.
        let layout = |tree: &mut WindowTree| {
            tree.layout(&res);
            for id in [chat, combat] {
                tree.get_mut(id).unwrap().tabs.as_mut().unwrap().frame = [15.0, 20.0, 5.0, 5.0];
            }
        };
        layout(&mut tree);
        // 290 wide, strip 270: both tabs get their 100.
        let (strip, rects) = tree.tab_rects(chat).unwrap();
        assert_eq!((strip.left, strip.top, strip.bottom), (25.0, 10.0, 30.0));
        assert_eq!(rects.iter().map(|r| (r.left, r.right)).collect::<Vec<_>>(), [(25.0, 125.0), (125.0, 225.0)]);
        // A press on Combat's tab shows Combat in Chat's place.
        assert!(tree.press_tab(chat, 150.0, 15.0));
        assert!(!tree.get(chat).unwrap().shown && tree.get(combat).unwrap().shown);
        // Below the strip is not a tab.
        assert!(!tree.press_tab(combat, 150.0, 40.0));
        // A narrow strip: the selected tab keeps 100, the other gets the rest.
        tree.get_mut(combat).unwrap().anchor_offsets[2] = 170.0;
        layout(&mut tree);
        let (_, rects) = tree.tab_rects(combat).unwrap();
        assert_eq!(rects.iter().map(|r| r.width()).collect::<Vec<_>>(), [40.0, 100.0]);
    }

    #[test]
    fn a_held_tab_swaps_with_the_tabs_it_is_dragged_over() {
        let res = crate::resources::UiResources::empty();
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let [a, b, c] = ["A", "B", "C"].map(|n| tab_window(&mut tree, n, 400.0));
        tree.attach_tab(a, b, false);
        tree.attach_tab(a, c, false);
        tree.layout(&res);
        for id in [a, b, c] {
            tree.get_mut(id).unwrap().tabs.as_mut().unwrap().frame = [0.0, 20.0, 0.0, 0.0];
        }
        // Tabs at 10..110, 110..210, 210..310. Hold A and drag it over B, then C.
        assert!(tree.press_tab(a, 50.0, 15.0));
        assert_eq!(tree.tab_held, Some(a));
        tree.drag_tab(150.0, 15.0);
        assert_eq!(tree.tab_group(a), Some(vec![b, a, c]));
        tree.drag_tab(250.0, 15.0);
        for id in [a, b, c] {
            assert_eq!(tree.tab_group(id), Some(vec![b, c, a]));
        }
        // A locked tab keeps its place.
        tree.get_mut(b).unwrap().tabs.as_mut().unwrap().locked = true;
        tree.drag_tab(50.0, 15.0);
        assert_eq!(tree.tab_group(a), Some(vec![b, c, a]));
        // A locked tab is not held: its press is the window's.
        tree.tab_held = None;
        assert!(!tree.press_tab(a, 50.0, 15.0));
        assert_eq!(tree.tab_held, None);
        assert!(tree.get(b).unwrap().shown);
    }

    #[test]
    fn a_tab_dragged_out_moves_alone_and_joins_the_strip_it_is_dropped_on() {
        let res = crate::resources::UiResources::empty();
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let chat = tab_window(&mut tree, "Chat", 400.0);
        let combat = tab_window(&mut tree, "Combat", 400.0);
        tree.attach_tab(chat, combat, false);
        let layout = |tree: &mut WindowTree| {
            tree.layout(&res);
            for id in [chat, combat] {
                tree.get_mut(id).unwrap().tabs.as_mut().unwrap().frame = [0.0, 20.0, 0.0, 0.0];
            }
        };
        layout(&mut tree);
        // Hold Combat (110..210) and pull it down out of the strip: it leaves the group and moves with the mouse.
        assert!(tree.press_tab(chat, 150.0, 15.0));
        tree.drag_tab(150.0, 60.0);
        assert_eq!(tree.tab_group(chat), Some(vec![chat]));
        assert_eq!(tree.tab_group(combat), Some(vec![combat]));
        assert!(tree.get(chat).unwrap().shown && tree.get(combat).unwrap().shown);
        assert_eq!(tree.tab_held, None);
        assert_eq!(tree.moving_window(), Some(combat));
        assert!(tree.move_window(250.0, 160.0));
        assert_eq!(tree.get(combat).unwrap().anchor_offsets, [110.0, 110.0, 500.0, 300.0]);
        layout(&mut tree);
        // Back over Chat's strip (10..400, 10..30): it joins Chat's group, selected, and its tab is held again.
        assert!(tree.move_window(300.0, 15.0));
        assert_eq!(tree.tab_group(chat), Some(vec![chat, combat]));
        assert_eq!(tree.moving_window(), None);
        assert_eq!(tree.tab_held, Some(combat));
        assert!(!tree.get(chat).unwrap().shown && tree.get(combat).unwrap().shown);
        assert_eq!(tree.get(combat).unwrap().anchor_offsets, [10.0, 10.0, 400.0, 200.0]);
        // Nothing moving: the mouse is the held tab's again.
        assert!(!tree.move_window(310.0, 15.0));
    }
}
