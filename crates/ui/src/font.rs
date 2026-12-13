//! Fonts: the definitions in `UI/Assets/Docs/General/ApolloFonts.xml`, the
//! TrueType faces shipped in `UI/Fonts/`, a glyph atlas, and text layout.
//!
//! ApolloFonts.xml has `<Font Name Face Size GfxFont_Bold GfxFont_Italic
//! GfxFont_Shadow GfxFont_Outline .../>` and `<Alias Name Font/>` entries;
//! forms name either (`CRB_HeaderLarge` → alias of `CRB_Header14`).
//!
//! **PROVISIONAL** (not traced in the client):
//! - `Face` → file: by name (`Segoe UI Semibold` → `seguisb.ttf`); see
//!   [`face_file`].
//! - `Size` is in points at 96 DPI (pixel height = size × 4/3).
//! - Shadow is a 1 px down-right black copy, outline a 1 px black ring.

use std::collections::HashMap;

use crate::color::Color;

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

/// The `UI/Fonts/*.ttf` file for a face name. **PROVISIONAL** (by name).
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
        _ => match (bold, italic) {
            (true, true) => "segoeuiz.ttf",
            (true, false) => "segoeuib.ttf",
            (false, true) => "segoeuii.ttf",
            _ => "segoeui.ttf",
        },
    }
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
}

/// Reads a font file (a `.ttf` path from the font table) from the game data.
type FontLoader = Box<dyn Fn(&str) -> Option<Vec<u8>>>;

/// The fonts in use: definitions, loaded faces and the glyph atlas.
pub struct Fonts {
    pub table: FontTable,
    loader: FontLoader,
    faces: Vec<Option<fontdue::Font>>,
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
        let font = (self.loader)(file).and_then(|bytes| {
            fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default())
                .map_err(|e| log::warn!(target: "ui", "font {file}: {e}"))
                .ok()
        });
        if font.is_none() {
            log::warn!(target: "ui", "font file {file} unavailable");
        }
        let i = self.faces.len() as u16;
        self.faces.push(font);
        self.face_index.insert(file, i);
        self.faces[i as usize].is_some().then_some(i)
    }

    /// (ascent, descent as a positive number, line height) in pixels.
    pub fn line_metrics(&mut self, def: &FontDef) -> (f32, f32, f32) {
        let px = def.pixel_size();
        let Some(face) = self.face(def) else {
            return (px * 0.8, px * 0.2, px * 1.2);
        };
        match self.faces[face as usize]
            .as_ref()
            .and_then(|f| f.horizontal_line_metrics(px))
        {
            Some(m) => (
                m.ascent.ceil(),
                (-m.descent).ceil(),
                m.new_line_size.ceil().max(1.0),
            ),
            None => (px * 0.8, px * 0.2, px * 1.2),
        }
    }

    fn glyph(&mut self, face: u16, px: f32, ch: char) -> Option<GlyphEntry> {
        let key = GlyphKey {
            face,
            px: px as u16,
            ch,
        };
        if let Some(e) = self.atlas.entries.get(&key) {
            return Some(*e);
        }
        let font = self.faces[face as usize].as_ref()?;
        let (m, coverage) = font.rasterize(ch, px);
        let (x, y) = if m.width == 0 || m.height == 0 {
            (0, 0)
        } else {
            self.atlas
                .insert(m.width as u32, m.height as u32, &coverage)?
        };
        let entry = GlyphEntry {
            x,
            y,
            w: m.width as u16,
            h: m.height as u16,
            left: m.xmin as f32,
            top: (m.ymin + m.height as i32) as f32,
            advance: m.advance_width,
        };
        self.atlas.entries.insert(key, entry);
        Some(entry)
    }

    /// Lay out styled runs. With `wrap_width`, lines break at spaces (or
    /// mid-word when a word alone is too wide), like `DT_WORDBREAK`. `\n`
    /// always breaks.
    pub fn layout(&mut self, runs: &[(&str, &TextStyle)], wrap_width: Option<f32>) -> Layout {
        struct Item {
            ch: char,
            glyph: Option<GlyphEntry>,
            advance: f32,
            style: usize,
        }
        // Resolve faces and glyphs first.
        let mut styles = Vec::new();
        let mut items = Vec::new();
        for (si, (text, style)) in runs.iter().enumerate() {
            let face = self.face(&style.font);
            let px = style.font.pixel_size();
            let metrics = self.line_metrics(&style.font);
            styles.push((style.color, style.font.shadow, style.font.outline, metrics));
            let mut prev: Option<char> = None;
            for ch in text.chars() {
                let glyph = match (face, ch) {
                    (_, '\n') | (None, _) => None,
                    (Some(f), c) => self.glyph(f, px, c),
                };
                let mut advance = glyph.map_or(0.0, |g| g.advance);
                if let (Some(f), Some(p)) = (face, prev) {
                    if let Some(k) = self.faces[f as usize]
                        .as_ref()
                        .and_then(|font| font.horizontal_kern(p, ch, px))
                    {
                        advance += k;
                    }
                }
                prev = Some(ch);
                items.push(Item {
                    ch,
                    glyph,
                    advance,
                    style: si,
                });
            }
        }

        // Break into lines: indices [start, end) into `items`.
        let mut lines: Vec<(usize, usize)> = Vec::new();
        let mut start = 0;
        let mut x = 0.0f32;
        let mut last_space: Option<usize> = None;
        let mut i = 0;
        while i < items.len() {
            let it = &items[i];
            if it.ch == '\n' {
                lines.push((start, i));
                start = i + 1;
                x = 0.0;
                last_space = None;
                i += 1;
                continue;
            }
            if let Some(w) = wrap_width {
                if x + it.advance > w && i > start && it.ch != ' ' {
                    match last_space {
                        Some(s) if s > start => {
                            lines.push((start, s));
                            start = s + 1;
                        }
                        _ => {
                            lines.push((start, i));
                            start = i;
                        }
                    }
                    x = items[start..i].iter().map(|t| t.advance).sum();
                    last_space = None;
                    continue;
                }
            }
            if it.ch == ' ' {
                last_space = Some(i);
            }
            x += it.advance;
            i += 1;
        }
        lines.push((start, items.len()));

        // Place lines: each line's height is its tallest style.
        let default_metrics = runs
            .first()
            .map(|(_, s)| self.line_metrics(&s.font))
            .unwrap_or((10.0, 3.0, 13.0));
        let mut out = Layout::default();
        let mut top = 0.0f32;
        for (li, &(s, e)) in lines.iter().enumerate() {
            let slice = &items[s..e];
            let (ascent, line_h) = slice
                .iter()
                .map(|t| (styles[t.style].3 .0, styles[t.style].3 .2))
                .fold(None, |acc: Option<(f32, f32)>, (a, h)| {
                    Some(acc.map_or((a, h), |(aa, hh)| (aa.max(a), hh.max(h))))
                })
                .unwrap_or((default_metrics.0, default_metrics.2));
            let baseline = top + ascent;
            let mut pen = 0.0f32;
            // Trailing spaces do not count towards the line width.
            let visible_end = slice
                .iter()
                .rposition(|t| t.ch != ' ')
                .map_or(0, |p| p + 1);
            let mut width = 0.0f32;
            for (k, t) in slice.iter().enumerate() {
                if let Some(g) = t.glyph {
                    let (color, shadow, outline, _) = styles[t.style];
                    if g.w > 0 {
                        out.glyphs.push(PlacedGlyph {
                            x: pen,
                            baseline,
                            glyph: g,
                            color,
                            shadow,
                            outline,
                            line: li,
                        });
                    }
                }
                pen += t.advance;
                if k < visible_end {
                    width = pen;
                }
            }
            out.line_widths.push(width);
            out.width = out.width.max(width);
            top += line_h;
        }
        out.height = top;
        out
    }

    /// Width and height of `text` in `font` on one line.
    pub fn measure(&mut self, text: &str, font: &str) -> (f32, f32) {
        let style = TextStyle {
            font: self.table.resolve(font),
            color: Color::WHITE,
        };
        let l = self.layout(&[(text, &style)], None);
        (l.width, l.height)
    }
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
