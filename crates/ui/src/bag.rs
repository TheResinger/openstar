//! The `BagWindow` class (`Apollo.BagWindow`, vtable `0x140b71080`): a grid of a container's slots with the items
//! in them. What the control does is written up in `spec/rules/bag-window.md`.
//!
//! The control keeps no items of its own: the script host (`openstar-lua`'s `bag_window`) fills [`BagData::cells`]
//! from the player's containers each frame, in the order they show, and handles the [`BagAction`]s the mouse
//! queues here.

use crate::color::Color;
use crate::draw::DrawList;
use crate::drag::DragResult;
use crate::font::TextStyle;
use crate::form::FormNode;
use crate::geom::Rect;
use crate::input::MouseButton;
use crate::render::{draw_sprite, draw_text, global_cooldown_rect};
use crate::resources::UiResources;
use crate::tree::{TextFlags, Window, WindowId, WindowTree};

/// The gap between two cells (`+0x7d4`).
pub const SPACING: i32 = 1;
/// The square size of a window whose form gives none (`DAT_140c4afa8` / `afac`).
pub const DEFAULT_SQUARE: i32 = 57;
/// `+0x7d0` of a window whose form gives no `BoxesPerRow`.
pub const DEFAULT_COLUMNS: i32 = 4;
/// `BeginDragDrop`'s type for an item out of a bag (`+0x430`).
pub const BAG_ITEM: &str = "DDBagItem";
/// The type of a part of a stack, its count in the data's bits 16 and up.
pub const SPLIT_STACK: &str = "DDItemSplitStack";

/// A press has to be held this long, in seconds, before moving the mouse drags the item (`FUN_1406d3280`: 125 ms).
const DRAG_DELAY: f64 = 0.125;
/// And the mouse has to have moved further than this, squared (`dx * dx + dy * dy > 0x30`).
const DRAG_DISTANCE: f32 = 48.0;

/// The least distance between the backplate's edge and the icon's (`FUN_140109900`'s last argument).
const ICON_INSET: f32 = 2.0;
/// `UI_RarityBorder_*` by quality (1 to 7; `+0xa00`).
pub(crate) const RARITY_BORDERS: [&str; 7] = ["Grey", "White", "Green", "Blue", "Purple", "Orange", "Pink"];
/// An icon's tint while its item is dragged (`DAT_140c777f0`) or its spell is being cast (`DAT_140b7b0c0`).
const DIMMED: Color = Color { r: 0.5, g: 0.5, b: 0.5, a: 1.0 };
/// The tint of the icon drawn again under a cooldown's time (`DAT_140b7aca0`).
const COOLDOWN_TINT: Color = Color { r: 0.15, g: 0.15, b: 0.15, a: 0.75 };

/// The art over an item while the global cooldown holds it back (`+0x9d0`, loaded by name in `FUN_1406d0410`).
const GLOBAL_COOLDOWN_FILL: &str = "sprAS_GCD_Fill";

/// What a cell draws of its item.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BagItem {
    /// The item's guid, which tells one item from another.
    pub guid: u64,
    /// The icon's sprite.
    pub icon: String,
    pub quality: u32,
    /// The stack count, at least 1.
    pub count: u32,
    /// It begins a quest the player has not taken.
    pub begins_quest: bool,
    /// It came in since the bag's items were last marked as seen.
    pub new: bool,
    pub cannot_use: bool,
    /// It is being dragged, or waits for the server's answer (`FUN_14053bc30`).
    pub pending: bool,
    /// Its spell is the player's current cast (display `+0x90` and `+0x94`).
    pub casting: bool,
    /// The time left of its cooldown, as it is written over the icon; empty without one.
    pub cooldown: String,
    /// The part of the global cooldown that is gone (display `+0x84`), 0 while it does not hold the item back.
    pub global_cooldown: f32,
}

/// One slot of the container.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BagCell {
    pub slot: u32,
    pub item: Option<BagItem>,
}

/// A BagWindow's state.
#[derive(Debug, Clone, PartialEq)]
pub struct BagData {
    /// The container (`+0x44c`): 1 the inventory, 2 the bank (`IsBank`), 10 the shared realm bank
    /// (`IsSharedRealmBank`).
    pub location: u16,
    /// `+0x7d0`.
    pub columns: i32,
    /// `+0x7dc` / `+0x7e0`.
    pub square: (i32, i32),
    /// The slots in the order they show.
    pub cells: Vec<BagCell>,
    pub new_quest_sprite: String,
    pub new_item_sprite: String,
    pub cannot_use_sprite: String,
    pub cannot_use_color: Color,
}

impl Default for BagData {
    fn default() -> Self {
        BagData {
            location: 1,
            columns: DEFAULT_COLUMNS,
            square: (DEFAULT_SQUARE, DEFAULT_SQUARE),
            cells: Vec::new(),
            new_quest_sprite: "QuestNew".into(),
            new_item_sprite: "sprItem_New".into(),
            cannot_use_sprite: "WhiteCircle".into(),
            // 0x40ff4040.
            cannot_use_color: Color { r: 1.0, g: 64.0 / 255.0, b: 64.0 / 255.0, a: 64.0 / 255.0 },
        }
    }
}

impl BagData {
    /// The form's attributes (`FUN_1406d5a40`). `SquareSize` works out the columns only once the window has a
    /// width, which a form being loaded has not, so `BoxesPerRow` stands.
    pub fn from_node(node: &FormNode, color: impl Fn(&str) -> Option<Color>) -> BagData {
        let flag = |k: &str| node.attr(k).is_some_and(|v| v.trim() == "1");
        let int = |k: &str| node.attr(k).and_then(|v| v.trim().parse::<i32>().ok()).filter(|n| *n > 0);
        let mut b = BagData::default();
        if flag("IsBank") {
            b.location = 2;
        }
        if flag("IsSharedRealmBank") {
            b.location = 10;
        }
        for (key, sprite) in [
            ("NewQuestOverlaySprite", &mut b.new_quest_sprite),
            ("NewItemSprite", &mut b.new_item_sprite),
            ("CannotUseSprite", &mut b.cannot_use_sprite),
        ] {
            if let Some(v) = node.attr(key) {
                *sprite = v.to_owned();
            }
        }
        // 0xffffffff without the attribute, not the constructor's colour.
        b.cannot_use_color = node.attr("CannotUseColor").and_then(color).unwrap_or(Color::WHITE);
        if let Some(n) = int("BoxesPerRow") {
            b.columns = n;
        }
        if let Some(n) = int("SquareSize") {
            b.square = (n, n);
        }
        b
    }

    /// `SetSquareSize` (`FUN_1406d6880`) in a client area `width` wide: an argument not given keeps its side, the
    /// height is scaled to the width's sign and size, and as many columns as fit are taken.
    pub fn set_square_size(&mut self, w: Option<i32>, h: Option<i32>, width: i32) {
        let (w, h) = (w.unwrap_or(self.square.0), h.unwrap_or(self.square.1));
        let side = w.saturating_abs().max(1);
        self.square = (side, h.saturating_abs());
        if width > 0 {
            self.columns = ((width - side) / (side + SPACING) + 1).max(1);
        }
    }

    /// The size a cell is drawn at in a client area `width` wide (`FUN_1406d0ec0`): the square size, or what fits
    /// when the columns do not.
    pub fn cell_size(&self, width: i32) -> (i32, i32) {
        let (w, h) = self.square;
        let gaps = (self.columns - 1) * SPACING;
        if w * self.columns + gaps <= width {
            return (w, h);
        }
        let fit = ((width - gaps) / self.columns).max(0);
        (fit, h * fit / w)
    }

    /// `FUN_1406d0e20`.
    pub fn rows(&self) -> i32 {
        let n = self.cells.len() as i32;
        (n + self.columns - 1) / self.columns
    }

    /// The height of all the rows (`FUN_1400cad80`'s scroll range plus the client area).
    pub fn content_height(&self, client: Rect) -> f32 {
        let (rows, (_, h)) = (self.rows(), self.cell_size(client.width() as i32));
        if rows == 0 { 0.0 } else { ((rows - 1) * SPACING + rows * h) as f32 }
    }

    /// Cell `i` on the screen (`FUN_1406d2e10`): the rows are centred in the client area, and all start one pixel
    /// in from it. **PROVISIONAL**: the client moves the left padding a pixel each paint until the rows are
    /// centred; here they always are.
    pub fn cell_rect(&self, i: usize, client: Rect, scroll: (f32, f32)) -> Rect {
        let width = client.width() as i32;
        let (w, h) = self.cell_size(width);
        let across = self.columns.min(self.cells.len() as i32).max(1);
        let pad = (width - SPACING * (across - 1) - w * across) / 2;
        let (col, row) = (i as i32 % self.columns, i as i32 / self.columns);
        let left = client.left - scroll.0 + (pad + 1 + (w + SPACING) * col) as f32;
        let top = client.top - scroll.1 + (1 + (h + SPACING) * row) as f32;
        Rect::new(left, top, left + w as f32, top + h as f32)
    }

    /// The cell at (x, y) (`FUN_1406d3140`).
    pub fn hit(&self, x: f32, y: f32, client: Rect, scroll: (f32, f32)) -> Option<usize> {
        (0..self.cells.len()).find(|&i| self.cell_rect(i, client, scroll).contains(x, y))
    }
}

/// The mouse button held on a cell (`+0x828` to `+0x830`) or an item slot (`+0x400`, `+0x401`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct BagPress {
    window: WindowId,
    button: MouseButton,
    slot: u32,
    at: (f32, f32),
    time: f64,
}

/// What the mouse did to a bag's or an item slot's item, for the script host to act on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BagAction {
    /// The item in `slot` is dragged off.
    BeginDrag { window: WindowId, slot: u32 },
    /// A click on the item in `slot`, with the Shift (1), Ctrl (2) and Alt (4) keys held.
    Click { window: WindowId, slot: u32, button: MouseButton, modifiers: u32 },
    /// The wheel turned over `slot` with only Shift held, which takes part of a stack.
    Wheel { window: WindowId, slot: u32, up: bool },
}

impl WindowTree {
    /// The cell of bag window `id` under the mouse; an item slot window's one cell is its client area.
    pub fn bag_cell(&self, id: WindowId) -> Option<&BagCell> {
        let w = self.get(id)?;
        let (x, y) = self.mouse;
        if let Some(s) = &w.item_slot {
            return w.client.contains(x, y).then_some(&s.cell);
        }
        let b = w.bag.as_ref()?;
        // A row scrolled out of the client area is not under the mouse.
        if !w.rect.contains(x, y) {
            return None;
        }
        b.cells.get(b.hit(x, y, w.client, (w.hscroll, w.vscroll))?)
    }

    /// Every bag window on the screen and its container: shown, as are its ancestors, and with some size.
    pub fn shown_bags(&self) -> Vec<(WindowId, u16)> {
        self.shown_with(|w| w.bag.as_ref().map(|b| b.location))
    }

    /// What `f` finds in the windows on the screen.
    pub(crate) fn shown_with<T>(&self, f: impl Fn(&Window) -> Option<T>) -> Vec<(WindowId, T)> {
        fn collect<T>(t: &WindowTree, id: WindowId, f: &dyn Fn(&Window) -> Option<T>, out: &mut Vec<(WindowId, T)>) {
            let Some(w) = t.get(id).filter(|w| w.shown) else { return };
            if !w.rect.is_empty() {
                out.extend(f(w).map(|found| (id, found)));
            }
            for &c in w.children() {
                collect(t, c, f, out);
            }
        }
        let mut out = Vec::new();
        for root in self.roots() {
            collect(self, root, &f, &mut out);
        }
        out
    }

    /// The size a cell of bag window `id` is drawn at.
    pub fn bag_cell_size(&self, id: WindowId) -> Option<(f32, f32)> {
        let w = self.get(id)?;
        let (cw, ch) = w.bag.as_ref()?.cell_size(w.client.width() as i32);
        Some((cw as f32, ch as f32))
    }

    /// Whether bag window `w` takes the mouse at (x, y) although it has `IgnoreMouse`: its class's handlers run all
    /// the same (`FUN_1406d33e0`), on a cell with an item, and anywhere for a drag's drop.
    pub(crate) fn bag_takes_mouse(&self, w: &Window, x: f32, y: f32) -> bool {
        let Some(b) = &w.bag else { return false };
        self.drag().is_some()
            || b.hit(x, y, w.client, (w.hscroll, w.vscroll)).is_some_and(|i| b.cells[i].item.is_some())
    }

    /// `FUN_1406d33e0`: a button goes down on a cell.
    pub(crate) fn bag_press(&mut self, id: WindowId, button: MouseButton) {
        self.bag_pressed = None;
        if !matches!(button, MouseButton::Left | MouseButton::Right) {
            return;
        }
        let Some(slot) = self.bag_cell(id).map(|c| c.slot) else { return };
        self.bag_pressed = Some(BagPress { window: id, button, slot, at: self.mouse, time: self.time });
    }

    /// `FUN_1406d3280`: the mouse moves with the left button held on an item.
    pub(crate) fn bag_drag(&mut self) {
        let Some(p) = self.bag_pressed.filter(|p| p.button == MouseButton::Left) else { return };
        if self.drag().is_some() {
            return;
        }
        let (dx, dy) = (self.mouse.0 - p.at.0, self.mouse.1 - p.at.1);
        if dx * dx + dy * dy <= DRAG_DISTANCE || self.time - p.time <= DRAG_DELAY {
            return;
        }
        let cells = self.get(p.window).map_or(&[][..], |w| match (&w.bag, &w.item_slot) {
            (Some(b), _) => &b.cells[..],
            (None, Some(s)) => std::slice::from_ref(&s.cell),
            (None, None) => &[],
        });
        let item = cells.iter().find(|c| c.slot == p.slot).and_then(|c| c.item.as_ref());
        if item.is_some_and(|i| !i.pending) {
            self.bag_pressed = None;
            self.bag_actions.push(BagAction::BeginDrag { window: p.window, slot: p.slot });
        }
    }

    /// `FUN_1406d34c0`: the button goes up; on the cell it went down on, that is a click on its item.
    pub(crate) fn bag_release(&mut self, button: MouseButton) {
        // A drag not begun yet has nothing left to drop.
        self.bag_actions.retain(|a| !matches!(a, BagAction::BeginDrag { .. }));
        let Some(p) = self.bag_pressed.take().filter(|p| p.button == button) else { return };
        let Some(cell) = self.bag_cell(p.window).filter(|c| c.slot == p.slot) else { return };
        if cell.item.as_ref().is_some_and(|i| !i.pending) {
            let modifiers = self.meta_keys;
            self.bag_actions.push(BagAction::Click { window: p.window, slot: p.slot, button, modifiers });
        }
    }

    /// `FUN_1406d4370`: the wheel over bag window `id`. Whether the bag took it.
    pub(crate) fn bag_wheel(&mut self, id: WindowId, notches: f32, modifiers: u32) -> bool {
        if modifiers != 1 || notches == 0.0 || self.get(id).is_none_or(|w| w.bag.is_none()) {
            return false;
        }
        let Some(slot) = self.bag_cell(id).map(|c| c.slot) else { return false };
        self.bag_actions.push(BagAction::Wheel { window: id, slot, up: notches > 0.0 });
        true
    }

    /// The bag actions queued since the last call.
    pub fn take_bag_actions(&mut self) -> Vec<BagAction> {
        std::mem::take(&mut self.bag_actions)
    }

    /// `FUN_1406d2e10` / `FUN_1406d1da0`: the cells in the client area and what is in them.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_bag(
        &self,
        id: WindowId,
        w: &Window,
        b: &BagData,
        res: &mut UiResources,
        opacity: f32,
        t: f32,
        clip: &Rect,
        out: &mut DrawList,
    ) {
        let clip = clip.intersect(&w.client);
        let drag = self.drag();
        let id_of = |slot: u32| i64::from(b.location) << 8 | i64::from(slot);
        let hovered = drag.filter(|d| d.target == Some(id)).and_then(|_| self.bag_cell(id)).map(|c| c.slot);
        for (i, cell) in b.cells.iter().enumerate() {
            let r = b.cell_rect(i, w.client, (w.hscroll, w.vscroll));
            if r.bottom <= clip.top || r.top >= clip.bottom {
                continue;
            }
            let own = drag.filter(|d| d.source == id && d.data & 0xffff == id_of(cell.slot));
            match &cell.item {
                None => draw_sprite(res, "UI_BK3_Holo_InsetSimple", r, Color::WHITE, opacity, t, None, &clip, out),
                Some(item) => {
                    let count = match own {
                        Some(d) if d.kind == SPLIT_STACK => item.count.saturating_sub((d.data >> 16) as u32),
                        Some(_) => 0,
                        None if item.count == 1 => 0,
                        None => item.count,
                    };
                    draw_item(w, b, item, count, r, res, opacity, t, &clip, out);
                }
            }
            if own.is_some() {
                draw_sprite(res, "UI_BK3_ItemDrag_OriginalNoGlow", r, Color::WHITE, opacity, t, None, &clip, out);
            }
            if hovered == Some(cell.slot) {
                let accepts = drag.is_some_and(|d| d.result == DragResult::Accept);
                let name = if accepts {
                    "UI_BK3_ItemDrag_DestinationNoGlow"
                } else {
                    "UI_BK3_ItemDrag_DestinationDeniedNoGlow"
                };
                draw_sprite(res, name, r, Color::WHITE, opacity, t, None, &clip, out);
            }
        }
    }
}

/// `FUN_140109900`: `r` without the border of `sprite`, at most `limit` on each side; all of it with no sprite.
pub(crate) fn content_rect(res: &UiResources, sprite: &str, r: Rect, limit: f32) -> Rect {
    let Some(f) = res.sprites.first_frame(sprite) else { return r };
    let edge = |a: f32, b: f32| (b - a).clamp(0.0, limit);
    r.inset(edge(f.x[0], f.x[1]), edge(f.y[0], f.y[1]), edge(f.x[4], f.x[5]), edge(f.y[4], f.y[5]))
}

/// One item (`FUN_1406d1da0`), `count` 0 showing none.
#[allow(clippy::too_many_arguments)]
fn draw_item(
    w: &Window,
    b: &BagData,
    item: &BagItem,
    count: u32,
    cell: Rect,
    res: &mut UiResources,
    opacity: f32,
    t: f32,
    clip: &Rect,
    out: &mut DrawList,
) {
    let white = Color::WHITE;
    draw_sprite(res, "UI_BK3_ItemIconBackplate", cell, white, opacity, t, None, clip, out);
    let icon = content_rect(res, "UI_BK3_ItemIconBackplate", cell, ICON_INSET);
    let tint = if item.pending || item.casting { DIMMED } else { white };
    draw_sprite(res, &item.icon, icon, tint, opacity, t, None, clip, out);
    let border = format!("UI_RarityBorder_{}", RARITY_BORDERS[item.quality.clamp(1, 7) as usize - 1]);
    draw_sprite(res, &border, icon.inset(-2.0, -2.0, -2.0, -2.0), white, opacity, t, None, clip, out);
    let font = res.fonts.table.resolve(&w.font);
    let style = TextStyle { font, color: white };
    if item.global_cooldown > 0.0 {
        let left = global_cooldown_rect(icon, item.global_cooldown);
        draw_sprite(res, GLOBAL_COOLDOWN_FILL, left, white, opacity, t, None, clip, out);
    } else if !item.cooldown.is_empty() {
        draw_sprite(res, &item.icon, icon, COOLDOWN_TINT, opacity, t, None, clip, out);
        let flags = TextFlags { center: true, vcenter: true, ..TextFlags::default() };
        draw_text(res, &[(&item.cooldown, &style)], icon, flags, opacity, clip, out);
    }
    let overlay = if item.begins_quest {
        &b.new_quest_sprite
    } else if item.new {
        &b.new_item_sprite
    } else {
        ""
    };
    draw_sprite(res, overlay, icon, white, opacity, t, None, clip, out);
    if item.cannot_use {
        let (l, top) = (icon.left + 2.0, icon.top + 2.0);
        let r = Rect::new(l, top, l + icon.width() * 0.5, top + icon.height() * 0.5);
        draw_sprite(res, &b.cannot_use_sprite, r, b.cannot_use_color, opacity, t, None, clip, out);
    }
    if count != 0 {
        let flags = TextFlags { right: true, bottom: true, ..TextFlags::default() };
        draw_text(res, &[(&count.to_string(), &style)], icon.inset(2.0, 0.0, 2.0, 0.0), flags, opacity, clip, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::FormDoc;
    use crate::tree::Parent;

    fn bag(slots: u32) -> BagData {
        let cells = (0..slots).map(|slot| BagCell { slot, item: None }).collect();
        BagData { cells, ..BagData::default() }
    }

    /// The real client's inventory on a new character: 48-pixel squares, six to a row with a 49-pixel pitch, and
    /// rows of 6, 6 and 4.
    #[test]
    fn square_size_takes_the_columns_that_fit() {
        let mut b = bag(16);
        b.set_square_size(Some(48), Some(48), 295);
        assert_eq!((b.columns, b.rows()), (6, 3));
        assert_eq!(b.cell_size(295), (48, 48));
        let client = Rect::new(100.0, 200.0, 395.0, 480.0);
        // 295 - 5 - 288 leaves 2, so a pixel each side, and one more.
        assert_eq!(b.cell_rect(0, client, (0.0, 0.0)), Rect::new(102.0, 201.0, 150.0, 249.0));
        assert_eq!(b.cell_rect(7, client, (0.0, 0.0)), Rect::new(151.0, 250.0, 199.0, 298.0));
        assert_eq!(b.cell_rect(15, client, (0.0, 10.0)).top, 201.0 + 98.0 - 10.0);
        assert_eq!(b.content_height(client), 146.0);
        // One pixel short of six columns.
        b.set_square_size(None, None, 292);
        assert_eq!(b.columns, 5);
        // Narrower than one square there is still a column; no width keeps them.
        b.set_square_size(Some(-48), Some(24), 20);
        assert_eq!((b.square, b.columns), ((48, 24), 1));
        b.columns = 8;
        b.set_square_size(Some(50), None, 0);
        assert_eq!(b.columns, 8);
    }

    #[test]
    fn squares_shrink_to_fit_the_columns() {
        let mut b = bag(10);
        b.columns = 8;
        b.square = (50, 25);
        assert_eq!(b.cell_size(407), (50, 25));
        // (207 - 7) / 8.
        assert_eq!(b.cell_size(207), (25, 12));
        assert_eq!(b.rows(), 2);
        assert_eq!(bag(0).content_height(Rect::new(0.0, 0.0, 300.0, 300.0)), 0.0);
    }

    #[test]
    fn few_slots_are_centred_and_gaps_miss() {
        let mut b = bag(2);
        b.square = (20, 20);
        let client = Rect::new(0.0, 0.0, 101.0, 50.0);
        // (101 - 1 - 40) / 2 + 1.
        assert_eq!(b.cell_rect(0, client, (0.0, 0.0)).left, 31.0);
        assert_eq!(b.hit(31.0, 1.0, client, (0.0, 0.0)), Some(0));
        assert_eq!(b.hit(51.0, 1.0, client, (0.0, 0.0)), None);
        assert_eq!(b.hit(52.0, 20.0, client, (0.0, 0.0)), Some(1));
        assert_eq!(b.hit(52.0, 21.0, client, (0.0, 0.0)), None);
        assert_eq!(b.hit(52.0, 0.0, client, (0.0, 20.0)), Some(1));
    }

    const FORM: &str = r#"<Forms>
  <Form Class="Window" Name="Root" LAnchorPoint="0" TAnchorPoint="0" RAnchorPoint="1" BAnchorPoint="1">
    <Control Class="BagWindow" Name="Bag" RAnchorOffset="101" BAnchorOffset="50" SquareSize="20" BoxesPerRow="4"
      IgnoreMouse="1" IsBank="1" NewItemSprite="New"/>
  </Form>
</Forms>"#;

    fn setup() -> (WindowTree, WindowId, WindowId) {
        let res = UiResources::empty();
        let doc = FormDoc::parse(FORM).unwrap();
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let root = tree.create_form(&doc.form("Root").unwrap(), Parent::Default, Some(1), &res);
        let id = tree.find_child(root, "Bag").unwrap();
        let b = tree.get_mut(id).unwrap().bag.as_mut().unwrap();
        let item = BagItem { guid: 7, count: 3, ..BagItem::default() };
        b.cells = vec![BagCell { slot: 5, item: Some(item) }, BagCell { slot: 6, item: None }];
        tree.layout(&res);
        (tree, root, id)
    }

    #[test]
    fn the_form_sets_the_bag_up() {
        let (tree, _, id) = setup();
        let w = tree.get(id).unwrap();
        let b = w.bag.as_ref().unwrap();
        assert_eq!((b.location, b.columns, b.square), (2, 4, (20, 20)));
        assert_eq!((b.new_item_sprite.as_str(), b.new_quest_sprite.as_str()), ("New", "QuestNew"));
        assert_eq!(b.content_height(w.client), 20.0);
    }

    #[test]
    fn clicks_and_drags() {
        let (mut tree, root, id) = setup();
        // The item's cell takes the mouse though the window ignores it; the empty one leaves it to the parent.
        tree.mouse_move(35.0, 5.0);
        assert_eq!(tree.hover, Some(id));
        assert_eq!(tree.bag_cell(id).unwrap().slot, 5);
        tree.mouse_move(55.0, 5.0);
        assert_eq!(tree.hover, Some(root));

        tree.mouse_move(35.0, 5.0);
        tree.set_meta_keys(1);
        tree.mouse_button(MouseButton::Right, true);
        tree.mouse_button(MouseButton::Right, false);
        let click = BagAction::Click { window: id, slot: 5, button: MouseButton::Right, modifiers: 1 };
        assert_eq!(tree.take_bag_actions(), [click]);

        // Held and moved: a drag, once, and only after the delay and the distance.
        tree.mouse_button(MouseButton::Left, true);
        tree.mouse_move(45.0, 5.0);
        assert!(tree.take_bag_actions().is_empty(), "too soon");
        tree.time += 0.2;
        tree.mouse_move(40.0, 5.0);
        assert!(tree.take_bag_actions().is_empty(), "too near");
        tree.mouse_move(45.0, 5.0);
        tree.mouse_move(46.0, 5.0);
        assert_eq!(tree.take_bag_actions(), [BagAction::BeginDrag { window: id, slot: 5 }]);
        // With a drag on, the empty cell takes the mouse too.
        tree.begin_drag(id, BAG_ITEM, "", 0x205, "", false);
        tree.mouse_move(55.0, 5.0);
        assert_eq!(tree.hover, Some(id));

        // Released on another cell: no click.
        tree.end_drag();
        tree.mouse_move(35.0, 5.0);
        tree.mouse_button(MouseButton::Left, true);
        tree.mouse_move(55.0, 5.0);
        tree.mouse_button(MouseButton::Left, false);
        assert!(tree.take_bag_actions().is_empty());
    }
}
