//! The draw list the window tree produces each frame: textured, tinted quads
//! already clipped on the CPU, in back-to-front order. They are in the units the UI is laid out in, which the renderer
//! brings to the window's pixels by the list's [`scale`](DrawList::scale).
//!
//! The order is not the one the quads are added in: like the client's
//! renderer, the list keeps a [`Depth`] that the drawing windows raise, and
//! [`DrawList::sort`] puts the quads in its order (`spec/rules/window-drawing.md`).

use std::sync::Arc;

use crate::costume::{PreviewDraw, PreviewId};
use crate::geom::Rect;
use crate::movie::{MovieId, MoviePicture};

#[derive(Debug, Clone, PartialEq)]
pub enum TexRef {
    /// The glyph atlas ([`crate::font::GlyphAtlas`]). Its texels (0,0)..(2,2)
    /// are opaque, so solid fills use it with a source rect inside them.
    Glyphs,
    /// A `.tex` by archive path (`UI/Assets/Textures/Foo.tex`).
    Texture(Arc<str>),
    /// A zone map's picture ([`crate::zone_map`]); `src` is in its map pixels.
    ZoneMap(Arc<crate::zone_map::MapPicture>),
    /// A tile of a minimap's terrain ([`crate::mini_map`]) by archive path, black until it is there. Unlike a
    /// [`Texture`](Self::Texture) it is let go some time after it was last drawn.
    MapTile(Arc<str>),
    /// The picture the client renders of a costume window's model ([`crate::costume`]), as big as the window and with
    /// premultiplied colour, cut out by `mask`'s alpha.
    Preview { id: PreviewId, mask: Option<Box<PreviewMask>> },
    /// The picture a movie is at ([`crate::movie`]).
    Movie(Box<MoviePicture>),
}

/// What cuts a [`TexRef::Preview`] out: the alpha of the texels of `src` in `texture`, stretched over the window.
#[derive(Debug, Clone, PartialEq)]
pub struct PreviewMask {
    pub texture: Arc<str>,
    pub src: Rect,
}

/// A texture stretched over `rect`, on the screen, whose alpha what is drawn there is multiplied by
/// ([`DrawList::set_alpha_mask`]).
#[derive(Debug, Clone, PartialEq)]
pub struct AlphaMask {
    pub texture: Arc<str>,
    pub rect: Rect,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Quad {
    pub dst: Rect,
    /// Source rectangle in texels of `tex`. The renderer divides by the
    /// texture's size.
    pub src: Rect,
    /// The part of `tex` that repeats over the quad, in texels: `src` may then reach past it, and a texel of `src`
    /// is looked up modulo this rect. `None` samples `src` as it is.
    pub tile: Option<Rect>,
    pub tex: TexRef,
    /// Straight RGBA multiplied with the texel.
    pub color: [f32; 4],
}

/// A corner of a turned quad: its place on the screen and the texel there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Corner {
    pub pos: (f32, f32),
    pub texel: (f32, f32),
}

/// Turns, scales and moves what is drawn (renderer `+0x58`): `x' = a x + c y + tx`, `y' = b x + d y + ty`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    tx: f32,
    ty: f32,
}

impl Transform {
    /// Scale by `scale`, turn by `angle` (radians, from x towards y) and move the origin to `to`.
    pub fn new(scale: f32, angle: f32, to: (f32, f32)) -> Transform {
        let (sin, cos) = if angle == 0.0 { (0.0, 1.0) } else { angle.sin_cos() };
        Transform { a: scale * cos, b: scale * sin, c: -scale * sin, d: scale * cos, tx: to.0, ty: to.1 }
    }

    /// Turn by `angle` (radians, clockwise on the screen) about `pivot`.
    pub fn about(pivot: (f32, f32), angle: f32) -> Transform {
        let turn = Transform::new(1.0, angle, (0.0, 0.0));
        let to = turn.apply(pivot);
        Transform { tx: pivot.0 - to.0, ty: pivot.1 - to.1, ..turn }
    }

    pub fn apply(&self, (x, y): (f32, f32)) -> (f32, f32) {
        (self.a * x + self.c * y + self.tx, self.b * x + self.d * y + self.ty)
    }

    /// `inner`, then this one.
    fn after(&self, inner: &Transform) -> Transform {
        let (tx, ty) = self.apply((inner.tx, inner.ty));
        Transform {
            a: self.a * inner.a + self.c * inner.b,
            b: self.b * inner.a + self.d * inner.b,
            c: self.a * inner.c + self.c * inner.d,
            d: self.b * inner.c + self.d * inner.d,
            tx,
            ty,
        }
    }
}

/// Source rect for a solid fill from the glyph atlas.
pub const SOLID_SRC: Rect = Rect::new(0.5, 0.5, 1.5, 1.5);

/// The most a texel's colour is multiplied by. The renderer keeps half the tint (`+0xa8`, `0x140285a70`), multiplies it by
/// what `+0xb0` was given and by the sprite's colour, and holds the product in 0 to 1 as it packs it into bytes
/// (`FUN_140286030`); `SpriteVS` doubles it again. `Spell4Runner.tbl` has a tint of 255.
const BRIGHTEST: f32 = 2.0;

/// What of a picture is drawn over the rest at the same depth (renderer `+0xe8`, 0 but while a text is drawn:
/// `FUN_1402ba770` sets 1 for its outline or shadow and 2 for its letters).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pass {
    #[default]
    Sprite,
    Shadow,
    Text,
}

/// Where a quad is drawn among the others: by layer, then by depth in it, then by its [`Pass`] (`FUN_140285f80`), then in
/// the order they were added (**PROVISIONAL**: the client goes on by a state it keeps at `+0x40` and by the texture's
/// address).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Depth {
    layer: u32,
    depth: i32,
}

#[derive(Debug, Clone, Default)]
pub struct DrawList {
    /// What is still to be drawn over the form at hand.
    pub(crate) pad_keys: Vec<PadKey>,
    pub quads: Vec<Quad>,
    /// The costume windows drawn, whose pictures [`TexRef::Preview`] names.
    pub previews: Vec<PreviewDraw>,
    /// The movies drawn ([`TexRef::Movie`]), each with its window's size in pixels.
    pub movies: Vec<(MovieId, (f32, f32))>,
    /// The depth of each of the quads added since the last [`sort`](Self::sort), the last ones in `quads`.
    keys: Vec<(Depth, Pass)>,
    current: Depth,
    pass: Pass,
    /// The last layer given out.
    layers: u32,
    transform: Option<Transform>,
    /// A convex polygon on the screen that what follows shows through ([`set_mask`](Self::set_mask)).
    mask: Option<Vec<(f32, f32)>>,
    /// The corners of the turned quads by their index in `quads`, in rising order ([`corners`](Self::corners)).
    turned: Vec<(usize, Vec<Corner>)>,
    /// Kept for [`sort`](Self::sort): the quads as they were, and the order they go in.
    unsorted: Vec<Quad>,
    order: Vec<u128>,
    alpha_mask: Option<Arc<AlphaMask>>,
    /// The quads with an alpha mask, as `turned` ([`alpha_mask`](Self::alpha_mask)).
    masked: Vec<(usize, Arc<AlphaMask>)>,
    /// How much of its colour what follows keeps ([`set_saturation`](Self::set_saturation)); `None` for all.
    saturation: Option<f32>,
    /// The quads that keep only a part of it, as `turned` ([`saturation`](Self::saturation)).
    greyed: Vec<(usize, f32)>,
    /// [`greyed_so_far`](Self::greyed_so_far).
    grey_below: Option<(usize, f32)>,
    /// `None` for 1.
    scale: Option<f32>,
}

/// The pictures of a controller's buttons on an ActionBarButton, drawn when the whole form is.
#[derive(Debug, Clone)]
pub(crate) struct PadKey {
    pub sprites: Arc<[String]>,
    /// The line the button's key goes in.
    pub line: Rect,
    pub color: crate::color::Color,
    pub opacity: f32,
    pub clip: Rect,
}

impl DrawList {
    pub fn clear(&mut self) {
        self.quads.clear();
        self.previews.clear();
        self.movies.clear();
        self.keys.clear();
        (self.current, self.layers, self.pass) = (Depth::default(), 0, Pass::Sprite);
        (self.transform, self.mask) = (None, None);
        self.turned.clear();
        self.alpha_mask = None;
        self.masked.clear();
        self.saturation = None;
        self.greyed.clear();
        self.grey_below = None;
    }

    /// The pixels of the window a unit of the list is (`crate::scale`); 1 for a list drawn in pixels. It outlasts
    /// [`clear`](Self::clear).
    pub fn scale(&self) -> f32 {
        self.scale.unwrap_or(1.0)
    }

    pub fn set_scale(&mut self, scale: f32) {
        self.scale = Some(scale);
    }

    /// Transform what follows by `t` within the transform in force. Returns that one, for
    /// [`set_transform`](Self::set_transform) to put back (renderer `+0x40` and `+0x48` with mask 1).
    pub fn push_transform(&mut self, t: Transform) -> Option<Transform> {
        let outer = self.transform;
        self.transform = Some(outer.map_or(t, |o| o.after(&t)));
        outer
    }

    pub fn set_transform(&mut self, t: Option<Transform>) {
        self.transform = t;
    }

    /// Show what follows only inside a convex polygon, given under the transform in force (renderer `+0x68` for a rect,
    /// `+0x78` for points), or everywhere again.
    pub fn set_mask(&mut self, polygon: Option<&[(f32, f32)]>) {
        let t = self.transform.unwrap_or(Transform::new(1.0, 0.0, (0.0, 0.0)));
        self.mask = polygon.map(|p| p.iter().map(|&p| t.apply(p)).collect());
    }

    /// Multiply what follows by the alpha of a texture, or by nothing again.
    pub fn set_alpha_mask(&mut self, mask: Option<Arc<AlphaMask>>) {
        self.alpha_mask = mask;
    }

    /// Keep only this part of the colour of the pictures that follow, 0 for greys alone and 1 for all of it (renderer
    /// `+0xa0`; the sprite shader `SpritePS` mixes the texel with its luminance before the tint).
    pub fn set_saturation(&mut self, saturation: f32) {
        self.saturation = Some(saturation).filter(|&s| s != 1.0);
    }

    /// The part of its colour quad `i` keeps.
    pub fn saturation(&self, i: usize) -> f32 {
        self.greyed.binary_search_by_key(&i, |g| g.0).map_or(1.0, |at| self.greyed[at].1)
    }

    /// Turn the whole picture drawn so far to grey, what is under the list too, `part` (0 to 1) of the way: a screen that
    /// lies over the others is drawn next. The list must be in order ([`sort`](Self::sort)).
    pub fn grey_so_far(&mut self, part: f32) {
        self.grey_below = Some((self.quads.len(), part));
    }

    /// The quad before which the picture is turned to grey and by how much, if it is.
    pub fn greyed_so_far(&self) -> Option<(usize, f32)> {
        self.grey_below
    }

    /// The alpha mask of quad `i`, if it has one.
    pub fn alpha_mask(&self, i: usize) -> Option<&Arc<AlphaMask>> {
        let at = self.masked.binary_search_by_key(&i, |m| m.0).ok()?;
        Some(&self.masked[at].1)
    }

    /// The corners of quad `i` when it was turned or masked, a convex polygon already clipped; its `dst` is then only the box
    /// around them. `None` for the others, which are their `dst`.
    pub fn corners(&self, i: usize) -> Option<&[Corner]> {
        let at = self.turned.binary_search_by_key(&i, |t| t.0).ok()?;
        Some(&self.turned[at].1)
    }

    /// Whether what follows is drawn where it says, without a [`Transform`].
    pub fn is_plain(&self) -> bool {
        self.transform.is_none()
    }

    /// The depth the next quads get. A window puts back the one it started at when it is done.
    pub fn depth(&self) -> Depth {
        self.current
    }

    pub fn set_depth(&mut self, depth: Depth) {
        self.current = depth;
    }

    /// What follows is part of a text, or of a picture again.
    pub fn set_pass(&mut self, pass: Pass) {
        self.pass = pass;
    }

    /// Draw what follows `by` higher (renderer `+0x90`).
    pub fn raise(&mut self, by: i32) {
        self.current.depth = self.current.depth.saturating_add(by);
    }

    /// Draw what follows over everything added so far, and over what is added later in any earlier layer
    /// (renderer `+0x88`).
    pub fn new_layer(&mut self) {
        self.layers += 1;
        self.current = Depth { layer: self.layers, depth: 0 };
    }

    /// Put the quads added since the last call in the order they are drawn in.
    pub fn sort(&mut self) {
        if self.keys.is_sorted() {
            self.keys.clear();
            return;
        }
        let first = self.quads.len() - self.keys.len();
        // Only the keys are sorted, each with its quad's place, which also keeps equal ones in order: with many nameplates
        // there are thousands of quads, and moving them about took longer than making them.
        let mut order = std::mem::take(&mut self.order);
        order.clear();
        order.extend(self.keys.drain(..).zip(0u32..).map(|((d, pass), old)| {
            // `i32`'s order as an unsigned number.
            let depth = d.depth as u32 ^ 1 << 31;
            u128::from(d.layer) << 96 | u128::from(depth) << 64 | (pass as u128) << 32 | u128::from(old)
        }));
        // The stable sort makes use of the runs that are in order already, and there are many.
        order.sort();
        let was = |key: &u128| *key as u32 as usize;
        let last = self.turned.last().map(|t| t.0).max(self.masked.last().map(|m| m.0));
        let last = last.max(self.greyed.last().map(|g| g.0));
        if last.is_some_and(|i| i >= first) {
            let mut to = vec![0; order.len()];
            for (new, key) in order.iter().enumerate() {
                to[was(key)] = first + new;
            }
            self.turned.iter_mut().filter(|t| t.0 >= first).for_each(|t| t.0 = to[t.0 - first]);
            self.turned.sort_by_key(|t| t.0);
            self.masked.iter_mut().filter(|m| m.0 >= first).for_each(|m| m.0 = to[m.0 - first]);
            self.masked.sort_by_key(|m| m.0);
            self.greyed.iter_mut().filter(|g| g.0 >= first).for_each(|g| g.0 = to[g.0 - first]);
            self.greyed.sort_by_key(|g| g.0);
        }
        let mut unsorted = std::mem::take(&mut self.unsorted);
        if first == 0 {
            std::mem::swap(&mut unsorted, &mut self.quads);
        } else {
            unsorted.extend(self.quads.drain(first..));
        }
        self.quads.extend(order.iter().map(|key| {
            let left = Quad { dst: Rect::default(), src: Rect::default(), tile: None, tex: TexRef::Glyphs, color: [0.0; 4] };
            std::mem::replace(&mut unsorted[was(key)], left)
        }));
        unsorted.clear();
        (self.unsorted, self.order) = (unsorted, order);
    }

    /// Add `q`, transformed ([`push_transform`](Self::push_transform)) and clipped to `clip`, which is on the screen,
    /// shrinking the source rect in proportion.
    pub fn push_clipped(&mut self, mut q: Quad, clip: &Rect) {
        if q.color[3] <= 0.0 {
            return;
        }
        if self.mask.is_some() {
            let t = self.transform.unwrap_or(Transform::new(1.0, 0.0, (0.0, 0.0)));
            return self.push_turned(q, &t, clip);
        }
        if let Some(t) = self.transform {
            if t.b != 0.0 || t.c != 0.0 {
                return self.push_turned(q, &t, clip);
            }
            let ((l, top), (r, b)) = (t.apply((q.dst.left, q.dst.top)), t.apply((q.dst.right, q.dst.bottom)));
            q.dst = Rect::new(l, top, r, b);
        }
        let d = q.dst;
        let c = d.intersect(clip);
        if c.is_empty() {
            return;
        }
        if c != d {
            let (w, h) = (d.width(), d.height());
            let s = q.src;
            let fx = |x: f32| s.left + (x - d.left) / w * s.width();
            let fy = |y: f32| s.top + (y - d.top) / h * s.height();
            q.src = Rect::new(fx(c.left), fy(c.top), fx(c.right), fy(c.bottom));
            q.dst = c;
        }
        self.push(q);
    }

    fn push(&mut self, mut q: Quad) {
        let [rgb @ .., a] = &mut q.color;
        rgb.iter_mut().for_each(|c| *c = c.clamp(0.0, BRIGHTEST));
        *a = a.clamp(0.0, 1.0);
        if let Some(m) = &self.alpha_mask {
            self.masked.push((self.quads.len(), m.clone()));
        }
        if let Some(s) = self.saturation {
            self.greyed.push((self.quads.len(), s));
        }
        self.quads.push(q);
        self.keys.push((self.current, self.pass));
    }

    fn push_turned(&mut self, mut q: Quad, t: &Transform, clip: &Rect) {
        let (d, s) = (q.dst, q.src);
        if d.is_empty() {
            return;
        }
        let corner = |x: f32, y: f32, u: f32, v: f32| Corner { pos: t.apply((x, y)), texel: (u, v) };
        let corners = clip_corners(
            vec![
                corner(d.left, d.top, s.left, s.top),
                corner(d.right, d.top, s.right, s.top),
                corner(d.right, d.bottom, s.right, s.bottom),
                corner(d.left, d.bottom, s.left, s.bottom),
            ],
            clip,
            self.mask.as_deref().unwrap_or_default(),
        );
        let Some(first) = corners.first().filter(|_| corners.len() > 2) else { return };
        let point = Rect::new(first.pos.0, first.pos.1, first.pos.0, first.pos.1);
        q.dst = corners.iter().fold(point, |b, c| {
            Rect::new(b.left.min(c.pos.0), b.top.min(c.pos.1), b.right.max(c.pos.0), b.bottom.max(c.pos.1))
        });
        self.turned.push((self.quads.len(), corners));
        self.push(q);
    }

    /// A solid rectangle.
    pub fn fill(&mut self, dst: Rect, color: [f32; 4], clip: &Rect) {
        self.push_clipped(
            Quad {
                dst,
                src: SOLID_SRC,
                tile: None,
                tex: TexRef::Glyphs,
                color,
            },
            clip,
        );
    }
}

/// The part of a convex polygon inside `clip` and the convex polygon `mask` (none for no points), side by side
/// (Sutherland-Hodgman).
fn clip_corners(mut poly: Vec<Corner>, clip: &Rect, mask: &[(f32, f32)]) -> Vec<Corner> {
    // Each side as a point on it and the way in.
    let mut sides = vec![
        ((clip.left, clip.top), (1.0, 0.0)),
        ((clip.right, clip.top), (-1.0, 0.0)),
        ((clip.left, clip.top), (0.0, 1.0)),
        ((clip.left, clip.bottom), (0.0, -1.0)),
    ];
    let edges = || mask.iter().zip(mask.iter().cycle().skip(1));
    // Twice the area, below 0 when the points go round the other way.
    let area: f32 = edges().map(|(a, b)| a.0 * b.1 - a.1 * b.0).sum();
    if !mask.is_empty() && area == 0.0 {
        return Vec::new();
    }
    let turn = area.signum();
    sides.extend(edges().map(|(a, b)| (*a, (turn * (a.1 - b.1), turn * (b.0 - a.0)))));
    for (at, way) in sides {
        // How far inside a corner is.
        let inside = |c: &Corner| (c.pos.0 - at.0) * way.0 + (c.pos.1 - at.1) * way.1;
        let mut out = Vec::with_capacity(poly.len() + 1);
        for (i, a) in poly.iter().enumerate() {
            let b = &poly[(i + 1) % poly.len()];
            let (da, db) = (inside(a), inside(b));
            if da >= 0.0 {
                out.push(*a);
            }
            if (da >= 0.0) != (db >= 0.0) {
                let f = da / (da - db);
                let mix = |a: (f32, f32), b: (f32, f32)| (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
                out.push(Corner { pos: mix(a.pos, b.pos), texel: mix(a.texel, b.texel) });
            }
        }
        poly = out;
    }
    poly
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_saturation_follows_its_quad_through_the_sort() {
        let (mut l, r) = (DrawList::default(), Rect::new(0.0, 0.0, 10.0, 10.0));
        l.raise(5);
        l.set_saturation(0.4);
        l.push_clipped(quad(r), &r);
        l.set_saturation(1.0);
        l.raise(-5);
        l.push_clipped(quad(r), &r);
        assert_eq!((l.saturation(0), l.saturation(1)), (0.4, 1.0));
        l.sort();
        assert_eq!((l.saturation(0), l.saturation(1)), (1.0, 0.4));
        l.clear();
        assert_eq!(l.saturation(1), 1.0);
    }

    #[test]
    fn a_colour_brightens_to_twice_the_texel_at_most() {
        let (mut l, r) = (DrawList::default(), Rect::new(0.0, 0.0, 10.0, 10.0));
        for color in [[0.0, 255.0, 0.0, 1.0], [1.4, 0.56, -1.0, 3.0]] {
            l.push_clipped(Quad { color, ..quad(r) }, &r);
        }
        assert_eq!([l.quads[0].color, l.quads[1].color], [[0.0, 2.0, 0.0, 1.0], [1.4, 0.56, 0.0, 1.0]]);
    }

    fn quad(dst: Rect) -> Quad {
        Quad {
            dst,
            src: Rect::new(0.0, 0.0, 10.0, 10.0),
            tile: None,
            tex: TexRef::Texture("a.tex".into()),
            color: [1.0; 4],
        }
    }

    #[test]
    fn a_transform_scales_and_moves_before_the_clip() {
        let mut list = DrawList::default();
        let outer = list.push_transform(Transform::new(2.0, 0.0, (100.0, 50.0)));
        assert_eq!(outer, None);
        list.push_clipped(quad(Rect::new(-10.0, 0.0, 10.0, 10.0)), &Rect::new(100.0, 0.0, 200.0, 200.0));
        assert_eq!(list.quads[0].dst, Rect::new(100.0, 50.0, 120.0, 70.0));
        assert_eq!(list.quads[0].src, Rect::new(5.0, 0.0, 10.0, 10.0));
        assert!(list.corners(0).is_none());
        list.set_transform(outer);
        list.push_clipped(quad(Rect::new(0.0, 0.0, 1.0, 1.0)), &Rect::new(0.0, 0.0, 9.0, 9.0));
        assert_eq!(list.quads[1].dst, Rect::new(0.0, 0.0, 1.0, 1.0));
    }

    #[test]
    fn a_turned_quad_keeps_its_corners_through_the_clip_and_the_sort() {
        let mut list = DrawList::default();
        let screen = Rect::new(0.0, 0.0, 100.0, 100.0);
        // Down from (50, 40), 20 long at twice the size, inside another transform.
        list.push_transform(Transform::new(2.0, 0.0, (50.0, 0.0)));
        list.push_transform(Transform::new(1.0, std::f32::consts::FRAC_PI_2, (0.0, 20.0)));
        list.raise(1);
        list.push_clipped(quad(Rect::new(0.0, -1.0, 20.0, 1.0)), &screen);
        list.push_clipped(quad(Rect::new(0.0, -1.0, 20.0, 1.0)), &Rect::new(0.0, 0.0, 100.0, 60.0));
        list.push_clipped(quad(Rect::new(0.0, -1.0, 20.0, 1.0)), &Rect::new(0.0, 0.0, 10.0, 10.0));
        list.set_transform(None);
        list.raise(-1);
        list.push_clipped(quad(screen), &screen);
        list.sort();
        assert_eq!(list.quads.len(), 3, "one is clipped away");
        assert!(list.corners(0).is_none(), "the lower quad goes first");
        let near = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3;
        let whole = list.corners(1).unwrap();
        assert!(near(whole[0].pos, (52.0, 40.0)) && near(whole[2].pos, (48.0, 80.0)), "{whole:?}");
        assert_eq!(whole[2].texel, (10.0, 10.0));
        // Half of it: the texels stop half way along.
        let half = list.corners(2).unwrap();
        assert!((list.quads[2].dst.bottom - 60.0).abs() < 1e-3);
        assert!(half.iter().all(|c| c.texel.0 <= 5.001), "{half:?}");
    }

    #[test]
    fn a_mask_cuts_what_is_drawn_through_it() {
        let mut list = DrawList::default();
        let screen = Rect::new(0.0, 0.0, 100.0, 100.0);
        list.push_transform(Transform::new(2.0, 0.0, (10.0, 0.0)));
        // The lower left half, given in both directions.
        for mask in [[(0.0, 0.0), (10.0, 10.0), (0.0, 10.0)], [(0.0, 0.0), (0.0, 10.0), (10.0, 10.0)]] {
            list.set_mask(Some(&mask));
            list.push_clipped(quad(Rect::new(0.0, 0.0, 10.0, 10.0)), &screen);
        }
        list.set_mask(Some(&[(0.0, 0.0), (0.0, 0.0), (0.0, 10.0)]));
        list.push_clipped(quad(Rect::new(0.0, 0.0, 10.0, 10.0)), &screen);
        list.set_mask(None);
        list.push_clipped(quad(Rect::new(0.0, 0.0, 10.0, 10.0)), &screen);
        assert_eq!(list.quads.len(), 3, "a mask with nothing in it shows nothing");
        assert!(list.corners(2).is_none());
        for i in 0..2 {
            let corners = list.corners(i).unwrap();
            assert!(corners.iter().all(|c| c.texel.1 >= c.texel.0 - 1e-3), "{corners:?}");
            assert!(corners.iter().any(|c| c.pos == (30.0, 20.0) && c.texel == (10.0, 10.0)), "{corners:?}");
        }
    }

    #[test]
    fn an_alpha_mask_stays_with_its_quads_through_the_sort() {
        let mut list = DrawList::default();
        let screen = Rect::new(0.0, 0.0, 100.0, 100.0);
        let mask = Arc::new(AlphaMask { texture: "m.tex".into(), rect: screen });
        list.raise(1);
        list.set_alpha_mask(Some(mask.clone()));
        list.push_clipped(quad(Rect::new(1.0, 0.0, 2.0, 1.0)), &screen);
        list.push_transform(Transform::about((50.0, 50.0), 1.0));
        list.push_clipped(quad(Rect::new(40.0, 40.0, 60.0, 60.0)), &screen);
        list.set_transform(None);
        list.set_alpha_mask(None);
        list.raise(-1);
        list.push_clipped(quad(Rect::new(3.0, 0.0, 4.0, 1.0)), &screen);
        list.sort();
        let masked = |list: &DrawList| (0..3).map(|i| list.alpha_mask(i).is_some()).collect::<Vec<_>>();
        assert_eq!(masked(&list), [false, true, true]);
        assert_eq!(list.alpha_mask(1), Some(&mask));
        assert!(list.corners(2).is_some() && list.corners(1).is_none());
        list.clear();
        assert_eq!(masked(&list), [false; 3]);
    }

    #[test]
    fn clipping_adjusts_source() {
        let mut list = DrawList::default();
        list.push_clipped(
            Quad {
                dst: Rect::new(0.0, 0.0, 100.0, 50.0),
                src: Rect::new(0.0, 0.0, 10.0, 10.0),
                tile: None,
                tex: TexRef::Texture("a.tex".into()),
                color: [1.0; 4],
            },
            &Rect::new(50.0, 25.0, 200.0, 200.0),
        );
        let q = &list.quads[0];
        assert_eq!(q.dst, Rect::new(50.0, 25.0, 100.0, 50.0));
        assert_eq!(q.src, Rect::new(5.0, 5.0, 10.0, 10.0));
        list.fill(Rect::new(0.0, 0.0, 1.0, 1.0), [1.0; 4], &Rect::new(5.0, 5.0, 6.0, 6.0));
        assert_eq!(list.quads.len(), 1, "fully clipped quads are dropped");
    }

    #[test]
    fn turned_quads_turn_clockwise_and_are_clipped() {
        let mut list = DrawList::default();
        let screen = Rect::new(0.0, 0.0, 100.0, 100.0);
        let (dst, src) = (Rect::new(40.0, 30.0, 60.0, 50.0), Rect::new(0.0, 0.0, 20.0, 20.0));
        // A quarter turn about the bottom centre takes the top edge to the right.
        let quarter = std::f32::consts::FRAC_PI_2;
        let q = Quad { src, ..quad(dst) };
        list.push_transform(Transform::about((50.0, 50.0), quarter));
        list.push_clipped(q.clone(), &screen);
        let near = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 0.001 && (a.1 - b.1).abs() < 0.001;
        let p = list.corners(0).unwrap();
        assert_eq!(p.len(), 4);
        assert!(near(p[0].pos, (70.0, 40.0)) && near(p[0].texel, (0.0, 0.0)), "{p:?}");
        assert!(near(p[2].pos, (50.0, 60.0)) && near(p[2].texel, (20.0, 20.0)), "{p:?}");
        // Clipped to x < 60, the texture's upper half goes.
        list.push_clipped(q.clone(), &Rect::new(0.0, 0.0, 60.0, 100.0));
        let p = list.corners(1).unwrap();
        assert!(p.iter().all(|c| c.pos.0 <= 60.001 && c.texel.1 >= 9.999), "{p:?}");
        // Not turned, it stays an ordinary quad.
        list.set_transform(Some(Transform::about((50.0, 50.0), 0.0)));
        list.push_clipped(q.clone(), &screen);
        assert_eq!((list.quads[2].dst, list.corners(2)), (dst, None));
        list.push_clipped(q, &Rect::new(0.0, 0.0, 10.0, 10.0));
        assert_eq!(list.quads.len(), 3, "fully clipped quads are dropped");
    }

    #[test]
    fn text_lies_over_the_pictures_at_its_depth() {
        let mut list = DrawList::default();
        let screen = Rect::new(0.0, 0.0, 100.0, 100.0);
        let add = |list: &mut DrawList, pass: Pass, x: f32| {
            list.set_pass(pass);
            list.fill(Rect::new(x, 0.0, x + 1.0, 1.0), [1.0; 4], &screen);
        };
        add(&mut list, Pass::Shadow, 0.0);
        add(&mut list, Pass::Text, 1.0);
        add(&mut list, Pass::Shadow, 2.0);
        add(&mut list, Pass::Text, 3.0);
        add(&mut list, Pass::Sprite, 4.0);
        list.raise(1);
        add(&mut list, Pass::Sprite, 5.0);
        list.sort();
        let order: Vec<_> = list.quads.iter().map(|q| q.dst.left as i32).collect();
        assert_eq!(order, [4, 0, 2, 1, 3, 5]);
    }

    #[test]
    fn quads_sort_by_layer_then_depth_then_order() {
        let mut list = DrawList::default();
        let screen = Rect::new(0.0, 0.0, 100.0, 100.0);
        let add = |list: &mut DrawList, x: f32| list.fill(Rect::new(x, 0.0, x + 1.0, 1.0), [1.0; 4], &screen);
        list.new_layer();
        let base = list.depth();
        list.raise(3);
        add(&mut list, 0.0);
        list.new_layer();
        add(&mut list, 1.0);
        list.set_depth(base);
        list.raise(20);
        add(&mut list, 2.0);
        list.set_depth(base);
        add(&mut list, 3.0);
        add(&mut list, 4.0);
        list.sort();
        let order = |list: &DrawList| list.quads.iter().map(|q| q.dst.left as i32).collect::<Vec<_>>();
        assert_eq!(order(&list), [3, 4, 0, 2, 1]);
        // What is sorted stays put; a later layer goes over it.
        list.new_layer();
        list.raise(1);
        add(&mut list, 5.0);
        list.raise(-1);
        add(&mut list, 6.0);
        list.sort();
        assert_eq!(order(&list), [3, 4, 0, 2, 1, 6, 5]);
    }
}
