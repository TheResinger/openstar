//! The `MiniMapWindow` class: what it draws in its client rect. How the client's control does it is written up in
//! `spec/rules/minimap-window.md`.
//!
//! The control keeps no map of its own: the script host (`openstar-lua`'s `mini_map`) leaves in [`MiniMapData`] each
//! frame where the player is, how the map is turned and which objects lie on it. Everything is in pixels from the
//! window's corner, and angles turn clockwise on the screen.

use std::sync::Arc;

use crate::color::Color;
use crate::draw::{AlphaMask, DrawList, Quad, TexRef, Transform};
use crate::geom::Rect;
use crate::render::{draw_sprite, draw_turned};
use crate::resources::UiResources;
use crate::tree::{Window, WindowId, WindowTree};
use crate::zone_map::{draw_mark, draw_sprite_turned, MapMark};

/// The world units a map tile spans, as an area does.
pub const TILE_SIZE: f32 = 512.0;
/// The tiles a world is wide and high; its middle is the corner of tile 64.
const TILES: i32 = 128;
/// The texels of a tile's side.
const TILE_TEXELS: f32 = 512.0;
/// How far inside the map's edge an object off a map that is not round is held (`FUN_1407711c0`).
pub const EDGE_MARGIN: f32 = 20.0;

/// The control's sprites, from the constructor `FUN_1406bc4a0`.
const PLAYER_MARKER: &str = "sprMM_PlayerMarker";
const CAMERA_CONE: &str = "MiniMapCameraCone";
const COMPASS: &str = "MiniMapCompass";
const COMPASS_OVERLAY: &str = "MiniMapCompassOverlay";

/// Which way is up on the map (`+0x8fc`, `MapOrientation` and `SetMapOrientation`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Orientation {
    /// Any value but the two below.
    #[default]
    North,
    /// 1: the way the player faces.
    Player,
    /// 2: the way the camera looks.
    Camera,
}

impl Orientation {
    pub fn from_int(n: i32) -> Orientation {
        match n {
            1 => Orientation::Player,
            2 => Orientation::Camera,
            _ => Orientation::North,
        }
    }
}

/// The world units a pixel spans at a zoom level, which is held to -1..1 (`FUN_1406c2020`).
pub fn zoom_scale(level: f32) -> f32 {
    2f32.powf(level.clamp(-1.0, 1.0))
}

/// The tile a world place is on (`FUN_1406bfdb0`): x to the east and z to the south.
pub fn tile_at(x: f32, z: f32) -> (i32, i32) {
    let index = |v: f32| ((v / (TILE_SIZE * TILES as f32) + 0.5) * TILES as f32).floor() as i32;
    (index(x), index(z))
}

/// Where `offset` (pixels from the middle) is held on the edge of a rect with the half sides `half`, if it is past it
/// (`FUN_1407711c0`). **PROVISIONAL**: the pseudocode limits the x by half the height, not the width.
pub fn held_in_rect((x, y): (f32, f32), (w, h): (f32, f32)) -> Option<(f32, f32)> {
    let held = |s: f32| Some((x * s, y * s));
    if y.abs() > h && (x * h / y).abs() <= w {
        return held(h / y.abs());
    }
    if x.abs() > w && (y * h / x).abs() <= h {
        return held(h / x.abs());
    }
    None
}

/// The same for an ellipse with the half axes `radii`: an offset on it or past it goes to where the line from the middle
/// meets it.
pub fn held_in_ellipse((x, y): (f32, f32), (rx, ry): (f32, f32)) -> Option<(f32, f32)> {
    if rx <= 0.0 || ry <= 0.0 {
        return Some((0.0, 0.0));
    }
    let out = (x / rx).hypot(y / ry);
    (out >= 1.0).then(|| (x / out, y / out))
}

/// Which part of the world the map shows and how.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapLayout {
    /// The window's width and height.
    pub size: (f32, f32),
    /// The player's x and z, in the middle of the map.
    pub player: (f32, f32),
    /// The world units a pixel spans ([`zoom_scale`]).
    pub scale: f32,
    /// How far the map is turned: the way that is up, which like all the client's facings grows to the west from north.
    pub turn: f32,
    /// `ItemRadius` with `CircularItems` set: objects are held in an ellipse, that part of the window's size.
    pub circle: Option<f32>,
}

impl MapLayout {
    /// The middle of the map, on whole pixels.
    pub fn centre(&self) -> (f32, f32) {
        ((self.size.0 * 0.5).floor(), (self.size.1 * 0.5).floor())
    }

    /// Where a world place goes, and for one past the map's edge the way to it, clockwise from up; it is then held on the
    /// edge (`FUN_1407711c0`).
    pub fn place(&self, x: f32, z: f32) -> ((f32, f32), Option<f32>) {
        let (cx, cy) = self.centre();
        let offset = ((x - self.player.0) / self.scale, (z - self.player.1) / self.scale);
        let (x, y) = Transform::new(1.0, self.turn, (0.0, 0.0)).apply(offset);
        let (w, h) = (self.size.0 * 0.5, self.size.1 * 0.5);
        let held = match self.circle {
            Some(r) => held_in_ellipse((x, y), (w * r, h * r)),
            None => held_in_rect((x, y), (w - EDGE_MARGIN, h - EDGE_MARGIN)),
        };
        match held {
            Some((hx, hy)) => ((cx + hx, cy + hy), Some(x.atan2(-y))),
            None => ((cx + x, cy + y), None),
        }
    }

    /// The world x and z `ClientPointToWorldLoc` gives for a pixel (`FUN_1406c2200`), which leaves out the map's turn.
    pub fn world_at(&self, px: f32, py: f32) -> (f32, f32) {
        let at = |p: f32, size: f32, player: f32| player + (p - size * 0.5) * self.scale;
        (at(px, self.size.0, self.player.0), at(py, self.size.1, self.player.1))
    }

    /// The nine tiles around the player, row by row from the north west, and where each goes before the map is turned
    /// (`FUN_1406be680`): the north west one by its corner, the others side by side with it.
    pub fn tiles(&self) -> [((i32, i32), Rect); 9] {
        let (tx, tz) = tile_at(self.player.0, self.player.1);
        let side = (TILE_SIZE / self.scale + 0.5).floor();
        let (cx, cy) = self.centre();
        let corner = |t: i32, player: f32, c: f32| {
            ((t - 1 - TILES / 2) as f32 * TILE_SIZE - player) / self.scale + c + 0.5
        };
        let (left, top) = (corner(tx, self.player.0, cx), corner(tz, self.player.1, cy));
        std::array::from_fn(|i| {
            let (x, z) = (i as i32 % 3, i as i32 / 3);
            let (l, r) = (left + side * x as f32, left + side * (x + 1) as f32);
            let (t, b) = (top + side * z as f32, top + side * (z + 1) as f32);
            ((tx + x - 1, tz + z - 1), Rect::new(l, t, r, b))
        })
    }
}

/// The texture of a tile of the map whose files are `stem` (`Map/Eastern/Eastern`): `<stem>.<zz><xx>.tex`, the name of
/// the area under it with another extension. `None` past the world's edge.
pub fn tile_texture(stem: &str, (x, z): (i32, i32)) -> Option<Arc<str>> {
    let inside = (0..TILES).contains(&x) && (0..TILES).contains(&z);
    inside.then(|| format!("{stem}.{z:02x}{x:02x}.tex").into())
}

/// What the map shows this frame.
#[derive(Debug, Clone, PartialEq)]
pub struct MiniMapView {
    pub layout: MapLayout,
    /// The way the player faces and the camera looks, from north to the west.
    pub facing: f32,
    pub camera: f32,
    /// What the tiles are multiplied by, the sky's light.
    pub tint: [f32; 3],
    /// The map's files ([`tile_texture`]); without it there are no tiles.
    pub stem: Option<Arc<str>>,
    /// The objects under the compass and those over it (`bAboveOverlay`).
    pub marks: Vec<MapMark>,
    pub marks_above: Vec<MapMark>,
}

/// A minimap's attributes and what it shows.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MiniMapData {
    /// `Mask`, the texture whose alpha cuts the map out.
    pub mask: Option<Arc<str>>,
    /// `ItemRadius` with `CircularItems` set.
    pub circle: Option<f32>,
    pub orientation: Orientation,
    /// The zoom level, -1..1 (`+0x754`).
    pub zoom: f32,
    /// Nothing without a player.
    pub view: Option<MiniMapView>,
}

impl MiniMapData {
    /// From the control's attributes (`FUN_1406bc4a0`).
    pub(crate) fn from_attrs<'a>(a: impl Fn(&str) -> Option<&'a str>) -> MiniMapData {
        let int = |k: &str| a(k).and_then(|v| v.trim().parse::<i32>().ok()).unwrap_or(0);
        let radius = a("ItemRadius").and_then(|v| v.trim().parse().ok()).unwrap_or(1.0);
        MiniMapData {
            mask: a("Mask").filter(|m| !m.is_empty()).map(|m| m.replace('\\', "/").into()),
            circle: (int("CircularItems") != 0).then_some(radius),
            orientation: Orientation::from_int(int("MapOrientation")),
            zoom: 0.0,
            view: None,
        }
    }

    /// The map pass and what goes over it (`FUN_1406be680`), `t` seconds into the sprites' animation.
    ///
    /// The client draws the map on a target of its own and cuts that out; here each thing is cut out as it is drawn,
    /// which differs only where the mask or the window is see-through and things overlap.
    pub(crate) fn draw(&self, w: &Window, res: &mut UiResources, opacity: f32, t: f32, clip: &Rect, out: &mut DrawList) {
        let Some(v) = &self.view else { return };
        let (dx, dy) = (w.rect.left, w.rect.top);
        let (cx, cy) = v.layout.centre();
        let centre = (cx + dx, cy + dy);
        out.set_alpha_mask(self.mask.clone().map(|texture| Arc::new(AlphaMask { texture, rect: w.rect })));
        let outer = out.push_transform(Transform::about(centre, v.layout.turn));
        for (tile, dst) in v.layout.tiles() {
            let dst = dst.translate(dx, dy);
            match v.stem.as_deref().and_then(|s| tile_texture(s, tile)) {
                Some(path) => {
                    let src = Rect::new(0.0, 0.0, TILE_TEXELS, TILE_TEXELS);
                    let [r, g, b] = v.tint;
                    let tex = TexRef::MapTile(path);
                    out.push_clipped(Quad { dst, src, tile: None, tex, color: [r, g, b, opacity] }, clip);
                }
                None => out.fill(dst, [0.0, 0.0, 0.0, opacity], clip),
            }
        }
        out.set_transform(outer);
        for m in &v.marks {
            draw_mark(w, m, res, opacity, t, clip, out);
        }
        let turn = v.layout.turn;
        draw_sprite_turned(res, PLAYER_MARKER, centre, Color::WHITE, turn - v.facing, opacity, t, clip, out);
        draw_sprite_turned(res, CAMERA_CONE, centre, Color::WHITE, turn - v.camera, opacity, t, clip, out);
        draw_compass(res, COMPASS, w.rect, centre, turn, opacity, t, clip, out);
        out.set_alpha_mask(None);
        draw_compass(res, COMPASS_OVERLAY, w.rect, centre, turn, opacity, t, clip, out);
        for m in &v.marks_above {
            draw_mark(w, m, res, opacity, t, clip, out);
        }
    }
}

/// A compass sprite, stretched over the window and turned with the map.
#[allow(clippy::too_many_arguments)]
fn draw_compass(
    res: &UiResources,
    name: &str,
    rect: Rect,
    centre: (f32, f32),
    turn: f32,
    opacity: f32,
    t: f32,
    clip: &Rect,
    out: &mut DrawList,
) {
    if turn == 0.0 {
        draw_sprite(res, name, rect, Color::WHITE, opacity, t, None, clip, out);
    } else {
        draw_turned(res, name, rect, Color::WHITE, opacity, t, centre, turn, clip, out);
    }
}

impl WindowTree {
    /// The minimaps shown, with every window above them.
    pub fn shown_mini_maps(&self) -> Vec<WindowId> {
        self.shown_where(|w| w.mini_map.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::FormDoc;
    use crate::tree::Parent;
    use std::f32::consts::{FRAC_PI_2, PI};

    fn layout(turn: f32, circle: Option<f32>) -> MapLayout {
        MapLayout { size: (210.0, 210.0), player: (1000.0, -2000.0), scale: 1.0, turn, circle }
    }

    fn near(a: (f32, f32), b: (f32, f32)) -> bool {
        (a.0 - b.0).abs() < 1e-2 && (a.1 - b.1).abs() < 1e-2
    }

    #[test]
    fn a_place_is_on_the_tile_of_its_area() {
        // Northern Wilds: Eastern.3548.
        assert_eq!(tile_at(4110.71, -5145.48), (0x48, 0x35));
        assert_eq!(tile_at(0.0, -0.5), (64, 63));
        assert_eq!(tile_at(512.0, 511.9), (65, 64));
        assert_eq!(tile_texture("Map/Eastern/Eastern", (0x48, 0x35)).as_deref(), Some("Map/Eastern/Eastern.3548.tex"));
        assert_eq!(tile_texture("M", (128, 0)), None);
        assert_eq!(tile_texture("M", (0, -1)), None);
    }

    #[test]
    fn the_zoom_level_doubles_and_halves_the_scale() {
        assert_eq!([-1.0, 0.0, 1.0].map(zoom_scale), [0.5, 1.0, 2.0]);
        assert_eq!([-3.0, 3.0].map(zoom_scale), [0.5, 2.0]);
    }

    #[test]
    fn nine_tiles_lie_side_by_side_around_the_player() {
        let l = MapLayout { player: (256.0, -128.0), ..layout(0.0, None) };
        let tiles = l.tiles();
        assert_eq!((tiles[0].0, tiles[4].0, tiles[5].0, tiles[8].0), ((63, 62), (64, 63), (65, 63), (65, 64)));
        // The player is half way along its own tile and three quarters down.
        assert_eq!(tiles[4].1, Rect::new(105.0 - 255.5, 105.0 - 383.5, 105.0 + 256.5, 105.0 + 128.5));
        assert_eq!((tiles[5].1.left, tiles[7].1.top), (tiles[4].1.right, tiles[4].1.bottom));
        // Zoomed out a tile takes half the pixels, a whole number of them.
        let out = MapLayout { scale: 2.0, ..l }.tiles();
        assert_eq!(out[4].1.width(), 256.0);
        assert_eq!(MapLayout { scale: 1.3, ..l }.tiles()[4].1.width(), 394.0);
    }

    #[test]
    fn the_way_that_is_up_is_up() {
        let l = layout(0.0, None);
        assert!(near(l.place(1010.0, -2020.0).0, (115.0, 85.0)));
        // Facing west (a quarter turn from north), what lies west is up and what lies north to the right.
        let west = layout(FRAC_PI_2, None);
        assert!(near(west.place(980.0, -2000.0).0, (105.0, 85.0)), "{:?}", west.place(980.0, -2000.0));
        assert!(near(west.place(1000.0, -2020.0).0, (125.0, 105.0)));
        let half = MapLayout { scale: 2.0, ..l };
        assert!(near(half.place(1010.0, -2020.0).0, (110.0, 95.0)));
    }

    #[test]
    fn round_maps_hold_what_is_past_their_edge_on_an_ellipse() {
        let l = layout(0.0, Some(0.7));
        // 105 * 0.7 = 73.5 pixels.
        assert_eq!(l.place(1073.0, -2000.0), ((178.0, 105.0), None));
        let (at, way) = l.place(1500.0, -2000.0);
        assert!(near(at, (178.5, 105.0)) && (way.unwrap() - FRAC_PI_2).abs() < 1e-4, "{at:?} {way:?}");
        let (at, way) = l.place(1000.0, -1000.0);
        assert!(near(at, (105.0, 178.5)) && (way.unwrap().abs() - PI).abs() < 1e-4, "{at:?} {way:?}");
        let (at, way) = l.place(1300.0, -2300.0);
        let d = 73.5 * 0.5f32.sqrt();
        assert!(near(at, (105.0 + d, 105.0 - d)) && (way.unwrap() - FRAC_PI_2 / 2.0).abs() < 1e-4, "{at:?} {way:?}");
        // Turned with the map: north is to the right when the map faces west.
        let (at, way) = layout(FRAC_PI_2, Some(0.7)).place(1000.0, -3000.0);
        assert!(near(at, (178.5, 105.0)) && (way.unwrap() - FRAC_PI_2).abs() < 1e-4, "{at:?} {way:?}");
        // Wider than high.
        let (rx, ry) = (100.0, 50.0);
        assert_eq!(held_in_ellipse((99.0, 0.0), (rx, ry)), None);
        assert_eq!(held_in_ellipse((0.0, 200.0), (rx, ry)), Some((0.0, 50.0)));
        let (x, y) = held_in_ellipse((300.0, 300.0), (rx, ry)).unwrap();
        assert!((x - y).abs() < 1e-3 && ((x / rx).powi(2) + (y / ry).powi(2) - 1.0).abs() < 1e-4);
    }

    #[test]
    fn square_maps_hold_it_twenty_pixels_inside() {
        let l = layout(0.0, None);
        assert_eq!(l.place(1084.0, -2000.0).1, None);
        assert!(near(l.place(1500.0, -2000.0).0, (190.0, 105.0)));
        assert!(near(l.place(1000.0, -2500.0).0, (105.0, 20.0)));
    }

    #[test]
    fn a_point_of_the_window_is_a_world_place_whatever_the_turn() {
        let l = MapLayout { scale: 2.0, ..layout(1.0, None) };
        assert_eq!(l.world_at(105.0, 105.0), (1000.0, -2000.0));
        assert_eq!(l.world_at(115.0, 95.0), (1020.0, -2020.0));
    }

    #[test]
    fn the_map_is_cut_out_by_its_mask_and_the_overlay_is_not() {
        let mut res = UiResources::empty();
        let sheet = r#"<Sprites>
            <Sprite Name="sprMM_PlayerMarker"><Frame Texture="p.tga" x5="60" y5="60" HotspotX="30" HotspotY="30" Stretchy="1"/></Sprite>
            <Sprite Name="MiniMapCompassOverlay"><Frame Texture="c.tga" x5="204" y5="204" Stretchy="1"/></Sprite>
            <Sprite Name="Dot"><Frame Texture="dot.tga" x5="10" y5="10" Stretchy="1"/></Sprite>
        </Sprites>"#;
        res.sprites.load_sheet("S", sheet, &res.colors.clone()).unwrap();
        let xml = r#"<Forms><Form Class="MiniMapWindow" Name="M" Text="OK" RAnchorOffset="210" BAnchorOffset="210"
            Mask="ui\textures\Mask.tex" CircularItems="1" ItemRadius="0.700000" MapOrientation="2"/></Forms>"#;
        let mut tree = WindowTree::default();
        let id = tree.create_form(&FormDoc::parse(xml).unwrap().forms[0], Parent::Default, None, &res);
        let m = tree.get(id).unwrap().mini_map.clone().unwrap();
        assert_eq!((m.mask.as_deref(), m.circle, m.orientation), (Some("ui/textures/Mask.tex"), Some(0.7), Orientation::Camera));
        let mut list = DrawList::default();
        tree.draw(&mut res, &mut list);
        assert!(list.quads.is_empty(), "nothing without a player, and never the window's text");

        let dot = MapMark { at: (105.0, 50.0), sprite: "Dot".into(), color: Color::WHITE, ..MapMark::default() };
        tree.get_mut(id).unwrap().mini_map.as_mut().unwrap().view = Some(MiniMapView {
            layout: layout(0.0, Some(0.7)),
            facing: FRAC_PI_2,
            camera: 0.0,
            tint: [0.5; 3],
            stem: Some("Map/E/E".into()),
            marks: vec![dot.clone()],
            marks_above: vec![dot],
        });
        tree.draw(&mut res, &mut list);
        let drawn: Vec<(String, bool)> = (0..list.quads.len())
            .map(|i| {
                let name = match &list.quads[i].tex {
                    TexRef::Texture(t) | TexRef::MapTile(t) => t.to_string(),
                    other => format!("{other:?}"),
                };
                (name, list.alpha_mask(i).is_some())
            })
            .collect();
        // Tile (65, 60), near whose top edge the player is, and its neighbours, less those outside the window.
        let tiles: Vec<_> = drawn.iter().filter(|(n, m)| n.starts_with("Map/") && *m).map(|(n, _)| &n[8..12]).collect();
        assert_eq!(tiles, ["3b41", "3b42", "3c41", "3c42"], "{drawn:?}");
        let rest: Vec<_> = drawn.iter().skip_while(|(n, _)| n.starts_with("Map/")).map(|(n, m)| (n.as_str(), *m)).collect();
        assert_eq!(rest, [("dot.tex", true), ("p.tex", true), ("c.tex", false), ("dot.tex", false)]);
        assert_eq!(list.quads[0].color, [0.5, 0.5, 0.5, 1.0]);
        assert_eq!(list.alpha_mask(0).unwrap().rect, Rect::new(0.0, 0.0, 210.0, 210.0));
    }
}
