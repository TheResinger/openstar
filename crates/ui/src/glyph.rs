//! Glyphs as Windows' GDI makes them for the client: whole-pixel advances, line metrics and `ClearType` coverage.
//!
//! The client draws text with a GDI font (Uniscribe over a `CLEARTYPE_QUALITY` `HFONT`) and keeps one coverage value
//! per pixel. This does the same without GDI, so that it looks the same on every system
//! (`spec/rules/text-layout.md` §2, §3):
//! - an advance is the width the font's own instructions give the glyph at the pixel size, a whole number of pixels;
//! - ascent and descent come from the `VDMX` table, else from `usWinAscent` / `usWinDescent` rounded;
//! - a glyph is hinted, sampled six times across each pixel and once down it, and `ClearType`'s contrast is applied;
//! - an italic font whose face has no italic cut is slanted ([`SLANT`]).
//!
//! **PROVISIONAL**: a glyph with horizontal instructions is stretched to its whole-pixel advance, which is close to
//! what GDI draws but not the same: a stem's edge can be up to a third of a pixel off.

use std::collections::HashMap;

use skrifa::outline::{
    DrawSettings, Engine, HintingInstance, HintingOptions, OutlineGlyph, OutlinePen, SmoothMode, Target,
};
use skrifa::raw::TableProvider;
use skrifa::{FontRef, GlyphId, MetadataProvider, prelude::LocationRef, prelude::Size};

/// GDI's `tmAscent` and `tmDescent`, in pixels; together its `tmHeight`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineMetrics {
    pub ascent: f32,
    pub descent: f32,
}

/// A rasterised glyph: `left` is its first column from the pen, `top` its first row above the baseline.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Bitmap {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
    pub coverage: Vec<u8>,
    pub advance: f32,
}

/// Horizontal samples per pixel.
const SAMPLES: i32 = 6;
/// How far an italic made from an upright face leans, across per pixel of height above the baseline: the sine of 20
/// degrees (measured on GDI's glyphs of the game's `ErasMediumBold.ttf` at 21 to 45 pixels, 0.338 to 0.344).
const SLANT: f32 = 0.342;
/// The coverage of a pixel with 0..=6 samples inside, at Windows' default `ClearType` contrast: `(n / 6) ^ (1 / 1.2)`.
const CONTRAST: [u8; 7] = [0, 57, 102, 143, 182, 219, 255];

/// A TrueType face.
pub struct TrueType {
    data: Vec<u8>,
    sizes: HashMap<u16, Option<Hinters>>,
}

/// The two ways a glyph's instructions are run at one size.
struct Hinters {
    /// As for a black and white glyph: gives the advance.
    mono: HintingInstance,
    /// As for `ClearType`: gives the shape.
    smooth: HintingInstance,
}

impl TrueType {
    pub fn new(data: Vec<u8>) -> Result<Self, String> {
        let font = FontRef::new(&data).map_err(|e| e.to_string())?;
        font.head().map_err(|e| e.to_string())?;
        Ok(Self { data, sizes: HashMap::new() })
    }

    pub fn metrics(&self, px: u16) -> Option<LineMetrics> {
        let font = FontRef::new(&self.data).ok()?;
        let os2 = font.os2().ok()?;
        let scale = f32::from(px) / f32::from(font.head().ok()?.units_per_em());
        let round = |v: f32| (v * scale + 0.5).floor();
        let (ascent, descent) = (f32::from(os2.us_win_ascent()), f32::from(os2.us_win_descent()));
        let table = font.table_data(skrifa::Tag::new(b"VDMX"));
        let (ascent, descent) = table
            .and_then(|t| vdmx(t.as_bytes(), px))
            .map_or((round(ascent), round(descent)), |(a, d)| (f32::from(a), f32::from(d)));
        Some(LineMetrics { ascent, descent })
    }

    /// The glyph of `ch`, leaning over the same advance when `slanted`.
    pub fn glyph(&mut self, px: u16, ch: char, slanted: bool) -> Option<Bitmap> {
        let font = FontRef::new(&self.data).ok()?;
        let outlines = font.outline_glyphs();
        let size = Size::new(f32::from(px));
        let hinters = self
            .sizes
            .entry(px)
            .or_insert_with(|| {
                let hinter = |target| {
                    let options = HintingOptions { engine: Engine::Interpreter, target };
                    HintingInstance::new(&outlines, size, LocationRef::default(), options)
                };
                let smooth = Target::Smooth {
                    mode: SmoothMode::Lcd,
                    symmetric_rendering: false,
                    preserve_linear_metrics: false,
                };
                Some(Hinters { mono: hinter(Target::Mono).ok()?, smooth: hinter(smooth).ok()? })
            })
            .as_ref();
        let id = font.charmap().map(ch).unwrap_or(GlyphId::NOTDEF);
        let linear = font.glyph_metrics(size, LocationRef::default()).advance_width(id).unwrap_or(0.0);
        let outline = outlines.get(id)?;
        let draw = |hinter: Option<&HintingInstance>| -> Option<(Shape, Option<f32>)> {
            let mut shape = Shape::default();
            let settings = match hinter {
                Some(h) => DrawSettings::hinted(h, false),
                None => DrawSettings::unhinted(size, LocationRef::default()),
            };
            let metrics = OutlineGlyph::draw(&outline, settings, &mut shape).ok()?;
            Some((shape, metrics.advance_width))
        };
        let mono = draw(hinters.map(|h| &h.mono));
        let advance = mono.as_ref().and_then(|m| m.1).unwrap_or(linear).round();
        let (mut shape, _) = draw(hinters.map(|h| &h.smooth)).or_else(|| draw(None))?;
        let moved = mono.is_some_and(|(m, _)| m.differs_across(&shape));
        if moved && linear > 0.0 && advance > 0.0 {
            shape.stretch(advance / linear);
        }
        if slanted {
            shape.slant();
        }
        Some(shape.rasterize(advance))
    }
}

/// The ascent and descent the `VDMX` table gives a square-pixel display at `px` pixels per em.
fn vdmx(table: &[u8], px: u16) -> Option<(i16, i16)> {
    let u16_at = |at: usize| Some(u16::from_be_bytes(table.get(at..at + 2)?.try_into().ok()?));
    let ratios = usize::from(u16_at(4)?);
    let group = (0..ratios).find_map(|i| {
        let r = table.get(6 + i * 4 + 1..6 + i * 4 + 4)?;
        let square = r == [0, 0, 0] || (r[0] == 1 && r[1] <= 1 && r[2] >= 1);
        square.then(|| u16_at(6 + ratios * 4 + i * 2)).flatten()
    })?;
    let group = usize::from(group);
    let rows = usize::from(u16_at(group)?);
    (0..rows).map(|i| group + 4 + i * 6).find(|&at| u16_at(at) == Some(px)).and_then(|at| {
        let (max, min) = (u16_at(at + 2)? as i16, u16_at(at + 4)? as i16);
        Some((max, -min))
    })
}

/// An outline in pixels, y up, its curves flattened.
#[derive(Default)]
struct Shape {
    contours: Vec<Vec<(f32, f32)>>,
}

impl OutlinePen for Shape {
    fn move_to(&mut self, x: f32, y: f32) {
        self.contours.push(vec![(x, y)]);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        if let Some(c) = self.contours.last_mut() {
            c.push((x, y));
        }
    }

    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        const STEPS: u32 = 8;
        let Some((c, (x0, y0))) = self.contours.last_mut().and_then(|c| c.last().copied().map(|p| (c, p))) else {
            return;
        };
        for i in 1..=STEPS {
            let t = i as f32 / STEPS as f32;
            let (a, b, d) = ((1.0 - t) * (1.0 - t), 2.0 * (1.0 - t) * t, t * t);
            c.push((a * x0 + b * cx + d * x, a * y0 + b * cy + d * y));
        }
    }

    /// Only PostScript outlines have cubics, and the game ships none.
    fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, x: f32, y: f32) {
        self.line_to(x, y);
    }

    fn close(&mut self) {}
}

impl Shape {
    fn points(&self) -> impl Iterator<Item = &(f32, f32)> {
        self.contours.iter().flatten()
    }

    /// Whether the two outlines of one glyph differ horizontally: its instructions move it across.
    fn differs_across(&self, other: &Self) -> bool {
        self.points().zip(other.points()).any(|(a, b)| (a.0 - b.0).abs() > 0.02)
    }

    fn stretch(&mut self, factor: f32) {
        for p in self.contours.iter_mut().flatten() {
            p.0 *= factor;
        }
    }

    /// Leans the outline to the right about the baseline.
    fn slant(&mut self) {
        for p in self.contours.iter_mut().flatten() {
            p.0 += p.1 * SLANT;
        }
    }

    fn rasterize(&self, advance: f32) -> Bitmap {
        let bounds = self.points().fold(None, |b: Option<[f32; 4]>, &(x, y)| {
            let b = b.unwrap_or([x, y, x, y]);
            Some([b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)])
        });
        let Some([x0, y0, x1, y1]) = bounds else { return Bitmap { advance, ..Bitmap::default() } };
        let (left, right) = (x0.floor() as i32, x1.ceil() as i32);
        let (bottom, top) = (y0.floor() as i32, y1.ceil() as i32);
        let (width, height) = ((right - left).max(0) as u32, (top - bottom).max(0) as u32);
        let mut coverage = Vec::with_capacity((width * height) as usize);
        let mut crossings: Vec<(f32, i32)> = Vec::new();
        for row in 0..height as i32 {
            // One sample down the pixel, at its middle.
            let y = (top - row) as f32 - 0.5;
            crossings.clear();
            for c in &self.contours {
                for (i, &a) in c.iter().enumerate() {
                    let b = c[(i + 1) % c.len()];
                    if (a.1 <= y) != (b.1 <= y) {
                        let x = a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0);
                        crossings.push((x, if b.1 > a.1 { 1 } else { -1 }));
                    }
                }
            }
            crossings.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (mut next, mut winding) = (0, 0);
            for column in 0..width as i32 {
                let mut inside = 0;
                for s in 0..SAMPLES {
                    let x = (left + column) as f32 + (s as f32 + 0.5) / SAMPLES as f32;
                    while next < crossings.len() && crossings[next].0 <= x {
                        winding += crossings[next].1;
                        next += 1;
                    }
                    inside += usize::from(winding != 0);
                }
                coverage.push(CONTRAST[inside]);
            }
        }
        Bitmap { left, top, width, height, coverage, advance }
    }
}

/// One size of a Windows bitmap font (`.fon`): the client's `Courier` is the system's (`coure.fon`), not one of the
/// game's own.
pub struct BitmapFont {
    ascent: u16,
    height: u16,
    first: u8,
    last: u8,
    default: u8,
    /// Width and column bytes (top to bottom, a byte column at a time) of each character from `first`.
    glyphs: Vec<(u16, Vec<u8>)>,
}

impl BitmapFont {
    /// The largest font in the `.fon` file that is at most `px` pixels high, else its smallest.
    pub fn load(file: &[u8], px: u16) -> Option<Self> {
        let mut fonts: Vec<Self> = font_resources(file)?.into_iter().filter_map(Self::parse).collect();
        fonts.sort_by_key(|f| f.height);
        let at = fonts.iter().rposition(|f| f.height <= px).unwrap_or(0);
        (at < fonts.len()).then(|| fonts.swap_remove(at))
    }

    /// A `FONTINFO` resource, version 2 or 3.
    fn parse(data: &[u8]) -> Option<Self> {
        let (byte, word) = (|at: usize| data.get(at).copied(), |at: usize| read_u16(data, at));
        let version = word(0)?;
        // Bit 0 of the type is a vector font.
        if !matches!(version, 0x200 | 0x300) || word(0x42)? & 1 != 0 {
            return None;
        }
        let (height, first, last) = (word(0x58)?, byte(0x5f)?, byte(0x60)?);
        let (table, entry) = if version == 0x200 { (0x76, 4) } else { (0x94, 6) };
        let glyphs = (0..=usize::from(last.checked_sub(first)?))
            .map(|i| {
                let at = table + i * entry;
                let width = word(at)?;
                let offset = if version == 0x200 { usize::from(word(at + 2)?) } else { read_u32(data, at + 2)? };
                let size = usize::from(width.div_ceil(8)) * usize::from(height);
                Some((width, data.get(offset..offset + size)?.to_vec()))
            })
            .collect::<Option<Vec<_>>>()?;
        if glyphs.is_empty() {
            return None;
        }
        Some(Self {
            ascent: word(0x4a)?,
            height,
            first,
            last,
            default: byte(0x61)?.saturating_add(first),
            glyphs,
        })
    }

    pub fn metrics(&self) -> LineMetrics {
        LineMetrics {
            ascent: f32::from(self.ascent),
            descent: f32::from(self.height) - f32::from(self.ascent),
        }
    }

    pub fn glyph(&self, ch: char) -> Bitmap {
        // The font's Windows-1252 characters are Unicode's outside 0x80..0xa0.
        let code = u8::try_from(u32::from(ch)).ok().filter(|c| (self.first..=self.last).contains(c));
        let index = usize::from(code.unwrap_or(self.default) - self.first).min(self.glyphs.len() - 1);
        let (width, columns) = &self.glyphs[index];
        let (w, h) = (usize::from(*width), usize::from(self.height));
        let coverage = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                let set = columns[x / 8 * h + y] & (0x80 >> (x % 8)) != 0;
                if set { 255 } else { 0 }
            })
            .collect();
        Bitmap {
            left: 0,
            top: i32::from(self.ascent),
            width: w as u32,
            height: h as u32,
            coverage,
            advance: f32::from(*width),
        }
    }
}

/// The font resources of a 16-bit (`NE`) module.
fn font_resources(file: &[u8]) -> Option<Vec<&[u8]>> {
    const RT_FONT: u16 = 0x8008;
    let ne = read_u32(file, 0x3c)?;
    if file.get(ne..ne + 2)? != b"NE" {
        return None;
    }
    let table = ne + usize::from(read_u16(file, ne + 0x24)?);
    let shift = u32::from(read_u16(file, table)?).min(16);
    let mut at = table + 2;
    let mut fonts = Vec::new();
    loop {
        let (kind, count) = (read_u16(file, at)?, usize::from(read_u16(file, at + 2)?));
        if kind == 0 {
            return Some(fonts);
        }
        at += 8;
        if kind == RT_FONT {
            for i in 0..count {
                let offset = usize::from(read_u16(file, at + i * 12)?) << shift;
                let length = usize::from(read_u16(file, at + i * 12 + 2)?) << shift;
                fonts.push(file.get(offset..offset + length)?);
            }
        }
        at += count * 12;
    }
}

fn read_u16(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

fn read_u32(data: &[u8], at: usize) -> Option<usize> {
    usize::try_from(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?)).ok()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn samples_six_across_and_one_down() {
        let mut s = Shape::default();
        // 1.5 pixels wide from x = 0.5, one row and a bit high: only rows whose middle is inside are drawn.
        s.move_to(0.5, 0.0);
        s.line_to(2.0, 0.0);
        s.line_to(2.0, 1.4);
        s.line_to(0.5, 1.4);
        let b = s.rasterize(3.0);
        assert_eq!((b.left, b.top, b.width, b.height, b.advance), (0, 2, 2, 2, 3.0));
        assert_eq!(b.coverage, [0, 0, 143, 255]);
        s.stretch(2.0);
        let b = s.rasterize(3.0);
        assert_eq!((b.left, b.coverage), (1, vec![0, 0, 0, 255, 255, 255]));
    }

    #[test]
    fn a_slanted_outline_leans_about_the_baseline() {
        let mut s = Shape::default();
        s.move_to(1.0, -10.0);
        s.line_to(1.0, 10.0);
        s.slant();
        let [foot, head] = s.contours[0][..] else { panic!() };
        assert!((foot.0 + 2.42).abs() < 1e-4 && (head.0 - 4.42).abs() < 1e-4, "{foot:?} {head:?}");
        assert_eq!((foot.1, head.1), (-10.0, 10.0));
    }

    #[test]
    fn a_counter_is_a_hole() {
        let mut s = Shape::default();
        let outer = [(0.0, 0.0), (0.0, 3.0), (3.0, 3.0), (3.0, 0.0)];
        let counter = [(1.0, 1.0), (2.0, 1.0), (2.0, 2.0), (1.0, 2.0)];
        for points in [outer, counter] {
            s.move_to(points[0].0, points[0].1);
            points[1..].iter().for_each(|p| s.line_to(p.0, p.1));
        }
        assert_eq!(s.rasterize(3.0).coverage, [255, 255, 255, 255, 0, 255, 255, 255, 255]);
    }

    #[test]
    fn vdmx_gives_the_square_ratio_group() {
        // Two ratios, the first for 2:1 pixels; the group of the second has rows for 12 and 13.
        let mut t = vec![0, 1, 0, 2, 0, 2, 1, 2, 1, 1, 1, 1, 1, 1, 0, 0, 0, 18];
        t.extend([0, 2, 12, 13]);
        t.extend([0, 12, 0, 12, 0xff, 0xfd]);
        t.extend([0, 13, 0, 14, 0xff, 0xfc]);
        assert_eq!(vdmx(&t, 13), Some((14, 4)));
        assert_eq!(vdmx(&t, 12), Some((12, 3)));
        assert_eq!(vdmx(&t, 14), None);
        assert_eq!(vdmx(&t[..20], 13), None);
    }

    /// A `.fon` with one 9x`height` font for each height given: `A` is a full block, `B` empty.
    pub(crate) fn fon(heights: &[u16]) -> Vec<u8> {
        let mut file = vec![0u8; 0x200];
        file[0x3c] = 0x40;
        file[0x40..0x42].copy_from_slice(b"NE");
        file[0x64] = 0x40;
        let table = 0x80;
        file[table] = 4;
        file[table + 2..table + 4].copy_from_slice(&0x8008u16.to_le_bytes());
        file[table + 4] = heights.len() as u8;
        for (i, &h) in heights.iter().enumerate() {
            let mut font = vec![0u8; 0x76 + 8];
            font[1] = 2;
            font[0x4a] = h as u8 - 3;
            font[0x58] = h as u8;
            (font[0x5f], font[0x60], font[0x61]) = (b'A', b'B', 1);
            for (c, fill) in [(0, 0xff), (1, 0)] {
                let at = font.len() as u16;
                font[0x76 + c * 4] = 9;
                font[0x76 + c * 4 + 2..0x76 + c * 4 + 4].copy_from_slice(&at.to_le_bytes());
                font.extend(vec![fill; 2 * usize::from(h)]);
            }
            font.resize(font.len().next_multiple_of(16), 0);
            let entry = table + 10 + i * 12;
            let (offset, length) = ((file.len() >> 4) as u16, (font.len() >> 4) as u16);
            file[entry..entry + 2].copy_from_slice(&offset.to_le_bytes());
            file[entry + 2..entry + 4].copy_from_slice(&length.to_le_bytes());
            file.extend(font);
        }
        file
    }

    #[test]
    fn picks_the_bitmap_font_that_fits() {
        let file = fon(&[13, 16, 20]);
        let f = BitmapFont::load(&file, 16).unwrap();
        assert_eq!(f.metrics(), LineMetrics { ascent: 13.0, descent: 3.0 });
        let a = f.glyph('A');
        assert_eq!((a.width, a.height, a.top, a.advance), (9, 16, 13, 9.0));
        assert!(a.coverage.iter().all(|&c| c == 255));
        assert_eq!(f.glyph('?'), f.glyph('B'), "the default character");
        assert_eq!(BitmapFont::load(&file, 19).unwrap().height, 16);
        assert_eq!(BitmapFont::load(&file, 5).unwrap().height, 13);
        assert!(BitmapFont::load(b"MZ", 16).is_none());
    }
}
