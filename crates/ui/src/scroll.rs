//! The scroll bars of windows with `VScroll` or `HScroll` (flag bits 1 and 2): their size, the strip they take off
//! the client rect, how far they scroll, how they draw and what the mouse does to them.
//!
//! - Skins: the window's template's `<VScroll>` and `<HScroll>` blocks (template `+0xa8` and `+0x198`,
//!   `FUN_14010b980`): `DecButton`, `IncButton`, `Thumb` and the `Internal` sprite of the track.
//! - Width of the vertical bar (`FUN_1400c4410`): the wider button's, or with no button the thumb's; the
//!   horizontal bar's height likewise. A part's natural size is its largest cell ([`SpriteLibrary::largest_cell`],
//!   `FUN_1400c3930`).
//! - Layout (`FUN_1400cb960`): the vertical bar takes its width off the client rect's right, or its left with
//!   `VScrollLeftSide`, then the horizontal one its height off the bottom of what is left, which also shortens the
//!   vertical bar. They do so whether or not there is anything to scroll, and with `AutoHideScroll` too, which only
//!   leaves the bar undrawn while there is nothing.
//! - Range (`FUN_1400c7600`): from the shown children's extents in the window's own coordinates, the client rect's
//!   offset included, so what the content needs beyond the client's size. A page is the client's size and a line 30
//!   pixels. A Grid's range is its header and rows, a line one row (`FUN_14015f180`); an MLWindow's its text, a line
//!   16 (`FUN_140116010`); a multi-line EditBox's its text plus a pixel, a line one line of text (`FUN_140110ad0`).
//! - Parts ([`parts`], `FUN_1400c44b0`), drawn by `FUN_1400c4790` ([`WindowTree::draw_scroll_bars`]) with the frame's
//!   opacity (`FUN_1400c9e40`). With nothing to scroll the buttons are in their Disabled state and there is no thumb.
//! - Mouse: the left button (`FUN_1400c4c10`) on an arrow moves a pixel and then goes on at 8 lines a second while the
//!   mouse stays on it (`FUN_1400c5090`), and its release makes up a whole line (`FUN_1400c4df0`); on the track it
//!   moves a page; on the thumb it drags it (`FUN_1400c4ee0`). The bars take the press before the window does, and
//!   also on an `IgnoreMouse` window (`FUN_1400d2120`). The wheel moves the vertical bar by a tenth of a page,
//!   whatever the wheel's own distance (`FUN_1400d2660`).
//!
//! **PROVISIONAL**: the client works the range out on some events (arranging children, `RecalculateContentExtents`,
//! a size change), and we on every layout; it takes a held arrow's sounds from the template's `ButtonSoundTemplate`,
//! which are not played; a Grid's horizontal line is taken as its row height.

use crate::color::Color;
use crate::draw::DrawList;
use crate::geom::Rect;
use crate::input::MouseButton;
use crate::render::{draw_sprite, layout_aml};
use crate::resources::UiResources;
use crate::sprite::ButtonState;
use crate::template::ScrollSkin;
use crate::tree::{Window, WindowId, WindowTree};

/// `+0x51c` of a window scrolling its children (`FUN_1400c7600`), in pixels.
const LINE: i32 = 30;
/// `+0x51c` of an MLWindow (`FUN_140116010`).
const ML_LINE: i32 = 16;
/// A held arrow moves this many lines a second (`FUN_1400cad80`).
const LINES_PER_SECOND: i32 = 8;

/// One of a window's scroll bars (`+0x1d8` vertical, `+0x1d0` horizontal), as last laid out. Its position (`+0x514`)
/// is the window's `vscroll` or `hscroll`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ScrollBar {
    /// `+0x520`: where the bar is on screen.
    pub rect: Rect,
    /// `+0x510`: the furthest position, 0 when everything fits.
    pub range: i32,
    /// `+0x518`: how much is visible at a time.
    pub page: i32,
    /// `+0x51c`: what an arrow moves at least.
    pub line: i32,
    /// The buttons' and thumb's natural lengths along the bar.
    pub dec: i32,
    pub inc: i32,
    pub thumb: i32,
}

/// Where a bar's parts are.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ScrollParts {
    pub dec: Rect,
    pub inc: Rect,
    /// The track between the buttons, and its two pieces around the thumb.
    pub track: Rect,
    pub before: Rect,
    pub after: Rect,
    /// Empty with nothing to scroll, or no room for it.
    pub thumb: Rect,
}

/// Which part of a bar the mouse holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollPart {
    Dec,
    Inc,
    /// The track before or after the thumb.
    Track,
    Thumb,
}

/// The bar the left button holds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ScrollHold {
    pub window: WindowId,
    pub vertical: bool,
    pub part: ScrollPart,
    /// `+0x534`: the position before the press.
    start: i32,
    /// `+0x538`: where along the bar the mouse was when it last moved the thumb.
    last: i32,
    /// The mouse is on the held part.
    inside: bool,
    /// The held button's time since it last moved (`+0x194`).
    waited: f64,
}

impl ScrollBar {
    /// The bar's parts with its position at `pos` (`FUN_1400c44b0`).
    pub fn parts(&self, pos: i32, vertical: bool) -> ScrollParts {
        let r = self.rect;
        let length = if vertical { r.height() } else { r.width() } as i32;
        let (mut dec, mut inc) = (self.dec, self.inc);
        let mut track = length - dec - inc;
        let (mut thumb, mut at) = (0, 0);
        if track < 0 {
            (dec, inc, track) = (0, 0, length);
        } else if self.thumb < track && self.range > 0 {
            thumb = self.thumb.max((self.page as i64 * track as i64 / (self.page + self.range) as i64) as i32);
            at = ((track - thumb) as i64 * pos as i64 / self.range as i64) as i32;
        }
        let span = |from: i32, to: i32| {
            if vertical {
                Rect::new(r.left, r.top + from as f32, r.right, r.top + to as f32)
            } else {
                Rect::new(r.left + from as f32, r.top, r.left + to as f32, r.bottom)
            }
        };
        let (first, end) = (dec, dec + track);
        ScrollParts {
            dec: span(0, first),
            inc: span(end, end + inc),
            track: span(first, end),
            before: span(first, first + at),
            after: span(first + at + thumb, end),
            thumb: span(first + at, first + at + thumb),
        }
    }

    /// The natural lengths of `skin`'s parts along the bar.
    fn set_lengths(&mut self, res: &UiResources, skin: &ScrollSkin, vertical: bool) {
        let length = |s: &Option<String>| {
            let (w, h) = part_size(res, s);
            if vertical { h as i32 } else { w as i32 }
        };
        (self.dec, self.inc, self.thumb) = (length(&skin.dec), length(&skin.inc), length(&skin.thumb));
    }
}

fn part_size(res: &UiResources, sprite: &Option<String>) -> (f32, f32) {
    sprite.as_deref().and_then(|s| res.sprites.largest_cell(s)).unwrap_or((0.0, 0.0))
}

/// How thick a bar with `skin` is (`FUN_1400c4410`).
pub fn thickness(res: &UiResources, skin: &ScrollSkin, vertical: bool) -> f32 {
    let across = |s: &Option<String>| {
        let (w, h) = part_size(res, s);
        if vertical { w } else { h }
    };
    let buttons = across(&skin.dec).max(across(&skin.inc));
    if buttons < 1.0 { across(&skin.thumb) } else { buttons }
}

/// Whether `w` scrolls text of its own rather than its children.
fn scrolls_text(w: &Window) -> bool {
    w.ml.is_some() || w.edit.as_ref().is_some_and(|e| e.multi_line)
}

impl Window {
    fn bar(&self, vertical: bool) -> &ScrollBar {
        if vertical { &self.vbar } else { &self.hbar }
    }

    fn scrolls(&self, vertical: bool) -> bool {
        if vertical { self.vscroll_enabled } else { self.hscroll_enabled }
    }

    fn scroll_pos(&self, vertical: bool) -> i32 {
        if vertical { self.vscroll as i32 } else { self.hscroll as i32 }
    }

    /// How far the window's content is moved: a position counts only with its flag (`FUN_1400cb0e0`).
    pub fn scroll_offset(&self) -> (f32, f32) {
        let on = |flag: bool, pos: f32| if flag { pos } else { 0.0 };
        (on(self.hscroll_enabled, self.hscroll), on(self.vscroll_enabled, self.vscroll))
    }

    /// Take the bars' strips off `client`, the rect inside the window's border (`FUN_1400cb960`), and place them.
    pub(crate) fn reserve_scroll_bars(&mut self, res: &UiResources, client: Rect) -> Rect {
        let mut client = client;
        if !(self.vscroll_enabled || self.hscroll_enabled) {
            return client;
        }
        let Some(template) = res.templates.get(&self.template) else {
            (self.vbar.rect, self.hbar.rect) = Default::default();
            return client;
        };
        if self.vscroll_enabled {
            let size = thickness(res, &template.vscroll, true);
            self.vbar.rect = if self.has_flag("VScrollLeftSide") {
                client.left += size;
                Rect::new(client.left - size, client.top, client.left, client.bottom)
            } else {
                client.right -= size;
                Rect::new(client.right, client.top, client.right + size, client.bottom)
            };
            self.vbar.set_lengths(res, &template.vscroll, true);
        }
        if self.hscroll_enabled {
            let size = thickness(res, &template.hscroll, false);
            client.bottom -= size;
            self.vbar.rect.bottom -= size;
            self.hbar.rect = Rect::new(client.left, client.bottom, client.right, client.bottom + size);
            self.hbar.set_lengths(res, &template.hscroll, false);
        }
        client
    }

    /// Set the bars' ranges from `extent`, the children's union in the window's coordinates, and keep the positions
    /// within them. Returns whether a position moved.
    pub(crate) fn set_scroll_extent(&mut self, extent: Rect) -> bool {
        let (cw, ch) = (self.client.width() as i32, self.client.height() as i32);
        let over = |size: i32, view: i32| if size > view { size - view } else { 0 };
        let (h, v, page, line) = if let Some(g) = &self.grid {
            let (gw, gh) = g.extent(self.client);
            (over(gw as i32, cw), over(gh as i32, ch), (cw, ch), (g.row_height as i32).max(1))
        } else if let Some(b) = &self.bag {
            // A bag's range is its rows' (`FUN_1400cad80`). PROVISIONAL: the line step is the windows' own.
            (over(extent.width() as i32, cw), over(b.content_height(self.client) as i32, ch), (cw, ch), LINE)
        } else if scrolls_text(self) {
            let edit = self.edit.is_some();
            let (tw, th) = self.text_size;
            let v = over(th as i32, ch) + (edit && th as i32 > ch) as i32;
            (over(tw as i32, cw), v, (cw, ch), if edit { self.text_line as i32 } else { ML_LINE })
        } else {
            let (h, v) = (over(extent.width() as i32, cw), over(extent.height() as i32, ch));
            (h, v, (if h > 0 { cw } else { 0 }, if v > 0 { ch } else { 0 }), LINE)
        };
        let mut moved = false;
        if self.hscroll_enabled {
            (self.hbar.range, self.hbar.page, self.hbar.line) = (h, page.0, line);
            moved |= clamp(&mut self.hscroll, h);
        }
        if self.vscroll_enabled {
            (self.vbar.range, self.vbar.page, self.vbar.line) = (v, page.1, line);
            moved |= clamp(&mut self.vscroll, v);
        }
        moved
    }
}

fn clamp(pos: &mut f32, range: i32) -> bool {
    let to = pos.trunc().clamp(0.0, range as f32);
    std::mem::replace(pos, to) != to
}

impl WindowTree {
    /// Scroll `id` to `pos`, kept within its range (`FUN_1400deb70`). Returns whether it moved.
    pub fn scroll_to(&mut self, id: WindowId, vertical: bool, pos: i32) -> bool {
        let Some(w) = self.get(id) else { return false };
        let range = if w.scrolls(vertical) { w.bar(vertical).range } else { 0 };
        let pos = pos.clamp(0, range);
        if w.scroll_pos(vertical) == pos {
            return false;
        }
        let Some(w) = self.get_mut(id) else { return false };
        *(if vertical { &mut w.vscroll } else { &mut w.hscroll }) = pos as f32;
        true
    }

    fn scroll_by(&mut self, id: WindowId, vertical: bool, by: i32) -> bool {
        let pos = self.get(id).map_or(0, |w| w.scroll_pos(vertical));
        self.scroll_to(id, vertical, pos.saturating_add(by))
    }

    /// Measure the text a window with `VScroll` or `HScroll` shows, for its range: an MLWindow's or a multi-line
    /// EditBox's. Text needs the fonts, so the layout does not do it; drawing does, and what reads the range.
    ///
    /// An MLWindow that was at the end stays there (`FUN_140116010`), so one whose text first overflows starts at its
    /// end. An EditBox scrolls to its caret after an edit.
    pub fn measure_scrolled_text(&mut self, id: WindowId, res: &mut UiResources) {
        let Some(w) = self.get(id) else { return };
        if !(w.vscroll_enabled || w.hscroll_enabled) || !scrolls_text(w) {
            return;
        }
        let width = w.client.width();
        let mut caret = None;
        let (size, line) = if let Some(doc) = &w.ml {
            let layouts = layout_aml(res, doc, &w.font, w.text_color, width);
            let wide = layouts.iter().map(|(l, _)| l.width).fold(0.0, f32::max);
            ((wide, layouts.iter().map(|(l, _)| l.height).sum()), 0.0)
        } else {
            let font = res.fonts.table.resolve(&w.font);
            let line = res.fonts.line_metrics(&font).2;
            let style = crate::font::TextStyle { font, color: w.text_color };
            let wrap = (w.flags.wordbreak && !w.flags.singleline).then_some(width.max(1.0));
            let layout = res.fonts.layout_edit(&w.text, &style, wrap);
            if let Some(e) = w.edit.as_ref().filter(|e| e.reveal_caret) {
                let before: String = w.text.chars().take(e.cursor).collect();
                caret = Some(res.fonts.layout_edit(&before, &style, wrap).height.max(line));
            }
            ((layout.width, layout.height), line)
        };
        let Some(w) = self.get_mut_unlaid(id) else { return };
        let at_end = w.ml.is_some() && w.vscroll as i32 >= w.vbar.range;
        (w.text_size, w.text_line) = (size, line);
        w.set_scroll_extent(Rect::default());
        let range = w.vbar.range;
        if at_end && w.vscroll_enabled {
            w.vscroll = range as f32;
        }
        if let Some(bottom) = caret {
            let view = w.client.height();
            w.vscroll = w.vscroll.min(bottom - line).max(bottom - view).trunc().clamp(0.0, range as f32);
        }
        if let Some(e) = w.edit.as_mut() {
            e.reveal_caret = false;
        }
    }

    /// Measure every scrolled text that is showing ([`Self::measure_scrolled_text`]).
    pub(crate) fn measure_shown_text(&mut self, res: &mut UiResources) {
        // Down from the roots, leaving a hidden window's whole subtree: most of a tree of some 15,000 windows is
        // hidden, and asking each window in turn whether its ancestors show cost as much as drawing the frame.
        let mut open = self.roots();
        let mut scrolled = Vec::new();
        while let Some(id) = open.pop() {
            let Some(w) = self.get(id).filter(|w| w.shown) else { continue };
            if (w.vscroll_enabled || w.hscroll_enabled) && scrolls_text(w) {
                scrolled.push(id);
            }
            open.extend_from_slice(w.children());
        }
        for id in scrolled {
            self.measure_scrolled_text(id, res);
        }
    }

    /// The scroll bar that has the mouse at (x, y): the topmost there, where a window with something to scroll has
    /// one, `IgnoreMouse` or not, and no other window that takes the mouse is over it.
    pub(crate) fn scroll_bar_at(&self, x: f32, y: f32) -> Option<(WindowId, bool)> {
        let bar_of = |id: WindowId, w: &Window| {
            let on = |vertical: bool| {
                let bar = w.bar(vertical);
                w.scrolls(vertical) && bar.range > 0 && bar.rect.contains(x, y) && self.enabled_in_tree(id)
            };
            let hit = [true, false].into_iter().find(|&v| on(v)).map(|v| (id, v));
            // `Some(None)` where a window without a bar there takes the mouse.
            hit.map(Some).or((!w.lets_mouse_through()).then_some(None))
        };
        self.roots_topmost_first().into_iter().find_map(|r| self.find_under(r, x, y, true, &bar_of)).flatten()
    }

    /// The left button went down: a bar under the mouse takes it (`FUN_1400c4c10`).
    pub(crate) fn scroll_press(&mut self) -> bool {
        let (mx, my) = self.mouse;
        let Some((id, vertical)) = self.scroll_bar_at(mx, my) else { return false };
        let Some(w) = self.get(id) else { return false };
        // The window's own sizing handles come first (`FUN_1400d2120`).
        if w.sizable && (0..8).any(|i| self.sizing_handle(id, i).is_some_and(|r| r.contains(mx, my))) {
            return false;
        }
        let (start, page) = (w.scroll_pos(vertical), w.bar(vertical).page);
        let parts = w.bar(vertical).parts(start, vertical);
        let (part, by) = if parts.inc.contains(mx, my) {
            (ScrollPart::Inc, 1)
        } else if parts.dec.contains(mx, my) {
            (ScrollPart::Dec, -1)
        } else if parts.thumb.contains(mx, my) {
            (ScrollPart::Thumb, 0)
        } else if parts.before.contains(mx, my) {
            (ScrollPart::Track, -page)
        } else if parts.after.contains(mx, my) {
            (ScrollPart::Track, page)
        } else {
            return false;
        };
        self.scroll_by(id, vertical, by);
        let last = if vertical { my } else { mx } as i32;
        self.scroll_hold = Some(ScrollHold { window: id, vertical, part, start, last, inside: true, waited: 0.0 });
        true
    }

    /// The mouse moved while the left button holds a bar (`FUN_1400c4ee0`): the thumb follows it, and coming back
    /// onto a held arrow moves another pixel. Returns whether a bar is held.
    ///
    /// The client drops what a move is short of a whole pixel of content, and sees one move a frame. We see every
    /// move, so the remainder is kept for the next one.
    pub(crate) fn scroll_drag(&mut self) -> bool {
        let Some(mut hold) = self.scroll_hold else { return false };
        let (mx, my) = self.mouse;
        let (id, vertical) = (hold.window, hold.vertical);
        let Some(w) = self.get(id) else {
            self.scroll_hold = None;
            return false;
        };
        let range = w.bar(vertical).range;
        let parts = w.bar(vertical).parts(w.scroll_pos(vertical), vertical);
        match hold.part {
            ScrollPart::Dec | ScrollPart::Inc => {
                let (rect, by) = if hold.part == ScrollPart::Dec { (parts.dec, -1) } else { (parts.inc, 1) };
                let inside = rect.contains(mx, my);
                if inside && !hold.inside {
                    self.scroll_by(id, vertical, by);
                }
                hold.inside = inside;
            }
            ScrollPart::Thumb => {
                let along = |r: Rect| if vertical { r.height() } else { r.width() } as i32;
                let free = along(parts.track) - along(parts.thumb);
                let at = if vertical { my } else { mx } as i32;
                let by = if free > 0 { (at - hold.last) as i64 * range as i64 / free as i64 } else { 0 };
                if by != 0 {
                    self.scroll_by(id, vertical, by as i32);
                    hold.last = at;
                }
            }
            ScrollPart::Track => {}
        }
        self.scroll_hold = Some(hold);
        true
    }

    /// The left button went up: an arrow has moved at least a line from where it started (`FUN_1400c4df0`). Returns
    /// whether a bar was held.
    pub(crate) fn scroll_release(&mut self) -> bool {
        let Some(hold) = self.scroll_hold.take() else { return false };
        let Some(w) = self.get(hold.window) else { return true };
        let (line, pos) = (w.bar(hold.vertical).line, w.scroll_pos(hold.vertical));
        let to = match hold.part {
            ScrollPart::Inc => pos.max(hold.start + line),
            ScrollPart::Dec => pos.min(hold.start - line),
            _ => return true,
        };
        self.scroll_to(hold.window, hold.vertical, to);
        true
    }

    /// Go on moving while an arrow is held (`FUN_1400c5090`, `FUN_1400c4090`).
    pub(crate) fn scroll_repeat(&mut self, dt: f64) {
        let Some(mut hold) = self.scroll_hold else { return };
        let by = match hold.part {
            ScrollPart::Dec if hold.inside => -1,
            ScrollPart::Inc if hold.inside => 1,
            _ => return,
        };
        let line = self.get(hold.window).map_or(0, |w| w.bar(hold.vertical).line);
        let period = 1.0 / (line * LINES_PER_SECOND).max(1) as f64;
        hold.waited += dt;
        if hold.waited >= period {
            hold.waited = (hold.waited - period).min(period);
            self.scroll_by(hold.window, hold.vertical, by * (dt / period).ceil() as i32);
        }
        self.scroll_hold = Some(hold);
    }

    /// Scroll what is under the mouse one wheel step (`FUN_1400d2660`): the innermost `VScroll` window there, on up
    /// through its ancestors, except one that hides its bar for want of a range. Returns whether one took it.
    ///
    /// **PROVISIONAL**: a window that takes the mouse keeps the wheel from the windows behind it that are not its
    /// ancestors.
    pub(crate) fn scroll_wheel(&mut self, notches: f32) -> bool {
        let (mx, my) = self.mouse;
        // A sideways wheel has no vertical distance.
        if notches == 0.0 {
            return false;
        }
        let found = self.roots_topmost_first().into_iter().find_map(|r| self.wheel_in(r, mx, my, true)).flatten();
        let Some(id) = found else { return false };
        let step = (self.get(id).map_or(0, |w| w.vbar.page) / 10).max(1);
        self.scroll_by(id, true, if notches > 0.0 { -step } else { step });
        true
    }

    fn wheel_in(&self, id: WindowId, x: f32, y: f32, parent_inside: bool) -> Option<Option<WindowId>> {
        let w = self.get(id).filter(|w| w.shown)?;
        let inside = w.rect.contains(x, y) && (parent_inside || w.no_clip);
        let in_client = inside && w.client.contains(x, y);
        let hit = w.children().iter().rev().find_map(|&c| self.wheel_in(c, x, y, in_client));
        if !inside || matches!(hit, Some(Some(_))) {
            return hit;
        }
        let takes = w.vscroll_enabled && (w.vbar.range > 0 || !w.has_flag("AutoHideScroll")) && self.enabled_in_tree(id);
        if takes {
            return Some(Some(id));
        }
        hit.or((!w.lets_mouse_through()).then_some(None))
    }

    /// Draw `id`'s bars (`FUN_1400cf460`, each by `FUN_1400c4790`).
    pub(crate) fn draw_scroll_bars(
        &self,
        id: WindowId,
        w: &Window,
        res: &UiResources,
        opacity: f32,
        clip: &Rect,
        out: &mut DrawList,
    ) {
        if !(w.vscroll_enabled || w.hscroll_enabled) {
            return;
        }
        let Some(template) = res.templates.get(&w.template) else { return };
        let auto_hide = w.has_flag("AutoHideScroll");
        let window_enabled = self.enabled_in_tree(id);
        let (mx, my) = self.mouse;
        for (vertical, skin) in [(true, &template.vscroll), (false, &template.hscroll)] {
            let bar = w.bar(vertical);
            if !w.scrolls(vertical) || (auto_hide && bar.range <= 0) || bar.rect.is_empty() {
                continue;
            }
            let parts = bar.parts(w.scroll_pos(vertical), vertical);
            let held = self.scroll_hold.filter(|h| h.window == id && h.vertical == vertical).map(|h| h.part);
            let has_mouse = held.is_some() || (self.scroll_hold.is_none() && self.scroll_hover == Some((id, vertical)));
            let state = |part: ScrollPart, rect: &Rect| {
                Some(match (held == Some(part), has_mouse && rect.contains(mx, my)) {
                    _ if !window_enabled || bar.range <= 0 => ButtonState::Disabled,
                    (true, true) => ButtonState::PressedFlyby,
                    (true, false) => ButtonState::Pressed,
                    (false, true) => ButtonState::Flyby,
                    (false, false) => ButtonState::Normal,
                })
            };
            let mut draw = |sprite: &Option<String>, rect: Rect, state: Option<ButtonState>, clip: &Rect| {
                if let Some(s) = sprite.as_deref().filter(|_| !rect.is_empty()) {
                    draw_sprite(res, s, rect, Color::WHITE, opacity, self.time() as f32, state, clip, out);
                }
            };
            draw(&skin.dec, parts.dec, state(ScrollPart::Dec, &parts.dec), clip);
            // The track's sprite spans the whole track, and shows on both sides of the thumb only.
            draw(&skin.track, parts.track, None, &parts.before.intersect(clip));
            draw(&skin.track, parts.track, None, &parts.after.intersect(clip));
            draw(&skin.thumb, parts.thumb, state(ScrollPart::Thumb, &parts.thumb), clip);
            draw(&skin.inc, parts.inc, state(ScrollPart::Inc, &parts.inc), clip);
        }
    }

    /// Whether this press or release is a scroll bar's.
    pub(crate) fn scroll_mouse_button(&mut self, button: MouseButton, down: bool) -> bool {
        button == MouseButton::Left && if down { self.scroll_press() } else { self.scroll_release() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::TexRef;
    use crate::form::FormDoc;
    use crate::tree::Parent;

    /// A vertical bar 12 wide with 10 pixel arrows and a 20 pixel thumb, and a horizontal one 8 high with no buttons.
    fn resources() -> UiResources {
        let mut res = UiResources::empty();
        let cell = |tag: &str, name: &str, w: i32, h: i32| {
            format!(
                r#"<{tag} Name="{name}" Texture="{name}.tga" StateBits="31" Direction="Across" x0="0" x1="0" x2="{w}" x3="{w}" x4="{w}" x5="{w}" y0="0" y1="0" y2="{h}" y3="{h}" y4="{h}" y5="{h}"/>"#
            )
        };
        let sheet = format!(
            r#"<Sprites>{}{}{}{}<Sprite Name="Track"><Frame Texture="Track.tga" x0="0" x1="0" x2="4" x3="4" x4="4" x5="4" y0="0" y1="0" y2="4" y3="4" y4="4" y5="4"/></Sprite></Sprites>"#,
            cell("AutoButton", "Up", 12, 10),
            cell("AutoButton", "Down", 11, 10),
            cell("AutoButton", "Bar", 14, 20),
            cell("AutoButton", "HBar", 16, 8),
        );
        res.sprites.load_sheet("S", &sheet, &res.colors.clone()).unwrap();
        res.templates
            .load_xml(
                r#"<WindowTemplates><WindowTemplate Name="T" UseMargins="1" LeftMargin="5" TopMargin="5" RightMargin="5" BottomMargin="5">
                    <VScroll Internal="S:Track"><DecButton Auto="S:Up"/><IncButton Auto="S:Down"/><Thumb Auto="S:Bar"/></VScroll>
                    <HScroll Internal="S:Track"><DecButton Auto=""/><IncButton Auto=""/><Thumb Auto="S:HBar"/></HScroll>
                </WindowTemplate></WindowTemplates>"#,
            )
            .unwrap();
        res
    }

    /// A 100 x 120 list with `attrs` over a window that takes the mouse, holding `items` 40 pixel rows.
    fn list(attrs: &str, items: usize) -> (WindowTree, WindowId, UiResources) {
        let res = resources();
        let rows: String = (0..items)
            .map(|i| {
                let (top, bottom) = (i * 40, i * 40 + 40);
                format!(
                    r#"<Control Name="Row" RelativeToClient="1" IgnoreMouse="1" RAnchorPoint="1" TAnchorOffset="{top}" BAnchorOffset="{bottom}"/>"#
                )
            })
            .collect();
        let xml = format!(
            r#"<Forms><Form Name="Main" RAnchorOffset="200" BAnchorOffset="200">
                <Control Name="List" Template="T" {attrs} RAnchorOffset="100" BAnchorOffset="120">{rows}</Control>
            </Form></Forms>"#
        );
        let mut tree = WindowTree::default();
        tree.set_screen_size(200.0, 200.0);
        let main = tree.create_form(&FormDoc::parse(&xml).unwrap().forms[0], Parent::Default, None, &res);
        tree.layout(&res);
        let id = tree.find_child(main, "List").unwrap();
        tree.take_events();
        (tree, id, res)
    }

    fn pos(tree: &WindowTree, id: WindowId) -> f32 {
        tree.get(id).unwrap().vscroll
    }

    fn press(tree: &mut WindowTree, x: f32, y: f32) -> bool {
        tree.mouse_move(x, y);
        tree.take_events();
        tree.mouse_button(MouseButton::Left, true)
    }

    fn textures(tree: &mut WindowTree, res: &mut UiResources) -> Vec<(String, Rect, f32)> {
        let mut out = DrawList::default();
        tree.draw(res, &mut out);
        out.quads
            .iter()
            .map(|q| match &q.tex {
                TexRef::Texture(t) => (t.to_string(), q.dst, q.src.left),
                other => (format!("{other:?}"), q.dst, q.src.left),
            })
            .collect()
    }

    #[test]
    fn a_bar_takes_its_width_off_the_client_rect() {
        let of = |attrs: &str| {
            let (tree, id, _) = list(attrs, 1);
            let w = tree.get(id).unwrap();
            (w.client, w.vbar.rect, w.hbar.rect, tree.get(w.children()[0]).unwrap().rect.width())
        };
        // The wider arrow is 12; the thumb, wider still, does not count beside it.
        let (client, v, _, row) = of(r#"VScroll="1""#);
        assert_eq!((client, v), (Rect::new(0.0, 0.0, 88.0, 120.0), Rect::new(88.0, 0.0, 100.0, 120.0)));
        assert_eq!(row, 88.0);
        // Inside the border's margins, and on the left.
        let (client, v, ..) = of(r#"VScroll="1" VScrollLeftSide="1" Border="1""#);
        assert_eq!((client, v), (Rect::new(17.0, 5.0, 95.0, 115.0), Rect::new(5.0, 5.0, 17.0, 115.0)));
        // The horizontal bar, with no arrows, is as high as its thumb, and shortens the vertical one.
        let (client, v, h, _) = of(r#"VScroll="1" HScroll="1""#);
        assert_eq!(client, Rect::new(0.0, 0.0, 88.0, 112.0));
        assert_eq!((v, h), (Rect::new(88.0, 0.0, 100.0, 112.0), Rect::new(0.0, 112.0, 88.0, 120.0)));
        // AutoHideScroll keeps the strip; without a flag there is none.
        assert_eq!(of(r#"VScroll="1" AutoHideScroll="1""#).0.right, 88.0);
        assert_eq!(of("").0.right, 100.0);
    }

    #[test]
    fn the_range_is_what_the_children_need_beyond_the_client() {
        let range = |attrs: &str, items| {
            let (tree, id, _) = list(attrs, items);
            let b = tree.get(id).unwrap().vbar;
            (b.range, b.page)
        };
        assert_eq!(range(r#"VScroll="1""#, 3), (0, 0));
        assert_eq!(range(r#"VScroll="1""#, 5), (80, 120));
        // In the window's coordinates: the 5 pixel top margin counts.
        assert_eq!(range(r#"VScroll="1" Border="1""#, 5), (95, 110));
        // Hidden rows do not count, and a position past the end comes back.
        let (mut tree, id, res) = list(r#"VScroll="1""#, 5);
        assert!(tree.scroll_to(id, true, 500));
        assert_eq!(pos(&tree, id), 80.0);
        let rows = tree.get(id).unwrap().children().to_vec();
        tree.layout(&res);
        assert_eq!(tree.get(rows[0]).unwrap().rect.top, -80.0);
        tree.get_mut(rows[4]).unwrap().shown = false;
        tree.layout(&res);
        assert_eq!((pos(&tree, id), tree.get(rows[0]).unwrap().rect.top), (40.0, -40.0));
        // Without the flag nothing scrolls.
        let (mut tree, id, _) = list("", 5);
        assert!(!tree.scroll_to(id, true, 10));
    }

    #[test]
    fn the_thumb_is_the_visible_share_of_the_track() {
        let mut bar =
            ScrollBar { rect: Rect::new(0.0, 0.0, 12.0, 120.0), range: 80, page: 120, line: 30, dec: 10, inc: 10, thumb: 20 };
        // 100 of track, 120 / 200 of it the thumb.
        let p = bar.parts(40, true);
        assert_eq!((p.dec, p.inc), (Rect::new(0.0, 0.0, 12.0, 10.0), Rect::new(0.0, 110.0, 12.0, 120.0)));
        assert_eq!(p.thumb, Rect::new(0.0, 30.0, 12.0, 90.0));
        assert_eq!((p.before.bottom, p.after.top), (30.0, 90.0));
        assert_eq!(bar.parts(80, true).thumb.bottom, 110.0);
        // Never shorter than its sprite.
        bar.range = 100_000;
        assert_eq!(bar.parts(0, true).thumb.height(), 20.0);
        // Nothing to scroll: no thumb. No room for the arrows: none.
        bar.range = 0;
        assert!(bar.parts(0, true).thumb.is_empty());
        bar.rect.bottom = 15.0;
        assert!(bar.parts(0, true).dec.is_empty() && bar.parts(0, true).inc.is_empty());
        // Along the other axis.
        let bar = ScrollBar { rect: Rect::new(0.0, 0.0, 120.0, 12.0), range: 80, ..bar };
        assert_eq!(bar.parts(40, false).thumb, Rect::new(30.0, 0.0, 90.0, 12.0));
    }

    #[test]
    fn bars_draw_greyed_with_nothing_to_scroll() {
        // The Disabled cell is the fifth.
        let (mut tree, _, mut res) = list(r#"VScroll="1""#, 1);
        let drawn = textures(&mut tree, &mut res);
        let names: Vec<_> = drawn.iter().map(|(t, _, src)| (t.as_str(), *src)).collect();
        assert_eq!(names, [("Up.tex", 48.0), ("Track.tex", 0.0), ("Down.tex", 44.0)]);
        assert_eq!(drawn[1].1, Rect::new(88.0, 10.0, 100.0, 110.0));
        // With something to scroll, the track shows around the thumb and the parts are in their Normal cell.
        let (mut tree, id, mut res) = list(r#"VScroll="1""#, 5);
        tree.scroll_to(id, true, 40);
        let drawn = textures(&mut tree, &mut res);
        let names: Vec<_> = drawn.iter().map(|(t, _, src)| (t.as_str(), *src)).collect();
        assert_eq!(names, [("Up.tex", 0.0), ("Track.tex", 0.0), ("Track.tex", 0.0), ("Bar.tex", 0.0), ("Down.tex", 0.0)]);
        assert_eq!(drawn[3].1, Rect::new(88.0, 30.0, 100.0, 90.0));
        // Under the mouse: Flyby, the third cell.
        tree.mouse_move(90.0, 40.0);
        assert_eq!(textures(&mut tree, &mut res)[3].2, 28.0);
        // A disabled window's bar is Disabled whatever it holds.
        tree.get_mut(id).unwrap().enabled = false;
        assert_eq!(textures(&mut tree, &mut res)[3].2, 56.0);
        // AutoHideScroll draws none until there is something.
        let (mut tree, _, mut res) = list(r#"VScroll="1" AutoHideScroll="1""#, 1);
        assert!(textures(&mut tree, &mut res).is_empty());
        let (mut tree, _, mut res) = list(r#"VScroll="1" AutoHideScroll="1""#, 5);
        // At the top there is no track above the thumb.
        assert_eq!(textures(&mut tree, &mut res).len(), 4);
    }

    #[test]
    fn client_relative_children_are_clipped_off_the_bar() {
        let (mut tree, id, mut res) = list(r#"VScroll="1""#, 1);
        let row = tree.get(id).unwrap().children()[0];
        let w = tree.get_mut(row).unwrap();
        (w.sprite, w.draw_sprite, w.anchor_offsets[2]) = ("S:Track".into(), true, 50.0);
        assert_eq!(textures(&mut tree, &mut res).last().unwrap().1.right, 88.0);
        tree.get_mut(row).unwrap().relative_to_client = false;
        assert_eq!(textures(&mut tree, &mut res).last().unwrap().1.right, 100.0);
    }

    #[test]
    fn arrows_move_a_line_at_least_and_repeat_while_held() {
        // The rows and the list ignore the mouse; its bar does not, and the press is not the window's.
        let (mut tree, id, _) = list(r#"VScroll="1" IgnoreMouse="1""#, 10);
        assert!(press(&mut tree, 90.0, 115.0));
        assert_eq!(pos(&tree, id), 1.0);
        assert!(tree.mouse_button(MouseButton::Left, false));
        assert_eq!(pos(&tree, id), 30.0);
        assert!(tree.take_events().is_empty());
        // 240 pixels a second while the mouse is on it.
        press(&mut tree, 90.0, 115.0);
        for _ in 0..10 {
            tree.advance(0.0125);
        }
        assert_eq!(pos(&tree, id), 61.0);
        tree.mouse_move(50.0, 50.0);
        tree.advance(1.0);
        assert_eq!(pos(&tree, id), 61.0);
        tree.mouse_move(90.0, 115.0);
        assert_eq!(pos(&tree, id), 62.0);
        tree.mouse_button(MouseButton::Left, false);
        assert_eq!(pos(&tree, id), 62.0);
        tree.advance(1.0);
        assert_eq!(pos(&tree, id), 62.0);
        press(&mut tree, 90.0, 5.0);
        tree.mouse_button(MouseButton::Left, false);
        assert_eq!(pos(&tree, id), 32.0);
        // The right button does nothing to it.
        tree.mouse_button(MouseButton::Right, true);
        tree.mouse_button(MouseButton::Right, false);
        assert_eq!(pos(&tree, id), 32.0);
    }

    #[test]
    fn the_track_pages_and_the_thumb_drags() {
        let (mut tree, id, _) = list(r#"VScroll="1""#, 10);
        // Range 280, page 120: a 30 pixel thumb in 100 of track.
        press(&mut tree, 90.0, 80.0);
        tree.mouse_button(MouseButton::Left, false);
        assert_eq!(pos(&tree, id), 120.0);
        press(&mut tree, 90.0, 15.0);
        tree.mouse_button(MouseButton::Left, false);
        assert_eq!(pos(&tree, id), 0.0);
        press(&mut tree, 90.0, 20.0);
        // 70 pixels of travel for 280 of range, off the bar's own column too.
        tree.mouse_move(20.0, 45.0);
        assert_eq!(pos(&tree, id), 100.0);
        assert!(!tree.take_events().iter().any(|e| e.name == "MouseMove"));
        tree.mouse_move(20.0, 400.0);
        assert_eq!(pos(&tree, id), 280.0);
        tree.mouse_button(MouseButton::Left, false);
        tree.mouse_move(20.0, 20.0);
        assert_eq!(pos(&tree, id), 280.0);
        // A range of 10 over 67 pixels of travel: slow moves add up.
        let bar = &mut tree.get_mut_unlaid(id).unwrap().vbar;
        (bar.range, bar.page) = (10, 5);
        tree.scroll_to(id, true, 0);
        press(&mut tree, 90.0, 20.0);
        for y in 21..=48 {
            tree.mouse_move(90.0, y as f32);
        }
        assert_eq!(pos(&tree, id), 4.0);
    }

    #[test]
    fn the_wheel_moves_a_tenth_of_a_page_through_ignore_mouse_windows() {
        let (mut tree, id, _) = list(r#"VScroll="1" IgnoreMouse="1""#, 10);
        tree.mouse_move(50.0, 50.0);
        assert!(tree.mouse_wheel(-1.0, 0));
        assert_eq!(pos(&tree, id), 12.0);
        // The distance does not count.
        tree.mouse_wheel(-3.0, 0);
        assert_eq!(pos(&tree, id), 24.0);
        tree.mouse_wheel(1.0, 0);
        assert_eq!(pos(&tree, id), 12.0);
        // Off the list, it stays.
        tree.mouse_move(150.0, 150.0);
        tree.mouse_wheel(-1.0, 0);
        assert_eq!(pos(&tree, id), 12.0);
    }

    #[test]
    fn a_child_out_of_view_is_scrolled_in() {
        let (mut tree, id, res) = list(r#"VScroll="1""#, 10);
        let rows = tree.get(id).unwrap().children().to_vec();
        tree.ensure_child_visible(id, rows[6], &res);
        assert_eq!(pos(&tree, id), 160.0);
        // Showing in part is enough.
        tree.scroll_to(id, true, 150);
        tree.ensure_child_visible(id, rows[6], &res);
        assert_eq!(pos(&tree, id), 150.0);
        tree.ensure_child_visible(id, rows[1], &res);
        assert_eq!(pos(&tree, id), 40.0);
    }

    #[test]
    fn a_horizontal_bar_scrolls_across() {
        let (mut tree, id, res) = list(r#"HScroll="1""#, 1);
        let row = tree.get(id).unwrap().children()[0];
        tree.get_mut(row).unwrap().anchor_offsets[2] = 100.0;
        tree.layout(&res);
        // No arrows: the thumb has the whole 100, half of it its share. The wheel is the vertical bar's.
        assert_eq!(tree.get(id).unwrap().hbar.range, 100);
        press(&mut tree, 10.0, 115.0);
        tree.mouse_move(35.0, 115.0);
        tree.mouse_button(MouseButton::Left, false);
        assert_eq!(tree.get(id).unwrap().hscroll, 50.0);
        tree.layout(&res);
        assert_eq!(tree.get(row).unwrap().rect.left, -50.0);
        tree.mouse_wheel(-1.0, 0);
        assert_eq!(tree.get(id).unwrap().hscroll, 50.0);
    }

    #[test]
    fn a_grid_scrolls_by_rows_under_its_header() {
        use crate::grid::{GridCell, GridRow};
        let doc = FormDoc::parse(
            r#"<Forms><Form Class="Grid" Name="G" Template="T" VScroll="1" HeaderRow="1" HeaderHeight="20" RowHeight="30" RAnchorOffset="100" BAnchorOffset="120">
                <Column Name="A" Width="50"/></Form></Forms>"#,
        )
        .unwrap();
        let res = resources();
        let mut tree = WindowTree::default();
        let g = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        for _ in 0..5 {
            tree.get_mut(g).unwrap().grid.as_mut().unwrap().rows.push(GridRow::new(vec![GridCell::default()], 30.0));
        }
        tree.layout(&res);
        let bar = tree.get(g).unwrap().vbar;
        assert_eq!((bar.range, bar.page, bar.line), (50, 120, 30));
        assert_eq!(bar.rect.left, 88.0);
    }

    #[test]
    fn a_text_window_scrolls_by_its_lines() {
        let mut res = resources();
        let line = res.fonts.line_metrics(&res.fonts.table.resolve("Default")).2;
        let text = "x\n".repeat(200);
        let doc = FormDoc::parse(
            r#"<Forms><Form Class="EditBox" MultiLine="1" ReadOnly="1" Name="E" Template="T" VScroll="1" RAnchorOffset="100" BAnchorOffset="120"/>
                <Form Class="MLWindow" Name="M" Template="T" VScroll="1" RAnchorOffset="100" BAnchorOffset="120"/></Forms>"#,
        )
        .unwrap();
        let mut tree = WindowTree::default();
        let e = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        tree.get_mut(e).unwrap().text = text.clone();
        let mut out = DrawList::default();
        tree.draw(&mut res, &mut out);
        let bar = tree.get(e).unwrap().vbar;
        assert_eq!((bar.range, bar.line), ((201.0 * line) as i32 - 120 + 1, line as i32));
        assert_eq!(pos(&tree, e), 0.0);
        // An MLWindow at its end stays there.
        let m = tree.create_form(&doc.forms[1], Parent::Default, None, &res);
        tree.get_mut(m).unwrap().ml = Some(crate::aml::parse(&"<P>x</P>".repeat(50)));
        tree.draw(&mut res, &mut out);
        let range = tree.get(m).unwrap().vbar.range;
        assert!(range > 0);
        assert_eq!(pos(&tree, m), range as f32);
        tree.scroll_to(m, true, 5);
        tree.get_mut(m).unwrap().ml = Some(crate::aml::parse(&"<P>x</P>".repeat(60)));
        tree.draw(&mut res, &mut out);
        assert_eq!(pos(&tree, m), 5.0);
    }
}
