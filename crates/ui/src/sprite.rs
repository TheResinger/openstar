//! Sprite sheets (`<Sprites>` XML files).
//!
//! The client loads every `UI\SpriteDocs\*.xml` and `UI\Assets\Docs\Sprites\*.xml`
//! plus `UI\ClientSprites.xml` (UTF-16 path strings near 0x140a16316 in
//! `WildStar64.exe`), and addons add their own with `Apollo.LoadSprites` and
//! the `<SpriteFile>`s of their forms (`spec/rules/textures.md` §10). A sprite is
//! named `"Sheet:Name"`, where the sheet is the file's base name
//! (`BK3:btnHolo_Blue_Med` lives in `BK3.xml`) or the one it was loaded as; the forms
//! write sheet names in any case (`bk3:`, `BK3:`), so lookups ignore case.
//!
//! The element kinds:
//!
//! - `<Sprite Name Cycle><Frame Texture x0..x5 y0..y5 Stretchy Duration
//!   StartColor EndColor/>...</Sprite>`: one or more animation frames.
//! - `<AutoButton Name Texture x0..x5 y0..y5 StateBits Direction/>`: a button
//!   skin whose states are laid side by side (`Across`) or stacked (`Down`).
//!   Verified on `BK3:btnHolo_Blue_Med`: x0..x5 span 108 px, the texture is
//!   540 px wide = 5 states with StateBits 31. Each state is also a sprite of
//!   its own, `Name` + the state's name (`btnHolo_Blue_MedPressed`,
//!   FUN_1401054f0), which forms use as a `Sprite`.
//! - `<AutoIconButton Name NormalUnderIcon NormalIcon NormalOverIcon .../>`:
//!   a button whose states are up to three sprites each (FUN_140107de0);
//!   each state is a sprite `Name` + the state's name as well.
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
//! [`slice_axis`] is FUN_1400ff280.
//!
//! # Stretching and tiling
//!
//! Each piece of a `Stretchy="1"` frame is scaled into its place; a frame
//! without the attribute repeats each piece at its own size from the place's
//! top left, cutting the last tile (the byte at frame `+0x38` in
//! FUN_140100010, `spec/rules/sprites.md`). [`piece_source`] is the choice.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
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
    /// `Stretchy="1"`: the pieces are scaled into their places; otherwise they repeat ([`piece_source`]).
    pub stretchy: bool,
    /// `FlipX="1"`: turned over about the horizontal axis, top to bottom ([`mirrored`](Frame::mirrored)).
    pub flip_x: bool,
    /// `FlipY="1"`: mirrored left to right.
    pub flip_y: bool,
    pub hotspot: (f32, f32),
    /// Seconds.
    pub duration: f32,
    pub start_color: Color,
    pub end_color: Color,
}

impl Frame {
    /// Which directions the frame is mirrored in, for [`pieces`]: its columns (left to right, frame `+0x3a`) and its
    /// rows (top to bottom, `+0x39`). Which attribute is which is in `spec/rules/window-drawing.md`.
    pub fn mirrored(&self) -> (bool, bool) {
        (self.flip_y, self.flip_x)
    }

    /// The frame's colour at a progress of 0 to 1: `(end - start) * progress + start` per channel, which the client
    /// multiplies the tint by (`FUN_140100010`, frame `+0x58` and `+0x5c`).
    pub fn color_at(&self, progress: f32) -> Color {
        let (a, b) = (self.start_color, self.end_color);
        let mix = |a: f32, b: f32| (b - a) * progress + a;
        Color::rgba(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b), mix(a.a, b.a))
    }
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

/// The states' names (0x140a33098), by state bit. `Focused` has no [`ButtonState`]: no window draws it yet.
pub const STATE_NAMES: [&str; 6] = ["Normal", "Pressed", "Flyby", "PressedFlyby", "Disabled", "Focused"];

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
    /// An `<AutoIconButton>`: drawn in a button state it is the sprite `name` + [`STATE_NAMES`].
    pub icon_button: bool,
}

impl Sprite {
    /// Total length of one animation cycle in seconds.
    pub fn cycle_length(&self) -> f32 {
        self.frames.iter().map(|f| f.duration.max(0.0)).sum()
    }

    /// The frame shown `t` seconds after the animation started.
    pub fn frame_at(&self, t: f32) -> Option<&Frame> {
        self.frame_progress(t).map(|(f, _)| f)
    }

    /// The frame shown `t` seconds after the animation started and how far through it that is, 0 to 1
    /// (`FUN_140101260`, called by `FUN_1401039e0`). **PROVISIONAL**: a sprite that does not loop holds the end of its
    /// last frame; `FUN_140101260` itself is not read.
    pub fn frame_progress(&self, t: f32) -> Option<(&Frame, f32)> {
        let len = self.cycle_length();
        if len <= 0.0 {
            return self.frames.first().map(|f| (f, 0.0));
        }
        let mut t = if self.cycle { t.rem_euclid(len) } else { t.max(0.0) };
        for f in self.frames.iter().filter(|f| f.duration > 0.0) {
            if t < f.duration {
                return Some((f, t / f.duration));
            }
            t -= f.duration;
        }
        self.frames.last().map(|f| (f, 1.0))
    }

    /// The source cell for an AutoButton state: frame 0 offset by the state's
    /// index among the present states. A missing PressedFlyby is the Pressed
    /// one, any other missing state Normal (FUN_1401054f0).
    pub fn button_cell(&self, state: ButtonState) -> Option<([f32; 6], [f32; 6])> {
        self.state_cell(state as u32)
    }

    fn state_cell(&self, bit: u32) -> Option<([f32; 6], [f32; 6])> {
        let f = self.frames.first()?;
        let Some(layout) = self.button else {
            return Some((f.x, f.y));
        };
        let has = |bit: u32| layout.state_bits & (1 << bit) != 0;
        let bit = if bit == ButtonState::PressedFlyby as u32 && !has(bit) { ButtonState::Pressed as u32 } else { bit };
        let index = if has(bit) { (layout.state_bits & ((1 << bit) - 1)).count_ones() } else { 0 } as f32;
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

/// Map one axis of a 5-segment source onto `[d0, d1]` (FUN_1400ff280).
/// Segments 0, 2 and 4 take their own size, in that order, as far as there is
/// room; the rest goes to the stretching segments 1 and 3, half each when both
/// exist. With neither, the sprite does not fill the target. A `mirrored` axis
/// has the segments of the same sizes from `d0` on in the opposite order.
/// Returns `(dst_start, dst_end, src_start, src_end)` per segment, along the
/// target.
pub fn slice_axis(src: &[f32; 6], d0: f32, d1: f32, mirrored: bool) -> [(f32, f32, f32, f32); 5] {
    let seg: [f32; 5] = std::array::from_fn(|i| (src[i + 1] - src[i]).max(0.0));
    let mut left = (d1 - d0).max(0.0);
    let mut size = [0.0; 5];
    for i in [0, 2, 4] {
        size[i] = seg[i].min(left);
        left -= size[i];
    }
    (size[1], size[3]) = match (seg[1] > 0.0, seg[3] > 0.0) {
        (true, true) => (left * 0.5, left * 0.5),
        (true, false) => (left, 0.0),
        (false, true) => (0.0, left),
        (false, false) => (0.0, 0.0),
    };
    let mut out = [(0.0, 0.0, 0.0, 0.0); 5];
    let mut d = d0;
    for (i, place) in out.iter_mut().enumerate() {
        let i = if mirrored { 4 - i } else { i };
        *place = (d, d + size[i], src[i], src[i + 1]);
        d += size[i];
    }
    out
}

/// A stretched column or row one texel wide on the sprite's edge is sampled from that texel's centre outwards:
/// linear filtering would otherwise smear the texel beyond, another sprite's or empty, over half of it.
/// `BK3:UI_BK3_Metal_Framing_BlockerRight` drew grey bars so, which the client does not show.
/// **PROVISIONAL**: how the client samples is not traced; wider segments are sampled up to their edges.
fn within((d0, d1, mut s0, mut s1): (f32, f32, f32, f32), axis: &[f32; 6]) -> (f32, f32, f32, f32) {
    if s1 - s0 == 1.0 && d1 - d0 > 1.0 {
        let centre = s0 + 0.5;
        if s0 == axis[0] {
            s0 = centre;
        }
        if s1 == axis[5] {
            s1 = centre;
        }
    }
    (d0, d1, s0, s1)
}

/// The (destination, source-texel) rectangles that draw a cell into `dst`.
/// With `hollow` only the outer ring's: the cells in the first or last row or
/// column (FUN_140100010's last argument). `mirrored`: the order of the columns
/// and of the rows is reversed.
pub fn slice(x: &[f32; 6], y: &[f32; 6], dst: Rect, hollow: bool, mirrored: (bool, bool)) -> Vec<(Rect, Rect)> {
    let xs = slice_axis(x, dst.left, dst.right, mirrored.0).map(|s| within(s, x));
    let ys = slice_axis(y, dst.top, dst.bottom, mirrored.1).map(|s| within(s, y));
    let mut out = Vec::with_capacity(9);
    let outer = |i: usize| i == 0 || i == 4;
    for (row, &(dy0, dy1, sy0, sy1)) in ys.iter().enumerate() {
        if dy1 - dy0 <= 0.0 || sy1 - sy0 < 0.0 {
            continue;
        }
        for (col, &(dx0, dx1, sx0, sx1)) in xs.iter().enumerate() {
            if hollow && !outer(row) && !outer(col) {
                continue;
            }
            if dx1 - dx0 <= 0.0 || sx1 - sx0 < 0.0 {
                continue;
            }
            out.push((Rect::new(dx0, dy0, dx1, dy1), Rect::new(sx0, sy0, sx1, sy1)));
        }
    }
    out
}

/// How a piece fills its place `dst` (both from [`slice`]): the source rect mapped onto `dst` and, when the piece
/// repeats, the tile it repeats in. A frame that is not `stretchy` is drawn at its own size, so the source spans as
/// many texels as `dst` has pixels: past the piece when the place is larger, only its first part when it is smaller
/// (FUN_140100010: the piece mapped onto a rect of its own size at the place's corner, drawn over the place).
pub fn piece_source(piece: Rect, dst: Rect, stretchy: bool) -> (Rect, Option<Rect>) {
    if stretchy {
        return (piece, None);
    }
    let src = Rect::new(piece.left, piece.top, piece.left + dst.width(), piece.top + dst.height());
    let repeats = src.right > piece.right || src.bottom > piece.bottom;
    (src, repeats.then_some(piece))
}

/// The pieces of a cell drawn into `dst`: each one's place, its source rect and the tile it repeats in ([`slice`],
/// [`piece_source`]). In a `mirrored` direction (columns, rows) a piece's source rect runs from right to left / bottom
/// to top, about the piece's own centre.
///
/// The client maps a piece that is mirrored and does not stretch onto a rect of the size of the segment on the other
/// side; here it keeps its own. No stock frame is both.
pub fn pieces(
    x: &[f32; 6],
    y: &[f32; 6],
    dst: Rect,
    hollow: bool,
    stretchy: bool,
    mirrored: (bool, bool),
) -> Vec<(Rect, Rect, Option<Rect>)> {
    slice(x, y, dst, hollow, mirrored)
        .into_iter()
        .map(|(d, piece)| {
            let (mut src, tile) = piece_source(piece, d, stretchy);
            if mirrored.0 {
                let ends = piece.left + piece.right;
                (src.left, src.right) = (ends - src.left, ends - src.right);
            }
            if mirrored.1 {
                let ends = piece.top + piece.bottom;
                (src.top, src.bottom) = (ends - src.top, ends - src.bottom);
            }
            (d, src, tile)
        })
        .collect()
}

/// The one name whose own sheet's sprite is not what the client shows: the forms write the first for the dark glass over
/// the Primal Matrix, and the real client draws the second, the first being an opaque teal. **PROVISIONAL**: an exception
/// taken from a capture; the rule behind it is in what fills the client's sprite map, which is not read.
const SHOWN_AS: (&str, &str) = ("chatlogsprites:sprchatbackground", "crb_chatlogsprites:sprchatbackground");

/// All loaded sheets.
#[derive(Debug, Default)]
pub struct SpriteLibrary {
    /// Lower-case sheet name → its index in `order`.
    sheets: HashMap<String, usize>,
    /// Each sheet's lower-case sprite name → sprite, in the order the sheets were first loaded.
    order: Vec<HashMap<String, Arc<Sprite>>>,
    /// The sheets' indices in the order a file was last read into them: the last one that has a bare name wins
    /// ([`get`](Self::get)).
    read: Vec<usize>,
    /// The names the sheet file read last gives itself, which its folders' files do not take.
    named: HashSet<String>,
    /// What [`get`](Self::get) gave for each name as it was asked for, since the last sheet was read.
    found: RefCell<HashMap<String, Option<Arc<Sprite>>>>,
}

impl SpriteLibrary {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sheet `sheet`'s sprites, to read a file into: a new sheet is added after the others.
    fn sheet_mut(&mut self, sheet: &str) -> &mut HashMap<String, Arc<Sprite>> {
        self.found.get_mut().clear();
        let next = self.order.len();
        let i = *self.sheets.entry(sheet.to_ascii_lowercase()).or_insert(next);
        if i == next {
            self.order.push(HashMap::new());
        }
        self.read.retain(|&other| other != i);
        self.read.push(i);
        &mut self.order[i]
    }

    pub fn has_sheet(&self, sheet: &str) -> bool {
        self.sheets.contains_key(&sheet.to_ascii_lowercase())
    }

    pub fn sheet_count(&self) -> usize {
        self.sheets.len()
    }

    pub fn sprite_count(&self) -> usize {
        self.order.iter().map(HashMap::len).sum()
    }

    /// Parse a `<Sprites>` file as sheet `sheet`. Returns the number of
    /// sprites added and the sheet's `<Folder>` entries, which the caller
    /// expands with [`add_folder`](Self::add_folder) once it has listed their
    /// files.
    pub fn load_sheet(
        &mut self,
        sheet: &str,
        xml: &str,
        colors: &ColorTable,
    ) -> Result<LoadedSheet, roxmltree::Error> {
        self.load_sheet_with(sheet, xml, colors, &texture_path)
    }

    /// [`load_sheet`](Self::load_sheet), with `texture` telling which file a frame's `Texture` is.
    pub fn load_sheet_with(
        &mut self,
        sheet: &str,
        xml: &str,
        colors: &ColorTable,
        texture: &dyn Fn(&str) -> String,
    ) -> Result<LoadedSheet, roxmltree::Error> {
        let doc = roxmltree::Document::parse(xml.trim_start_matches('\u{feff}'))?;
        let mut map: HashMap<String, Arc<Sprite>> = HashMap::new();
        let mut loaded = LoadedSheet::default();
        // The buttons' states, added last so that a sprite the sheet names itself wins (PROVISIONAL).
        let mut states: Vec<Sprite> = Vec::new();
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
                        .filter_map(|f| parse_frame(&f, colors, texture))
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
                        icon_button: false,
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
                        // PROVISIONAL: a layer is looked up in the composite's own sheet first, then in every sheet.
                        // `CRB_ChatLogSprites` and the older `ChatLogSprites` both name
                        // `sprChatTabUnselectedOverlay`; the old one is opaque black, which the client's unselected
                        // chat tab is not. How the client orders the sheet list FUN_140106d70 walks is not
                        // confirmed.
                        .map(|l| if l.contains(':') { l.to_owned() } else { format!("{sheet}:{l}") })
                        .collect();
                    // The composite's own `Cycle` (`+0x38`) is kept, but the draw goes by each layer's: FUN_140106d70
                    // does not carry it into the sprite it builds.
                    Sprite {
                        name: name.to_owned(),
                        frames: Vec::new(),
                        cycle: node.attribute("Cycle").and_then(|v| v.trim().parse::<i32>().ok()).unwrap_or(1) != 0,
                        button: None,
                        layers,
                        icon_button: false,
                    }
                }
                // FUN_140107de0: a state's sprites are `<State>UnderIcon`, `<State>Icon` (the plain `Icon` when it
                // has none) and `<State>OverIcon`. PROVISIONAL: drawn over each other in that order.
                "AutoIconButton" => {
                    let layers = |state: &str| -> Vec<String> {
                        let attr = |part: &str| node.attribute(format!("{state}{part}").as_str()).filter(|s| !s.is_empty());
                        let icon = attr("Icon").or(node.attribute("Icon"));
                        [attr("UnderIcon"), icon, attr("OverIcon")].into_iter().flatten().map(str::to_owned).collect()
                    };
                    let composite = |name: String, layers, icon_button| Sprite {
                        name,
                        frames: Vec::new(),
                        cycle: true,
                        button: None,
                        layers,
                        icon_button,
                    };
                    for state in STATE_NAMES {
                        states.push(composite(format!("{name}{state}"), layers(state), false));
                    }
                    composite(name.to_owned(), layers(STATE_NAMES[0]), true)
                }
                "AutoButton" => {
                    // PROVISIONAL: the buttons are taken as stretching, although FUN_140104fd0 reads `Stretchy` for
                    // them and takes them not to without it. It reads both flips from `FlipX`.
                    let Some(frame) =
                        parse_frame(&node, colors, texture).map(|f| Frame { stretchy: true, flip_y: f.flip_x, ..f })
                    else {
                        continue;
                    };
                    let sprite = Sprite {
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
                        icon_button: false,
                    };
                    for (bit, state) in STATE_NAMES.iter().enumerate() {
                        let Some((x, y)) = sprite.state_cell(bit as u32) else { continue };
                        states.push(Sprite {
                            name: format!("{name}{state}"),
                            frames: vec![Frame { x, y, ..sprite.frames[0].clone() }],
                            button: None,
                            ..sprite.clone()
                        });
                    }
                    sprite
                }
                _ => continue,
            };
            map.insert(name.to_ascii_lowercase(), Arc::new(sprite));
            loaded.sprites += 1;
        }
        for s in states {
            map.entry(s.name.to_ascii_lowercase()).or_insert_with(|| Arc::new(s));
        }
        self.named = map.keys().cloned().collect();
        self.sheet_mut(sheet).extend(map);
        Ok(loaded)
    }

    /// Add one sprite per texture file of `folder` to sheet `sheet`
    /// (FUN_1401074d0, called by FUN_1401073a0 per extension): the sprite is
    /// the folder's `Name` followed by the file's name up to its first `.`
    /// (`Icon_SkillEnergy_` + `UI_srcr_shckcntrp`), drawn from
    /// `Path\<stem>` and the extension as one `Width` x `Height` frame with
    /// the folder's hotspot. `files` are the folder's file names or paths;
    /// those with one of the `extensions` count, in the order of these, a
    /// later file taking the name of an earlier one (FUN_1400fddf0). Returns
    /// the number of sprites added.
    pub fn add_folder(&mut self, sheet: &str, folder: &Folder, files: &[impl AsRef<str>], extensions: &[&str]) -> usize {
        let named = std::mem::take(&mut self.named);
        let map = self.sheet_mut(sheet);
        let (w, h) = (folder.width as f32, folder.height as f32);
        let mut n = 0;
        for (extension, file) in extensions.iter().flat_map(|e| files.iter().map(move |f| (e, f.as_ref()))) {
            let base = file.rsplit(['/', '\\']).next().unwrap_or(file);
            if !base.rsplit_once('.').is_some_and(|(_, e)| e.eq_ignore_ascii_case(extension)) {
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
                    texture: format!("{}/{stem}.{extension}", folder.path).into(),
                    x: [0.0, 0.0, w, w, w, w],
                    y: [0.0, 0.0, h, h, h, h],
                    stretchy: true,
                    flip_x: false,
                    flip_y: false,
                    hotspot: folder.hotspot,
                    duration: 1.0,
                    start_color: Color::WHITE,
                    end_color: Color::WHITE,
                }],
                cycle: true,
                button: None,
                layers: Vec::new(),
                icon_button: false,
            };
            // A sprite the sheet names itself wins over a folder file of the same name
            // (`Icon_MapNode_Map_QuestMarkerAbove` sits beside the `Icon_MapNode_` folder): the client reads a sheet's
            // folders first (FUN_1401045a0).
            let key = name.to_ascii_lowercase();
            if !named.contains(&key) {
                map.insert(key, Arc::new(sprite));
                n += 1;
            }
        }
        self.named = named;
        n
    }

    /// The sprite `"Sheet:Name"`; when there is none, or for a name with no sheet, the part after the first `:` as a
    /// bare name, as FUN_140108e80 looks a name up (`WindowTemplates.xml` names `Basekit3:btnHolo_Check`, and no
    /// `Basekit3` sheet exists).
    ///
    /// Of the sheets that have a bare name the one a file was last read into wins: the client then puts all of the
    /// sheet's sprites into its map again, over those there (FUN_140109290, FUN_1400fddf0). **PROVISIONAL**:
    /// [`SHOWN_AS`] is the one name known to be another sheet's sprite.
    pub fn get(&self, full: &str) -> Option<Arc<Sprite>> {
        if let Some(found) = self.found.borrow().get(full) {
            return found.clone();
        }
        let sprite = self.look_up(full);
        self.found.borrow_mut().insert(full.to_owned(), sprite.clone());
        sprite
    }

    fn look_up(&self, full: &str) -> Option<Arc<Sprite>> {
        let full = full.trim();
        let mut key = full.to_ascii_lowercase();
        if key == SHOWN_AS.0 && self.sheets.contains_key("crb_chatlogsprites") {
            key = SHOWN_AS.1.to_owned();
        }
        let bare = match key.split_once(':') {
            Some((sheet, name)) => {
                if let Some(s) = self.sheets.get(sheet).and_then(|&i| self.order[i].get(name)) {
                    return Some(s.clone());
                }
                name
            }
            None => &key,
        };
        self.read.iter().rev().find_map(|&i| self.order[i].get(bare).cloned())
    }

    /// The size of `name`'s first frame (an AutoButton's one state); for a composite, its first layer that
    /// has one. `None` when the sprite is unknown.
    pub fn cell_size(&self, name: &str) -> Option<(f32, f32)> {
        self.first_frame(name).map(|f| (f.x[5] - f.x[0], f.y[5] - f.y[0]))
    }

    /// The size of `name`'s largest frame, or of its layers' for a composite (`FUN_140101470`): the natural size of a
    /// scroll bar's button.
    pub fn largest_cell(&self, name: &str) -> Option<(f32, f32)> {
        self.largest_cell_at(name, 0)
    }

    fn largest_cell_at(&self, name: &str, depth: usize) -> Option<(f32, f32)> {
        let s = self.get(name)?;
        let frames = s.frames.iter().map(|f| (f.x[5] - f.x[0], f.y[5] - f.y[0]));
        let layers = s.layers.iter().filter(|_| depth < MAX_LAYER_DEPTH);
        let layers = layers.filter_map(|l| self.largest_cell_at(l, depth + 1));
        frames.chain(layers).reduce(|a, b| (a.0.max(b.0), a.1.max(b.1)))
    }

    /// `name`'s first frame; for a composite, its first layer's that has one.
    pub fn first_frame(&self, name: &str) -> Option<Frame> {
        self.first_frame_at(name, 0)
    }

    fn first_frame_at(&self, name: &str, depth: usize) -> Option<Frame> {
        let s = self.get(name)?;
        match s.frames.first() {
            Some(f) => Some(f.clone()),
            None if depth < MAX_LAYER_DEPTH => s.layers.iter().find_map(|l| self.first_frame_at(l, depth + 1)),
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

fn parse_frame(node: &roxmltree::Node, colors: &ColorTable, texture: &dyn Fn(&str) -> String) -> Option<Frame> {
    let named = node.attribute("Texture")?;
    let coord = |axis: char| -> [f32; 6] {
        std::array::from_fn(|i| {
            node.attribute(format!("{axis}{i}").as_str())
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(0.0)
        })
    };
    let color = |attr: &str| {
        node.attribute(attr)
            .and_then(|v| short_hex(v).or_else(|| colors.resolve(v)))
            .unwrap_or(Color::WHITE)
    };
    let num = |attr: &str, d: f32| {
        node.attribute(attr)
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(d)
    };
    let flag = |attr: &str| node.attribute(attr).is_some_and(|v| v.trim() == "1");
    Some(Frame {
        texture: texture(named).into(),
        x: coord('x'),
        y: coord('y'),
        // Absent on every frame that tiles: the sheets only ever write "1".
        stretchy: flag("Stretchy"),
        flip_x: flag("FlipX"),
        flip_y: flag("FlipY"),
        hotspot: (num("HotspotX", 0.0), num("HotspotY", 0.0)),
        duration: num("Duration", 1.0),
        start_color: color("StartColor"),
        end_color: color("EndColor"),
    })
}

/// A frame's colour of less than 8 hex digits: the sheets leave its leading zeros out (`0`, `affffff`), so `ffffff` is a
/// white one cannot see. They fade sprites in and out with it, from `ffffff` to `ffffffff` and back, and the client's
/// zone map does not show the glow of its player arrow in between.
fn short_hex(v: &str) -> Option<Color> {
    let v = v.trim();
    let hex = (1..8).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_hexdigit());
    hex.then(|| u32::from_str_radix(v, 16).ok().map(Color::from_argb)).flatten()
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
    fn a_name_s_own_sheet_comes_first_and_then_the_last_that_has_it() {
        let mut lib = SpriteLibrary::new();
        let frame = |texture: &str| {
            format!(r#"<Frame Texture="{texture}" x0="0" x1="4" x2="4" x3="4" x4="4" x5="4" y0="0" y1="4" y2="4" y3="4" y4="4" y5="4"/>"#)
        };
        let sheet = |texture: &str| {
            let f = frame(texture);
            format!(r#"<Sprites><Sprite Name="Back">{f}</Sprite><Sprite Name="sprChatBackground">{f}</Sprite></Sprites>"#)
        };
        let (old, new) = (sheet("old.tex"), sheet("new.tex"));
        lib.load_sheet("ChatLogSprites", &old, &ColorTable::default()).unwrap();
        lib.load_sheet("CRB_ChatLogSprites", &new, &ColorTable::default()).unwrap();
        let texture = |name: &str| lib.first_frame(name).unwrap().texture.to_string();
        assert_eq!(texture("ChatLogSprites:Back"), "old.tex");
        assert_eq!(texture("CRB_ChatLogSprites:Back"), "new.tex");
        assert_eq!(texture("Back"), "new.tex");
        assert_eq!(texture("NoSuchSheet:Back"), "new.tex");
        assert_eq!(texture("ChatLogSprites:sprChatBackground"), "new.tex", "what the real client shows");
    }

    #[test]
    fn mirrored_frames_swap_their_pieces_and_edges() {
        let mut lib = SpriteLibrary::new();
        let axes = r#"x0="0" x1="4" x2="10" x3="10" x4="10" x5="12" y0="0" y1="6" y2="6" y3="6" y4="6" y5="6""#;
        let sheet = format!(
            r#"<Sprites><Sprite Name="Down"><Frame Texture="a.tex" {axes} Stretchy="1" FlipX="1"/></Sprite>
            <Sprite Name="Left"><Frame Texture="a.tex" {axes} Stretchy="1" FlipY="1"/></Sprite>
            <Sprite Name="Tiled"><Frame Texture="a.tex" {axes} FlipY="1"/></Sprite></Sprites>"#
        );
        lib.load_sheet("S", &sheet, &ColorTable::default()).unwrap();
        let r = Rect::new;
        let draw = |name: &str, dst: Rect| {
            let f = lib.first_frame(name).unwrap();
            pieces(&f.x, &f.y, dst, false, f.stretchy, f.mirrored())
        };
        let dst = r(100.0, 0.0, 120.0, 6.0);
        assert_eq!(
            draw("S:Down", dst),
            [
                (r(100.0, 0.0, 104.0, 6.0), r(0.0, 6.0, 4.0, 0.0), None),
                (r(104.0, 0.0, 118.0, 6.0), r(4.0, 6.0, 10.0, 0.0), None),
                (r(118.0, 0.0, 120.0, 6.0), r(10.0, 6.0, 12.0, 0.0), None),
            ]
        );
        assert_eq!(
            draw("S:Left", dst),
            [
                (r(100.0, 0.0, 102.0, 6.0), r(12.0, 0.0, 10.0, 6.0), None),
                (r(102.0, 0.0, 116.0, 6.0), r(10.0, 0.0, 4.0, 6.0), None),
                (r(116.0, 0.0, 120.0, 6.0), r(4.0, 0.0, 0.0, 6.0), None),
            ]
        );
        // The middle repeats from its place's left, backwards from its own right edge.
        let tile = Some(r(4.0, 0.0, 10.0, 6.0));
        assert_eq!(draw("S:Tiled", dst)[1], (r(102.0, 0.0, 116.0, 6.0), r(10.0, 0.0, -4.0, 6.0), tile));
        // Too narrow for both ends, the first segment of the frame still keeps its size, and not the one drawn first.
        let narrow: Vec<_> = draw("S:Left", r(0.0, 0.0, 5.0, 6.0)).iter().map(|p| p.0).collect();
        assert_eq!(narrow, [r(0.0, 0.0, 1.0, 6.0), r(1.0, 0.0, 5.0, 6.0)]);
    }

    // With no segment that stretches, a mirrored frame still starts at the target's corner.
    #[test]
    fn mirrored_frames_that_do_not_fill_stay_at_the_start() {
        let axis = [0.0, 4.0, 4.0, 4.0, 4.0, 10.0];
        assert_eq!(slice_axis(&axis, 50.0, 100.0, true).map(|s| (s.0, s.1)), [(50.0, 56.0), (56.0, 56.0), (56.0, 56.0), (56.0, 56.0), (56.0, 60.0)]);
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
        let parts = slice(&f.x, &f.y, Rect::new(0.0, 0.0, 465.0, 413.0), false, (false, false));
        assert_eq!(parts.len(), 9);
        let (top_left, src) = parts[0];
        assert_eq!((top_left.width(), top_left.height()), (192.0, 156.0));
        assert_eq!(src, Rect::new(0.0, 0.0, 192.0, 156.0));
        let (mid, _) = parts[4];
        assert!((mid.height() - (413.0 - 156.0 - 158.0)).abs() < 1e-3);
    }

    #[test]
    fn fixed_centre_between_two_stretches() {
        let axis = slice_axis(&[0.0, 10.0, 12.0, 40.0, 42.0, 51.0], 0.0, 100.0, false);
        let sizes: Vec<f32> = axis.iter().map(|s| s.1 - s.0).collect();
        assert_eq!(sizes, [10.0, 26.5, 28.0, 26.5, 9.0]);
        // Smaller than the fixed parts: the first ones keep their size, the last get what is left.
        let sizes = |a: [(f32, f32, f32, f32); 5]| a.map(|s| s.1 - s.0);
        assert_eq!(sizes(slice_axis(&[0.0, 10.0, 12.0, 40.0, 42.0, 51.0], 0.0, 40.0, false)), [10.0, 0.0, 28.0, 0.0, 2.0]);
        assert_eq!(sizes(slice_axis(&[0.0, 628.0, 628.0, 628.0, 628.0, 628.0], 0.0, 314.0, false))[0], 314.0);
        // Both stretches share evenly, whatever their source sizes; with none the target is not filled.
        assert_eq!(sizes(slice_axis(&[0.0, 10.0, 30.0, 30.0, 35.0, 45.0], 0.0, 100.0, false)), [10.0, 40.0, 0.0, 40.0, 10.0]);
        assert_eq!(sizes(slice_axis(&[0.0, 10.0, 10.0, 10.0, 10.0, 20.0], 0.0, 100.0, false)), [10.0, 0.0, 0.0, 0.0, 10.0]);
    }

    #[test]
    fn magnified_edges_stay_inside_the_sprite() {
        // BlockerRight: one texel column at the sprite's left edge, stretched, then a fixed 10.
        let x = [19.0, 19.0, 20.0, 30.0, 30.0, 30.0];
        let parts = slice(&x, &[0.0, 8.0, 9.0, 19.0, 19.0, 19.0], Rect::new(0.0, 0.0, 710.0, 18.0), false, (false, false));
        assert_eq!((parts[0].1.left, parts[0].1.right), (19.5, 20.0));
        assert_eq!((parts[1].1.left, parts[1].1.right), (20.0, 30.0));
        // One texel wide and stretched, both edges its own: its centre.
        let one = [4.0, 4.0, 5.0, 5.0, 5.0, 5.0];
        let parts = slice(&one, &one, Rect::new(0.0, 0.0, 8.0, 8.0), false, (false, false));
        assert_eq!(parts, [(Rect::new(0.0, 0.0, 8.0, 8.0), Rect::new(4.5, 4.5, 4.5, 4.5))]);
    }

    #[test]
    fn hollow_slices_leave_out_the_centre() {
        let axis = [0.0, 10.0, 20.0, 20.0, 20.0, 30.0];
        let dst = Rect::new(0.0, 0.0, 100.0, 100.0);
        let centre = Rect::new(10.0, 10.0, 90.0, 90.0);
        let full = slice(&axis, &axis, dst, false, (false, false));
        let ring = slice(&axis, &axis, dst, true, (false, false));
        assert_eq!((full.len(), ring.len()), (9, 8));
        assert!(full.iter().any(|(d, _)| *d == centre));
        assert!(!ring.iter().any(|(d, _)| *d == centre));
    }

    #[test]
    fn button_states_are_sprites_of_their_own() {
        let lib = lib();
        let pressed = lib.get("PreGame:btnHolo_Blue_MedPressed").unwrap();
        assert!(pressed.button.is_none());
        assert_eq!((pressed.frames[0].x[0], pressed.frames[0].x[5]), (108.0, 216.0));
        assert_eq!(lib.get("btnHolo_Blue_MedNormal").unwrap().frames[0].x[0], 0.0);
        // No PressedFlyby in StateBits 19: the Pressed cell.
        assert_eq!(lib.get("StackedPressedFlyby").unwrap().frames[0].y[0], 20.0);
    }

    #[test]
    fn icon_buttons_layer_each_state() {
        let mut lib = SpriteLibrary::new();
        let xml = r#"<Sprites><AutoIconButton Name="Bag" Icon="Any" NormalUnderIcon="Base" NormalIcon="Box" NormalOverIcon=""
            PressedOverIcon="Click"/></Sprites>"#;
        lib.load_sheet("S", xml, &ColorTable::new()).unwrap();
        assert!(lib.get("Bag").unwrap().icon_button);
        assert_eq!(lib.get("BagNormal").unwrap().layers, ["Base", "Box"]);
        assert_eq!(lib.get("BagPressed").unwrap().layers, ["Any", "Click"]);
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
        assert_eq!(lib.add_folder("IconSprites", warrior, &files, &["tex"]), 2);
        let s = lib.get("Icon_SkillWarrior_Bulwark").unwrap();
        assert_eq!(&*s.frames[0].texture, "UI/Icon/Skill/Warrior/Bulwark.tex");
        assert_eq!(s.frames[0].x, [0.0, 0.0, 64.0, 64.0, 64.0, 64.0]);
        assert!(lib.get("IconSprites:icon_skillwarrior_atomic_slash").is_some());
        // One that was not there when it was first asked for is once its files are read.
        assert!(lib.get("Icon_MapNode_Vendor").is_none());

        assert_eq!(lib.add_folder("IconSprites", node, &["Map_Quest.tex", "Vendor.tex"], &["tex"]), 1);
        assert_eq!(&*lib.get("Icon_MapNode_Map_Quest").unwrap().frames[0].texture, "q.tex");
        assert_eq!(lib.get("Icon_MapNode_Vendor").unwrap().frames[0].hotspot, (16.0, 16.0));

        lib.add_folder("IconSprites", archetype, &["UI_CRB_Tank.tex"], &["tex"]);
        assert!(lib.get("Icon_ArchetypeUI_CRB_Tank").is_some());

        // One name in two kinds of file is the later kind's.
        let two = ["Tank.TGA", "Tank.tex", "Healer.tex", "Healer.txt"];
        lib.add_folder("IconSprites", archetype, &two, &["tex", "bmp", "tga"]);
        let texture = |name: &str| lib.first_frame(name).unwrap().texture.to_string();
        assert_eq!(texture("Icon_ArchetypeTank"), "UI/Icon/Archetype/Tank.tga");
        assert_eq!(texture("Icon_ArchetypeHealer"), "UI/Icon/Archetype/Healer.tex");
    }

    #[test]
    fn a_sheet_read_again_comes_last() {
        let mut lib = SpriteLibrary::new();
        let mut load = |sheet: &str, name: &str, texture: &str| {
            let xml = format!(r#"<Sprites><AutoButton Name="{name}" Texture="{texture}" x5="4" y5="4" StateBits="1"/></Sprites>"#);
            lib.load_sheet(sheet, &xml, &ColorTable::default()).unwrap();
        };
        load("", "Mine", "first.tex");
        load("Other", "Mine", "other.tex");
        load("", "Mine", "again.tex");
        let texture = |name: &str| lib.first_frame(name).unwrap().texture.to_string();
        assert_eq!(texture("Mine"), "again.tex");
        // So do the sprites of a button's states.
        assert_eq!(texture("MineNormal"), "again.tex");
        assert_eq!(texture("Other:Mine"), "other.tex");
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

    #[test]
    fn a_frame_fades_from_its_start_to_its_end_colour() {
        let colors = ColorTable::new();
        let mut lib = SpriteLibrary::new();
        // The daily reward's burst: a quick fade in, a slow fade out, played once.
        let frame = |start: &str, end: &str, time: &str| {
            format!(
                r#"<Frame Texture="a.tga" x0="0" x1="0" x2="8" x3="8" x4="8" x5="8" y0="0" y1="0" y2="8" y3="8" y4="8"
                   y5="8" StartColor="{start}" EndColor="{end}" Duration="{time}"/>"#
            )
        };
        let burst = frame("00ffffff", "ffffffff", "0.5") + &frame("ffffffff", "00ffffff", "2.0");
        let glow = frame("ffffff", "ffffffff", "1.0");
        let sheet = format!(
            r#"<Sprites><Sprite Name="Burst" Cycle="0">{burst}</Sprite><Sprite Name="Glow" Cycle="1">{glow}</Sprite></Sprites>"#
        );
        lib.load_sheet("Anim", &sheet, &colors).unwrap();
        let alpha = |name: &str, t: f32| {
            let sprite = lib.get(name).unwrap();
            let (f, progress) = sprite.frame_progress(t).unwrap();
            f.color_at(progress).a
        };
        let near = |a: f32, b: f32| assert!((a - b).abs() < 0.01, "{a} is not {b}");
        near(alpha("Anim:Burst", 0.0), 0.0);
        near(alpha("Anim:Burst", 0.25), 0.5);
        near(alpha("Anim:Burst", 0.5), 1.0);
        near(alpha("Anim:Burst", 1.5), 0.5);
        // Done: it stays at the end of its last frame.
        near(alpha("Anim:Burst", 60.0), 0.0);
        // A single frame fades too, and starts over when it loops.
        near(alpha("Anim:Glow", 0.25), 0.25);
        near(alpha("Anim:Glow", 1.25), 0.25);
    }
}
