//! The `ZoneMapWindow` class: what it draws in its client rect. How the client's control does it is written up in
//! `spec/rules/zone-map-window.md`.
//!
//! The control keeps no map of its own: the script host (`openstar-lua`'s `zone_map`) works out each frame which
//! picture shows where, and which points and labels lie on it, and leaves them in [`ZoneMapData`]. The positions are
//! relative to the window's corner.

use std::sync::Arc;

use crate::color::Color;
use crate::draw::{DrawList, Quad, TexRef};
use crate::font::TextStyle;
use crate::geom::Rect;
use crate::render::{draw_sprite, draw_text, draw_turned};
use crate::resources::UiResources;
use crate::sprite::{Frame, MAX_LAYER_DEPTH};
use crate::tree::{TextFlags, Window, WindowId, WindowTree};

/// The side of a zone's art and of the map pixels a picture's source rect is in.
pub const MAP_SIZE: f32 = 2048.0;
/// What a label's box is wider than its text (`FUN_14052bd40`), and higher than its line.
const LABEL_MARGIN: (f32, f32) = (40.0, 15.0);
/// The label box's sprite (`+0x438`, from the constructor `FUN_140528bd0`).
pub const LABEL_BACKER: &str = "sprMap_LabelBacker";
/// The player's sprite (`+0x408`) from the constructor.
const PLAYER_ARROW: &str = "sprMap_PlayerArrow";

/// What stands left and right of a continent's art (`+0x5c0`, `+0x5f0`), from the constructor.
const CONTINENT_SIDES: [&str; 2] = ["sprMap_SuperMapEdgeLeft", "sprMap_SuperMapEdgeRight"];

/// A hex of the map: in the bounds but not in the zone, in it and unexplored, or explored (`FUN_14052d5c0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum HexState {
    Outside = 0,
    Unexplored = 1,
    Explored = 2,
}

/// The fill and the edge colour of a kind of hex, a row of the client's palette texture (`+0x598`). The edge between
/// two kinds takes the colour of the lower one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HexColors {
    pub fill: Color,
    pub edge: Color,
}

const fn opaque(r: u8, g: u8, b: u8) -> Color {
    Color { r: r as f32 / 255.0, g: g as f32 / 255.0, b: b as f32 / 255.0, a: 1.0 }
}

/// The colours of the three [`HexState`]s. **PROVISIONAL**: measured in a capture of the client's zone map, as the
/// function that writes the palette is not read. Dividing the shader's light and falloff out of the capture leaves
/// each fill flat to within a grey level. No explored hex's edge shows, as nothing is above it.
pub const BASE_COLORS: [HexColors; 3] = [
    HexColors { fill: opaque(38, 38, 38), edge: opaque(89, 255, 255) },
    HexColors { fill: opaque(26, 64, 64), edge: opaque(0, 0, 0) },
    HexColors { fill: Color { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }, edge: Color { r: 0.0, g: 0.0, b: 0.0, a: 0.0 } },
];

/// The overlay's colours where no type's are set. **PROVISIONAL**: in the same capture everything past the zone's
/// bounds is black, which is the overlay's row 0, what its hex texture reads out there, and no edge is drawn there.
pub const OVERLAY_DEFAULT: HexColors =
    HexColors { fill: opaque(0, 0, 0), edge: Color { r: 0.0, g: 0.0, b: 0.0, a: 0.0 } };

/// A zone's picture, as the client's `Shaders/ZoneMapPS` draws it from the zone's art, its hexes and their colours.
#[derive(Debug, Clone, PartialEq)]
pub struct MapPicture {
    /// The art, `UI/Maps/<folder>/UI_CRB_Revealed.tex`, [`MAP_SIZE`] square.
    pub art: Arc<str>,
    /// The hexes `cells` covers: `[x0, y0, x1, y1)`.
    pub bounds: [i32; 4],
    /// The world units a map pixel spans.
    pub scale: f32,
    /// The world x and z of the art's corner.
    pub origin: [f32; 2],
    /// Row by row, a hex's [`HexState`] and the overlay type that covers it, [`NO_OVERLAY`](Self::NO_OVERLAY) for
    /// none.
    pub cells: Vec<[u8; 2]>,
    /// The overlay types' colours.
    pub overlay: Vec<HexColors>,
}

impl MapPicture {
    pub const NO_OVERLAY: u8 = u8::MAX;
}

/// A point of interest: its sprite over its hotspot, and its label under the point.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MapPoint {
    pub at: (i32, i32),
    pub sprite: String,
    pub label: String,
}

/// The half side of the box an object's text is centred in when the object has no size (`FUN_140773320`).
const MARK_TEXT_BOX: f32 = 100.0;

/// An object on the map, or a region's marker (`FUN_140773320`, `FUN_140773080`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MapMark {
    pub at: (f32, f32),
    pub sprite: String,
    pub color: Color,
    /// Half the side of the square the sprite is stretched over; without it the sprite keeps its size and lies over its
    /// hotspot, or centred when that is (0, 0).
    pub half: Option<f32>,
    /// For one past the map's edge, how far its sprite is turned clockwise about its hotspot, in radians.
    pub turn: Option<f32>,
    pub text: String,
}

impl MapMark {
    /// Where the mark goes, unturned, relative to the window as `at` is; nothing without a sprite.
    pub fn rect(&self, res: &UiResources, t: f32) -> Option<Rect> {
        let (x, y) = self.at;
        if let (Some(h), None) = (self.half, self.turn) {
            return Some(Rect::new(x - h, y - h, x + h, y + h));
        }
        let r = hotspot_rect(res, &self.sprite, self.at, t)?;
        if self.turn.is_some() || (r.left, r.top) != (x, y) {
            return Some(r);
        }
        Some(r.translate(r.width() * -0.5, r.height() * -0.5))
    }
}

/// What a zone map draws, from the bottom up.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ZoneMapData {
    /// The zone's picture, where it goes and the part of it in map pixels.
    pub picture: Option<(Arc<MapPicture>, Rect, Rect)>,
    /// In the Continent mode the continent's art, where it goes and the part of it in texels.
    pub continent: Option<(Arc<str>, Rect, Rect)>,
    /// The regions' markers, then the objects.
    pub marks: Vec<MapMark>,
    pub points: Vec<MapPoint>,
    /// `ShowLabels` (`+0x530`): the points' labels show without the mouse on them.
    pub show_labels: bool,
    /// `SetLabelTextColor` (`+0x470`).
    pub label_color: Color,
    /// `SetPlayerArrowSprite` (`+0x408`).
    pub arrow_sprite: String,
    /// Where the player is and how far the arrow is turned clockwise from pointing north, in radians.
    pub arrow: Option<((i32, i32), f32)>,
}

impl ZoneMapData {
    pub fn new() -> ZoneMapData {
        ZoneMapData { label_color: Color::WHITE, arrow_sprite: PLAYER_ARROW.into(), ..Default::default() }
    }

    /// The paint (`FUN_14052bd40`), `t` seconds into the sprites' animation.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw(
        &self,
        w: &Window,
        mouse: (f32, f32),
        res: &mut UiResources,
        opacity: f32,
        t: f32,
        clip: &Rect,
        out: &mut DrawList,
    ) {
        let (dx, dy) = (w.rect.left, w.rect.top);
        let white = [1.0, 1.0, 1.0, opacity];
        if let Some((art, dst, src)) = &self.continent {
            out.raise(1);
            // As high as the art, and as wide as that makes them.
            let dst = dst.translate(dx, dy);
            for (sprite, right) in CONTINENT_SIDES.into_iter().zip([false, true]) {
                let (sw, sh) = res.sprites.cell_size(sprite).filter(|s| s.1 > 0.0).unwrap_or((0.0, 1.0));
                let wide = dst.height() / sh * sw;
                let left = if right { dst.right } else { dst.left - wide };
                let side = Rect::new(left, dst.top, left + wide, dst.bottom);
                draw_sprite(res, sprite, side, Color::WHITE, opacity, t, None, clip, out);
            }
            let tex = TexRef::Texture(art.clone());
            out.push_clipped(Quad { dst, src: *src, tile: None, tex, color: white }, clip);
        } else if let Some((picture, dst, src)) = &self.picture {
            let tex = TexRef::ZoneMap(picture.clone());
            out.push_clipped(Quad { dst: dst.translate(dx, dy), src: *src, tile: None, tex, color: white }, clip);
            out.raise(1);
        }
        out.raise(3);
        let at = |(x, y): (i32, i32)| (x as f32 + dx, y as f32 + dy);
        for m in &self.marks {
            draw_mark(w, m, res, opacity, t, clip, out);
        }
        for p in &self.points {
            let icon = hotspot_rect(res, &p.sprite, at(p.at), t);
            if let Some(dst) = icon {
                draw_sprite(res, &p.sprite, dst, Color::WHITE, opacity, t, None, clip, out);
            }
            let labelled = self.show_labels || icon.is_some_and(|r| r.contains(mouse.0, mouse.1));
            if labelled && !p.label.is_empty() {
                self.draw_label(w, &p.label, at(p.at), res, opacity, t, clip, out);
            }
        }
        if let Some((player, angle)) = self.arrow {
            out.raise(1);
            draw_sprite_turned(res, &self.arrow_sprite, at(player), Color::WHITE, angle, opacity, t, clip, out);
        }
    }

    /// A label: a box under the point, kept in the client rect, with the text in its middle.
    #[allow(clippy::too_many_arguments)]
    fn draw_label(
        &self,
        w: &Window,
        text: &str,
        at: (f32, f32),
        res: &mut UiResources,
        opacity: f32,
        t: f32,
        clip: &Rect,
        out: &mut DrawList,
    ) {
        let style = TextStyle { font: res.fonts.table.resolve(&w.font), color: self.label_color };
        let layout = res.fonts.layout(&[(text, &style)], None);
        let size = (layout.width.ceil() + LABEL_MARGIN.0, layout.height.ceil() + LABEL_MARGIN.1);
        let rect = label_rect(at, size, w.client);
        draw_sprite(res, LABEL_BACKER, rect, Color::WHITE, opacity, t, None, clip, out);
        let flags = TextFlags { center: true, vcenter: true, ..Default::default() };
        draw_text(res, &[(text, &style)], rect, flags, opacity, clip, out);
    }
}

/// Draw a mark of the map window `w`.
pub(crate) fn draw_mark(
    w: &Window,
    m: &MapMark,
    res: &mut UiResources,
    opacity: f32,
    t: f32,
    clip: &Rect,
    out: &mut DrawList,
) {
    let (x, y) = (m.at.0 + w.rect.left, m.at.1 + w.rect.top);
    if let Some(angle) = m.turn {
        draw_sprite_turned(res, &m.sprite, (x, y), m.color, angle, opacity, t, clip, out);
        return;
    }
    if let Some(dst) = m.rect(res, t) {
        draw_sprite(res, &m.sprite, dst.translate(w.rect.left, w.rect.top), m.color, opacity, t, None, clip, out);
    }
    if !m.text.is_empty() {
        let h = m.half.unwrap_or(MARK_TEXT_BOX);
        let style = TextStyle { font: res.fonts.table.resolve(&w.font), color: Color::WHITE };
        let flags = TextFlags { center: true, vcenter: true, ..Default::default() };
        draw_text(res, &[(&m.text, &style)], Rect::new(x - h, y - h, x + h, y + h), flags, opacity, clip, out);
    }
}

impl WindowTree {
    /// The zone maps shown, with every window above them.
    pub fn shown_zone_maps(&self) -> Vec<WindowId> {
        self.shown_where(|w| w.zone_map.is_some())
    }

    /// The windows `is` accepts that are shown, with every window above them.
    pub(crate) fn shown_where(&self, is: impl Fn(&Window) -> bool) -> Vec<WindowId> {
        let mut out = Vec::new();
        let mut left = self.roots();
        while let Some(id) = left.pop() {
            let Some(w) = self.get(id).filter(|w| w.shown) else { continue };
            if is(w) {
                out.push(id);
            }
            left.extend(w.children());
        }
        out
    }
}

/// A label's box: centred under the point, then moved into `client` by its right, left, bottom and top edge in turn.
fn label_rect((x, y): (f32, f32), (w, h): (f32, f32), client: Rect) -> Rect {
    let mut left = x - (w * 0.5).ceil();
    let mut top = y;
    left = left.min(client.right - w).max(client.left);
    top = top.min(client.bottom - h).max(client.top);
    Rect::new(left, top, left + w, top + h)
}

/// The frame `name` shows `t` seconds in, a composite's first layer's.
fn frame_of(res: &UiResources, name: &str, t: f32, depth: usize) -> Option<Frame> {
    let s = res.sprites.get(name)?;
    match s.frame_at(t) {
        Some(f) => Some(f.clone()),
        None if depth < MAX_LAYER_DEPTH => s.layers.iter().find_map(|l| frame_of(res, l, t, depth + 1)),
        None => None,
    }
}

/// Where `name` goes at its own size with its hotspot at `at`.
fn hotspot_rect(res: &UiResources, name: &str, at: (f32, f32), t: f32) -> Option<Rect> {
    let f = frame_of(res, name, t, 0)?;
    let (l, top) = (at.0 - f.hotspot.0, at.1 - f.hotspot.1);
    Some(Rect::new(l, top, l + f.x[5] - f.x[0], top + f.y[5] - f.y[0]))
}

/// Draw `name` at its own size with its hotspot at `at`, turned clockwise about it by `angle`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_sprite_turned(
    res: &UiResources,
    name: &str,
    at: (f32, f32),
    color: Color,
    angle: f32,
    opacity: f32,
    t: f32,
    clip: &Rect,
    out: &mut DrawList,
) {
    if let Some(dst) = hotspot_rect(res, name, at, t) {
        draw_turned(res, name, dst, color, opacity, t, at, angle, clip, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::FormDoc;
    use crate::tree::Parent;

    #[test]
    fn labels_stand_under_their_point_and_stay_in_the_map() {
        let client = Rect::new(0.0, 50.0, 400.0, 300.0);
        assert_eq!(label_rect((200.0, 100.0), (81.0, 30.0), client), Rect::new(159.0, 100.0, 240.0, 130.0));
        assert_eq!(label_rect((395.0, 290.0), (80.0, 30.0), client), Rect::new(320.0, 270.0, 400.0, 300.0));
        assert_eq!(label_rect((5.0, 20.0), (80.0, 30.0), client), Rect::new(0.0, 50.0, 80.0, 80.0));
        // One wider than the map keeps its left edge in it.
        assert_eq!(label_rect((200.0, 100.0), (500.0, 30.0), client).left, 0.0);
    }

    #[test]
    fn marks_go_by_their_size_their_hotspot_or_their_middle() {
        let mut res = UiResources::empty();
        let sheet = r#"<Sprites>
            <Sprite Name="Pin"><Frame Texture="pin.tga" x5="20" y5="30" HotspotX="10" HotspotY="30" Stretchy="1"/></Sprite>
            <Sprite Name="Dot"><Frame Texture="dot.tga" x5="20" y5="30" Stretchy="1"/></Sprite>
        </Sprites>"#;
        res.sprites.load_sheet("S", sheet, &res.colors.clone()).unwrap();
        let mark = |sprite: &str, half, turn| MapMark { at: (50.0, 60.0), sprite: sprite.into(), half, turn, ..Default::default() };
        let rect = |m: MapMark| m.rect(&res, 0.0);
        assert_eq!(rect(mark("Pin", None, None)), Some(Rect::new(40.0, 30.0, 60.0, 60.0)));
        assert_eq!(rect(mark("Dot", None, None)), Some(Rect::new(40.0, 45.0, 60.0, 75.0)));
        assert_eq!(rect(mark("Pin", Some(8.0), None)), Some(Rect::new(42.0, 52.0, 58.0, 68.0)));
        // Turned at the edge, a mark keeps its hotspot whatever its size.
        assert_eq!(rect(mark("Dot", Some(8.0), Some(1.0))), Some(Rect::new(50.0, 60.0, 70.0, 90.0)));
        assert_eq!(rect(mark("", None, None)), None);
    }

    #[test]
    fn a_zone_map_draws_its_picture_then_its_points_then_the_player() {
        let mut res = UiResources::empty();
        let sheet = r#"<Sprites>
            <Sprite Name="Tower"><Frame Texture="tower.tga" x5="64" y5="64" HotspotX="32" HotspotY="32" Stretchy="1"/></Sprite>
            <Composite Name="Arrow"><Layer Name="Base"/><Layer Name="Glow"/></Composite>
            <Sprite Name="Base"><Frame Texture="base.tga" x5="72" y5="74" HotspotX="36" HotspotY="37" Stretchy="1"/></Sprite>
            <Sprite Name="Glow"><Frame Texture="glow.tga" x5="72" y5="74" HotspotX="36" HotspotY="37" Stretchy="1"/></Sprite>
        </Sprites>"#;
        res.sprites.load_sheet("S", sheet, &res.colors.clone()).unwrap();
        let xml = r#"<Forms><Form Class="ZoneMapWindow" Name="M" Text="OK" RAnchorOffset="200" BAnchorOffset="200"/></Forms>"#;
        let mut tree = WindowTree::default();
        let id = tree.create_form(&FormDoc::parse(xml).unwrap().forms[0], Parent::Default, None, &res);
        let picture = Arc::new(MapPicture {
            art: "UI/Maps/A/UI_CRB_Revealed.tex".into(),
            bounds: [0, 0, 1, 1],
            scale: 1.0,
            origin: [0.0, 0.0],
            cells: vec![[1, MapPicture::NO_OVERLAY]],
            overlay: Vec::new(),
        });
        let full = Rect::new(0.0, 0.0, 200.0, 200.0);
        tree.get_mut(id).unwrap().zone_map = Some(ZoneMapData {
            picture: Some((picture, full, Rect::new(0.0, 0.0, MAP_SIZE, MAP_SIZE))),
            points: vec![MapPoint { at: (50, 60), sprite: "Tower".into(), label: String::new() }],
            arrow_sprite: "Arrow".into(),
            arrow: Some(((100, 100), 0.0)),
            ..ZoneMapData::new()
        });
        let mut list = DrawList::default();
        tree.draw(&mut res, &mut list);
        // The window's text ("OK" on the stock form) is not drawn.
        assert_eq!(list.quads.len(), 4, "{:?}", list.quads);
        assert!(matches!(list.quads[0].tex, TexRef::ZoneMap(_)));
        assert_eq!(list.quads[1].dst, Rect::new(18.0, 28.0, 82.0, 92.0));
        for (q, name) in list.quads[2..].iter().zip(["base.tex", "glow.tex"]) {
            assert_eq!((&q.tex, q.dst), (&TexRef::Texture(name.into()), Rect::new(64.0, 63.0, 136.0, 137.0)));
        }
    }

    #[test]
    fn a_continent_stands_between_its_sides() {
        let mut res = UiResources::empty();
        let sheet = r#"<Sprites>
            <Sprite Name="sprMap_SuperMapEdgeLeft"><Frame Texture="l.tga" x4="50" x5="50" y4="100" y5="100" Stretchy="1"/></Sprite>
            <Sprite Name="sprMap_SuperMapEdgeRight"><Frame Texture="r.tga" x4="50" x5="50" y4="100" y5="100" Stretchy="1"/></Sprite>
        </Sprites>"#;
        res.sprites.load_sheet("S", sheet, &res.colors.clone()).unwrap();
        let xml = r#"<Forms><Form Class="ZoneMapWindow" Name="M" RAnchorOffset="400" BAnchorOffset="200"/></Forms>"#;
        let mut tree = WindowTree::default();
        let id = tree.create_form(&FormDoc::parse(xml).unwrap().forms[0], Parent::Default, None, &res);
        let art = (Arc::from("c.tex"), Rect::new(100.0, 0.0, 300.0, 200.0), Rect::new(0.0, 0.0, 1000.0, 1000.0));
        tree.get_mut(id).unwrap().zone_map = Some(ZoneMapData { continent: Some(art), ..ZoneMapData::new() });
        let mut list = DrawList::default();
        tree.draw(&mut res, &mut list);
        let across: Vec<_> = list.quads.iter().map(|q| (q.dst.left, q.dst.right)).collect();
        assert_eq!(across, [(0.0, 100.0), (300.0, 400.0), (100.0, 300.0)]);
        assert!(list.quads.iter().all(|q| q.dst.height() == 200.0));
    }
}
