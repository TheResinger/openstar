//! Tooltips: what each window's tooltip is, which window's shows, and where (`spec/rules/ui-tooltips.md`).
//!
//! - **What** ([`Tooltip`], `wnd + 0x2a8`): raw text, a document or a form, and a secondary document or form beside
//!   it. A form belongs to the window: replacing it, or destroying the window, destroys it.
//! - **Which**: a mouse move releases the tooltip window, then walks the windows under the mouse, topmost first
//!   ([`WindowTree::take_tooltip_chain`]). The script host lets each make its tooltip (`GenerateTooltip`) and offers
//!   it ([`WindowTree::offer_tooltip`], `FUN_1400e6730`); the first that has one is kept, and an `Overlapped` window
//!   stops those beneath it.
//! - **When** (`FUN_1400e7c40`): once the mouse has rested for `ui.TooltipDelay`, at once if a tooltip was showing
//!   the frame before or the window has `IgnoreTooltipDelay`.
//! - **Where** (`FUN_1400e7df0`): by the window's [`TooltipType`] ([`place`]).

use crate::aml::{Align, Paragraph, Run};
use crate::color::Color;
use crate::draw::DrawList;
use crate::font::{Layout, TextStyle};
use crate::geom::Rect;
use crate::render::{draw_template, emit_layout, layout_aml, line_x};
use crate::resources::UiResources;
use crate::tree::{Window, WindowId, WindowTree};

/// The template around text and document tooltips (manager `+0xb78`, set at 0x1400403e1 and 0x140435171).
const TEMPLATE: &str = "CRB_TooltipBasic";
/// The font and colour of a raw text tooltip (`FUN_1400e8390`).
const TEXT_FONT: &str = "CRB_InterfaceSmall";
const TEXT_COLOR: &str = "TooltipText";
/// The width text and documents are laid out in (320.0 in `FUN_1400cd300` and `FUN_14013feb0`).
pub const DEFAULT_WIDTH: f32 = 320.0;
/// `ui.TooltipDelay`'s default.
const DEFAULT_DELAY: f64 = 0.2;

/// A window's `TooltipType` (`wnd + 0x2a4`, names at 0x140a33380).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TooltipType {
    #[default]
    OnCursor = 0,
    NavText = 1,
    /// Nothing is drawn.
    UserDraw = 2,
    DynamicFloater = 3,
}

impl TooltipType {
    /// `SetTooltipType`'s number (`FUN_1400dd5e0`); `None` for one that names no type.
    pub fn from_i64(n: i64) -> Option<Self> {
        [Self::OnCursor, Self::NavText, Self::UserDraw, Self::DynamicFloater].into_iter().find(|t| *t as i64 == n)
    }

    /// A form's `TooltipType`; anything else is `OnCursor`.
    pub fn from_attr(v: &str) -> Self {
        match v {
            "NavText" => Self::NavText,
            "UserDraw" => Self::UserDraw,
            "DynamicFloater" => Self::DynamicFloater,
            _ => Self::OnCursor,
        }
    }
}

/// A tooltip document, laid out in `width` (`XmlDoc:StartTooltip`'s, else [`DEFAULT_WIDTH`]).
#[derive(Debug, Clone, PartialEq)]
pub struct TooltipDoc {
    pub paragraphs: Vec<Paragraph>,
    pub width: f32,
}

impl TooltipDoc {
    pub fn from_aml(src: &str, width: f32) -> Self {
        Self { paragraphs: crate::aml::parse(src), width }
    }

    /// `FUN_1400ccb50`: `<P Font TextColor>` around plain text.
    fn plain(text: &str, font: &str, color: &str) -> Self {
        let set = |s: &str| (!s.is_empty()).then(|| s.to_owned());
        let run = Run { text: text.to_owned(), font: set(font), color: set(color), link: None };
        Self { paragraphs: vec![Paragraph { runs: vec![run], ..Paragraph::default() }], width: DEFAULT_WIDTH }
    }
}

/// A window's tooltip. At most one of `text`, `doc` and `form` is set, and one of `doc2` and `form2`.
#[derive(Debug, Clone, Default)]
pub struct Tooltip {
    /// A form's `Tooltip` with no font or colour (`FUN_1400ccd40`).
    pub text: String,
    pub doc: Option<TooltipDoc>,
    pub form: Option<WindowId>,
    pub doc2: Option<TooltipDoc>,
    pub form2: Option<WindowId>,
    /// `TooltipFont` / `TooltipColor`.
    pub font: String,
    pub color: String,
}

impl Tooltip {
    /// The tooltip a form gives a window: `TooltipId`'s string or `Tooltip`, as a document if it has a
    /// `TooltipFont` or `TooltipColor`.
    pub(crate) fn from_attrs(text: &str, font: &str, color: &str) -> Self {
        let mut t = Self { font: font.to_owned(), color: color.to_owned(), ..Self::default() };
        if font.is_empty() && color.is_empty() {
            t.text = text.to_owned();
        } else if !text.is_empty() {
            t.doc = Some(TooltipDoc::plain(text, font, color));
        }
        t
    }
}

/// `Apollo.SetNavTextAnchor`'s anchor (manager `+0xb80`): where `NavText` tooltips go.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct NavAnchor {
    /// Left, top, right, bottom.
    pub points: [f32; 4],
    pub offsets: [f32; 4],
    /// Grow right from the left edge (flag 0x100), else left from the right one.
    pub grow_right: bool,
    /// Grow down from the top edge (flag 0x200), else up from the bottom one.
    pub grow_down: bool,
}

/// The tooltip state of a tree (manager `+0xb58..+0xbd0`).
#[derive(Debug, Clone)]
pub(crate) struct TooltipState {
    /// The window whose tooltip shows (`+0xb60`).
    window: Option<WindowId>,
    /// Seconds since the mouse last moved (`+0xb58`).
    idle: f64,
    /// A tooltip was drawn last frame (`+0xb5c`).
    shown: bool,
    /// The mouse moved and the windows under it have not been asked yet.
    pending: bool,
    delay: f64,
    nav: NavAnchor,
}

impl Default for TooltipState {
    fn default() -> Self {
        Self { window: None, idle: 0.0, shown: false, pending: false, delay: DEFAULT_DELAY, nav: NavAnchor::default() }
    }
}

impl TooltipState {
    pub(crate) fn advance(&mut self, dt: f64) {
        self.idle += dt;
    }

    /// WM_MOUSEMOVE (`FUN_1400e67a0`).
    pub(crate) fn mouse_moved(&mut self) {
        self.idle = 0.0;
        self.window = None;
        self.pending = true;
    }

    pub(crate) fn forget(&mut self, gone: &[WindowId]) {
        if self.window.is_some_and(|w| gone.contains(&w)) {
            self.window = None;
        }
    }
}

impl WindowTree {
    /// `ui.TooltipDelay` and the nav text anchor, which the script host keeps.
    pub fn set_tooltip_settings(&mut self, delay: f64, nav: NavAnchor) {
        self.tip.delay = delay;
        self.tip.nav = nav;
    }

    /// The window whose tooltip shows, or waits for the delay.
    pub fn tooltip_window(&self) -> Option<WindowId> {
        self.tip.window
    }

    /// Whether a tooltip was drawn last frame.
    pub fn tooltip_shown(&self) -> bool {
        self.tip.shown
    }

    /// `FUN_1400c3420`: the window has a primary tooltip.
    pub fn has_tooltip(&self, id: WindowId) -> bool {
        self.get(id).is_some_and(|w| {
            let t = &w.tooltip;
            !t.text.is_empty() || t.doc.is_some() || t.form.is_some_and(|f| self.contains(f))
        })
    }

    /// The window has a secondary tooltip.
    pub fn has_tooltip_secondary(&self, id: WindowId) -> bool {
        self.get(id).is_some_and(|w| w.tooltip.doc2.is_some() || w.tooltip.form2.is_some_and(|f| self.contains(f)))
    }

    /// `SetTooltip` (`FUN_1400dd490`): nothing for "", markup if it starts with `<`, else the text in the window's
    /// tooltip font and colour. Returns the windows destroyed, as [`WindowTree::destroy`] does.
    pub fn set_tooltip_text(&mut self, id: WindowId, text: &str) -> Vec<WindowId> {
        let Some(w) = self.get(id) else { return Vec::new() };
        let doc = if text.is_empty() {
            None
        } else if text.starts_with('<') {
            Some(TooltipDoc::from_aml(text, DEFAULT_WIDTH))
        } else {
            Some(TooltipDoc::plain(text, &w.tooltip.font, &w.tooltip.color))
        };
        self.set_tooltip_doc(id, false, doc)
    }

    /// The primary (`FUN_1400cce60`) or secondary document. It replaces the text and the form; `None` clears them.
    pub fn set_tooltip_doc(&mut self, id: WindowId, secondary: bool, doc: Option<TooltipDoc>) -> Vec<WindowId> {
        let Some(w) = self.get_mut(id) else { return Vec::new() };
        let t = &mut w.tooltip;
        let old = if secondary {
            t.doc2 = doc;
            t.form2.take()
        } else {
            t.doc = doc;
            t.text.clear();
            t.form.take()
        };
        old.map(|f| self.destroy(f)).unwrap_or_default()
    }

    /// The primary (`FUN_1400ccfc0`) or secondary form. False, changing nothing, for a form with a parent. It
    /// replaces the text and the document, and another form, which is destroyed; `None` clears them.
    pub fn set_tooltip_form(
        &mut self,
        id: WindowId,
        secondary: bool,
        form: Option<WindowId>,
    ) -> (bool, Vec<WindowId>) {
        if !self.contains(id) {
            return (false, Vec::new());
        }
        if let Some(f) = form {
            match self.get_mut(f) {
                Some(w) if w.parent.is_none() => w.tooltip_form = true,
                _ => return (false, Vec::new()),
            }
        }
        let Some(w) = self.get_mut(id) else { return (false, Vec::new()) };
        let t = &mut w.tooltip;
        let old = if secondary {
            t.doc2 = None;
            std::mem::replace(&mut t.form2, form)
        } else {
            t.doc = None;
            t.text.clear();
            std::mem::replace(&mut t.form, form)
        };
        let gone = old.filter(|f| Some(*f) != form).map(|f| self.destroy(f)).unwrap_or_default();
        (true, gone)
    }

    /// The windows the last mouse move reached, if they have not been asked for their tooltips yet: each stratum's
    /// roots and each window's children topmost first, children before their parent (`FUN_1400e6d10`,
    /// `FUN_1400c84b0`).
    pub fn take_tooltip_chain(&mut self) -> Vec<WindowId> {
        if std::mem::take(&mut self.tip.pending) { self.hovered_windows() } else { Vec::new() }
    }

    /// The windows under the mouse, topmost first, children before their parent.
    pub(crate) fn hovered_windows(&self) -> Vec<WindowId> {
        let mut out = Vec::new();
        for r in self.roots_topmost_first() {
            self.hovered(r, true, &mut out);
        }
        out
    }

    /// The hover bit (`FUN_1400d0f30`): shown and not transparent, the mouse in its rect and in its parent (or
    /// `NoClip`), enabled or `ShowDisabledTooltips`. An `IgnoreMouse` window counts. A disabled window's children
    /// are not reached.
    fn hovered(&self, id: WindowId, parent_inside: bool, out: &mut Vec<WindowId>) {
        let Some(w) = self.get(id).filter(|w| w.shown && w.opacity > 0.0) else { return };
        let (x, y) = self.mouse;
        let inside = w.rect.contains(x, y) && (parent_inside || w.no_clip);
        if w.enabled {
            for &c in w.children().iter().rev() {
                self.hovered(c, inside, out);
            }
        }
        if inside && (w.enabled || w.has_flag("ShowDisabledTooltips")) {
            out.push(id);
        }
    }

    /// `FUN_1400e6730`: `id` becomes the tooltip window if there is none yet and it has a tooltip, or is
    /// `Overlapped` without `DoNotBlockTooltip`.
    pub fn offer_tooltip(&mut self, id: WindowId) {
        if self.tip.window.is_some() {
            return;
        }
        let blocks = self.get(id).is_some_and(|w| w.has_flag("Overlapped") && !w.has_flag("DoNotBlockTooltip"));
        if blocks || self.has_tooltip(id) {
            self.tip.window = Some(id);
        }
    }

    /// Whether the in-game UI's world tooltip may show (`FUN_140425570`): no tooltip window, or one with no tooltip
    /// that does not block.
    pub fn world_tooltip_allowed(&self) -> bool {
        match self.tip.window {
            None => true,
            Some(t) => !self.has_tooltip(t) && self.get(t).is_some_and(|w| w.has_flag("DoNotBlockTooltip")),
        }
    }

    /// The end of the frame's drawing (`FUN_1400e7c40`): the tooltip over everything, once it is due.
    pub(crate) fn draw_tooltip(&mut self, res: &mut UiResources, out: &mut DrawList) {
        if let Some(id) = self.tip.window {
            if !self.is_visible(id) || self.get(id).is_none_or(|w| w.opacity <= 0.0) {
                self.tip.window = None;
            }
        }
        let due = self.tip.window.filter(|&id| {
            let now = self.tip.shown || self.tip.idle > self.tip.delay;
            self.has_tooltip(id) && (now || self.get(id).is_some_and(|w| w.has_flag("IgnoreTooltipDelay")))
        });
        self.tip.shown = due.is_some();
        if let Some(id) = due {
            self.draw_tooltip_of(id, res, out);
        }
    }

    /// `FUN_1400e8390`.
    fn draw_tooltip_of(&mut self, id: WindowId, res: &mut UiResources, out: &mut DrawList) {
        let Some(w) = self.get(id) else { return };
        let (kind, tip) = (w.tooltip_type, w.tooltip.clone());
        if kind == TooltipType::UserDraw {
            return;
        }
        let first = self.part(tip.form, tip.doc.as_ref(), &tip.text, res);
        let second = self.part(tip.form2, tip.doc2.as_ref(), "", res);
        let Some(first) = first else { return };
        let owner = self.get(self.root_of(id)).map(|w| w.rect).unwrap_or_default();
        let size2 = second.as_ref().map(Part::size);
        let (r1, r2) = place(kind, first.size(), size2, self.mouse, self.screen, owner, &self.tip.nav);
        self.draw_part(first, r1, res, out);
        if let Some(p) = second {
            self.draw_part(p, r2, res, out);
        }
    }

    /// A tooltip laid out: the form, else the document, else the text.
    fn part(
        &self,
        form: Option<WindowId>,
        doc: Option<&TooltipDoc>,
        text: &str,
        res: &mut UiResources,
    ) -> Option<Part> {
        if let Some((f, w)) = form.and_then(|f| Some((f, self.get(f)?))) {
            return Some(Part::Form(f, (w.rect.width(), w.rect.height())));
        }
        let (blocks, width, extra) = if let Some(d) = doc {
            (layout_aml(res, &d.paragraphs, "Default", Color::WHITE, d.width), d.width, 0.0)
        } else if !text.is_empty() {
            let color = res.colors.resolve(TEXT_COLOR).unwrap_or(Color::WHITE);
            let style = TextStyle { font: res.fonts.table.resolve(TEXT_FONT), color };
            // One more pixel each way, as `FUN_1400cd300` adds.
            let layout = res.fonts.layout(&[(text, &style)], Some(DEFAULT_WIDTH));
            (vec![(layout, Align::Left)], DEFAULT_WIDTH, 1.0)
        } else {
            return None;
        };
        // FUN_140141910: from the leftmost block to the rightmost, and down to the lowest.
        let (mut left, mut right, mut height) = (width, 0.0f32, 0.0f32);
        for (layout, align) in &blocks {
            for (line, &w) in layout.line_widths.iter().enumerate() {
                let x = line_x(layout, line, Rect::new(0.0, 0.0, width, 0.0), *align);
                left = left.min(x);
                right = right.max(x + w);
            }
            height += layout.height;
        }
        let content = ((right - left).max(0.0).ceil() + extra, height.ceil() + extra);
        let border = res.template_margins(TEMPLATE);
        Some(Part::Text { blocks, left, width, content, border })
    }

    fn draw_part(&mut self, part: Part, r: Rect, res: &mut UiResources, out: &mut DrawList) {
        let screen = self.screen;
        match part {
            // FUN_1400cc7c0: the form is moved there, and drawn as any window (FUN_1400d0a00).
            Part::Form(f, _) => {
                let to = [r.left, r.top, r.right, r.bottom];
                if self.get(f).is_some_and(|w| w.anchor_offsets != to || w.anchor_points != [0.0; 4]) {
                    if let Some(w) = self.get_mut(f) {
                        w.anchor_points = [0.0; 4];
                        w.anchor_offsets = to;
                    }
                    self.layout(res);
                }
                self.draw_window(f, res, out, screen, 1.0);
            }
            Part::Text { blocks, left, width, border, .. } => {
                let mut frame = Window::new("Window", "");
                frame.template = TEMPLATE.to_owned();
                frame.border = true;
                frame.template_bg = true;
                frame.rect = r;
                frame.client = r.inset(border[0], border[1], border[2], border[3]);
                draw_template(&frame, res, 1.0, 0.0, &screen, out);
                let x = (frame.client.left - left).round();
                let mut top = frame.client.top;
                for (layout, align) in &blocks {
                    let line = Rect::new(x, top, x + width, top + layout.height);
                    emit_layout(layout, line, top, *align, 1.0, &screen, out);
                    top += layout.height;
                }
            }
        }
    }
}

/// One of a tooltip's two parts, laid out.
enum Part {
    Form(WindowId, (f32, f32)),
    Text {
        blocks: Vec<(Layout, Align)>,
        /// The leftmost block's left edge in the layout width.
        left: f32,
        width: f32,
        content: (f32, f32),
        /// The template's margins, or its border's size without any: left, top, right, bottom (`FUN_1400e13c0`).
        border: [f32; 4],
    },
}

impl Part {
    fn size(&self) -> (f32, f32) {
        match self {
            Part::Form(_, size) => *size,
            Part::Text { content, border, .. } => {
                (content.0 + border[0] + border[2], content.1 + border[1] + border[3])
            }
        }
    }
}

/// The rects of a tooltip and its secondary (`FUN_1400e7df0`). `owner` is the rect of the tooltip window's top-level
/// window.
fn place(
    kind: TooltipType,
    (w1, h1): (f32, f32),
    second: Option<(f32, f32)>,
    mouse: (f32, f32),
    screen: Rect,
    owner: Rect,
    nav: &NavAnchor,
) -> (Rect, Rect) {
    let (w2, h2) = second.unwrap_or_default();
    let total = w1 + if w2 > 0.0 { w2 + 2.0 } else { 0.0 };
    let tall = h1.max(h2);
    let (mut x, y) = match kind {
        TooltipType::NavText => {
            let edge = |i: usize, size: f32| nav.points[i] * size + nav.offsets[i];
            let (sw, sh) = (screen.width(), screen.height());
            let x = if nav.grow_right { edge(0, sw) } else { edge(2, sw) - w1 };
            let y = if nav.grow_down { edge(1, sh) } else { edge(3, sh) - h1 };
            (x, y)
        }
        TooltipType::DynamicFloater => {
            let (mut x, mut y) = (owner.right, (mouse.1 - tall * 0.5).floor());
            if x + total > screen.right {
                x = owner.left - total;
            }
            if y + tall > screen.bottom {
                y = screen.bottom - tall;
            }
            (x.max(0.0), y.max(0.0))
        }
        TooltipType::OnCursor | TooltipType::UserDraw => {
            let (mut x, mut y) = (mouse.0 + 32.0, mouse.1);
            if x + total > screen.right {
                x = mouse.0 - total;
            }
            if y + tall > screen.bottom {
                y = screen.bottom - tall;
            }
            (x, y)
        }
    };
    let mut x2 = x + w1 + 2.0;
    // Left of the mouse, the two change places so that the first stays next to it.
    if w2 > 0.0 && x < mouse.0 {
        x2 = x;
        x += w2 + 2.0;
    }
    (Rect::new(x, y, x + w1, y + h1), Rect::new(x2, y, x2 + w2, y + h2))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::Parent;

    const SCREEN: Rect = Rect { left: 0.0, top: 0.0, right: 800.0, bottom: 600.0 };

    fn at(kind: TooltipType, size2: Option<(f32, f32)>, mouse: (f32, f32)) -> (Rect, Rect) {
        let owner = Rect::new(300.0, 100.0, 500.0, 200.0);
        place(kind, (100.0, 50.0), size2, mouse, SCREEN, owner, &NavAnchor::default())
    }

    #[test]
    fn on_the_cursor_it_keeps_to_the_screen() {
        assert_eq!(at(TooltipType::OnCursor, None, (10.0, 20.0)).0, Rect::new(42.0, 20.0, 142.0, 70.0));
        assert_eq!(at(TooltipType::OnCursor, None, (700.0, 590.0)).0, Rect::new(600.0, 550.0, 700.0, 600.0));
    }

    #[test]
    fn the_secondary_goes_on_the_far_side_of_the_mouse() {
        let (a, b) = at(TooltipType::OnCursor, Some((80.0, 90.0)), (10.0, 20.0));
        assert_eq!((a.left, b.left, b.bottom), (42.0, 144.0, 110.0));
        let (a, b) = at(TooltipType::OnCursor, Some((80.0, 90.0)), (790.0, 20.0));
        assert_eq!((b.left, a.left, a.right), (608.0, 690.0, 790.0));
    }

    #[test]
    fn a_floater_goes_beside_its_top_window() {
        assert_eq!(at(TooltipType::DynamicFloater, None, (350.0, 150.0)).0, Rect::new(500.0, 125.0, 600.0, 175.0));
        let wide = at(TooltipType::DynamicFloater, Some((250.0, 10.0)), (350.0, 10.0));
        assert_eq!((wide.1.left, wide.0.left, wide.0.top), (0.0, 252.0, 0.0));
    }

    #[test]
    fn nav_text_grows_from_its_anchor() {
        let mut nav = NavAnchor { offsets: [10.0, 400.0, 10.0, 400.0], grow_right: true, ..NavAnchor::default() };
        let go = |nav: &NavAnchor| place(TooltipType::NavText, (100.0, 50.0), None, (0.0, 0.0), SCREEN, SCREEN, nav).0;
        assert_eq!(go(&nav), Rect::new(10.0, 350.0, 110.0, 400.0));
        (nav.grow_right, nav.grow_down) = (false, true);
        assert_eq!(go(&nav), Rect::new(-90.0, 400.0, 10.0, 450.0));
    }

    fn window(tree: &mut WindowTree, parent: Parent, rect: [f32; 4], tooltip: &str) -> WindowId {
        let mut w = Window::new("Window", "w");
        w.anchor_offsets = rect;
        w.tooltip.text = tooltip.to_owned();
        tree.insert(w, parent)
    }

    fn hover(tree: &mut WindowTree, x: f32, y: f32) -> Vec<WindowId> {
        tree.layout(&UiResources::empty());
        tree.mouse_move(x, y);
        let chain = tree.take_tooltip_chain();
        for &id in &chain {
            tree.offer_tooltip(id);
        }
        chain
    }

    fn frame(tree: &mut WindowTree, dt: f64) -> bool {
        tree.advance(dt);
        tree.draw(&mut UiResources::empty(), &mut DrawList::default());
        tree.tooltip_shown()
    }

    #[test]
    fn it_waits_for_the_mouse_to_rest() {
        let mut tree = WindowTree::default();
        let root = window(&mut tree, Parent::Default, [0.0, 0.0, 200.0, 200.0], "");
        let a = window(&mut tree, Parent::Window(root), [0.0, 0.0, 50.0, 50.0], "a");
        let b = window(&mut tree, Parent::Window(root), [50.0, 0.0, 100.0, 50.0], "b");
        assert_eq!(hover(&mut tree, 10.0, 10.0), vec![a, root]);
        assert_eq!(tree.tooltip_window(), Some(a));
        assert!(!frame(&mut tree, 0.1));
        assert!(frame(&mut tree, 0.2));
        // Moving on to the next one shows it at once.
        hover(&mut tree, 60.0, 10.0);
        assert_eq!(tree.tooltip_window(), Some(b));
        assert!(frame(&mut tree, 0.01));
        // Off both, the delay starts over.
        hover(&mut tree, 150.0, 10.0);
        assert!(!frame(&mut tree, 0.01));
        hover(&mut tree, 10.0, 10.0);
        assert!(!frame(&mut tree, 0.01));
        tree.get_mut(root).unwrap().shown = false;
        assert!(!frame(&mut tree, 1.0));
        assert_eq!(tree.tooltip_window(), None);
    }

    #[test]
    fn an_overlapped_window_blocks_those_beneath() {
        let mut tree = WindowTree::default();
        let under = window(&mut tree, Parent::Default, [0.0, 0.0, 100.0, 100.0], "under");
        let over = window(&mut tree, Parent::Default, [0.0, 0.0, 100.0, 100.0], "");
        hover(&mut tree, 10.0, 10.0);
        assert_eq!(tree.tooltip_window(), Some(under));
        tree.get_mut(over).unwrap().styles.insert("Overlapped".into());
        hover(&mut tree, 10.0, 10.0);
        assert_eq!(tree.tooltip_window(), Some(over));
        assert!(!tree.world_tooltip_allowed());
        assert!(!frame(&mut tree, 1.0));
        tree.get_mut(over).unwrap().styles.insert("DoNotBlockTooltip".into());
        hover(&mut tree, 10.0, 10.0);
        assert_eq!(tree.tooltip_window(), Some(under));
    }

    #[test]
    fn a_window_owns_its_tooltip_forms() {
        let mut tree = WindowTree::default();
        let w = window(&mut tree, Parent::Default, [0.0, 0.0, 100.0, 100.0], "text");
        let child = window(&mut tree, Parent::Window(w), [0.0, 0.0, 10.0, 10.0], "");
        let f1 = window(&mut tree, Parent::Default, [0.0, 0.0, 120.0, 40.0], "");
        let f2 = window(&mut tree, Parent::Default, [0.0, 0.0, 120.0, 40.0], "");
        assert_eq!(tree.set_tooltip_form(w, false, Some(child)), (false, vec![]));
        assert_eq!(tree.set_tooltip_form(w, false, Some(f1)), (true, vec![]));
        assert_eq!(tree.set_tooltip_form(w, true, Some(f2)), (true, vec![]));
        assert!(tree.get(w).unwrap().tooltip.text.is_empty());
        // Tooltip forms take no mouse, and show at the mouse.
        hover(&mut tree, 70.0, 20.0);
        assert_eq!(tree.hover(), Some(w));
        assert!(frame(&mut tree, 1.0));
        assert_eq!(tree.get(f1).unwrap().rect, Rect::new(102.0, 20.0, 222.0, 60.0));
        assert_eq!(tree.get(f2).unwrap().rect.left, 224.0);
        assert_eq!(tree.set_tooltip_doc(w, false, None), vec![f1]);
        assert_eq!(tree.destroy(w), vec![child, f2, w]);
        assert!(tree.is_empty() && tree.roots().is_empty());
    }
}
