//! Colours as the UI files write them: `AARRGGBB` hex (`"ff2f94ac"`), a name
//! from `UI/Assets/Docs/General/ApolloColors.xml` (`"UI_TextHoloBody"`), or a
//! built-in name (`"white"`, `"xkcdReddish"`, see [`crate::builtin_colors`]).

use std::collections::HashMap;

use crate::builtin_colors::BUILTIN_COLORS;

/// Straight (not premultiplied) RGBA in 0..1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Default for Color {
    fn default() -> Self {
        Color::WHITE
    }
}

impl Color {
    pub const WHITE: Color = Color::rgba(1.0, 1.0, 1.0, 1.0);
    pub const BLACK: Color = Color::rgba(0.0, 0.0, 0.0, 1.0);
    pub const TRANSPARENT: Color = Color::rgba(0.0, 0.0, 0.0, 0.0);

    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Color {
        Color { r, g, b, a }
    }

    /// From a packed `0xAARRGGBB`.
    pub fn from_argb(v: u32) -> Color {
        let c = |s: u32| ((v >> s) & 0xff) as f32 / 255.0;
        Color::rgba(c(16), c(8), c(0), c(24))
    }

    pub fn to_argb(self) -> u32 {
        let c = |f: f32| (f.clamp(0.0, 1.0) * 255.0).round() as u32;
        (c(self.a) << 24) | (c(self.r) << 16) | (c(self.g) << 8) | c(self.b)
    }

    /// `AARRGGBB` as 8 hex digits, optionally prefixed with `0x`.
    pub fn parse_hex(s: &str) -> Option<Color> {
        let s = s.trim();
        let s = s
            .strip_prefix("0x")
            .or_else(|| s.strip_prefix("0X"))
            .unwrap_or(s);
        if s.len() != 8 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        u32::from_str_radix(s, 16).ok().map(Color::from_argb)
    }

    pub fn to_array(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }

    pub fn with_alpha(self, a: f32) -> Color {
        Color { a, ..self }
    }

    /// Component-wise product (tinting).
    pub fn tint(self, o: Color) -> Color {
        Color::rgba(self.r * o.r, self.g * o.g, self.b * o.b, self.a * o.a)
    }
}

/// Named colours: ApolloColors.xml first, then the client's built-in table.
#[derive(Debug, Clone, Default)]
pub struct ColorTable {
    named: HashMap<String, Color>,
}

impl ColorTable {
    /// The built-in names only.
    pub fn new() -> ColorTable {
        ColorTable::default()
    }

    /// Add the `<Colors><Color Name=".." Color="AARRGGBB"/></Colors>` entries of
    /// an ApolloColors.xml. Returns how many were read.
    pub fn load_xml(&mut self, xml: &str) -> Result<usize, roxmltree::Error> {
        let doc = roxmltree::Document::parse(xml.trim_start_matches('\u{feff}'))?;
        let mut n = 0;
        for node in doc.descendants().filter(|n| n.has_tag_name("Color")) {
            let (Some(name), Some(value)) = (node.attribute("Name"), node.attribute("Color")) else {
                continue;
            };
            if let Some(c) = Color::parse_hex(value) {
                self.named.insert(name.trim().to_ascii_lowercase(), c);
                n += 1;
            }
        }
        Ok(n)
    }

    /// Resolve a colour attribute. Names are case-insensitive. A `2x:` prefix
    /// (used by a few forms, e.g. `"2x:ffffffff"`) is accepted and ignored
    /// (**PROVISIONAL**: presumably a brightness doubler; not traced).
    pub fn resolve(&self, s: &str) -> Option<Color> {
        let s = s.trim();
        let s = s.strip_prefix("2x:").unwrap_or(s);
        if s.is_empty() {
            return None;
        }
        if let Some(c) = Color::parse_hex(s) {
            return Some(c);
        }
        let key = s.to_ascii_lowercase();
        if let Some(c) = self.named.get(&key) {
            return Some(*c);
        }
        BUILTIN_COLORS
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(&key))
            .map(|&(_, v)| Color::from_argb(v))
    }

    /// The ApolloColors.xml entries (lower-cased names).
    pub fn named(&self) -> impl Iterator<Item = (&str, Color)> {
        self.named.iter().map(|(k, v)| (k.as_str(), *v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_is_argb() {
        let c = Color::parse_hex("aaffff00").unwrap(); // UI_WindowYellow
        assert_eq!(c.to_argb(), 0xaaffff00);
        assert_eq!((c.r, c.g, c.b), (1.0, 1.0, 0.0));
        assert!((c.a - 0xaa as f32 / 255.0).abs() < 1e-6);
        assert_eq!(Color::parse_hex("0xff000000"), Some(Color::BLACK));
        assert_eq!(Color::parse_hex("ffffff"), None);
    }

    #[test]
    fn names_resolve_xml_then_builtin() {
        let mut t = ColorTable::new();
        let n = t
            .load_xml(r#"<Colors><Color Name="UI_TextHoloBody" Color="ff2f94ac" /><Color Name ="UI_WindowYellow" Color="aaffff00" /></Colors>"#)
            .unwrap();
        assert_eq!(n, 2);
        assert_eq!(t.resolve("ui_textholobody").unwrap().to_argb(), 0xff2f94ac);
        assert_eq!(t.resolve("White"), Some(Color::WHITE));
        assert_eq!(t.resolve("darkgray").unwrap().to_argb(), 0xff808080);
        assert_eq!(t.resolve("xkcdYellowyGreen").unwrap().to_argb(), 0xffbff128);
        assert_eq!(t.resolve("2x:ffffffff"), Some(Color::WHITE));
        assert_eq!(t.resolve("nope"), None);
        assert_eq!(t.resolve(""), None);
    }
}
