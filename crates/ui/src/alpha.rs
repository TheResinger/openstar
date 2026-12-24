//! `TestAlpha` (window flag bit 21): a button whose skin is see-through where the mouse is does not have the mouse
//! (`FUN_1400c3f20`), so that ones that overlap, as the hexagons of the character creation do, share it by their shapes.
//!
//! The textures are the host's: it lends the tree an [`AlphaTest`], which can be made of [`sprite_alpha`].

use std::rc::Rc;

use crate::geom::Rect;
use crate::sprite::{pieces, ButtonState, SpriteLibrary, MAX_LAYER_DEPTH};
use crate::tree::{Window, WindowId, WindowTree};

/// How opaque a sprite, in a button state, drawn into a rect is at a place on the screen, 0 to 1.
pub type AlphaTest = Rc<dyn Fn(&str, ButtonState, Rect, (f32, f32)) -> f32>;

/// The least alpha that has the mouse is over this (button `+0x198`, `FUN_1400c3880`).
const THRESHOLD: f32 = 0.5;

/// The alpha of sprite `name` drawn into `rect` at `at` (`FUN_140109ab0` -> `FUN_1400ffa10`): its frame's texel there, and
/// a composite's layers summed up to 1. `texel(texture, x, y)` gives a texture's alpha, 1 for one that cannot be read, as
/// in the client. **PROVISIONAL**: an animated sprite's first frame counts, not the one shown.
pub fn sprite_alpha(
    sprites: &SpriteLibrary, name: &str, state: ButtonState, rect: Rect, at: (f32, f32),
    texel: &dyn Fn(&str, u32, u32) -> f32,
) -> f32 {
    fn of(
        sprites: &SpriteLibrary, name: &str, state: ButtonState, rect: Rect, at: (f32, f32),
        texel: &dyn Fn(&str, u32, u32) -> f32, depth: usize,
    ) -> f32 {
        let Some(sprite) = sprites.get(name) else { return 0.0 };
        if sprite.frames.is_empty() {
            if depth >= MAX_LAYER_DEPTH {
                return 0.0;
            }
            let state_name = crate::sprite::STATE_NAMES[state as usize];
            let skin = if sprite.icon_button { sprites.get(&format!("{name}{state_name}")) } else { None };
            let layers = &skin.as_ref().unwrap_or(&sprite).layers;
            return layers.iter().map(|l| of(sprites, l, state, rect, at, texel, depth + 1)).sum::<f32>().min(1.0);
        }
        let Some((x, y)) = sprite.button_cell(state) else { return 0.0 };
        let f = &sprite.frames[0];
        let place = pieces(&x, &y, rect, false, f.stretchy, f.mirrored()).into_iter().find(|p| p.0.contains(at.0, at.1));
        let Some((dst, src, tile)) = place else { return 0.0 };
        let mut u = src.left + (at.0 - dst.left) / dst.width() * (src.right - src.left);
        let mut v = src.top + (at.1 - dst.top) / dst.height() * (src.bottom - src.top);
        if let Some(t) = tile {
            u = t.left + (u - t.left).rem_euclid(t.width().max(1.0));
            v = t.top + (v - t.top).rem_euclid(t.height().max(1.0));
        }
        if u < 0.0 || v < 0.0 { 0.0 } else { texel(&f.texture, u as u32, v as u32) }
    }
    of(sprites, name, state, rect, at, texel, 0)
}

impl WindowTree {
    /// Lend the tree the look of the textures; without it `TestAlpha` changes nothing.
    pub fn set_alpha_test(&mut self, test: AlphaTest) {
        self.alpha_test = Some(test);
    }

    /// Whether window `id`, which the mouse is inside, is solid there.
    pub(crate) fn solid_at(&self, id: WindowId, w: &Window, x: f32, y: f32) -> bool {
        let (Some(test), Some(b), true) = (&self.alpha_test, &w.button, w.test_alpha) else { return true };
        if b.base.is_empty() || b.draw_as_checkbox {
            return true;
        }
        let state = self.button_state(id, w).unwrap_or(ButtonState::Normal);
        test(&b.base, state, w.rect, (x, y)) > THRESHOLD
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::FormDoc;
    use crate::tree::Parent;
    use crate::UiResources;

    #[test]
    fn overlapping_buttons_share_the_mouse_by_their_shapes() {
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="F" RAnchorOffset="150" BAnchorOffset="100">
                <Control Class="Button" Base="a" Name="A" TestAlpha="1" RAnchorOffset="100" BAnchorOffset="100"/>
                <Control Class="Button" Base="b" Name="B" TestAlpha="1" LAnchorOffset="50" RAnchorOffset="150" BAnchorOffset="100"/>
            </Form></Forms>"#,
        )
        .unwrap();
        let res = UiResources::empty();
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        tree.layout(&res);
        let over = |t: &WindowTree, x| t.get(t.hit_test(x, 50.0).unwrap()).unwrap().name.clone();
        assert_eq!(over(&tree, 60.0), "B");
        // Each is solid in the middle 40 of its rect.
        tree.set_alpha_test(Rc::new(|_, _, rect, (x, _)| {
            if (x - (rect.left + rect.right) * 0.5).abs() < 20.0 { 1.0 } else { 0.5 }
        }));
        assert_eq!([60.0, 100.0, 5.0].map(|x| over(&tree, x)), ["A", "B", "F"]);
    }
}
