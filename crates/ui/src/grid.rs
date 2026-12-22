//! Grid windows (`Class="Grid"`, Lua `Apollo.GridWindow`): columns, rows of
//! cells, the header row, the selection and the cell under the mouse.
//!
//! From the client: FUN_140163d90 loads a grid from its form, FUN_1401618e0
//! draws the rows (FUN_140160a20 the header, FUN_1401610d0 a cell,
//! FUN_14015fad0 a cell's rect, FUN_1401606f0 a cell's image and text),
//! FUN_140161f20 takes a click and FUN_140163280 a mouse move.
//!
//! The class flags (`wnd + 0x298`, from the table at 0x140a32f40, bit = index):
//! MultiColumn 0, HeaderRow 1, VariableHeight 2, SelectWholeRow 3,
//! MultiSelect 4, FocusOnMouseOver 5, AutoSizeX 6, AutoSizeY 7, FocusOnClick 8.
//!
//! The "focus" cell (`+0x410` row, `+0x414` column) picks the `*Focus*`
//! colours and the Flyby skin states. A click sets it to the clicked cell; a
//! mouse move over a cell sets it only with FocusOnMouseOver, and a move over
//! no cell clears it.

use crate::color::Color;
use crate::geom::Rect;
use crate::sprite::ButtonState;
use crate::tree::TextFlags;

/// One `<Column>` of a grid's form, or one `AddCol` made.
#[derive(Debug, Clone)]
pub struct GridColumn {
    pub title: String,
    pub width: f32,
    pub min_width: f32,
    pub max_width: f32,
    /// `col + 1`: the header cell joins the column to its left's.
    pub merge_left: bool,
    /// `TextColor`: the header text's (`col + 0x4c`), not the cells'.
    pub text_color: Option<Color>,
    /// `Image`: drawn in the header cell, before its title.
    pub image: String,
    /// The column's `DT_*` flags, for its cells' text.
    pub flags: TextFlags,
}

impl GridColumn {
    pub fn new(title: String, width: f32) -> Self {
        Self {
            title,
            width,
            min_width: 0.0,
            max_width: f32::MAX,
            merge_left: false,
            text_color: None,
            image: String::new(),
            flags: TextFlags { vcenter: true, ..Default::default() },
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct GridCell {
    pub text: String,
    pub sort_text: String,
    pub image: String,
    /// `SetCellImageColor`; white when unset.
    pub image_color: Option<Color>,
    pub data: f64,
}

#[derive(Debug, Clone)]
pub struct GridRow {
    pub cells: Vec<GridCell>,
    /// `row + 8`; `EnableRow`. A disabled row draws in the Disabled state and
    /// takes no clicks.
    pub enabled: bool,
    /// `row + 9`: selected, with MultiSelect.
    pub selected: bool,
    /// `row + 0xc`: the row's height, with VariableHeight.
    pub height: f32,
}

impl GridRow {
    pub fn new(cells: Vec<GridCell>, height: f32) -> Self {
        Self { cells, enabled: true, selected: false, height }
    }
}

/// The colour slots of `CellBG*Color` / `Text*Color`, in the order the skin
/// states take them.
pub const GRID_STATES: usize = 5;

/// A click waiting for its `GridSelChanging` answer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridClick {
    pub row: usize,
    pub col: usize,
    pub button: i64,
    pub double: bool,
}

#[derive(Debug, Clone)]
pub struct GridData {
    pub columns: Vec<GridColumn>,
    pub rows: Vec<GridRow>,
    /// `+0x408` / `+0x40c`.
    pub current_row: Option<usize>,
    pub current_col: Option<usize>,
    /// `+0x410` / `+0x414`, see the module doc.
    pub focus_row: Option<usize>,
    pub focus_col: Option<usize>,
    pub sort_column: Option<usize>,
    pub sort_ascending: bool,
    /// `RowHeight` (`+0x404`) and `HeaderHeight` (`+0x400`).
    pub row_height: f32,
    pub header_height: f32,
    pub multi_column: bool,
    pub header_row: bool,
    pub variable_height: bool,
    pub select_whole_row: bool,
    pub multi_select: bool,
    pub focus_on_mouse_over: bool,
    pub header_font: String,
    /// `HeaderBG` (`+0x4b8`), drawn in its Normal state.
    pub header_bg: String,
    /// `CellBGBase` (`+0x658`, a skin with the button states), or `WhiteFill`.
    pub cell_bg: String,
    /// `CellBG{Normal,Selected,NormalFocus,SelectedFocus,Disabled}Color`, in
    /// [`ButtonState`] order (`+0x88c`, `+0x894`, `+0x890`, `+0x898`, `+0x89c`).
    pub cell_bg_colors: [Color; GRID_STATES],
    /// `Text{Normal,Selected,NormalFocus,SelectedFocus,Disabled}Color`, the
    /// same order (`+0x8a0`, `+0x8a4`, `+0x8a8`, `+0x8ac`, `+0x8b0`). A cell
    /// in the Normal state uses its own colour (`cell + 0xa0`) instead, which
    /// starts as the Normal one and which nothing here changes.
    pub text_colors: [Color; GRID_STATES],
    /// `HorzRowMargin` (`+0x43c`): the first column's extra left margin.
    pub horz_row_margin: f32,
    /// `HorzCellMargin` (`+0x444`) and `VertRowMargin` (`+0x440`): every
    /// cell's content inset.
    pub horz_cell_margin: f32,
    pub vert_row_margin: f32,
    /// `ImageTextSpacing` (`+0x448`): around a cell's image, and before its text.
    pub image_text_spacing: f32,
    pub pending: Option<GridClick>,
}

impl Default for GridData {
    fn default() -> Self {
        Self {
            columns: Vec::new(),
            rows: Vec::new(),
            current_row: None,
            current_col: None,
            focus_row: None,
            focus_col: None,
            sort_column: None,
            sort_ascending: true,
            // PROVISIONAL: the constructor's heights are not read yet.
            row_height: 20.0,
            header_height: 20.0,
            multi_column: false,
            header_row: false,
            variable_height: false,
            select_whole_row: false,
            multi_select: false,
            focus_on_mouse_over: false,
            header_font: String::new(),
            header_bg: String::new(),
            cell_bg: "WhiteFill".into(),
            cell_bg_colors: [Color::WHITE; GRID_STATES],
            text_colors: [Color::WHITE; GRID_STATES],
            horz_row_margin: 0.0,
            horz_cell_margin: 0.0,
            vert_row_margin: 0.0,
            // PROVISIONAL: measured on a capture of the client's Who window, whose header titles and sort arrow sit
            // 2 further in and down than without it; the constructor is not read.
            image_text_spacing: 2.0,
            pending: None,
        }
    }
}

impl GridData {
    /// The header's height, when it has one.
    pub fn header(&self) -> f32 {
        if self.header_row { self.header_height } else { 0.0 }
    }

    pub fn row_h(&self, row: usize) -> f32 {
        match self.rows.get(row) {
            Some(r) if self.variable_height => r.height,
            _ => self.row_height,
        }
    }

    /// A column's width: the only column (or the first, without
    /// MultiColumn) spans the client area.
    pub fn col_w(&self, col: usize, client: Rect) -> f32 {
        if col == 0 && (!self.multi_column || self.columns.len() == 1) {
            return client.width();
        }
        self.columns.get(col).map_or(0.0, |c| c.width)
    }

    /// The rows' area: below the header, scrolled vertically.
    pub fn rows_clip(&self, client: Rect) -> Rect {
        Rect::new(client.left, client.top + self.header(), client.right, client.bottom)
    }

    /// The top of row `row` (FUN_14015fad0).
    pub fn row_top(&self, row: usize, client: Rect, vscroll: f32) -> f32 {
        let above: f32 = if self.variable_height {
            self.rows[..row.min(self.rows.len())].iter().map(|r| r.height).sum()
        } else {
            row as f32 * self.row_height
        };
        client.top + self.header() - vscroll + above
    }

    /// The left of column `col`, scrolled horizontally.
    pub fn col_left(&self, col: usize, client: Rect, hscroll: f32) -> f32 {
        client.left - hscroll + (0..col).map(|c| self.col_w(c, client)).sum::<f32>()
    }

    /// A cell's rect (FUN_14015fad0).
    pub fn cell_rect(&self, row: usize, col: usize, client: Rect, scroll: (f32, f32)) -> Rect {
        let top = self.row_top(row, client, scroll.1);
        let left = self.col_left(col, client, scroll.0);
        Rect::new(left, top, left + self.col_w(col, client), top + self.row_h(row))
    }

    /// The size of everything the grid draws, for its scroll range.
    pub fn extent(&self, client: Rect) -> (f32, f32) {
        let w = (0..self.columns.len()).map(|c| self.col_w(c, client)).sum();
        let h = self.header() + (0..self.rows.len()).map(|r| self.row_h(r)).sum::<f32>();
        (w, h)
    }

    /// The cell at `(x, y)`: `Some((None, col))` on the header, `Some((Some(row),
    /// col))` on a row's cell, `None` elsewhere. **PROVISIONAL**: the client's
    /// hit test (FUN_140161cd0) is not read; this inverts the drawn rects.
    pub fn hit(&self, x: f32, y: f32, client: Rect, scroll: (f32, f32)) -> Option<(Option<usize>, usize)> {
        if !client.contains(x, y) {
            return None;
        }
        let col = (0..self.columns.len()).find(|&c| {
            let l = self.col_left(c, client, scroll.0);
            x >= l && x < l + self.col_w(c, client)
        })?;
        if y < client.top + self.header() {
            return Some((None, col));
        }
        let mut top = self.row_top(0, client, scroll.1);
        for r in 0..self.rows.len() {
            let h = self.row_h(r);
            if y >= top && y < top + h {
                return Some((Some(r), col));
            }
            top += h;
        }
        None
    }

    pub fn is_selected(&self, row: usize) -> bool {
        if self.multi_select {
            self.rows.get(row).is_some_and(|r| r.selected)
        } else {
            self.current_row == Some(row)
        }
    }

    /// FUN_14015ee90: the cell (or with SelectWholeRow, its row) has the focus.
    pub fn is_focus(&self, row: usize, col: usize) -> bool {
        self.focus_row == Some(row) && (self.select_whole_row || self.focus_col == Some(col))
    }

    pub fn row_enabled(&self, row: usize) -> bool {
        self.rows.get(row).is_some_and(|r| r.enabled)
    }

    /// The skin state of a row's background (FUN_1401618e0) or a cell's
    /// (FUN_1401610d0).
    pub fn state(&self, row: usize, col: usize) -> ButtonState {
        if !self.row_enabled(row) {
            return ButtonState::Disabled;
        }
        match (self.is_selected(row), self.is_focus(row, col)) {
            (true, true) => ButtonState::PressedFlyby,
            (true, false) => ButtonState::Pressed,
            (false, true) => ButtonState::Flyby,
            (false, false) => ButtonState::Normal,
        }
    }

    /// A cell's text colour (FUN_1401610d0): the state's `Text*Color`.
    pub fn text_color(&self, row: usize, col: usize) -> Color {
        self.text_colors[self.state(row, col) as usize]
    }

    /// Clear the rows and what pointed into them.
    pub fn clear_rows(&mut self) {
        self.rows.clear();
        self.current_row = None;
        self.current_col = None;
        self.focus_row = None;
        self.focus_col = None;
        self.pending = None;
    }

    /// Row `row` (0-based) was deleted: move the indices after it up.
    pub fn row_removed(&mut self, row: usize) {
        let fix = |r: &mut Option<usize>| {
            *r = match *r {
                Some(x) if x == row => None,
                Some(x) if x > row => Some(x - 1),
                other => other,
            }
        };
        fix(&mut self.current_row);
        fix(&mut self.focus_row);
        self.pending = None;
    }
}

/// The sprites a header draws by its sort column's title: ascending and descending (`0x140a36318` /
/// `0x140a362e8`).
pub const SORT_ARROWS: [&str; 2] = ["HoloArrowUpBtnNormal", "HoloArrowDownBtnNormal"];

/// Where the sort arrow of `size` goes in a header cell's `rect` (its 4 by 2 inset), as FUN_140160a20 places it:
/// at the right, vertically centred and `spacing` (`ImageTextSpacing`) lower; a larger one shrinks to fit,
/// keeping its aspect. The column's title ends at its left.
pub fn sort_arrow(rect: Rect, size: (f32, f32), spacing: f32) -> Option<Rect> {
    let (aw, ah) = size;
    let (w, h) = (rect.width(), rect.height());
    if aw <= 0.0 || ah <= 0.0 || w <= 0.0 || h <= 0.0 {
        return None;
    }
    if aw <= w && ah <= h {
        let top = rect.top + spacing + ((h - ah) / 2.0).floor();
        return Some(Rect::new(rect.right - aw, top, rect.right, top + ah));
    }
    // Integer ratios, as the client divides.
    let inner = Rect::new(rect.left + spacing, rect.top + spacing, rect.right, rect.bottom - spacing);
    if ((aw as i32) / (w as i32).max(1)) < ((ah as i32) / (h as i32).max(1)) {
        Some(Rect::new(rect.right - (aw * h / ah).floor(), inner.top, rect.right, inner.bottom))
    } else {
        let scaled = (ah * w / aw).floor();
        let top = inner.top + ((h - scaled) / 2.0).floor();
        Some(Rect::new(inner.left, top, rect.right, top + scaled))
    }
}

/// Fit an image of `size` in `rect` (FUN_140160560): inset by `spacing` at
/// the left, top and bottom; an image that fits keeps its size, vertically
/// centred at the left; a larger one shrinks to fit, keeping its aspect.
pub fn fit_image(rect: Rect, size: (f32, f32), spacing: f32) -> Option<Rect> {
    let (iw, ih) = size;
    let (w, h) = (rect.width(), rect.height());
    if iw <= 0.0 || ih <= 0.0 || w <= 0.0 || h <= 0.0 {
        return None;
    }
    let mut r = Rect::new(rect.left + spacing, rect.top + spacing, rect.right, rect.bottom - spacing);
    if ih > h || iw > w {
        // Integer ratios, as the client divides.
        if ((iw as i32) / (w as i32).max(1)) < ((ih as i32) / (h as i32).max(1)) {
            let scaled = (h * iw / ih).floor();
            r.right = r.left + scaled;
        } else {
            let scaled = (w * ih / iw).floor();
            r.top += ((h - scaled) / 2.0).floor();
            r.bottom = r.top + scaled;
        }
    } else {
        r.top += ((h - ih) / 2.0).floor();
        r.bottom = r.top + ih;
        r.right = r.left + iw;
    }
    Some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sort_arrow_sits_at_the_right_of_the_header_cell() {
        // Who's Name header: a 378 by 26 cell inset 4 by 2, and the 21 by 11 arrow.
        let inner = Rect::new(4.0, 2.0, 374.0, 24.0);
        assert_eq!(sort_arrow(inner, (21.0, 11.0), 0.0), Some(Rect::new(353.0, 7.0, 374.0, 18.0)));
        // A column too narrow shrinks it, keeping its aspect.
        let narrow = Rect::new(0.0, 0.0, 14.0, 22.0);
        assert_eq!(sort_arrow(narrow, (21.0, 11.0), 0.0), Some(Rect::new(0.0, 7.0, 14.0, 14.0)));
    }

    fn grid() -> GridData {
        let mut g = GridData {
            multi_column: true,
            header_row: true,
            header_height: 26.0,
            row_height: 40.0,
            select_whole_row: true,
            ..Default::default()
        };
        g.columns = vec![GridColumn::new("A".into(), 30.0), GridColumn::new("B".into(), 150.0)];
        for _ in 0..3 {
            g.rows.push(GridRow::new(vec![GridCell::default(); 2], 40.0));
        }
        g
    }

    #[test]
    fn cells_sit_below_the_header_and_scroll() {
        let g = grid();
        let client = Rect::new(10.0, 20.0, 400.0, 300.0);
        assert_eq!(g.cell_rect(1, 1, client, (0.0, 0.0)), Rect::new(40.0, 86.0, 190.0, 126.0));
        assert_eq!(g.cell_rect(1, 1, client, (5.0, 30.0)), Rect::new(35.0, 56.0, 185.0, 96.0));
        assert_eq!(g.extent(client), (180.0, 146.0));
        assert_eq!(g.hit(45.0, 90.0, client, (0.0, 0.0)), Some((Some(1), 1)));
        assert_eq!(g.hit(45.0, 30.0, client, (0.0, 0.0)), Some((None, 1)));
        assert_eq!(g.hit(45.0, 250.0, client, (0.0, 0.0)), None);
    }

    #[test]
    fn a_single_column_spans_the_client() {
        let mut g = grid();
        g.columns.truncate(1);
        assert_eq!(g.col_w(0, Rect::new(0.0, 0.0, 200.0, 100.0)), 200.0);
        g.multi_column = false;
        g.columns.push(GridColumn::new("B".into(), 50.0));
        assert_eq!(g.col_w(0, Rect::new(0.0, 0.0, 200.0, 100.0)), 200.0);
    }

    #[test]
    fn states_follow_selection_focus_and_enable() {
        let mut g = grid();
        g.current_row = Some(0);
        g.focus_row = Some(1);
        assert_eq!(g.state(0, 0), ButtonState::Pressed);
        assert_eq!(g.state(1, 1), ButtonState::Flyby);
        assert_eq!(g.state(2, 0), ButtonState::Normal);
        g.focus_row = Some(0);
        assert_eq!(g.state(0, 1), ButtonState::PressedFlyby);
        g.rows[0].enabled = false;
        assert_eq!(g.state(0, 1), ButtonState::Disabled);
        // The rows take the grid's colours, whatever their column's (the header's) is.
        let [normal, selected] = [0.5, 0.25].map(|v| Color::rgba(v, v, v, 1.0));
        g.text_colors[ButtonState::Normal as usize] = normal;
        g.text_colors[ButtonState::PressedFlyby as usize] = selected;
        g.columns[0].text_color = Some(Color::BLACK);
        g.rows[0].enabled = true;
        assert_eq!((g.text_color(2, 0), g.text_color(0, 0)), (normal, selected));
        // Without SelectWholeRow the focus is one cell.
        g.select_whole_row = false;
        g.rows[0].enabled = true;
        g.focus_col = Some(1);
        assert_eq!(g.state(0, 0), ButtonState::Pressed);
        assert_eq!(g.state(0, 1), ButtonState::PressedFlyby);
    }

    #[test]
    fn images_fit_their_cell() {
        let cell = Rect::new(0.0, 0.0, 100.0, 40.0);
        assert_eq!(fit_image(cell, (16.0, 16.0), 2.0), Some(Rect::new(2.0, 14.0, 18.0, 30.0)));
        // Too tall: shrinks to the cell's height, at the left.
        assert_eq!(fit_image(cell, (32.0, 80.0), 0.0), Some(Rect::new(0.0, 0.0, 16.0, 40.0)));
    }
}
