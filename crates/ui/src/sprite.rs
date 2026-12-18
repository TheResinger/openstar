//! Sprite sheets (`<Sprites>` XML files).
//!
//! The client loads every `UI\SpriteDocs\*.xml` and `UI\Assets\Docs\Sprites\*.xml`
//! plus `UI\ClientSprites.xml` (UTF-16 path strings near 0x140a16316 in
//! `WildStar64.exe`), and addons add their own through toc.xml
//! `<SpriteXMLFile>`. A sprite is named `"Sheet:Name"`, where the sheet is the
//! file's base name (`BK3:btnHolo_Blue_Med` lives in `BK3.xml`); the forms
//! write sheet names in any case (`bk3:`, `BK3:`), so lookups ignore case.
//!
//! Two element kinds matter for drawing:
//!
//! - `<Sprite Name Cycle><Frame Texture x0..x5 y0..y5 Stretchy Duration
//!   StartColor EndColor/>...</Sprite>`: one or more animation frames.
//! - `<AutoButton Name Texture x0..x5 y0..y5 StateBits Direction/>`: a button
//!   skin whose states are laid side by side (`Across`) or stacked (`Down`).
//!   Verified on `BK3:btnHolo_Blue_Med`: x0..x5 span 108 px, the texture is
//!   540 px wide = 5 states with StateBits 31.
//!
//! # Slicing
//!
//! The six coordinates per axis bound five segments. Segments 0, 2 and 4 keep
//! their size; 1 and 3 stretch. Ordinary frames have x3 = x4 = x5 (a 9-slice);
//! the general form allows a fixed centre piece between two stretching gaps
//! (`CRB_Basekit:kitBtn_Holo_IconBaseStretch`: 10 | 2 | 28 | 2 | 9).
//! **PROVISIONAL**: inferred from the data, not from the drawing code. When
//! the fixed segments are larger than the target they are scaled down
//! together; `Stretchy="0"` (tiling?) is drawn stretched.

use std::collections::HashMap;
use std::sync::Arc;

use crate::color::{Color, ColorTable};
use crate::geom::Rect;

#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    /// Archive path of the texture, `/`-separated, extension `.tex` (the
    /// sheets name `.tga`/`.bmp` sources; the archives hold `.tex`).
    pub texture: Arc<str>,
    pub x: [f32; 6],
    pub y: [f32; 6],
    pub stretchy: bool,
    pub hotspot: (f32, f32),
    /// Seconds.
    pub duration: f32,
    pub start_color: Color,
    pub end_color: Color,
}

/// How an AutoButton's states are laid out in its texture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonLayout {
    /// Which of the five states exist (bit n = [`ButtonState`] n).
    pub state_bits: u32,
    /// `Direction="Down"`: states stacked vertically; otherwise across.
    pub down: bool,
}

/// AutoButton states, in the order of the forms' text colour attributes
/// (Normal, Pressed, Flyby, PressedFlyby, Disabled). **PROVISIONAL**: the
/// order of the texture cells is assumed to match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonState {
    Normal = 0,
    Pressed = 1,
    Flyby = 2,
    PressedFlyby = 3,
    Disabled = 4,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sprite {
    pub name: String,
    pub frames: Vec<Frame>,
    /// `Cycle="1"`: the animation loops.
    pub cycle: bool,
    pub button: Option<ButtonLayout>,
}

impl Sprite {
    /// Total length of one animation cycle in seconds.
    pub fn cycle_length(&self) -> f32 {
        self.frames.iter().map(|f| f.duration.max(0.0)).sum()
    }

    /// The frame shown `t` seconds after the animation started.
    pub fn frame_at(&self, t: f32) -> Option<&Frame> {
        if self.frames.len() <= 1 {
            return self.frames.first();
        }
        let len = self.cycle_length();
        if len <= 0.0 {
            return self.frames.first();
        }
        let mut t = if self.cycle { t.rem_euclid(len) } else { t.min(len - 1e-4) };
        for f in &self.frames {
            if t < f.duration {
                return Some(f);
            }
            t -= f.duration;
        }
        self.frames.last()
    }

    /// The source cell for an AutoButton state: frame 0 offset by the state's
    /// index among the present states. Missing states fall back to Normal.
    pub fn button_cell(&self, state: ButtonState) -> Option<([f32; 6], [f32; 6])> {
        let f = self.frames.first()?;
        let Some(layout) = self.button else {
            return Some((f.x, f.y));
        };
        let bit = state as u32;
        let index = if layout.state_bits & (1 << bit) != 0 {
            (layout.state_bits & ((1 << bit) - 1)).count_ones()
        } else {
            0
        } as f32;
        let (mut x, mut y) = (f.x, f.y);
        if layout.down {
            let h = f.y[5] - f.y[0];
            y.iter_mut().for_each(|v| *v += h * index);
        } else {
            let w = f.x[5] - f.x[0];
            x.iter_mut().for_each(|v| *v += w * index);
        }
        Some((x, y))
    }
}

/// Map one axis of a 5-segment source onto `[d0, d1]`. Returns
/// `(dst_start, dst_end, src_start, src_end)` per segment.
pub fn slice_axis(src: &[f32; 6], d0: f32, d1: f32) -> [(f32, f32, f32, f32); 5] {
    let seg: [f32; 5] = std::array::from_fn(|i| (src[i + 1] - src[i]).max(0.0));
    let fixed = seg[0] + seg[2] + seg[4];
    let stretch = seg[1] + seg[3];
    let avail = (d1 - d0).max(0.0);
    let mut size = seg;
    if stretch > 0.0 && avail >= fixed {
        let extra = avail - fixed;
        size[1] = extra * seg[1] / stretch;
        size[3] = extra * seg[3] / stretch;
    } else if fixed > 0.0 {
        // Too small for the fixed parts, or nothing to stretch: scale the
        // fixed parts to fit and drop the stretch parts.
        let k = avail / fixed;
        size = [seg[0] * k, 0.0, seg[2] * k, 0.0, seg[4] * k];
    } else {
        size = [0.0, avail, 0.0, 0.0, 0.0];
    }
    let mut out = [(0.0, 0.0, 0.0, 0.0); 5];
    let mut d = d0;
    for i in 0..5 {
        out[i] = (d, d + size[i], src[i], src[i + 1]);
        d += size[i];
    }
    out
}

/// The (destination, source-texel) rectangles that draw a cell into `dst`.
pub fn slice(x: &[f32; 6], y: &[f32; 6], dst: Rect) -> Vec<(Rect, Rect)> {
    let xs = slice_axis(x, dst.left, dst.right);
    let ys = slice_axis(y, dst.top, dst.bottom);
    let mut out = Vec::with_capacity(9);
    for &(dy0, dy1, sy0, sy1) in &ys {
        if dy1 - dy0 <= 0.0 || sy1 - sy0 <= 0.0 {
            continue;
        }
        for &(dx0, dx1, sx0, sx1) in &xs {
            if dx1 - dx0 <= 0.0 || sx1 - sx0 <= 0.0 {
                continue;
            }
            out.push((Rect::new(dx0, dy0, dx1, dy1), Rect::new(sx0, sy0, sx1, sy1)));
        }
    }
    out
}

/// All loaded sheets.
#[derive(Debug, Default)]
pub struct SpriteLibrary {
    /// Lower-case sheet name → lower-case sprite name → sprite.
    sheets: HashMap<String, HashMap<String, Arc<Sprite>>>,
}

impl SpriteLibrary {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn sheet_count(&self) -> usize {
        self.sheets.len()
    }

    pub fn sprite_count(&self) -> usize {
        self.sheets.values().map(HashMap::len).sum()
    }

    /// Parse a `<Sprites>` file as sheet `sheet`. Returns the number of
    /// sprites added. Unsupported elements (`Composite`, `Folder`) are skipped.
    pub fn load_sheet(
        &mut self,
        sheet: &str,
        xml: &str,
        colors: &ColorTable,
    ) -> Result<usize, roxmltree::Error> {
        let doc = roxmltree::Document::parse(xml.trim_start_matches('\u{feff}'))?;
        let map = self.sheets.entry(sheet.to_ascii_lowercase()).or_default();
        let mut n = 0;
        for node in doc.root_element().children().filter(|n| n.is_element()) {
            let Some(name) = node.attribute("Name") else {
                continue;
            };
            let sprite = match node.tag_name().name() {
                "Sprite" => {
                    let frames: Vec<Frame> = node
                        .children()
                        .filter(|c| c.has_tag_name("Frame"))
                        .filter_map(|f| parse_frame(&f, colors))
                        .collect();
                    if frames.is_empty() {
                        continue;
                    }
                    Sprite {
                        name: name.to_owned(),
                        frames,
                        cycle: node.attribute("Cycle") != Some("0"),
                        button: None,
                    }
                }
                "AutoButton" => {
                    let Some(frame) = parse_frame(&node, colors) else {
                        continue;
                    };
                    Sprite {
                        name: name.to_owned(),
                        frames: vec![frame],
                        cycle: true,
                        button: Some(ButtonLayout {
                            state_bits: node
                                .attribute("StateBits")
                                .and_then(|v| v.trim().parse().ok())
                                .unwrap_or(1),
                            down: node.attribute("Direction") == Some("Down"),
                        }),
                    }
                }
                _ => continue,
            };
            map.insert(name.to_ascii_lowercase(), Arc::new(sprite));
            n += 1;
        }
        Ok(n)
    }

    /// Look up `"Sheet:Name"`; when that sprite is not found, the part after
    /// the first `:` as a bare name (FUN_140108e80: WindowTemplates.xml names
    /// `Basekit3:btnHolo_Check`, and no `Basekit3` sheet exists). A bare name
    /// is searched in every sheet (**PROVISIONAL**: which sheet wins when two
    /// share a name is unknown).
    pub fn get(&self, full: &str) -> Option<Arc<Sprite>> {
        let full = full.trim();
        if full.is_empty() {
            return None;
        }
        let bare = |name: &str| {
            let key = name.to_ascii_lowercase();
            self.sheets.values().find_map(|m| m.get(&key).cloned())
        };
        match full.split_once(':') {
            Some((sheet, name)) => self
                .sheets
                .get(&sheet.to_ascii_lowercase())
                .and_then(|m| m.get(&name.to_ascii_lowercase()).cloned())
                .or_else(|| bare(name)),
            None => bare(full),
        }
    }
}

fn parse_frame(node: &roxmltree::Node, colors: &ColorTable) -> Option<Frame> {
    let texture = node.attribute("Texture")?;
    let coord = |axis: char| -> [f32; 6] {
        std::array::from_fn(|i| {
            node.attribute(format!("{axis}{i}").as_str())
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(0.0)
        })
    };
    let color = |attr: &str| {
        node.attribute(attr)
            .and_then(|v| colors.resolve(v))
            .unwrap_or(Color::WHITE)
    };
    let num = |attr: &str, d: f32| {
        node.attribute(attr)
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(d)
    };
    Some(Frame {
        texture: texture_path(texture).into(),
        x: coord('x'),
        y: coord('y'),
        stretchy: node.attribute("Stretchy") != Some("0"),
        hotspot: (num("HotspotX", 0.0), num("HotspotY", 0.0)),
        duration: num("Duration", 1.0),
        start_color: color("StartColor"),
        end_color: color("EndColor"),
    })
}

/// `UI\Assets\Textures\Foo.tga` → `UI/Assets/Textures/Foo.tex`.
pub fn texture_path(p: &str) -> String {
    let p = p.trim().replace('\\', "/");
    match p.rfind('.') {
        Some(dot) if !p[dot..].contains('/') => format!("{}.tex", &p[..dot]),
        _ => format!("{p}.tex"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHEET: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Sprites>
    <Sprite Name="UI_Login_Frame" Cycle="1">
        <Frame Texture="UI\Assets\Textures\UI_Login_Input_BG.tex" x0="0" x1="192" x2="267" x3="464" x4="464" x5="464" y0="0" y1="156" y2="210" y3="368" y4="368" y5="368" Stretchy="1" HotspotX="0" HotspotY="0" Duration="1.000" StartColor="white" EndColor="white"/>
    </Sprite>
    <AutoButton Name="btnHolo_Blue_Med" Texture="UI\Assets\Textures\UI_BK3_Holo_Btn_Blue_Med.tga" x0="0" x1="20" x2="88" x3="108" x4="108" x5="108" y0="0" y1="20" y2="52" y3="52" y4="52" y5="72" Stretchy="1" StateBits="31" Direction="Across"/>
    <AutoButton Name="Stacked" Texture="a.tga" x0="0" x1="0" x2="0" x3="0" x4="0" x5="10" y0="0" y1="0" y2="0" y3="0" y4="0" y5="20" StateBits="19" Direction="Down"/>
</Sprites>"#;

    fn lib() -> SpriteLibrary {
        let mut lib = SpriteLibrary::new();
        assert_eq!(lib.load_sheet("PreGame", SHEET, &ColorTable::new()).unwrap(), 3);
        lib
    }

    #[test]
    fn lookup_ignores_case_and_converts_paths() {
        let lib = lib();
        let s = lib.get("pregame:ui_login_frame").unwrap();
        assert_eq!(&*s.frames[0].texture, "UI/Assets/Textures/UI_Login_Input_BG.tex");
        assert!(lib.get("PreGame:btnHolo_Blue_Med").unwrap().button.is_some());
        assert!(lib.get("btnHolo_Blue_Med").is_some());
        // An unknown sheet falls back to the bare name (FUN_140108e80).
        assert!(lib.get("Basekit3:btnHolo_Blue_Med").is_some());
        assert!(lib.get("PreGame:NoSuchSprite").is_none());
    }

    #[test]
    fn button_states_step_across_and_down() {
        let lib = lib();
        let b = lib.get("PreGame:btnHolo_Blue_Med").unwrap();
        let (x, _) = b.button_cell(ButtonState::Disabled).unwrap();
        assert_eq!(x[0], 432.0); // 4 * 108: the 540-px texture's last cell
        // StateBits 19 = Normal, Pressed, Disabled: Disabled is the third cell.
        let s = lib.get("PreGame:Stacked").unwrap();
        assert_eq!(s.button_cell(ButtonState::Disabled).unwrap().1[0], 40.0);
        assert_eq!(s.button_cell(ButtonState::Flyby).unwrap().1[0], 0.0);
    }

    #[test]
    fn nine_slice_keeps_corners() {
        let lib = lib();
        let f = &lib.get("PreGame:UI_Login_Frame").unwrap().frames[0];
        // The login form is 465 x 413 px: width ~fits, height stretches.
        let parts = slice(&f.x, &f.y, Rect::new(0.0, 0.0, 465.0, 413.0));
        assert_eq!(parts.len(), 9);
        let (top_left, src) = parts[0];
        assert_eq!((top_left.width(), top_left.height()), (192.0, 156.0));
        assert_eq!(src, Rect::new(0.0, 0.0, 192.0, 156.0));
        let (mid, _) = parts[4];
        assert!((mid.height() - (413.0 - 156.0 - 158.0)).abs() < 1e-3);
    }

    #[test]
    fn fixed_centre_between_two_stretches() {
        let axis = slice_axis(&[0.0, 10.0, 12.0, 40.0, 42.0, 51.0], 0.0, 100.0);
        let sizes: Vec<f32> = axis.iter().map(|s| s.1 - s.0).collect();
        assert_eq!(sizes, [10.0, 26.5, 28.0, 26.5, 9.0]);
        // Smaller than the fixed parts: everything scales down.
        let small = slice_axis(&[0.0, 628.0, 628.0, 628.0, 628.0, 628.0], 0.0, 314.0);
        assert_eq!(small[0].1 - small[0].0, 314.0);
    }

    #[test]
    fn animation_frames() {
        let colors = ColorTable::new();
        let mut lib = SpriteLibrary::new();
        lib.load_sheet(
            "Anim",
            r#"<Sprites><Sprite Name="Spin" Cycle="1">
                <Frame Texture="a.tga" x0="0" x1="0" x2="8" x3="8" x4="8" x5="8" y0="0" y1="0" y2="8" y3="8" y4="8" y5="8" Duration="0.5"/>
                <Frame Texture="b.tga" x0="0" x1="0" x2="8" x3="8" x4="8" x5="8" y0="0" y1="0" y2="8" y3="8" y4="8" y5="8" Duration="0.5"/>
            </Sprite></Sprites>"#,
            &colors,
        )
        .unwrap();
        let s = lib.get("Anim:Spin").unwrap();
        assert_eq!(&*s.frame_at(0.2).unwrap().texture, "a.tex");
        assert_eq!(&*s.frame_at(0.7).unwrap().texture, "b.tex");
        assert_eq!(&*s.frame_at(1.2).unwrap().texture, "a.tex");
    }
}
