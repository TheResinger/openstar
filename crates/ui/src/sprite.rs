//! Sprite sheets (`<Sprites>` XML files).
//!
//! The client loads every `UI\SpriteDocs\*.xml` and `UI\Assets\Docs\Sprites\*.xml`
//! plus `UI\ClientSprites.xml` (UTF-16 path strings near 0x140a16316 in
//! `WildStar64.exe`), and addons add their own through toc.xml
//! `<SpriteXMLFile>`. A sprite is named `"Sheet:Name"`, where the sheet is the
//! file's base name (`BK3:btnHolo_Blue_Med` lives in `BK3.xml`); the forms
//! write sheet names in any case (`bk3:`, `BK3:`), so lookups ignore case.
//!
//! The element kinds:
//!
//! - `<Sprite Name Cycle><Frame Texture x0..x5 y0..y5 Stretchy Duration
//!   StartColor EndColor/>...</Sprite>`: one or more animation frames.
//! - `<AutoButton Name Texture x0..x5 y0..y5 StateBits Direction/>`: a button
//!   skin whose states are laid side by side (`Across`) or stacked (`Down`).
//!   Verified on `BK3:btnHolo_Blue_Med`: x0..x5 span 108 px, the texture is
//!   540 px wide = 5 states with StateBits 31.
//! - `<Composite Name Cycle><Layer Name/>...</Composite>`: other sprites
//!   drawn over each other in the same rect, in order, each on its own
//!   frames at the same animation time (FUN_1401039e0 draws a sprite with no
//!   frames as its layers). Layers are bare names in any sheet
//!   (`CRB_ActionBarIconSprites:sprAS_GCD_Fill` = `sprAS_GCD_FillBase` +
//!   `sprAS_GCD_Edge`).
//! - `<Folder Name Path Width Height HotspotX HotspotY/>`: every `.tex` in
//!   `Path` is a sprite `Name` + file stem (FUN_1401070b0 parses it,
//!   FUN_1401074d0 expands it). `IconSprites.xml` names every ability, item
//!   and buff icon this way (`Spell4Base.icon` = `Icon_SkillEnergy_UI_srcr_shckcntrp`).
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
    /// A `<Composite>`'s layers: the sprites it draws in order, by name, looked up when drawn. Empty for
    /// every other sprite; a composite has no frames of its own.
    pub layers: Vec<String>,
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
    /// sprites added and the sheet's `<Folder>` entries, which the caller
    /// expands with [`add_folder`](Self::add_folder) once it has listed their
    /// files. `Composite` elements are skipped.
    pub fn load_sheet(
        &mut self,
        sheet: &str,
        xml: &str,
        colors: &ColorTable,
    ) -> Result<LoadedSheet, roxmltree::Error> {
        let doc = roxmltree::Document::parse(xml.trim_start_matches('\u{feff}'))?;
        let map = self.sheets.entry(sheet.to_ascii_lowercase()).or_default();
        let mut loaded = LoadedSheet::default();
        for node in doc.root_element().children().filter(|n| n.is_element()) {
            let Some(name) = node.attribute("Name") else {
                continue;
            };
            let sprite = match node.tag_name().name() {
                "Folder" => {
                    if let Some(folder) = parse_folder(&node, name) {
                        loaded.folders.push(folder);
                    }
                    continue;
                }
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
                        layers: Vec::new(),
                    }
                }
                // FUN_140106740: `Name`, `Cycle` (default 1) and each `<Layer Name>`, a layer naming the
                // composite itself left out. FUN_140106d70 resolves the names in every sheet, the first
                // sheet that has one winning; names not found are dropped.
                "Composite" => {
                    let layers: Vec<String> = node
                        .children()
                        .filter(|c| c.has_tag_name("Layer"))
                        .filter_map(|l| l.attribute("Name"))
                        .filter(|l| !l.is_empty() && *l != name)
                        .map(str::to_owned)
                        .collect();
                    // The composite's own `Cycle` (`+0x38`) is kept, but the draw goes by each layer's: FUN_140106d70
                    // does not carry it into the sprite it builds.
                    Sprite {
                        name: name.to_owned(),
                        frames: Vec::new(),
                        cycle: node.attribute("Cycle").and_then(|v| v.trim().parse::<i32>().ok()).unwrap_or(1) != 0,
                        button: None,
                        layers,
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
                        layers: Vec::new(),
                    }
                }
                _ => continue,
            };
            map.insert(name.to_ascii_lowercase(), Arc::new(sprite));
            loaded.sprites += 1;
        }
        Ok(loaded)
    }

    /// Add one sprite per texture file of `folder` to sheet `sheet`
    /// (FUN_1401074d0, called by FUN_1401073a0 with `tex`): the sprite is
    /// the folder's `Name` followed by the file's name up to its first `.`
    /// (`Icon_SkillEnergy_` + `UI_srcr_shckcntrp`), drawn from
    /// `Path\<stem>.tex` as one `Width` x `Height` frame with the folder's
    /// hotspot. `files` are the folder's file names or paths; only `.tex`
    /// files count (the client also globs `*.bmp` and `*.tga` for sheets in
    /// the user's Addons folder). Returns the number of sprites added.
    pub fn add_folder<'a>(&mut self, sheet: &str, folder: &Folder, files: impl IntoIterator<Item = &'a str>) -> usize {
        let map = self.sheets.entry(sheet.to_ascii_lowercase()).or_default();
        let (w, h) = (folder.width as f32, folder.height as f32);
        let mut n = 0;
        for file in files {
            let base = file.rsplit(['/', '\\']).next().unwrap_or(file);
            if !base.to_ascii_lowercase().ends_with(".tex") {
                continue;
            }
            let stem = base.split('.').next().unwrap_or(base);
            if stem.is_empty() {
                continue;
            }
            let name = format!("{}{stem}", folder.name);
            let sprite = Sprite {
                name: name.clone(),
                frames: vec![Frame {
                    texture: format!("{}/{stem}.tex", folder.path).into(),
                    x: [0.0, 0.0, w, w, w, w],
                    y: [0.0, 0.0, h, h, h, h],
                    stretchy: true,
                    hotspot: folder.hotspot,
                    duration: 1.0,
                    start_color: Color::WHITE,
                    end_color: Color::WHITE,
                }],
                cycle: true,
                button: None,
                layers: Vec::new(),
            };
            // PROVISIONAL: a sprite the sheet names itself wins over a folder file of the same name
            // (`Icon_MapNode_Map_QuestMarkerAbove` sits beside the `Icon_MapNode_` folder); the client's
            // order is not confirmed.
            if let std::collections::hash_map::Entry::Vacant(e) = map.entry(name.to_ascii_lowercase()) {
                e.insert(Arc::new(sprite));
                n += 1;
            }
        }
        n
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

    /// The size of `name`'s first frame (an AutoButton's one state); for a composite, its first layer that
    /// has one. `None` when the sprite is unknown.
    pub fn cell_size(&self, name: &str) -> Option<(f32, f32)> {
        self.cell_size_at(name, 0)
    }

    fn cell_size_at(&self, name: &str, depth: usize) -> Option<(f32, f32)> {
        let s = self.get(name)?;
        match s.frames.first() {
            Some(f) => Some((f.x[5] - f.x[0], f.y[5] - f.y[0])),
            None if depth < MAX_LAYER_DEPTH => s.layers.iter().find_map(|l| self.cell_size_at(l, depth + 1)),
            None => None,
        }
    }
}

/// How deep composites are followed into composites. The stock sheets never nest them; the limit only stops
/// a cycle (`A` layering `B` layering `A`), which the client's loader does not guard against beyond a layer
/// naming its own composite.
pub const MAX_LAYER_DEPTH: usize = 4;

/// What [`SpriteLibrary::load_sheet`] found in a sheet.
#[derive(Debug, Default)]
pub struct LoadedSheet {
    /// `<Sprite>` and `<AutoButton>` entries added.
    pub sprites: usize,
    pub folders: Vec<Folder>,
}

/// A `<Folder Name Path Width Height HotspotX HotspotY/>` entry: every
/// texture in `Path` is a sprite named `Name` + its file name
/// (`IconSprites.xml`: `Icon_SkillWarrior_` → `UI\Icon\Skill\Warrior`).
#[derive(Debug, Clone, PartialEq)]
pub struct Folder {
    /// The sprite name prefix, as written (`Icon_Archetype` has no `_`).
    pub name: String,
    /// The folder, `/`-separated.
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub hotspot: (f32, f32),
}

/// FUN_1401070b0: `Name` and `Path` are required; `Width` and `Height` are
/// 64 unless both parse; `HotspotX` / `HotspotY` default to 0.
fn parse_folder(node: &roxmltree::Node, name: &str) -> Option<Folder> {
    let path = node.attribute("Path")?.trim().replace('\\', "/").trim_end_matches('/').to_owned();
    let int = |attr: &str| node.attribute(attr).and_then(|v| v.trim().parse::<i32>().ok());
    let (width, height) = match (int("Width"), int("Height")) {
        (Some(w), Some(h)) => (w.max(0) as u32, h.max(0) as u32),
        _ => (64, 64),
    };
    Some(Folder {
        name: name.to_owned(),
        path,
        width,
        height,
        hotspot: (int("HotspotX").unwrap_or(0) as f32, int("HotspotY").unwrap_or(0) as f32),
    })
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
        assert_eq!(lib.load_sheet("PreGame", SHEET, &ColorTable::new()).unwrap().sprites, 3);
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

    // Shaped like `UI/Assets/Docs/Sprites/IconSprites.xml`.
    #[test]
    fn folders_name_a_sprite_per_texture() {
        let mut lib = SpriteLibrary::new();
        let loaded = lib
            .load_sheet(
                "IconSprites",
                r#"<Sprites>
                <Folder Name="Icon_SkillWarrior_" Path="UI\Icon\Skill\Warrior" Width="64" Height="64"/>
                <Folder Name="Icon_MapNode_" Path="UI\Icon\Map\Node" Width="32" Height="32" HotspotX="16" HotspotY="16"/>
                <Folder Name="Icon_Archetype" Path="UI\Icon\Archetype" Width="32"/>
                <Sprite Name="Icon_MapNode_Map_Quest"><Frame Texture="q.tga" x0="0" x1="0" x2="8" x3="8" x4="8" x5="8" y0="0" y1="0" y2="8" y3="8" y4="8" y5="8"/></Sprite>
            </Sprites>"#,
                &ColorTable::new(),
            )
            .unwrap();
        assert_eq!(loaded.sprites, 1);
        let [warrior, node, archetype] = &loaded.folders[..] else { panic!("{:?}", loaded.folders) };
        assert_eq!(warrior.path, "UI/Icon/Skill/Warrior");
        // Width without Height falls back to 64 x 64 (FUN_1401070b0).
        assert_eq!((archetype.width, archetype.height), (64, 64));

        let files = ["UI/Icon/Skill/Warrior/atomic_slash.tex", "UI/Icon/Skill/Warrior/Bulwark.tex", "UI/Icon/Skill/Warrior/notes.txt"];
        assert_eq!(lib.add_folder("IconSprites", warrior, files), 2);
        let s = lib.get("Icon_SkillWarrior_Bulwark").unwrap();
        assert_eq!(&*s.frames[0].texture, "UI/Icon/Skill/Warrior/Bulwark.tex");
        assert_eq!(s.frames[0].x, [0.0, 0.0, 64.0, 64.0, 64.0, 64.0]);
        assert!(lib.get("IconSprites:icon_skillwarrior_atomic_slash").is_some());

        assert_eq!(lib.add_folder("IconSprites", node, ["Map_Quest.tex", "Vendor.tex"]), 1);
        assert_eq!(&*lib.get("Icon_MapNode_Map_Quest").unwrap().frames[0].texture, "q.tex");
        assert_eq!(lib.get("Icon_MapNode_Vendor").unwrap().frames[0].hotspot, (16.0, 16.0));

        lib.add_folder("IconSprites", archetype, ["UI_CRB_Tank.tex"]);
        assert!(lib.get("Icon_ArchetypeUI_CRB_Tank").is_some());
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
