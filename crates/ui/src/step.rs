//! Going from control to control with a controller's D-pad (`docs/CONTROLLER.md`).
//!
//! DELIBERATE DEVIATION: the real client knows no controller. The windows are not told of any of this: a step only says
//! where the cursor is to go, and the mouse's own rules do the rest there, so every form works as it is.

use crate::geom::Rect;
use crate::tree::{Window, WindowId, WindowTree};

/// A direction of the D-pad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    Up,
    Down,
    Left,
    Right,
}

/// The events of a plain window that is there to be clicked.
const CLICKS: [&str; 3] = ["MouseButtonDown", "MouseButtonUp", "MouseButtonDoubleClick"];
/// And of one that something dragged is put down on.
const DROPS: [&str; 2] = ["DragDrop", "QueryDragDrop"];
/// The places in a control tried for the cursor, as shares of its size: others may lie over its middle.
const PLACES: [(f32, f32); 7] = [(0.5, 0.5), (0.25, 0.5), (0.75, 0.5), (0.5, 0.25), (0.5, 0.75), (0.1, 0.5), (0.9, 0.5)];
/// How much of a control must show for it to be gone to.
const SHOWS: f32 = 4.0;
/// How much further aside than on a control may lie: one a little lower at the window's other end is not below.
const MOST_ASIDE: f32 = 2.0;
/// What lies aside of a step across is further than all that is level.
const NOT_LEVEL: f32 = 1e5;
/// How many presses take a slider from one end to the other at most.
const SLIDER_STEPS: f64 = 20.0;

/// The windows that stand for themselves (bags, a dialog, a menu), for a new one to be gone to first.
#[derive(Debug, Default)]
pub(crate) struct Panes {
    shown: Vec<WindowId>,
    fresh: Option<WindowId>,
}

/// Something the cursor can go to: a control, or a part of one.
#[derive(Debug, Clone, Copy)]
struct Stop {
    id: WindowId,
    /// All of it, also what is scrolled out of sight.
    rect: Rect,
    /// What its parents let be seen of it.
    seen: Rect,
    /// A row of a grid, where the cursor keeps its column.
    row: bool,
    pane: Option<WindowId>,
    /// The innermost window it scrolls with.
    scroller: Option<WindowId>,
}

impl Stop {
    fn shows(&self) -> bool {
        let least = |full: f32| full.min(SHOWS);
        self.seen.width() >= least(self.rect.width()) && self.seen.height() >= least(self.rect.height()) && !self.seen.is_empty()
    }
}

/// What a walk down the tree takes along.
#[derive(Clone, Copy)]
struct Within {
    /// A window's whole rect and its client's, as far as they are seen.
    rect: Rect,
    client: Rect,
    enabled: bool,
    pane: Option<WindowId>,
    scroller: Option<WindowId>,
}

fn centre(r: &Rect) -> (f32, f32) {
    ((r.left + r.right) / 2.0, (r.top + r.bottom) / 2.0)
}

/// `r` turned so that `way` is to the right.
fn turned(r: &Rect, way: Way) -> Rect {
    match way {
        Way::Right => *r,
        Way::Left => Rect::new(-r.right, r.top, -r.left, r.bottom),
        Way::Down => Rect::new(r.top, r.left, r.bottom, r.right),
        Way::Up => Rect::new(-r.bottom, r.left, -r.top, r.right),
    }
}

/// How far `to` is from `from` going `way` with the cursor at `at`, and whether it is rather that way than aside; `None`
/// when it is not that way at all.
fn distance(from: &Rect, at: (f32, f32), to: &Rect, way: Way) -> Option<(bool, f32)> {
    let at = turned(&Rect::new(at.0, at.1, at.0, at.1), way);
    let (from, to) = (turned(from, way), turned(to, way));
    // The cursor says where it is: the middle of a button may be a part that is see-through, with another over it.
    let on = centre(&to).0 - at.left;
    let aside = (to.top - from.bottom).max(from.top - to.bottom).max(0.0);
    // One that begins before the cursor lies that way if it is further on as a whole, or well inside what the cursor is on.
    let further = aside == 0.0 && to.left > from.left && to.right > from.right;
    if on <= 1.0 || aside > MOST_ASIDE * on || to.left < at.left && !further && on <= from.width() / 2.0 {
        return None;
    }
    let gap = (to.left - from.right).max(0.0);
    let off = (to.top - at.top).max(at.top - to.bottom).max(0.0);
    // Across, what is level comes first however far it is: the list beside a page, not the tab above it.
    let level = if aside > 0.0 && matches!(way, Way::Left | Way::Right) { NOT_LEVEL } else { 0.0 };
    Some((aside <= on, level + gap + 2.0 * aside + 0.5 * off + 0.1 * on))
}

/// How far `r` is from a point.
fn apart(r: &Rect, (x, y): (f32, f32)) -> f32 {
    let (dx, dy) = ((r.left - x).max(x - r.right).max(0.0), (r.top - y).max(y - r.bottom).max(0.0));
    dx.hypot(dy)
}

impl WindowTree {
    /// Look which windows that stand for themselves are there. One that came up is the next step's, unless the cursor was
    /// `moved` by hand since.
    pub fn follow_panes(&mut self, moved: bool) {
        let shown = self.shown_panes();
        let new = shown.iter().find(|p| !self.panes.shown.contains(p)).copied();
        let fresh = new.or(self.panes.fresh.filter(|p| !moved && shown.contains(p)));
        self.panes = Panes { shown, fresh };
    }

    /// The outermost shown windows that Escape closes or that want the mouse, the topmost first.
    fn shown_panes(&self) -> Vec<WindowId> {
        fn walk(t: &WindowTree, id: WindowId, out: &mut Vec<WindowId>) {
            let Some(w) = t.get(id).filter(|w| w.shown) else { return };
            if t.is_pane(id, w) {
                return out.push(id);
            }
            w.children().iter().rev().for_each(|&c| walk(t, c, out));
        }
        let mut out = Vec::new();
        self.roots_topmost_first().into_iter().for_each(|root| walk(self, root, &mut out));
        out
    }

    fn is_pane(&self, id: WindowId, w: &Window) -> bool {
        w.escapable || self.wants_mouse(id)
    }

    /// Where the cursor goes from `at` for a press of the D-pad; `None` when it stays. On a slider or a spinner left and
    /// right change the value instead. What is scrolled out of sight is scrolled to.
    pub fn step(&mut self, way: Way, at: (f32, f32)) -> Option<(f32, f32)> {
        let stops = self.stops();
        let hit = self.hit_test(at.0, at.1);
        let area = |s: &Stop| s.seen.width() * s.seen.height();
        let on = stops
            .iter()
            .filter(|s| s.seen.contains(at.0, at.1) && hit.is_some_and(|h| self.lies_in(h, s.id)))
            .min_by(|a, b| area(a).total_cmp(&area(b)))
            .copied();

        let fresh = self.panes.fresh.take();
        if let Some(pane) = fresh.filter(|&p| on.is_none_or(|s| s.pane != Some(p))) {
            if let Some(to) = self.nearest(&stops, at, |s| s.pane == Some(pane)) {
                return Some(to);
            }
        }
        if let Some(s) = on.filter(|_| matches!(way, Way::Left | Way::Right)) {
            if self.nudge(s.id, if way == Way::Right { 1.0 } else { -1.0 }) {
                return None;
            }
        }

        // With a window up, what lies around the windows is left to the stick.
        let windows = stops.iter().any(|s| s.pane.is_some() && s.shows());
        let pane = on.map_or_else(|| hit.and_then(|h| self.pane_of(h)), |s| s.pane);
        let from = on.map_or(Rect::new(at.0, at.1, at.0, at.1), |s| s.rect);
        let mut ways: Vec<(u8, f32, &Stop)> = stops
            .iter()
            .filter(|s| !windows || s.pane.is_some())
            .filter_map(|s| {
                let (ahead, far) = distance(&from, at, &s.rect, way)?;
                let along = on.is_some_and(|o| o.scroller == s.scroller) && self.scrolls_to(s);
                let rank = match (ahead, along, s.pane == pane) {
                    (true, true, _) => 0,
                    _ if !s.shows() => return None,
                    (true, _, true) => 1,
                    (true, _, false) => 2,
                    (false, _, true) => 3,
                    (false, _, false) => return None,
                };
                Some((rank, far, s))
            })
            .collect();
        ways.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let to = ways.into_iter().find_map(|(_, _, s)| if s.shows() { Some((*s, Some(self.place_in(s, at)?))) } else { Some((*s, None)) });
        match to {
            Some((s, place)) => Some(self.reveal(&s, place, at)),
            None if on.is_none() => self.nearest(&stops, at, |s| !windows || s.pane.is_some()),
            None => None,
        }
    }

    /// The place in the nearest of the stops that are `meant`.
    fn nearest(&mut self, stops: &[Stop], at: (f32, f32), meant: impl Fn(&Stop) -> bool) -> Option<(f32, f32)> {
        let mut near: Vec<&Stop> = stops.iter().filter(|s| s.shows() && meant(s)).collect();
        near.sort_by(|a, b| apart(&a.seen, at).total_cmp(&apart(&b.seen, at)));
        let (s, place) = near.into_iter().find_map(|s| Some((*s, self.place_in(s, at)?)))?;
        Some(self.reveal(&s, Some(place), at))
    }

    /// Where in a stop the mouse really finds it, with nothing over it.
    fn place_in(&self, s: &Stop, at: (f32, f32)) -> Option<(f32, f32)> {
        let plain = self.get(s.id).is_some_and(|w| !is_control(w));
        // An empty place of a bag does not have the mouse before the drag has begun.
        let lifts = self.bag_pressed.is_some() && self.get(s.id).is_some_and(|w| w.bag.is_some());
        let finds = |&(x, y): &(f32, f32)| {
            self.hit_test(x, y).is_some_and(|h| {
                h == s.id || plain && self.lies_in(h, s.id) || lifts && self.lies_in(s.id, h)
            })
        };
        let r = &s.seen;
        let aimed = self.aim(s, r, at);
        let places = PLACES.iter().map(|p| ((r.left + r.width() * p.0).floor(), (r.top + r.height() * p.1).floor()));
        std::iter::once(aimed).chain(places).find(finds)
    }

    /// Where in a stop the cursor belongs, of which `r` is seen: a slider's thumb, a grid's row below or above the cursor,
    /// the middle of the rest.
    fn aim(&self, s: &Stop, r: &Rect, at: (f32, f32)) -> (f32, f32) {
        let slider = self.get(s.id).and_then(|w| w.slider.as_ref());
        let thumb = slider.and_then(|s| s.thumb_rect(&s.geometry.get()?));
        let (x, y) = centre(&thumb.filter(|t| r.contains(centre(t).0, centre(t).1)).unwrap_or(*r));
        let x = if s.row && r.width() > 2.0 * SHOWS { at.0.clamp(r.left + SHOWS, r.right - SHOWS) } else { x };
        (x.floor(), y.floor())
    }

    /// Scroll until all of a stop shows, and say where the cursor goes: `place`, or what it then is for one out of sight.
    fn reveal(&mut self, s: &Stop, place: Option<(f32, f32)>, at: (f32, f32)) -> (f32, f32) {
        let (mut r, mut next, mut moved) = (s.rect, s.scroller, 0.0);
        let mut seen = None;
        while let Some(id) = next {
            let Some(w) = self.get(id) else { break };
            let (view, pos) = (w.grid.as_ref().map_or(w.client, |g| g.rows_clip(w.client)), w.vscroll);
            next = w.parent().and_then(|p| self.scroller_of(p));
            let by = if r.top < view.top || r.height() > view.height() {
                r.top - view.top
            } else {
                (r.bottom - view.bottom).max(0.0)
            };
            if self.scroll_to(id, true, (pos + by).round() as i32) {
                let by = self.get(id).map_or(0.0, |w| w.vscroll) - pos;
                r = r.translate(0.0, -by);
                moved += by;
            }
            seen.get_or_insert(r.intersect(&view));
        }
        match place {
            Some((x, y)) => (x, y - moved),
            None => self.aim(s, &seen.unwrap_or(r), at),
        }
    }

    /// The innermost window that scrolls up and down, `id` or one it is in.
    fn scroller_of(&self, id: WindowId) -> Option<WindowId> {
        self.up_from(id).find(|&i| self.get(i).is_some_and(scrolls))
    }

    /// Whether `s` scrolls up and down into sight, and is not cut off at the side.
    fn scrolls_to(&self, s: &Stop) -> bool {
        let middle = centre(&s.rect).0;
        s.scroller.and_then(|id| self.get(id)).is_some_and(|w| w.client.left <= middle && middle < w.client.right)
    }

    fn pane_of(&self, id: WindowId) -> Option<WindowId> {
        self.up_from(id).filter(|&i| self.get(i).is_some_and(|w| self.is_pane(i, w))).last()
    }

    fn lies_in(&self, id: WindowId, outer: WindowId) -> bool {
        self.up_from(id).any(|i| i == outer)
    }

    /// `id` and the windows it is in, from the inside out.
    fn up_from(&self, id: WindowId) -> impl Iterator<Item = WindowId> + '_ {
        std::iter::successors(Some(id), |&i| self.get(i).and_then(|w| w.parent()))
    }

    /// Change a slider or a spinner by one press, as the user does; false when the window is neither.
    fn nudge(&mut self, id: WindowId, way: f64) -> bool {
        let slider = self.get(id).and_then(|w| w.slider.as_ref());
        if let Some((value, step)) = slider.map(|s| (s.value, slider_step(s.max - s.min, s.tick))) {
            self.slider_change(id, value + way * step);
            return true;
        }
        self.spinner_step(id, way)
    }

    /// Whether something is dragged, or the button is down on an item, which the cursor's next move then drags off.
    fn carries(&self) -> bool {
        self.drag().is_some() || self.bag_pressed.is_some()
    }

    /// Whether `w` is of no special kind but there to be clicked, or for what is dragged now.
    fn is_plain(&self, w: &Window) -> bool {
        let has = |events: &[&str]| events.iter().any(|e| w.event_function(e).is_some());
        !is_control(w) && w.edit.is_none() && (has(&CLICKS) || self.carries() && has(&DROPS))
    }

    /// Everything on the screen the cursor can go to.
    fn stops(&self) -> Vec<Stop> {
        let screen = self.screen;
        let whole = Within { rect: screen, client: screen, enabled: true, pane: None, scroller: None };
        let mut out = Vec::new();
        self.roots_topmost_first().into_iter().for_each(|root| self.stops_in(root, &whole, &screen, &mut out));
        out
    }

    fn stops_in(&self, id: WindowId, around: &Within, screen: &Rect, out: &mut Vec<Stop>) {
        let Some(w) = self.get(id).filter(|w| w.shown && !w.tooltip_form) else { return };
        let clip = match (w.no_clip, w.relative_to_client) {
            (true, _) => *screen,
            (_, true) => around.client,
            _ => around.rect,
        };
        let rect = w.rect.intersect(&clip);
        let within = Within {
            rect,
            client: w.client.intersect(&rect),
            enabled: around.enabled && w.enabled,
            pane: around.pane.or_else(|| self.is_pane(id, w).then_some(id)),
            scroller: if scrolls(w) { Some(id) } else { around.scroller },
        };
        let before = out.len();
        w.children().iter().for_each(|&c| self.stops_in(c, &within, screen, out));
        if !within.enabled {
            return;
        }
        let has_controls = out.len() > before;
        let (pane, scroll) = (within.pane, (w.hscroll, w.vscroll));
        let stop = |r: Rect, clip: &Rect, scroller| Stop { id, rect: r, seen: r.intersect(clip), row: false, pane, scroller };
        // What a window's own scroll bar moves is within it; the window itself moves with the one around.
        if let Some(g) = &w.grid {
            let clip = within.client.intersect(&g.rows_clip(w.client));
            let rows = (0..g.rows.len()).filter(|&i| g.row_enabled(i)).map(|i| {
                let top = g.row_top(i, w.client, w.vscroll);
                let r = Rect::new(w.client.left, top, w.client.right, top + g.row_h(i));
                Stop { row: true, ..stop(r, &clip, within.scroller) }
            });
            out.extend(rows);
        } else if let Some(b) = &w.bag {
            // Places without an item are for putting one down.
            let wanted = |i: &usize| b.cells[*i].item.is_some() || self.carries();
            let cell = |i| stop(b.cell_rect(i, w.client, scroll), &within.client, within.scroller);
            out.extend((0..b.cells.len()).filter(wanted).map(cell));
        } else if let Some(m) = &w.matrix {
            out.extend(m.node_boxes(w.client).map(|r| stop(r, &within.client, around.scroller)));
        } else if is_control(w) || self.is_plain(w) && !has_controls {
            // One as large as the screen only lies behind the others, to catch the clicks beside them.
            let share = if is_control(w) { 2.0 } else { 3.0 };
            if w.rect.width() < screen.width() / share || w.rect.height() < screen.height() / share {
                out.push(stop(w.rect, &rect, around.scroller));
            }
        }
        if let Some((_, tabs)) = self.tab_rects(id) {
            out.extend(tabs.into_iter().map(|r| stop(r, &rect, around.scroller)));
        }
    }
}

fn scrolls(w: &Window) -> bool {
    w.vscroll_enabled && w.vbar.range > 0
}

fn is_control(w: &Window) -> bool {
    let types = w.edit.as_ref().is_some_and(|e| !e.read_only);
    w.button.is_some() || types || w.slider.is_some() || w.spinner.is_some() || w.item_slot.is_some()
}

/// What a press moves a slider by: whole ticks, and a part of its range that is worth a press.
fn slider_step(range: f64, tick: f64) -> f64 {
    let least = range / SLIDER_STEPS;
    if tick > 0.0 { (least / tick).round().max(1.0) * tick } else { least }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::FormDoc;
    use crate::resources::UiResources;
    use crate::tree::Parent;

    fn control(class: &str, name: &str, r: [i32; 4], more: &str, inside: &str) -> String {
        format!(
            r#"<Control Class="{class}" Name="{name}" LAnchorOffset="{}" TAnchorOffset="{}" RAnchorOffset="{}" BAnchorOffset="{}" {more}>{inside}</Control>"#,
            r[0], r[1], r[2], r[3]
        )
    }

    fn button(name: &str, r: [i32; 4]) -> String {
        control("Button", name, r, r#"ButtonType="PushButton""#, "")
    }

    /// A form of 400 by 400 at `left`.
    fn form(tree: &mut WindowTree, left: i32, more: &str, inside: &str) -> WindowId {
        let text = format!(
            r#"<Forms><Form Class="Window" Name="F" LAnchorOffset="{left}" TAnchorOffset="0" RAnchorOffset="{}" BAnchorOffset="400" {more}>{inside}</Form></Forms>"#,
            left + 400
        );
        let res = UiResources::empty();
        let id = tree.create_form(&FormDoc::parse(&text).unwrap().form("F").unwrap(), Parent::Default, Some(1), &res);
        tree.layout(&res);
        id
    }

    fn tree() -> WindowTree {
        let mut t = WindowTree::default();
        t.set_screen_size(1000.0, 800.0);
        t
    }

    /// The name of what the cursor is on after a step, which it takes along.
    fn go(t: &mut WindowTree, way: Way, at: &mut (f32, f32)) -> String {
        if let Some(to) = t.step(way, *at) {
            *at = to;
        }
        t.layout(&UiResources::empty());
        t.hit_test(at.0, at.1).and_then(|h| t.get(h)).map_or(String::new(), |w| w.name.clone())
    }

    #[test]
    fn a_press_goes_to_the_next_control_that_way() {
        let mut t = tree();
        let off = control("Button", "Off", [120, 10, 210, 40], r#"ButtonType="PushButton" DefaultDisabled="1""#, "");
        let all = [
            button("A", [10, 10, 110, 40]),
            off,
            button("B", [220, 14, 320, 44]),
            button("C", [10, 60, 110, 90]),
            button("D", [230, 200, 330, 230]),
        ];
        let id = form(&mut t, 0, "", &all.concat());
        let off = t.get(id).unwrap().children()[1];
        t.get_mut(off).unwrap().enabled = false;
        let mut at = (60.0, 25.0);
        assert_eq!(go(&mut t, Way::Right, &mut at), "B", "past the disabled one");
        assert_eq!(at, (270.0, 29.0));
        assert_eq!(go(&mut t, Way::Right, &mut at), "B", "the end");
        assert_eq!(go(&mut t, Way::Down, &mut at), "D");
        assert_eq!(go(&mut t, Way::Left, &mut at), "C", "aside, with nothing straight on");
        assert_eq!(go(&mut t, Way::Up, &mut at), "A");
        // From between them, and from where nothing is that way.
        at = (60.0, 52.0);
        assert_eq!(go(&mut t, Way::Down, &mut at), "C");
        at = (60.0, 700.0);
        assert_eq!(go(&mut t, Way::Down, &mut at), "D", "the nearest");
    }

    #[test]
    fn what_another_window_covers_is_passed_over() {
        let mut t = tree();
        let cover = control("Window", "Cover", [0, 50, 200, 100], r#"SwallowMouseClicks="1""#, "");
        let all = [button("A", [10, 10, 110, 40]), button("B", [10, 60, 110, 90]), button("C", [10, 110, 110, 140]), cover];
        form(&mut t, 0, "", &all.concat());
        let mut at = (60.0, 25.0);
        assert_eq!(go(&mut t, Way::Down, &mut at), "C");
        // Only a part is covered.
        let part = control("Window", "Part", [100, 0, 180, 400], r#"SwallowMouseClicks="1""#, "");
        let mut t = tree();
        form(&mut t, 0, "", &[button("A", [10, 10, 90, 40]), button("Wide", [10, 60, 250, 90]), part].concat());
        let mut at = (50.0, 25.0);
        assert_eq!(go(&mut t, Way::Down, &mut at), "Wide");
        assert_eq!(at.0, 70.0);
    }

    #[test]
    fn a_button_that_reaches_under_its_neighbour_does_not_hide_it() {
        // The login screen's corner: the lowest button is as high as two, its upper half see-through.
        let mut t = tree();
        form(&mut t, 0, "", &[button("Low", [0, 200, 150, 320]), button("Mid", [10, 194, 140, 266]), button("Top", [10, 143, 140, 215])].concat());
        let mut at = (75.0, 290.0);
        assert_eq!(go(&mut t, Way::Up, &mut at), "Mid");
        assert_eq!(go(&mut t, Way::Up, &mut at), "Top");
        assert_eq!(go(&mut t, Way::Down, &mut at), "Mid");
        assert_eq!(go(&mut t, Way::Down, &mut at), "Low");
    }

    #[test]
    fn a_list_is_scrolled_to_its_end_before_what_is_below_it() {
        let mut t = tree();
        let rows: String = (0..6).map(|i| button(&format!("R{i}"), [0, i * 40, 100, i * 40 + 40])).collect();
        let list = control("Window", "List", [0, 0, 150, 100], r#"VScroll="1""#, &rows);
        let id = form(&mut t, 0, "", &[list, button("Ok", [0, 110, 100, 140])].concat());
        let list = t.get(id).unwrap().children()[0];
        let mut at = (50.0, 20.0);
        let mut seen = Vec::new();
        for _ in 0..6 {
            seen.push(go(&mut t, Way::Down, &mut at));
            assert!(seen.last().is_some_and(|n| n == "Ok") || at.1 < 100.0);
        }
        assert_eq!(seen, ["R1", "R2", "R3", "R4", "R5", "Ok"]);
        assert_eq!(t.get(list).unwrap().vscroll, 140.0);
        assert_eq!(go(&mut t, Way::Up, &mut at), "R5");
        for _ in 0..5 {
            go(&mut t, Way::Up, &mut at);
        }
        assert_eq!((t.get(list).unwrap().vscroll, at), (0.0, (50.0, 20.0)));
    }

    #[test]
    fn what_a_list_cuts_off_at_the_side_is_passed_over() {
        let mut t = tree();
        let rows: String = (0..6).map(|i| button(&format!("R{i}"), [0, i * 40, 100, i * 40 + 40])).collect();
        let inside = rows + &button("Cut", [200, 0, 300, 40]);
        let list = control("Window", "List", [0, 0, 150, 100], r#"VScroll="1""#, &inside);
        form(&mut t, 0, "", &[list, button("Far", [300, 0, 390, 40])].concat());
        let mut at = (50.0, 20.0);
        assert_eq!(go(&mut t, Way::Right, &mut at), "Far");
    }

    #[test]
    fn across_goes_to_what_is_level() {
        let mut t = tree();
        let all = [button("Tab", [180, 0, 260, 30]), button("Page", [300, 80, 390, 120]), button("List", [0, 90, 60, 110])];
        form(&mut t, 0, "", &all.concat());
        let mut at = (345.0, 100.0);
        assert_eq!(go(&mut t, Way::Left, &mut at), "List");
    }

    #[test]
    fn a_new_window_is_gone_to_and_the_hud_is_not() {
        let mut t = tree();
        form(&mut t, 600, "", &button("Hud", [0, 0, 100, 40]));
        let mut at = (100.0, 300.0);
        t.follow_panes(false);
        assert_eq!(go(&mut t, Way::Right, &mut at), "Hud", "no window is up");
        form(&mut t, 0, r#"Escapable="1""#, &[button("A", [10, 10, 110, 40]), button("B", [200, 300, 300, 340])].concat());
        t.follow_panes(false);
        assert_eq!(go(&mut t, Way::Right, &mut at), "B", "the nearest of the new window, whichever way");
        assert_eq!(go(&mut t, Way::Right, &mut at), "B", "not out to the HUD");
        // A second one beside it, but the stick was used since.
        form(&mut t, 400, r#"Escapable="1""#, &button("Other", [10, 10, 110, 40]));
        t.follow_panes(false);
        t.follow_panes(true);
        assert_eq!(go(&mut t, Way::Up, &mut at), "A");
        assert_eq!(go(&mut t, Way::Right, &mut at), "Other", "over to the next window");
    }

    #[test]
    fn a_slider_takes_left_and_right() {
        let mut t = tree();
        let slider = control("SliderBar", "S", [0, 60, 200, 80], r#"Min="0" Max="100" TickAmount="1""#, "");
        let id = form(&mut t, 0, "", &[button("A", [0, 10, 100, 40]), slider, button("B", [0, 100, 100, 130])].concat());
        let slider = t.get(id).unwrap().children()[1];
        t.get_mut(slider).unwrap().slider.as_mut().unwrap().value = 50.0;
        let mut at = (50.0, 25.0);
        assert_eq!(go(&mut t, Way::Down, &mut at), "S");
        t.take_events();
        assert_eq!(t.step(Way::Right, at), None);
        let told = t.take_events();
        assert_eq!(told.len(), 1);
        assert_eq!(told[0].name, "SliderBarChanging");
        assert_eq!(format!("{:?}", told[0].args), "[Num(55.0), Num(50.0)]");
        assert_eq!(go(&mut t, Way::Down, &mut at), "B");
        assert_eq!((slider_step(1.0, 0.1), slider_step(4.0, 1.0)), (0.1, 1.0));
    }
}
