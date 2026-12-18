//! The `SliderBar` window class (factory FUN_140175de0, constructor
//! FUN_140174660, vtable 0x140b5d400): its value rules, the geometry of its
//! parts, how it draws and how the mouse moves it.
//!
//! - Value: clamped to `[min, max]`; with `DiscreteTicks` snapped to the
//!   nearest multiple of `TickAmount`, ties going down (FUN_140174900, and
//!   FUN_1401749f0 for a change the user makes).
//! - Parts (horizontal): `LeftCap` / `RightCap` at the client rect's ends, or
//!   with `UseButtons` the `DecButton` / `IncButton` at their natural widths
//!   (layout FUN_1401758c0); `Middle` stretched over the track between them;
//!   with `DrawTicks` one `Tick` sprite per `TickAmount` step; the `Thumb` at
//!   `track.left + floor((value - min) * (track_w - thumb_w) / range + 0.5)`
//!   (FUN_140174ce0), the track's full height. Drawn by FUN_1401752f0.
//! - Mouse (FUN_140175a00 / FUN_140175bb0 / FUN_140175b10): a press on the
//!   thumb grabs it, and moving drags the value by
//!   `dx * range / (track_w - thumb_w)`; with `UseButtons` the buttons step the
//!   value by `TickAmount` down or up. Each user change fires
//!   `SliderBarChanging` (event 0x48) then `SliderBarChanged` (0x49), both with
//!   `(fNewValue, fOldValue)`.
//!
//! **PROVISIONAL**: vertical sliders (+0x411, set by nothing the forms name)
//! are not drawn, as in the client's draw; the buttons step once on press,
//! without the client's button auto-repeat; `InstantMouseReact` is read but
//! nothing in the slider's own code tests it, so a press on the track off the
//! thumb does nothing.

use std::cell::Cell;

use crate::color::Color;
use crate::geom::Rect;
use crate::resources::UiResources;

/// Which part of a slider the mouse holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SliderPart {
    Thumb,
    Dec,
    Inc,
}

/// Where a slider's parts were last drawn, in screen coordinates, for input.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SliderGeometry {
    pub track: Rect,
    pub dec: Option<Rect>,
    pub inc: Option<Rect>,
    pub thumb_w: f32,
}

#[derive(Debug, Clone)]
pub struct SliderData {
    pub min: f64,
    pub max: f64,
    pub value: f64,
    pub tick: f64,
    pub discrete_ticks: bool,
    pub draw_ticks: bool,
    pub instant_mouse_react: bool,
    pub use_buttons: bool,
    pub left_cap: String,
    pub right_cap: String,
    pub middle: String,
    pub thumb: String,
    pub tick_sprite: String,
    pub dec_button: String,
    pub inc_button: String,
    /// +0x418: the tick mark's width in pixels (the factory sets 1).
    pub tick_width: f32,
    /// +0x41c: the tick marks' colour (white).
    pub tick_color: Color,
    /// The mouse's offset into the thumb while it is dragged (+0x414).
    pub(crate) grab: Option<f32>,
    pub(crate) held: Option<SliderPart>,
    pub(crate) geometry: Cell<Option<SliderGeometry>>,
}

impl Default for SliderData {
    /// The factory's defaults (FUN_140175de0): 0..100, tick 1, value 0, the
    /// `WhiteFill` tick sprite one pixel wide in white.
    fn default() -> Self {
        SliderData {
            min: 0.0,
            max: 100.0,
            value: 0.0,
            tick: 1.0,
            discrete_ticks: false,
            draw_ticks: false,
            instant_mouse_react: false,
            use_buttons: false,
            left_cap: String::new(),
            right_cap: String::new(),
            middle: String::new(),
            thumb: String::new(),
            tick_sprite: "WhiteFill".into(),
            dec_button: String::new(),
            inc_button: String::new(),
            tick_width: 1.0,
            tick_color: Color::WHITE,
            grab: None,
            held: None,
            geometry: Cell::new(None),
        }
    }
}

impl SliderData {
    /// Store `v` as FUN_140174900 does (`SetValue`, and after a user change):
    /// clamped, then with `DiscreteTicks` snapped to the nearer of the tick
    /// multiples around `v`. The snap is taken from `v` itself, not the
    /// clamped value, as in the client.
    pub fn set_value(&mut self, v: f64) {
        self.value = v.min(self.max).max(self.min);
        if self.discrete_ticks && self.tick > 0.0 {
            let lo = (v / self.tick).floor() * self.tick;
            let hi = (v / self.tick).ceil() * self.tick;
            if lo != hi {
                self.value = if (hi - v).abs() < (v - lo).abs() { hi } else { lo };
            }
        }
    }

    /// The value a user change to `v` lands on (FUN_1401749f0): clamped,
    /// then snapped with ties going down.
    pub fn user_value(&self, v: f64) -> f64 {
        let v = v.min(self.max).max(self.min);
        if !(self.discrete_ticks && self.tick > 0.0) {
            return v;
        }
        let lo = (v / self.tick).floor() * self.tick;
        let hi = (v / self.tick).ceil() * self.tick;
        if lo == hi || (v - lo).abs() <= (hi - v).abs() { lo } else { hi }
    }

    pub fn is_thumb_dragging(&self) -> bool {
        self.grab.is_some()
    }

    /// The parts' rects inside `client`. The caps' and buttons' sizes come
    /// from their sprites' cells.
    pub fn geometry(&self, res: &UiResources, client: Rect) -> SliderGeometry {
        let mut track = client;
        let (mut dec, mut inc) = (None, None);
        if self.use_buttons {
            let dw = sprite_size(res, &self.dec_button).0;
            let iw = sprite_size(res, &self.inc_button).0;
            dec = Some(Rect::new(client.left, client.top, client.left + dw, client.bottom));
            inc = Some(Rect::new(client.right - iw, client.top, client.right, client.bottom));
            track.left += dw;
            track.right -= iw;
        } else {
            track.left += sprite_size(res, &self.left_cap).0;
            track.right -= sprite_size(res, &self.right_cap).0;
        }
        SliderGeometry { track, dec, inc, thumb_w: sprite_size(res, &self.thumb).0 }
    }

    /// The thumb's rect (FUN_140174ce0); none when the range or the room to
    /// move in is empty.
    pub fn thumb_rect(&self, g: &SliderGeometry) -> Option<Rect> {
        let range = self.max - self.min;
        let span = g.track.width() - g.thumb_w;
        if range <= 0.0 || span <= 0.0 {
            return None;
        }
        let pos = ((self.value - self.min) * span as f64 / range + 0.5).floor() as f32;
        let left = g.track.left + pos;
        Some(Rect::new(left, g.track.top, left + g.thumb_w, g.track.bottom))
    }

    /// The tick marks' rects: one per `tick` from `min` to `max`.
    pub fn tick_rects(&self, g: &SliderGeometry) -> Vec<Rect> {
        let range = self.max - self.min;
        if range <= 0.0 || self.tick <= 0.0 || g.track.width() - g.thumb_w <= 0.0 {
            return Vec::new();
        }
        let half = (self.tick_width as i32 / 2) as f32;
        let tw = g.track.width() as f64;
        let mut out = Vec::new();
        let mut v = self.min;
        while v <= self.max && out.len() < 4096 {
            let x = g.track.left + ((v - self.min) / range * tw) as i32 as f32 - half;
            out.push(Rect::new(x, g.track.top, x + self.tick_width, g.track.bottom));
            v += self.tick;
        }
        out
    }
}

/// A sprite's cell size (an AutoButton's one state), zero when it is absent.
pub fn sprite_size(res: &UiResources, name: &str) -> (f32, f32) {
    res.sprites
        .get(name)
        .and_then(|s| s.frames.first().map(|f| (f.x[5] - f.x[0], f.y[5] - f.y[0])))
        .unwrap_or((0.0, 0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn geo(left: f32, right: f32, thumb_w: f32) -> SliderGeometry {
        SliderGeometry { track: Rect::new(left, 0.0, right, 20.0), dec: None, inc: None, thumb_w }
    }

    #[test]
    fn discrete_values_snap_to_the_nearest_tick() {
        let mut s = SliderData { min: 0.0, max: 1.0, tick: 0.25, discrete_ticks: true, ..SliderData::default() };
        s.set_value(0.3);
        assert_eq!(s.value, 0.25);
        s.set_value(0.4);
        assert_eq!(s.value, 0.5);
        // A tie goes down.
        assert_eq!(s.user_value(0.125), 0.0);
        assert_eq!(s.user_value(7.0), 1.0);
        s.discrete_ticks = false;
        s.set_value(0.3);
        assert_eq!(s.value, 0.3);
        s.set_value(-2.0);
        assert_eq!(s.value, 0.0);
    }

    #[test]
    fn thumb_moves_over_the_track_less_its_width() {
        let s = SliderData { min: 0.0, max: 100.0, value: 50.0, ..SliderData::default() };
        let g = geo(10.0, 110.0, 20.0);
        assert_eq!(s.thumb_rect(&g), Some(Rect::new(50.0, 0.0, 70.0, 20.0)));
        let s = SliderData { value: 100.0, ..s };
        assert_eq!(s.thumb_rect(&g), Some(Rect::new(90.0, 0.0, 110.0, 20.0)));
        assert_eq!(s.thumb_rect(&geo(10.0, 30.0, 20.0)), None);
    }

    #[test]
    fn ticks_span_the_whole_track() {
        let s = SliderData { min: 0.0, max: 4.0, tick: 1.0, tick_width: 3.0, ..SliderData::default() };
        let r = s.tick_rects(&geo(0.0, 100.0, 10.0));
        let xs: Vec<f32> = r.iter().map(|r| r.left).collect();
        assert_eq!(xs, vec![-1.0, 24.0, 49.0, 74.0, 99.0]);
    }
}
