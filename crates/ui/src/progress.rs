//! The `ProgressBar` class (`Apollo.ProgressBar`, vtable `0x140b5cd40`). What it does is written up in
//! `spec/rules/progress-bar.md`.
//!
//! A bar never stretches its fill: the whole fill sprite lies over the client rect, and as much of it shows as the bar
//! is full, through a clip that is a rect, a four-cornered shape (`PolygonalClipping`) or a wedge (`RadialBar`).

use std::f32::consts::{FRAC_PI_4, PI, TAU};

use crate::color::Color;
use crate::draw::DrawList;
use crate::geom::Rect;
use crate::render::{draw_sprite, draw_text};
use crate::resources::UiResources;
use crate::slider::sprite_size;
use crate::tree::{TextFlags, Window};
use crate::zone_map::draw_sprite_turned;

/// The class's flag attributes (`wnd + 0x298`, by bit; the names at `0x140a37550`).
pub const FLAGS: [&str; 15] = [
    "SetTextToProgress", "UseValues", "IgnoreMax", "UsePercent", "DrawTextOnFlyby", "EdgeGlow", "NoClipEdgeGlow",
    "DrawTicks", "VerticallyAligned", "BRtoLT", "UseTextRect", "PolygonalClipping", "RadialBar", "Clockwise",
    "SizeEdgeGlowToBar",
];

/// The most ticks `SetTickLocations` keeps.
pub const MAX_TICKS: usize = 10;

#[derive(Debug, Clone, PartialEq)]
pub struct ProgressData {
    /// `+0x524`.
    pub max: f32,
    /// `+0x528`: what `SetProgress` asked for.
    pub target: f32,
    /// `+0x520`: what shows, on its way to `target` at `rate` a second (`GetProgress`).
    pub shown: f32,
    /// `+0x52c`.
    pub rate: f32,
    /// `+0x530`: added to the value in the text.
    pub floor: f32,
    /// `+0x538` and `+0x534`, in radians: 0 is to the right and the angle grows anticlockwise.
    pub radial_min: f32,
    pub radial_max: f32,
    /// `ProgressEmpty` (`+0x400`), `ProgressFull` (`+0x430`), `ProgressFill` (`+0x460`), `ProgressEdgeGlow` (`+0x490`),
    /// `TickOff` (`+0x4c0`) and `TickOn` (`+0x4f0`).
    pub empty_sprite: String,
    pub full_sprite: String,
    pub fill_sprite: String,
    pub glow_sprite: String,
    pub tick_off: String,
    pub tick_on: String,
    /// `x0`, `y0` to `x3`, `y3` (`+0x540`), from the window's top left.
    pub corners: [(f32, f32); 4],
    /// `+0x580`, rising values.
    pub ticks: Vec<f32>,
    /// `BarColor` (`+0x5a4`).
    pub bar_color: Color,
    /// By bit, [`FLAGS`].
    flags: u32,
}

impl Default for ProgressData {
    /// `FUN_140168600`.
    fn default() -> Self {
        ProgressData {
            max: 1.0,
            target: 0.0,
            shown: 0.0,
            rate: 1.0,
            floor: 0.0,
            radial_min: 0.0,
            radial_max: TAU,
            empty_sprite: String::new(),
            full_sprite: String::new(),
            fill_sprite: String::new(),
            glow_sprite: String::new(),
            tick_off: String::new(),
            tick_on: String::new(),
            corners: [(0.0, 0.0); 4],
            ticks: Vec::new(),
            bar_color: Color::WHITE,
            flags: 0,
        }
    }
}

/// `RadialMin` / `RadialMax`: degrees, or radians when it ends in `R`, brought into 0 to a whole turn.
fn radial(v: &str) -> f32 {
    let v = v.trim();
    let number = v.trim_end_matches(|c: char| !c.is_ascii_digit() && c != '.').parse::<f64>().unwrap_or(0.0) as f32;
    turned(if v.ends_with('R') { number } else { number * DEGREE })
}

/// The client's (`0x140b79d50`).
const DEGREE: f32 = 0.017_453_3;

/// `a` brought into 0..=2π; both ends stay.
fn turned(mut a: f32) -> f32 {
    if !a.is_finite() {
        return 0.0;
    }
    while a < 0.0 {
        a += TAU;
    }
    while a > TAU {
        a -= TAU;
    }
    a
}

/// Where a bar's fill ends, and which way it grows (`FUN_14016a0c0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    Right,
    Left,
    Down,
    Up,
}

impl ProgressData {
    /// `FUN_14016a110`. The class has no attribute for its maximum.
    pub fn from_attrs<'a>(a: impl Fn(&str) -> Option<&'a str>, bar_color: Option<Color>) -> ProgressData {
        let sprite = |k: &str| a(k).unwrap_or_default().to_owned();
        let int = |k: String| a(&k).and_then(|v| v.trim().parse::<i32>().ok()).unwrap_or(0) as f32;
        let on = |k: &str| a(k).is_some_and(|v| v.trim() == "1");
        let flags = FLAGS.iter().enumerate().filter(|(_, k)| on(k)).fold(0, |f, (i, _)| f | 1 << i);
        ProgressData {
            radial_min: a("RadialMin").map_or(0.0, radial),
            radial_max: a("RadialMax").map_or(TAU, radial),
            empty_sprite: sprite("ProgressEmpty"),
            full_sprite: sprite("ProgressFull"),
            fill_sprite: sprite("ProgressFill"),
            glow_sprite: sprite("ProgressEdgeGlow"),
            tick_off: sprite("TickOff"),
            tick_on: sprite("TickOn"),
            corners: std::array::from_fn(|i| (int(format!("x{i}")), int(format!("y{i}")))),
            bar_color: bar_color.unwrap_or(Color::WHITE),
            flags,
            ..ProgressData::default()
        }
    }

    /// Whether the flag `name` (one of [`FLAGS`]) is set.
    pub fn flag(&self, name: &str) -> bool {
        FLAGS.iter().position(|f| *f == name).is_some_and(|i| self.flags & 1 << i != 0)
    }

    /// `SetStyleEx`; a name that is no flag of the class changes nothing.
    pub fn set_flag(&mut self, name: &str, on: bool) {
        if let Some(i) = FLAGS.iter().position(|f| *f == name) {
            self.flags = if on { self.flags | 1 << i } else { self.flags & !(1 << i) };
        }
    }

    /// `SetProgress(value, rate)` (`FUN_14016b380`): between 0 and the maximum, at once or, with a rate above 0, at so
    /// much a second from what shows now.
    pub fn set_progress(&mut self, value: f32, rate: f32) {
        self.target = value.min(self.max).max(0.0);
        if rate > 0.0 {
            self.rate = rate;
        } else {
            self.shown = self.target;
        }
    }

    /// `FUN_14016a060`, each frame.
    pub fn advance(&mut self, dt: f32) {
        let step = dt * self.rate;
        self.shown = if self.target < self.shown - step {
            self.shown - step
        } else if self.target > self.shown + step {
            self.shown + step
        } else {
            self.target
        };
    }

    /// The text `SetProgress` gives the window with `SetTextToProgress` (`FUN_1401689b0`).
    pub fn text(&self) -> Option<String> {
        if !self.flag("SetTextToProgress") {
            return None;
        }
        let (value, percent) = (self.target + self.floor, self.flag("UsePercent"));
        let mut text = String::new();
        if self.flag("UseValues") {
            text = if self.flag("IgnoreMax") { format!("{value:.0}") } else { format!("{value:.0} / {:.0}", self.max) };
            if percent {
                text.push(' ');
            }
        }
        if percent && self.max > 0.0 {
            text += &format!("{:.0}%", value * 100.0 / self.max);
        }
        Some(text)
    }

    fn way(&self) -> Way {
        match (self.flag("VerticallyAligned"), self.flag("BRtoLT")) {
            (false, false) => Way::Right,
            (false, true) => Way::Left,
            (true, false) => Way::Down,
            (true, true) => Way::Up,
        }
    }

    /// The angles a radial bar's fill lies between, anticlockwise from the first (`FUN_140168c20`). `Clockwise` it goes
    /// from `RadialMin` the other way round, so that the end stays.
    fn radial_span(&self) -> (f32, f32) {
        let (min, max, clockwise) = (self.radial_min, self.radial_max, self.flag("Clockwise"));
        if self.shown == self.max {
            return if clockwise { (max, min) } else { (min, max) };
        }
        let part = (self.shown / self.max).clamp(0.0, 1.0);
        let range = |r: f32| if r > 0.0 { r } else { r + TAU };
        if clockwise {
            (turned(min - range(min - max) * part), min)
        } else {
            (min, range(max - min) * part + min)
        }
    }

    /// The fill's shape with `PolygonalClipping`, `part` full, and the middle of its moving edge.
    fn polygon(&self, part: f32) -> ([(f32, f32); 4], (f32, f32)) {
        let mix = |a: (f32, f32), b: (f32, f32)| (a.0 + (b.0 - a.0) * part, a.1 + (b.1 - a.1) * part);
        let [p0, p1, p2, p3] = self.corners;
        let (shape, a, b) = match self.way() {
            Way::Right => ([p0, p1, mix(p1, p2), mix(p0, p3)], 2, 3),
            Way::Left => ([mix(p3, p0), mix(p2, p1), p2, p3], 0, 1),
            Way::Down => ([p0, mix(p0, p1), mix(p3, p2), p3], 1, 2),
            Way::Up => ([mix(p1, p0), p1, p2, mix(p2, p3)], 0, 3),
        };
        (shape, ((shape[a].0 + shape[b].0) * 0.5, (shape[a].1 + shape[b].1) * 0.5))
    }
}

/// The point of `r`'s edge in direction `angle` from its middle, as if it were a square (`FUN_1400ced30`): an eighth of a
/// turn is a corner whatever `r`'s shape.
fn edge_point(r: Rect, angle: f32) -> (f32, f32) {
    let (cx, cy) = ((r.left + r.right) * 0.5, (r.top + r.bottom) * 0.5);
    let (hw, hh) = (r.width() * 0.5, r.height() * 0.5);
    let (sin, cos) = turned(angle).sin_cos();
    let scale = 1.0 / sin.abs().max(cos.abs());
    (cx + cos * scale * hw, cy - sin * scale * hh)
}

/// The part of `r` between two angles at most half a turn apart (`FUN_1400cf1a0`): its middle, the first angle's point on
/// the edge, the corners between and the last angle's point.
fn wedge(r: Rect, from: f32, to: f32) -> Vec<(f32, f32)> {
    let eighth = |a: f32| (turned(a) / FRAC_PI_4).floor() as i32;
    let (first, mut last) = (eighth(from), eighth(to));
    if last < first {
        last += 8;
    }
    let mut out = vec![((r.left + r.right) * 0.5, (r.top + r.bottom) * 0.5), edge_point(r, from)];
    out.extend((first..last).map(|i| edge_point(r, ((i % 8) + 1) as f32 * FRAC_PI_4)));
    out.push(edge_point(r, to));
    out
}

/// The wedges a radial fill between two angles is drawn through: two when it is more than half a turn.
fn wedges(r: Rect, (from, to): (f32, f32)) -> Vec<Vec<(f32, f32)>> {
    let sweep = turned(to - from);
    if sweep > PI {
        let middle = sweep * 0.5 + from;
        vec![wedge(r, from, middle), wedge(r, middle, to)]
    } else {
        vec![wedge(r, from, to)]
    }
}

/// The bar's paint (`FUN_140169150`), over the client rect. `clip` is the client area's.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_progress(
    w: &Window,
    p: &ProgressData,
    hovered: bool,
    res: &mut UiResources,
    opacity: f32,
    t: f32,
    clip: &Rect,
    out: &mut DrawList,
) {
    let r = w.client;
    let sprite = |res: &UiResources, name: &str, dst: Rect, tint: Color, clip: &Rect, out: &mut DrawList| {
        draw_sprite(res, name, dst, tint, opacity, t, None, clip, out)
    };
    sprite(res, &p.empty_sprite, r, w.bg_color, clip, out);
    if p.flag("RadialBar") {
        // No text, ticks or glow, and the fill in the window's colour.
        out.raise(1);
        for shape in wedges(r, p.radial_span()) {
            out.set_mask(Some(&shape));
            sprite(res, &p.full_sprite, r, w.bg_color, clip, out);
        }
        out.set_mask(None);
        return;
    }
    let ticks = |out: &mut DrawList, name: &str, res: &UiResources, upto: f32| {
        for &tick in p.ticks.iter().take_while(|&&v| v <= upto) {
            let at = tick_point(r, p.way(), (tick / p.max).clamp(0.0, 1.0));
            draw_sprite_turned(res, name, at, w.bg_color, 0.0, opacity, t, clip, out);
        }
    };
    ticks(out, &p.tick_off, res, f32::INFINITY);
    if p.max > 0.0 {
        let part = (p.shown / p.max).clamp(0.0, 1.0);
        // ProgressFull is the picture of a full bar when there is a ProgressFill for the others.
        let fill = if p.shown < p.max && !p.fill_sprite.is_empty() { &p.fill_sprite } else { &p.full_sprite };
        let glow = p.flag("EdgeGlow") && !p.glow_sprite.is_empty();
        if p.flag("PolygonalClipping") {
            let place = |(x, y): (f32, f32)| (w.rect.left + x, w.rect.top + y);
            let (shape, edge) = p.polygon(part);
            out.set_mask(Some(&shape.map(place)));
            sprite(res, fill, r, p.bar_color, clip, out);
            out.set_mask(None);
            if glow {
                out.raise(1);
                // Its own rect is the clip, in place of the bar's and the window's.
                let free = Rect::new(f32::MIN, f32::MIN, f32::MAX, f32::MAX);
                draw_sprite_turned(res, &p.glow_sprite, place(edge), w.bg_color, 0.0, opacity, t, &free, out);
            }
        } else {
            let part = filled(r, p.way(), part);
            sprite(res, fill, r, p.bar_color, &part.intersect(clip), out);
            if glow {
                out.raise(1);
                draw_edge_glow(w, p, part, res, opacity, t, clip, out);
            }
        }
    }
    out.raise(1);
    ticks(out, &p.tick_on, res, p.shown);
    // PROVISIONAL: `UseTextRect` (`TextX`, `TextY`, `TextWidth`, `TextHeight`) is not acted on; no stock form sets it.
    if !w.text.is_empty() && (hovered || !p.flag("DrawTextOnFlyby")) {
        let mut at = r;
        if at.height() < 16.0 {
            (at.top, at.bottom) = (at.top - 8.0, at.bottom + 8.0);
        }
        // The class starts with the flags 0x25. PROVISIONAL: a form that sets any of its own replaces them.
        let centred = TextFlags { center: true, vcenter: true, singleline: true, ..TextFlags::default() };
        let flags = if w.flags == TextFlags::default() { centred } else { w.flags };
        let style = crate::font::TextStyle { font: res.fonts.table.resolve(&w.font), color: w.text_color };
        draw_text(res, &[(&w.text, &style)], at, flags, opacity, clip, out);
    }
}

/// The glow at the end of a straight fill `part`: at its own size on the edge's middle, or with `SizeEdgeGlowToBar` as
/// high as the bar.
#[allow(clippy::too_many_arguments)]
fn draw_edge_glow(
    w: &Window,
    p: &ProgressData,
    part: Rect,
    res: &UiResources,
    opacity: f32,
    t: f32,
    clip: &Rect,
    out: &mut DrawList,
) {
    let (gw, gh) = sprite_size(res, &p.glow_sprite);
    let (cx, cy) = (((part.left + part.right) * 0.5).floor(), ((part.top + part.bottom) * 0.5).floor());
    let (at, sized) = match p.way() {
        Way::Right => ((part.right, cy), Rect::new(part.right, part.top, part.right + gw, part.bottom)),
        Way::Left => ((part.left - gw, cy), Rect::new(part.left - gw, part.top, part.left, part.bottom)),
        Way::Down => ((cx, part.bottom), Rect::new(part.left, part.bottom, part.right, part.bottom + gh)),
        Way::Up => ((cx, part.top - gh), Rect::new(part.left, part.top - gh, part.right, part.top)),
    };
    let free = Rect::new(f32::MIN, f32::MIN, f32::MAX, f32::MAX);
    let clip = if p.flag("NoClipEdgeGlow") { &free } else { clip };
    if p.flag("SizeEdgeGlowToBar") {
        draw_sprite(res, &p.glow_sprite, sized, w.bg_color, opacity, t, None, clip, out);
    } else {
        draw_sprite_turned(res, &p.glow_sprite, at, w.bg_color, 0.0, opacity, t, clip, out);
    }
}

/// `r` as far as it is full, to whole pixels.
fn filled(r: Rect, way: Way, part: f32) -> Rect {
    let (dx, dy) = ((r.width() * part).trunc(), (r.height() * part).trunc());
    match way {
        Way::Right => Rect::new(r.left, r.top, r.left + dx, r.bottom),
        Way::Left => Rect::new(r.right - dx, r.top, r.right, r.bottom),
        Way::Down => Rect::new(r.left, r.top, r.right, r.top + dy),
        Way::Up => Rect::new(r.left, r.bottom - dy, r.right, r.bottom),
    }
}

fn tick_point(r: Rect, way: Way, part: f32) -> (f32, f32) {
    let (dx, dy) = ((r.width() * part).trunc(), (r.height() * part).trunc());
    let (cx, cy) = (r.left + (r.width() / 2.0).trunc(), r.top + (r.height() / 2.0).trunc());
    match way {
        Way::Right => (r.left + dx, cy),
        Way::Left => (r.right - dx, cy),
        Way::Down => (cx, r.top + dy),
        Way::Up => (cx, r.bottom - dy),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::FormDoc;
    use crate::tree::{Parent, WindowTree};

    fn bar(attrs: &[(&'static str, &'static str)]) -> ProgressData {
        ProgressData::from_attrs(|k| attrs.iter().find(|(n, _)| *n == k).map(|(_, v)| *v), None)
    }

    #[test]
    fn a_rate_moves_the_bar_there_over_time() {
        let mut p = bar(&[]);
        assert_eq!((p.max, p.shown), (1.0, 0.0), "the maximum starts at 1");
        p.max = 2000.0;
        // As the target frame's cast bar: at 500 ms now, then on to the end at 1000 a second.
        p.set_progress(500.0, 0.0);
        p.set_progress(2000.0, 1000.0);
        assert_eq!(p.shown, 500.0);
        p.advance(0.25);
        assert_eq!(p.shown, 750.0);
        p.advance(10.0);
        assert_eq!(p.shown, 2000.0);
        p.set_progress(0.0, 1000.0);
        p.advance(0.5);
        assert_eq!(p.shown, 1500.0);
        p.set_progress(9000.0, 0.0);
        assert_eq!((p.target, p.shown), (2000.0, 2000.0), "not past the maximum");
    }

    #[test]
    fn the_text_says_what_the_flags_ask_for() {
        let text = |attrs: &[(&'static str, &'static str)]| {
            let mut p = bar(attrs);
            p.max = 200.0;
            p.set_progress(50.0, 0.0);
            p.text()
        };
        assert_eq!(text(&[("UseValues", "1")]), None);
        assert_eq!(text(&[("SetTextToProgress", "1"), ("UseValues", "1")]).unwrap(), "50 / 200");
        assert_eq!(text(&[("SetTextToProgress", "1"), ("UsePercent", "1")]).unwrap(), "25%");
        let all = [("SetTextToProgress", "1"), ("UseValues", "1"), ("IgnoreMax", "1"), ("UsePercent", "1")];
        assert_eq!(text(&all).unwrap(), "50 25%");
    }

    #[test]
    fn a_radial_fill_sweeps_from_radial_min() {
        // The CSI's ring: clockwise from the upper right corner round to the left.
        let mut p = bar(&[("RadialBar", "1"), ("Clockwise", "1"), ("RadialMin", "45.0"), ("RadialMax", "180.0")]);
        p.max = 100.0;
        let near = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3;
        // 225 degrees in all: a fifth is from 45 back to 0.
        p.set_progress(20.0, 0.0);
        assert!(near(p.radial_span(), (0.0, 45f32.to_radians())), "{:?}", p.radial_span());
        p.set_progress(40.0, 0.0);
        assert!(near(p.radial_span(), (315f32.to_radians(), 45f32.to_radians())));
        p.set_progress(100.0, 0.0);
        assert!(near(p.radial_span(), (PI, 45f32.to_radians())));
        // The other way round.
        p.set_flag("Clockwise", false);
        p.set_progress(50.0, 0.0);
        assert!(near(p.radial_span(), (45f32.to_radians(), 112.5f32.to_radians())));
        assert_eq!(radial("-90"), turned(-90.0 * DEGREE));
        assert_eq!(radial("1.5R"), 1.5);
    }

    #[test]
    fn wedges_follow_the_rect_and_split_past_half_a_turn() {
        let r = Rect::new(0.0, 0.0, 200.0, 100.0);
        let near = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 1e-2 && (a.1 - b.1).abs() < 1e-2;
        // From straight right to straight up, round the upper right corner.
        let q = wedge(r, 0.0, PI / 2.0);
        assert_eq!(q.len(), 5, "{q:?}");
        assert!(near(q[0], (100.0, 50.0)) && near(q[1], (200.0, 50.0)) && near(q[2], (200.0, 0.0)), "{q:?}");
        assert!(near(q[4], (100.0, 0.0)));
        // Across straight right.
        let q = wedge(r, 7.0 * FRAC_PI_4 + 0.01, 0.01);
        assert!(q.iter().all(|p| p.0 >= 100.0), "{q:?}");
        assert_eq!(wedges(r, (0.0, PI * 0.9)).len(), 1);
        assert_eq!(wedges(r, (0.0, PI * 1.5)).len(), 2);
    }

    #[test]
    fn a_polygonal_fill_grows_between_its_corners() {
        let shape = [("x0", "10"), ("x1", "0"), ("x2", "90"), ("x3", "100"), ("y1", "20"), ("y2", "20")];
        let mut p = bar(&shape);
        let (corners, edge) = p.polygon(0.5);
        assert_eq!(corners, [(10.0, 0.0), (0.0, 20.0), (45.0, 20.0), (55.0, 0.0)]);
        assert_eq!(edge, (50.0, 10.0));
        p.set_flag("BRtoLT", true);
        assert_eq!(p.polygon(0.5).0, [(55.0, 0.0), (45.0, 20.0), (90.0, 20.0), (100.0, 0.0)]);
    }

    const FORM: &str = r#"<Forms><Form Class="Window" Name="Root" RAnchorOffset="400" BAnchorOffset="400">
        <Control Class="ProgressBar" Name="Bar" RAnchorOffset="100" BAnchorOffset="20" ProgressFull="Full"
            ProgressFill="Fill" ProgressEmpty="Empty"/>
        <Control Class="ProgressBar" Name="Up" RAnchorOffset="20" BAnchorOffset="100" ProgressFull="Full"
            VerticallyAligned="1" BRtoLT="1"/>
        <Control Class="ProgressBar" Name="Ring" RAnchorOffset="100" BAnchorOffset="100" ProgressFull="Full"
            RadialBar="1" Clockwise="1" RadialMin="90" RadialMax="-269"/>
      </Form></Forms>"#;

    fn setup() -> (WindowTree, UiResources) {
        let mut res = UiResources::empty();
        let sprite = |n: &str| {
            format!(
                r#"<Sprite Name="{n}"><Frame Texture="{n}.tga" x0="0" x1="0" x2="50" x3="50" x4="50" x5="50"
                  y0="0" y1="0" y2="10" y3="10" y4="10" y5="10" Stretchy="1"/></Sprite>"#
            )
        };
        let sheet = format!("<Sprites>{}{}{}</Sprites>", sprite("Full"), sprite("Fill"), sprite("Empty"));
        res.sprites.load_sheet("T", &sheet, &res.colors.clone()).unwrap();
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        tree.create_form(&FormDoc::parse(FORM).unwrap().forms[0], Parent::Default, None, &res);
        tree.layout(&res);
        (tree, res)
    }

    /// What bar `name` draws alone, `shown` of 100 full.
    fn drawn(name: &str, shown: f32) -> DrawList {
        let (mut tree, mut res) = setup();
        let root = tree.roots()[0];
        for child in tree.get(root).unwrap().children().to_vec() {
            let w = tree.get_mut(child).unwrap();
            w.shown = w.name == name;
            let p = w.progress.as_mut().unwrap();
            p.max = 100.0;
            p.set_progress(shown, 0.0);
        }
        let mut out = DrawList::default();
        tree.draw(&mut res, &mut out);
        out
    }

    #[test]
    fn the_fill_is_uncovered_not_stretched() {
        let texture = |q: &crate::draw::Quad| match &q.tex {
            crate::draw::TexRef::Texture(t) => t.to_string(),
            other => panic!("{other:?}"),
        };
        let list = drawn("Bar", 25.0);
        assert_eq!(list.quads.len(), 2);
        assert!(texture(&list.quads[0]).contains("Empty") && texture(&list.quads[1]).contains("Fill"));
        assert_eq!(list.quads[1].dst, Rect::new(0.0, 0.0, 25.0, 20.0));
        assert_eq!(list.quads[1].src, Rect::new(0.0, 0.0, 12.5, 10.0), "a quarter of the texture");
        assert!(texture(&drawn("Bar", 100.0).quads[1]).contains("Full"), "a full bar has its own picture");
        assert_eq!(drawn("Up", 25.0).quads[0].dst, Rect::new(0.0, 75.0, 20.0, 100.0));
        // Half a clockwise ring from the top is its right half.
        let ring = drawn("Ring", 50.0);
        for i in 0..ring.quads.len() {
            let corners = ring.corners(i).unwrap();
            assert!(corners.iter().all(|c| c.pos.0 >= 48.0), "{corners:?}");
        }
    }
}
