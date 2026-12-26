//! Fonts: the definitions in `UI/Assets/Docs/General/ApolloFonts.xml`, the
//! TrueType faces shipped in `UI/Fonts/`, a glyph atlas, and text layout.
//!
//! ApolloFonts.xml has `<Font Name Face Size GfxFont_Bold GfxFont_Italic
//! GfxFont_Shadow GfxFont_Outline .../>` and `<Alias Name Font/>` entries;
//! forms name either (`CRB_HeaderLarge` → alias of `CRB_Header14`).
//!
//! Text is measured, broken into lines and placed by the client's rules (`spec/rules/text-layout.md`): whole-pixel
//! advances without kerning, breaks where Uniscribe and `FUN_1402b98b0` put them. [`crate::glyph`] makes the glyphs.
//!
//! `Size` is in points at 96 DPI, rounded to whole pixels (measured on the real client for 9 to 14 points).
//!
//! **PROVISIONAL** (not traced in the client):
//! - `Face` → file: by name (`Segoe UI Semibold` → `seguisb.ttf`); see [`face_file`].
//! - Shadow is a 1 px down-right black copy, outline a 1 px black ring.

use std::collections::HashMap;

use crate::color::Color;
use crate::glyph::{Bitmap, BitmapFont, LineMetrics, TrueType};

#[derive(Debug, Clone, PartialEq)]
pub struct FontDef {
    pub name: String,
    pub face: String,
    /// Points.
    pub size: f32,
    pub bold: bool,
    pub italic: bool,
    pub shadow: bool,
    pub outline: bool,
}

impl FontDef {
    pub fn pixel_size(&self) -> f32 {
        (self.size * 4.0 / 3.0).round().max(1.0)
    }
}

#[derive(Debug, Clone, Default)]
pub struct FontTable {
    defs: HashMap<String, FontDef>,
    aliases: HashMap<String, String>,
}

impl FontTable {
    pub fn load_xml(&mut self, xml: &str) -> Result<usize, roxmltree::Error> {
        let doc = roxmltree::Document::parse(xml.trim_start_matches('\u{feff}'))?;
        let mut n = 0;
        for node in doc.root_element().children().filter(|n| n.is_element()) {
            let Some(name) = node.attribute("Name") else {
                continue;
            };
            let flag = |a: &str| node.attribute(a).is_some_and(|v| v.trim() == "1");
            match node.tag_name().name() {
                "Font" => {
                    let def = FontDef {
                        name: name.to_owned(),
                        face: node.attribute("Face").unwrap_or("Segoe UI").to_owned(),
                        size: node
                            .attribute("Size")
                            .and_then(|v| v.trim().parse().ok())
                            .unwrap_or(10.0),
                        bold: flag("GfxFont_Bold"),
                        italic: flag("GfxFont_Italic"),
                        shadow: flag("GfxFont_Shadow"),
                        outline: flag("GfxFont_Outline"),
                    };
                    self.defs.insert(name.to_ascii_lowercase(), def);
                    n += 1;
                }
                "Alias" => {
                    if let Some(target) = node.attribute("Font") {
                        self.aliases
                            .insert(name.to_ascii_lowercase(), target.to_ascii_lowercase());
                        n += 1;
                    }
                }
                _ => {}
            }
        }
        Ok(n)
    }

    /// Resolve a font or alias name (case-insensitive), falling back to
    /// `Default`, then to a built-in 10 pt Segoe UI.
    pub fn resolve(&self, name: &str) -> FontDef {
        let mut key = name.trim().to_ascii_lowercase();
        for _ in 0..8 {
            if let Some(d) = self.defs.get(&key) {
                return d.clone();
            }
            match self.aliases.get(&key) {
                Some(t) => key = t.clone(),
                None => break,
            }
        }
        self.defs.get("default").cloned().unwrap_or(FontDef {
            name: "Default".into(),
            face: "Segoe UI".into(),
            size: 10.0,
            bold: false,
            italic: false,
            shadow: true,
            outline: false,
        })
    }

    pub fn contains(&self, name: &str) -> bool {
        let k = name.trim().to_ascii_lowercase();
        self.defs.contains_key(&k) || self.aliases.contains_key(&k)
    }
}

/// The file of the face `Courier`: Windows' own bitmap font, not one of the game's.
pub const COURIER_FILE: &str = "coure.fon";

/// The `UI/Fonts/*.ttf` file for a face name, or [`COURIER_FILE`]. **PROVISIONAL** (by name).
pub fn face_file(face: &str, bold: bool, italic: bool) -> &'static str {
    let f = face.trim().to_ascii_lowercase();
    match f.as_str() {
        "segoe ui bold" => "segoeuib.ttf",
        "segoe ui semibold" => "seguisb.ttf",
        "segoe ui italic" => "segoeuii.ttf",
        "segoe ui light" => "segoeuil.ttf",
        "segoe ui bold italic" => "segoeuiz.ttf",
        "cube offc cond" => "CubeOffcCond.ttf",
        "cube offc cond light" => "CubeOffcCondLight.ttf",
        // Only the bold cut of Eras ships.
        "eras medium" | "eras medium bold" => "ErasMediumBold.ttf",
        "wildstarfontsmall" => "WildstarAlienFont.ttf",
        "wildstarfontlarge" => "WildstarAlienFontLarge.ttf",
        "courier" => COURIER_FILE,
        _ => match (bold, italic) {
            (true, true) => "segoeuiz.ttf",
            (true, false) => "segoeuib.ttf",
            (false, true) => "segoeuii.ttf",
            _ => "segoeui.ttf",
        },
    }
}

/// Whether GDI has to slant `file`'s glyphs for an italic font, the file not being an italic cut itself. A bitmap font
/// stays upright here (**PROVISIONAL**: no font of the game asks for an italic `Courier`).
fn slanted(file: &str, italic: bool) -> bool {
    italic && !matches!(file, "segoeuii.ttf" | "segoeuiz.ttf" | COURIER_FILE)
}

/// Where a glyph sits in the atlas, and how to place it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlyphEntry {
    /// Atlas texels.
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
    /// Offset of the bitmap's left edge from the pen.
    pub left: f32,
    /// Offset of the bitmap's top edge above the baseline.
    pub top: f32,
    pub advance: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct GlyphKey {
    face: u16,
    px: u16,
    ch: char,
    slanted: bool,
}

/// A single-channel coverage atlas, packed in shelves. When it fills up it is
/// cleared and [`generation`](Self::generation) increments.
pub struct GlyphAtlas {
    pub width: u32,
    pub height: u32,
    pixels: Vec<u8>,
    dirty: bool,
    generation: u64,
    cursor: (u32, u32),
    row_height: u32,
    entries: HashMap<GlyphKey, GlyphEntry>,
}

impl GlyphAtlas {
    fn new(width: u32, height: u32) -> Self {
        let mut a = Self {
            width,
            height,
            pixels: vec![0; (width * height) as usize],
            dirty: true,
            generation: 0,
            cursor: (0, 0),
            row_height: 0,
            entries: HashMap::new(),
        };
        a.reset();
        a
    }

    fn reset(&mut self) {
        self.pixels.fill(0);
        self.entries.clear();
        // Texel (0,0)..(2,2) stays opaque: quads with no texture sample it.
        for y in 0..2 {
            for x in 0..2 {
                self.pixels[(y * self.width + x) as usize] = 255;
            }
        }
        self.cursor = (4, 0);
        self.row_height = 4;
        self.generation += 1;
        self.dirty = true;
    }

    /// Pack a `w`×`h` bitmap; `None` when it does not fit in an empty atlas.
    fn insert(&mut self, w: u32, h: u32, coverage: &[u8]) -> Option<(u16, u16)> {
        let pad = 1;
        if w + pad > self.width || h + pad > self.height {
            return None;
        }
        if self.cursor.0 + w + pad > self.width {
            self.cursor = (0, self.cursor.1 + self.row_height);
            self.row_height = 0;
        }
        if self.cursor.1 + h + pad > self.height {
            log::debug!(target: "ui", "glyph atlas full, clearing");
            self.reset();
        }
        let (x, y) = self.cursor;
        for row in 0..h {
            let dst = ((y + row) * self.width + x) as usize;
            let src = (row * w) as usize;
            self.pixels[dst..dst + w as usize].copy_from_slice(&coverage[src..src + w as usize]);
        }
        self.cursor.0 += w + pad;
        self.row_height = self.row_height.max(h + pad);
        self.dirty = true;
        Some((x as u16, y as u16))
    }

    /// Coverage bytes, row-major.
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// True if the pixels changed since the last call (clears the flag).
    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }
}

/// A resolved style for laying out text.
#[derive(Debug, Clone)]
pub struct TextStyle {
    pub font: FontDef,
    pub color: Color,
}

/// One glyph placed by [`Fonts::layout`]: pen position relative to the layout
/// origin (x left, y baseline).
#[derive(Debug, Clone, Copy)]
pub struct PlacedGlyph {
    pub x: f32,
    pub baseline: f32,
    pub glyph: GlyphEntry,
    pub color: Color,
    pub shadow: bool,
    pub outline: bool,
    pub line: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Layout {
    pub glyphs: Vec<PlacedGlyph>,
    /// Width of each line.
    pub line_widths: Vec<f32>,
    pub width: f32,
    pub height: f32,
    pub last_line_height: f32,
}

/// Reads a font file by name: a `.ttf` from the game data, or [`COURIER_FILE`] from the system.
type FontLoader = Box<dyn Fn(&str) -> Option<Vec<u8>>>;

/// A loaded font file.
enum Face {
    TrueType(TrueType),
    /// A `.fon` file; its sizes are picked as they are asked for.
    Bitmap(Vec<u8>, HashMap<u16, Option<BitmapFont>>),
    /// Stands in for `Courier` on a system without it: another face's glyphs in cells of Courier's width.
    Cells(TrueType),
}

/// The width of a cell of `Courier` at `px`: 9 pixels at 16.
fn cell_width(px: u16) -> f32 {
    (f32::from(px) * 9.0 / 16.0).round()
}

impl Face {
    fn metrics(&mut self, px: u16) -> Option<LineMetrics> {
        match self {
            Self::TrueType(f) | Self::Cells(f) => f.metrics(px),
            Self::Bitmap(file, sizes) => bitmap_font(file, sizes, px).map(BitmapFont::metrics),
        }
    }

    fn glyph(&mut self, px: u16, ch: char, slanted: bool) -> Option<Bitmap> {
        match self {
            Self::TrueType(f) => f.glyph(px, ch, slanted),
            Self::Bitmap(file, sizes) => bitmap_font(file, sizes, px).map(|f| f.glyph(ch)),
            Self::Cells(f) => f.glyph(px, ch, slanted).map(|mut g| {
                let cell = cell_width(px);
                g.left += ((cell - g.advance) / 2.0).round() as i32;
                g.advance = cell;
                g
            }),
        }
    }
}

fn bitmap_font<'a>(
    file: &[u8],
    sizes: &'a mut HashMap<u16, Option<BitmapFont>>,
    px: u16,
) -> Option<&'a BitmapFont> {
    sizes.entry(px).or_insert_with(|| BitmapFont::load(file, px)).as_ref()
}

/// The fonts in use: definitions, loaded faces and the glyph atlas.
pub struct Fonts {
    pub table: FontTable,
    loader: FontLoader,
    faces: Vec<Option<Face>>,
    face_index: HashMap<&'static str, u16>,
    pub atlas: GlyphAtlas,
}

impl Fonts {
    /// `loader` reads a file from `UI/Fonts/` by file name (`"segoeui.ttf"`).
    pub fn new(table: FontTable, loader: impl Fn(&str) -> Option<Vec<u8>> + 'static) -> Self {
        Self {
            table,
            loader: Box::new(loader),
            faces: Vec::new(),
            face_index: HashMap::new(),
            atlas: GlyphAtlas::new(2048, 2048),
        }
    }

    fn face(&mut self, def: &FontDef) -> Option<u16> {
        let file = face_file(&def.face, def.bold, def.italic);
        if let Some(&i) = self.face_index.get(file) {
            return self.faces[i as usize].is_some().then_some(i);
        }
        let true_type = |file: &str| {
            (self.loader)(file).and_then(|bytes| {
                TrueType::new(bytes).map_err(|e| log::warn!(target: "ui", "font {file}: {e}")).ok()
            })
        };
        let font = if file == COURIER_FILE {
            let system = (self.loader)(file).filter(|bytes| BitmapFont::load(bytes, 16).is_some());
            system.map(|bytes| Face::Bitmap(bytes, HashMap::new())).or_else(|| true_type("segoeui.ttf").map(Face::Cells))
        } else {
            true_type(file).map(Face::TrueType)
        };
        if font.is_none() {
            log::warn!(target: "ui", "font file {file} unavailable");
        }
        let i = self.faces.len() as u16;
        self.faces.push(font);
        self.face_index.insert(file, i);
        self.faces[i as usize].is_some().then_some(i)
    }

    /// (ascent, descent as a positive number, line height) in pixels, all whole. The line height is their
    /// sum, without the external leading (font `+0x34`, measured). **PROVISIONAL**: that the one the UI code reads
    /// (`+0x5c`) is the same.
    pub fn line_metrics(&mut self, def: &FontDef) -> (f32, f32, f32) {
        let px = def.pixel_size();
        let face = self.face(def).and_then(|i| self.faces[i as usize].as_mut());
        match face.and_then(|f| f.metrics(px as u16)) {
            Some(m) => (m.ascent, m.descent, (m.ascent + m.descent).max(1.0)),
            None => (px * 0.8, px * 0.2, px * 1.2),
        }
    }

    fn glyph(&mut self, face: u16, def: &FontDef, ch: char) -> Option<GlyphEntry> {
        let px = def.pixel_size() as u16;
        let slanted = slanted(face_file(&def.face, def.bold, def.italic), def.italic);
        let key = GlyphKey { face, px, ch, slanted };
        if let Some(e) = self.atlas.entries.get(&key) {
            return Some(*e);
        }
        let g = self.faces[face as usize].as_mut()?.glyph(px, ch, slanted)?;
        let (x, y) = if g.coverage.is_empty() {
            (0, 0)
        } else {
            self.atlas.insert(g.width, g.height, &g.coverage)?
        };
        let entry = GlyphEntry {
            x,
            y,
            w: g.width as u16,
            h: g.height as u16,
            left: g.left as f32,
            top: g.top as f32,
            advance: g.advance,
        };
        self.atlas.entries.insert(key, entry);
        Some(entry)
    }

    /// Lay out styled runs. With `wrap_width`, lines break by the client's rules ([`break_lines`]), like
    /// `DT_WORDBREAK`. `\n` always breaks.
    pub fn layout(&mut self, runs: &[(&str, &TextStyle)], wrap_width: Option<f32>) -> Layout {
        self.layout_spaced(runs, wrap_width, 0.0)
    }

    /// [`layout`](Self::layout) with `spacing` pixels more below each line.
    pub(crate) fn layout_spaced(
        &mut self,
        runs: &[(&str, &TextStyle)],
        wrap_width: Option<f32>,
        spacing: f32,
    ) -> Layout {
        // Resolve faces and glyphs first.
        let mut styles = Vec::new();
        let (mut chars, mut advances, mut glyphs) = (Vec::new(), Vec::new(), Vec::new());
        for (si, (text, style)) in runs.iter().enumerate() {
            let face = self.face(&style.font);
            styles.push((style.color, style.font.shadow, style.font.outline, self.line_metrics(&style.font)));
            let mut skipping = false;
            for ch in text.chars() {
                // FUN_1402bb1f0 leaves out what is between 0x1c and the next `;`.
                if skipping || ch == '\u{1c}' {
                    skipping = ch != ';';
                    continue;
                }
                // It gives control characters, tabs included, no width and draws nothing for them.
                let glyph = face.filter(|_| !ch.is_control()).and_then(|f| self.glyph(f, &style.font, ch));
                chars.push(ch);
                advances.push(glyph.map_or(0.0, |g| g.advance));
                glyphs.push((glyph.filter(|g| g.w > 0), si));
            }
        }

        // Place lines: each line's height is its tallest style's.
        let default_metrics = runs.first().map_or((10.0, 3.0, 13.0), |(_, s)| self.line_metrics(&s.font));
        let mut out = Layout::default();
        let mut top = 0.0f32;
        for (li, line) in break_lines(&chars, &mut advances, wrap_width).into_iter().enumerate() {
            let (ascent, line_height) = glyphs[line.start..line.end]
                .iter()
                .map(|&(_, si)| (styles[si].3.0, styles[si].3.2))
                .reduce(|(a, h), (ascent, height)| (a.max(ascent), h.max(height)))
                .unwrap_or((default_metrics.0, default_metrics.2));
            let mut pen = 0.0f32;
            for i in line.start..line.end {
                let (glyph, si) = glyphs[i];
                if let Some(glyph) = glyph {
                    let (color, shadow, outline, _) = styles[si];
                    out.glyphs.push(PlacedGlyph {
                        x: pen,
                        baseline: top + ascent,
                        glyph,
                        color,
                        shadow,
                        outline,
                        line: li,
                    });
                }
                pen += advances[i];
            }
            out.line_widths.push(line.width);
            out.width = out.width.max(line.width);
            top += line_height + spacing;
            out.last_line_height = line_height + spacing;
        }
        out.height = top;
        out
    }

    /// The layout of an edit box's text: a `\n` at the end gives one more line, where the caret goes.
    pub(crate) fn layout_edit(&mut self, text: &str, style: &TextStyle, wrap_width: Option<f32>) -> Layout {
        let mut layout = self.layout(&[(text, style)], wrap_width);
        if text.ends_with('\n') {
            layout.line_widths.push(0.0);
            layout.height += self.line_metrics(&style.font).2;
        }
        layout
    }

    /// Where the caret after `before` stands in an edit box's text: its line and its x there. Unlike a line's width,
    /// it counts the spaces at the end.
    pub(crate) fn caret(&mut self, before: &str, style: &TextStyle, wrap_width: Option<f32>) -> (usize, f32) {
        let layout = self.layout_edit(before, style, wrap_width);
        let width = layout.line_widths.last().copied().unwrap_or(0.0);
        let spaces = before.chars().rev().take_while(|c| *c == ' ').count() as f32;
        let space = self.space_width(&style.font);
        let x = (width + spaces * space).min(wrap_width.map_or(f32::INFINITY, f32::ceil));
        (layout.line_widths.len().saturating_sub(1), x)
    }

    /// The width of a space, which at the end of a line has none.
    pub fn space_width(&mut self, def: &FontDef) -> f32 {
        self.face(def).and_then(|f| self.glyph(f, def, ' ')).map_or(0.0, |g| g.advance)
    }

    /// Width and height of `text` in `font` on one line. Blanks at the end take no width.
    pub fn measure(&mut self, text: &str, font: &str) -> (f32, f32) {
        let style = TextStyle {
            font: self.table.resolve(font),
            color: Color::WHITE,
        };
        let l = self.layout(&[(text, &style)], None);
        (l.width, l.height)
    }
}

/// A line of a text: its characters and its width without the blanks at its end.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Line {
    start: usize,
    end: usize,
    width: f32,
}

/// Whether a character is blank to the line breaker: Uniscribe's `fWhiteSpace`, and the control characters
/// `FUN_1402bb1f0` adds to it. A no-break space is not.
fn is_blank(ch: char) -> bool {
    ch.is_control() || matches!(ch, ' ' | '\u{2000}'..='\u{2006}' | '\u{2008}'..='\u{200b}' | '\u{3000}')
}

/// Whether a line may break before `chars[i]` (`FUN_1402bb1f0`): after a blank, and after a hyphen between two
/// characters that are neither hyphens nor blanks. **PROVISIONAL**: the few pairs of punctuation marks
/// `ScriptBreak` also breaks between are left out.
fn can_break_before(chars: &[char], i: usize) -> bool {
    if i == 0 || is_blank(chars[i]) {
        return false;
    }
    is_blank(chars[i - 1]) || (i >= 2 && chars[i - 1] == '-' && chars[i] != '-')
}

/// Break a text into lines as `FUN_1402b98b0` does. A line ends after `\n` and, with `wrap`, before the word that
/// does not fit whole; a word wider than a line breaks where it reaches the edge. Blanks stay on the line they
/// follow, squeezed (in `advances`) into what is left of it.
fn break_lines(chars: &[char], advances: &mut [f32], wrap: Option<f32>) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut finish = |advances: &mut [f32], start: usize, end: usize| {
        // FUN_1402ba4f0: the blanks at the end take no width.
        let blanks = chars[start..end].iter().rev().take_while(|c| is_blank(**c)).count();
        advances[end - blanks..end].fill(0.0);
        lines.push(Line { start, end, width: advances[start..end].iter().sum() });
    };
    // The client compares with the rect's width rounded up.
    let wrap = wrap.map(f32::ceil).filter(|w| *w > 0.0);
    let full = |x: f32| wrap.is_some_and(|w| x > w);
    let mut start = 0;
    // The last place to break the line, and the pen there.
    let (mut word, mut word_x) = (0, 0.0);
    let mut x = 0.0f32;
    for i in 0..chars.len() {
        if can_break_before(chars, i) {
            (word, word_x) = (i, x);
        }
        if chars[i] == '\n' {
            finish(advances, start, i + 1);
            (start, word, word_x, x) = (i + 1, i + 1, 0.0, 0.0);
        } else if is_blank(chars[i]) {
            if let Some(wrap) = wrap {
                if x >= wrap {
                    finish(advances, start, i);
                    (start, word, word_x, x) = (i, i, 0.0, 0.0);
                }
                advances[i] = advances[i].min(wrap - x);
            }
            x += advances[i];
        } else {
            if full(x + advances[i]) {
                if full(x - word_x + advances[i]) {
                    finish(advances, start, i);
                    (start, word, x) = (i, i, 0.0);
                } else {
                    finish(advances, start, word);
                    (start, x) = (word, x - word_x);
                }
                word_x = 0.0;
            }
            x += advances[i];
        }
    }
    // Nothing follows a `\n` at the end. The client gives an empty text no line either; here it has one, for the caret.
    if start < chars.len() || chars.is_empty() {
        finish(advances, start, chars.len());
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    const FONTS: &str = r#"<?xml version="1.0" ?>
<Fonts>
    <Font Name="Default" Face="Segoe UI" Size="10" GfxFont_3D="0" GfxFont_Bold="0" GfxFont_Italic="0" GfxFont_Shadow="1" GfxFont_Outline="0"/> <!--comment-->
    <Font Name="CRB_Header14" Face="Cube Offc Cond" Size="14" GfxFont_Shadow="1"/>
    <Font Name="CRB_Interface11_BO" Face="Segoe UI Semibold" Size="11" GfxFont_Outline="1"/>
	<Alias Name="CRB_HeaderLarge" Font="CRB_Header14"/>
	<Alias Name="Chain" Font="CRB_HeaderLarge"/>
</Fonts>"#;

    #[test]
    fn aliases_and_fallback() {
        let mut t = FontTable::default();
        assert_eq!(t.load_xml(FONTS).unwrap(), 5);
        let h = t.resolve("crb_headerlarge");
        assert_eq!((h.face.as_str(), h.size), ("Cube Offc Cond", 14.0));
        assert_eq!(t.resolve("Chain").name, "CRB_Header14");
        assert!(t.resolve("CRB_Interface11_BO").outline);
        assert_eq!(t.resolve("Missing").name, "Default");
        assert_eq!(face_file("Segoe UI Semibold", false, false), "seguisb.ttf");
        assert_eq!(face_file("Cube Offc Cond", false, false), "CubeOffcCond.ttf");
    }

    #[test]
    fn layout_without_font_files_wraps_nothing_but_counts_lines() {
        // No loader data: glyphs are absent but newlines still make lines.
        let mut fonts = Fonts::new(FontTable::default(), |_| None);
        let style = TextStyle {
            font: fonts.table.resolve("Default"),
            color: Color::WHITE,
        };
        let l = fonts.layout(&[("a\nb\nc", &style)], Some(100.0));
        assert_eq!(l.line_widths.len(), 3);
        assert!(l.height > 0.0);
    }

    /// Break `text`, every character 10 wide: the lines with their widths.
    fn broken(text: &str, wrap: f32) -> Vec<(String, f32)> {
        let chars: Vec<char> = text.chars().collect();
        let mut advances: Vec<f32> = chars.iter().map(|c| if c.is_control() { 0.0 } else { 10.0 }).collect();
        let lines = break_lines(&chars, &mut advances, Some(wrap));
        lines.iter().map(|l| (chars[l.start..l.end].iter().collect(), l.width)).collect()
    }

    fn lines(of: &[(&str, f32)]) -> Vec<(String, f32)> {
        of.iter().map(|&(t, w)| (t.to_owned(), w)).collect()
    }

    #[test]
    fn breaks_before_the_word_that_does_not_fit() {
        assert_eq!(broken("aaa bbb cc", 75.0), lines(&[("aaa bbb ", 70.0), ("cc", 20.0)]));
        assert_eq!(broken("aaa bbb", 69.0), lines(&[("aaa ", 30.0), ("bbb", 30.0)]));
        // The width is rounded up.
        assert_eq!(broken("aaa bbb", 69.1), lines(&[("aaa bbb", 70.0)]));
        // A no-break space keeps its words together.
        assert_eq!(broken("a b\u{a0}c", 40.0), lines(&[("a ", 10.0), ("b\u{a0}c", 30.0)]));
    }

    #[test]
    fn spaces_never_start_a_line_the_text_reaches_the_edge_of() {
        // They stay behind the word, squeezed into what is left, until the line is full.
        assert_eq!(broken("aaa    b", 45.0), lines(&[("aaa  ", 30.0), ("  b", 30.0)]));
        assert_eq!(broken("aaaa b", 40.0), lines(&[("aaaa", 40.0), (" b", 20.0)]));
    }

    #[test]
    fn a_word_wider_than_the_line_breaks_inside() {
        assert_eq!(broken("aaaaa", 30.0), lines(&[("aaa", 30.0), ("aa", 20.0)]));
        // It fills up the line it starts on first.
        assert_eq!(broken("b aaaaa", 40.0), lines(&[("b ", 10.0), ("aaaa", 40.0), ("a", 10.0)]));
    }

    #[test]
    fn breaks_after_a_hyphen_between_words() {
        assert_eq!(broken("aa-bb", 40.0), lines(&[("aa-", 30.0), ("bb", 20.0)]));
        assert_eq!(broken("-aaa", 30.0), lines(&[("-aa", 30.0), ("a", 10.0)]), "not at the start");
        assert_eq!(broken("a a--b", 50.0), lines(&[("a a--", 50.0), ("b", 10.0)]));
        assert_eq!(broken("a/bb", 30.0), lines(&[("a/b", 30.0), ("b", 10.0)]), "nor after a slash");
    }

    #[test]
    fn a_newline_ends_its_line() {
        assert_eq!(broken("a\n\nb\n", 50.0), lines(&[("a\n", 10.0), ("\n", 0.0), ("b\n", 10.0)]));
        assert_eq!(broken("", 50.0), lines(&[("", 0.0)]));
    }

    /// The font `Courier` at 12 points: 9x16 cells, `A` full and `B` empty.
    fn courier() -> (Fonts, TextStyle) {
        let mut table = FontTable::default();
        table.load_xml(r#"<Fonts><Font Name="C" Face="Courier" Size="12"/></Fonts>"#).unwrap();
        let fonts = Fonts::new(table, |file| (file == COURIER_FILE).then(|| crate::glyph::tests::fon(&[13, 16, 20])));
        let style = TextStyle { font: fonts.table.resolve("C"), color: Color::WHITE };
        (fonts, style)
    }

    #[test]
    fn places_glyphs_by_whole_advances_and_the_ascent() {
        let (mut fonts, style) = courier();
        assert_eq!(fonts.line_metrics(&style.font), (13.0, 3.0, 16.0));
        // The tab has no width and draws nothing.
        let l = fonts.layout(&[("A\tA\nA", &style)], None);
        let at: Vec<_> = l.glyphs.iter().map(|g| (g.x, g.baseline, g.line)).collect();
        assert_eq!(at, [(0.0, 13.0, 0), (9.0, 13.0, 0), (0.0, 29.0, 1)]);
        assert_eq!((l.line_widths, l.width, l.height), (vec![18.0, 9.0], 18.0, 32.0));
        assert_eq!(fonts.layout_spaced(&[("A\nA", &style)], None, 1.0).height, 34.0);
    }

    #[test]
    fn leaves_out_what_a_control_mark_hides() {
        let (mut fonts, style) = courier();
        assert_eq!(fonts.layout(&[("A\u{1c}AA;A", &style)], None).width, 18.0);
    }

    #[test]
    fn the_caret_counts_spaces_at_the_end() {
        // The font has no space: its default character's width stands for it.
        let (mut fonts, style) = courier();
        assert_eq!(fonts.measure("A  ", "C").0, 9.0);
        assert_eq!(fonts.caret("A  ", &style, None), (0, 27.0));
        assert_eq!(fonts.caret("A\n", &style, None), (1, 0.0));
    }

    #[test]
    fn atlas_packs_and_resets() {
        let mut a = GlyphAtlas::new(16, 16);
        let g0 = a.generation();
        let p = a.insert(4, 4, &[255; 16]).unwrap();
        assert_eq!(p, (4, 0));
        assert!(a.insert(20, 2, &[0; 40]).is_none());
        for _ in 0..8 {
            a.insert(6, 6, &[1; 36]);
        }
        assert!(a.generation() > g0, "atlas reset when full");
    }
}
