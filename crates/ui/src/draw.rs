//! The draw list the window tree produces each frame: textured, tinted quads
//! in screen pixels, already clipped on the CPU, in back-to-front order.

use std::sync::Arc;

use crate::geom::Rect;

#[derive(Debug, Clone, PartialEq)]
pub enum TexRef {
    /// The glyph atlas ([`crate::font::GlyphAtlas`]). Its texels (0,0)..(2,2)
    /// are opaque, so solid fills use it with a source rect inside them.
    Glyphs,
    /// A `.tex` by archive path (`UI/Assets/Textures/Foo.tex`).
    Texture(Arc<str>),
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

#[derive(Debug, Clone, Default)]
pub struct DrawList {
    pub quads: Vec<Quad>,
}

impl DrawList {
    pub fn clear(&mut self) {
        self.quads.clear();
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
}
