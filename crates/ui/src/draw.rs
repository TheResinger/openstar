//! The draw list the window tree produces each frame: textured, tinted quads
//! in screen pixels, already clipped on the CPU, in back-to-front order.
//!
//! The order is not the one the quads are added in: like the client's
//! renderer, the list keeps a [`Depth`] that the drawing windows raise, and
//! [`DrawList::sort`] puts the quads in its order (`spec/rules/window-drawing.md`).

use std::sync::Arc;

use crate::geom::Rect;

#[derive(Debug, Clone, PartialEq)]
pub enum TexRef {
    /// The glyph atlas ([`crate::font::GlyphAtlas`]). Its texels (0,0)..(2,2)
    /// are opaque, so solid fills use it with a source rect inside them.
    Glyphs,
    /// A `.tex` by archive path (`UI/Assets/Textures/Foo.tex`).
    Texture(Arc<str>),
    /// A turned quad, already clipped: `dst` is its bounding box and `src` is not used.
    Polygon(Arc<Polygon>),
    /// A zone map's picture ([`crate::zone_map`]); `src` is in its map pixels.
    ZoneMap(Arc<crate::zone_map::MapPicture>),
}

/// A convex polygon of `texture`, its corners in order as screen pixels and texels.
#[derive(Debug, Clone, PartialEq)]
pub struct Polygon {
    pub texture: Arc<str>,
    pub points: Vec<([f32; 2], [f32; 2])>,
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

/// Source rect for a solid fill from the glyph atlas.
pub const SOLID_SRC: Rect = Rect::new(0.5, 0.5, 1.5, 1.5);

/// Where a quad is drawn among the others: by layer, then by depth in it, then in the order they were added
/// (**PROVISIONAL**: how the renderer orders equal depths is not read).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Depth {
    layer: u32,
    depth: i32,
}

#[derive(Debug, Clone, Default)]
pub struct DrawList {
    pub quads: Vec<Quad>,
    /// The depth of each of the quads added since the last [`sort`](Self::sort), the last ones in `quads`.
    keys: Vec<Depth>,
    current: Depth,
    /// The last layer given out.
    layers: u32,
}

impl DrawList {
    pub fn clear(&mut self) {
        self.quads.clear();
        self.keys.clear();
        (self.current, self.layers) = (Depth::default(), 0);
    }

    /// The depth the next quads get. A window puts back the one it started at when it is done.
    pub fn depth(&self) -> Depth {
        self.current
    }

    pub fn set_depth(&mut self, depth: Depth) {
        self.current = depth;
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
        let keys = std::mem::take(&mut self.keys);
        if keys.is_sorted() {
            return;
        }
        let added = self.quads.split_off(self.quads.len() - keys.len());
        let mut added: Vec<_> = keys.into_iter().zip(added).collect();
        added.sort_by_key(|(k, _)| *k);
        self.quads.extend(added.into_iter().map(|(_, q)| q));
    }

    /// Add `q` clipped to `clip`, shrinking the source rect in proportion.
    pub fn push_clipped(&mut self, mut q: Quad, clip: &Rect) {
        if q.color[3] <= 0.0 {
            return;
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
        self.quads.push(q);
        self.keys.push(self.current);
    }

    /// Add `q` turned clockwise by `angle` (radians) about `pivot` and clipped to `clip`. Only a
    /// [`TexRef::Texture`] turns; others are dropped.
    pub fn push_turned(&mut self, q: Quad, pivot: (f32, f32), angle: f32, clip: &Rect) {
        let Quad { dst, src, tile, tex: TexRef::Texture(texture), color } = q else { return };
        if color[3] <= 0.0 {
            return;
        }
        let (sin, cos) = angle.sin_cos();
        let turn = |x: f32, y: f32| {
            let (dx, dy) = (x - pivot.0, y - pivot.1);
            [pivot.0 + dx * cos - dy * sin, pivot.1 + dx * sin + dy * cos]
        };
        let mut points = vec![
            (turn(dst.left, dst.top), [src.left, src.top]),
            (turn(dst.right, dst.top), [src.right, src.top]),
            (turn(dst.right, dst.bottom), [src.right, src.bottom]),
            (turn(dst.left, dst.bottom), [src.left, src.bottom]),
        ];
        // Each side of the clip rect cuts off what lies outside it: the axis, the limit and which way is out.
        for (axis, limit, out) in [(0, clip.left, -1.0), (0, clip.right, 1.0), (1, clip.top, -1.0), (1, clip.bottom, 1.0)] {
            let mut kept = Vec::with_capacity(points.len() + 1);
            for (i, &a) in points.iter().enumerate() {
                let b = points[(i + 1) % points.len()];
                let (da, db) = ((a.0[axis] - limit) * out, (b.0[axis] - limit) * out);
                if da <= 0.0 {
                    kept.push(a);
                }
                if (da < 0.0 && db > 0.0) || (da > 0.0 && db < 0.0) {
                    let t = da / (da - db);
                    let mix = |p: [f32; 2], q: [f32; 2]| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
                    kept.push((mix(a.0, b.0), mix(a.1, b.1)));
                }
            }
            points = kept;
        }
        if points.len() < 3 {
            return;
        }
        let bound = |axis: usize, f: fn(f32, f32) -> f32| points.iter().map(|p| p.0[axis]).reduce(f).unwrap_or(0.0);
        let dst = Rect::new(bound(0, f32::min), bound(1, f32::min), bound(0, f32::max), bound(1, f32::max));
        self.quads.push(Quad { dst, src, tile, tex: TexRef::Polygon(Arc::new(Polygon { texture, points })), color });
        self.keys.push(self.current);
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

#[cfg(test)]
mod tests {
    use super::*;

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
        let q = Quad { dst, src, tile: None, tex: TexRef::Texture("a.tex".into()), color: [1.0; 4] };
        list.push_turned(q.clone(), (50.0, 50.0), quarter, &screen);
        let near = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() < 0.001 && (a[1] - b[1]).abs() < 0.001;
        let TexRef::Polygon(p) = &list.quads[0].tex else { panic!() };
        assert_eq!(p.points.len(), 4);
        assert!(near(p.points[0].0, [70.0, 40.0]) && near(p.points[0].1, [0.0, 0.0]), "{:?}", p.points);
        assert!(near(p.points[2].0, [50.0, 60.0]) && near(p.points[2].1, [20.0, 20.0]), "{:?}", p.points);
        // Clipped to x < 60, the texture's upper half goes.
        list.push_turned(q.clone(), (50.0, 50.0), quarter, &Rect::new(0.0, 0.0, 60.0, 100.0));
        let TexRef::Polygon(p) = &list.quads[1].tex else { panic!() };
        assert!(p.points.iter().all(|(at, uv)| at[0] <= 60.001 && uv[1] >= 9.999), "{:?}", p.points);
        list.push_turned(q, (50.0, 50.0), 0.0, &Rect::new(0.0, 0.0, 10.0, 10.0));
        assert_eq!(list.quads.len(), 2, "fully clipped quads are dropped");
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
