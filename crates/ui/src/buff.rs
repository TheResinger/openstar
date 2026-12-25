//! The icons of a `BuffContainerWindow` (`Apollo.BuffContainerWindow`, vtable `0x140b6d860`), each a child window of the
//! class `BuffWindow` (`Apollo.BuffWindow`, vtable `0x140b6daa0`). What the two do is written up in
//! `spec/rules/buff-windows.md`.
//!
//! The script host (`openstar-lua`'s `buff_window`) makes a window for each buff of the container's unit, keeps its
//! [`BuffIcon`] and takes it away; here they are placed in the container's row and drawn.

use crate::color::Color;
use crate::draw::DrawList;
use crate::font::TextStyle;
use crate::geom::Rect;
use crate::render::{draw_sprite, draw_text};
use crate::resources::UiResources;
use crate::tree::{Parent, TextFlags, Window, WindowId, WindowTree};

/// The class bits (`buff + 0x14`, `openstar_rules::buff::class`) that wear each border (`FUN_1405b98a0`): spell classes 36,
/// 37 and 14, and 38 and 39.
const BUFF_BORDER: u32 = 0x4c;
const DEBUFF_BORDER: u32 = 0x30;

/// How long an icon swells as it comes and goes, seconds: out in the first half, back in the second.
const SWELL: f32 = 0.25;

/// The font its paint names.
const FONT: &str = "CRB_Pixel_O";

/// What a `BuffWindow` shows.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BuffIcon {
    /// The buff's id.
    pub id: u32,
    /// The spell's icon (`+0x410`).
    pub icon: String,
    /// The buff's class bits.
    pub class: u32,
    /// The time it has left as written, empty for none.
    pub time: String,
    pub count: i32,
    /// The container's `BuffOverlaySprite` and `DebuffOverlaySprite`, both empty without `ShowBuffTypeBorder`.
    pub buff_border: String,
    pub debuff_border: String,
    /// When it came, or once `gone` when its buff went (`+0x49c`), on the tree's clock.
    pub since: f64,
    /// Its buff is over: it closes up in a quarter of a second and goes.
    pub gone: bool,
}

/// The flag an icon has from its container (`FUN_1405bb6c0`), besides the tooltip type.
const INHERITED: &str = "IgnoreTooltipDelay";

impl WindowTree {
    /// A new icon at the end of `container`'s (`FUN_1405bb6c0`).
    pub fn add_buff_icon(&mut self, container: WindowId, icon: BuffIcon) -> Option<WindowId> {
        let c = self.get(container)?;
        let mut w = Window::new("BuffWindow", "");
        w.tooltip_type = c.tooltip_type;
        if c.has_flag(INHERITED) {
            w.styles.insert(INHERITED.to_owned());
        }
        w.anchor_points = [0.0, 0.0, 0.0, 1.0];
        w.sprite_start = self.time();
        w.buff = Some(Box::new(BuffIcon { since: self.time(), ..icon }));
        Some(self.insert(w, Parent::Window(container)))
    }

    /// `container`'s icons, in order.
    pub fn buff_icons(&self, container: WindowId) -> Vec<(WindowId, &BuffIcon)> {
        let children = self.get(container).map_or(&[][..], |w| w.children());
        children.iter().filter_map(|&c| Some((c, self.get(c)?.buff.as_deref()?))).collect()
    }

    /// Change icon window `id`; its place is not laid out for that.
    pub fn with_buff_icon(&mut self, id: WindowId, f: impl FnOnce(&mut BuffIcon)) {
        if let Some(b) = self.get_mut_unlaid(id).and_then(|w| w.buff.as_mut()) {
            f(b);
        }
    }

    /// The icon's buff is over (`FUN_1405b9d00`).
    pub fn end_buff_icon(&mut self, id: WindowId) {
        let now = self.time();
        self.with_buff_icon(id, |b| (b.gone, b.since) = (true, now));
    }

    /// Puts `container`'s icons in a row, each as wide as the row is high (`FUN_1405bae90`, `FUN_1400cd7a0`): from the left,
    /// or with `AlignBuffsRight` packed to the right, the first one leftmost either way. Returns the ones that have
    /// closed up and are to be destroyed.
    pub fn arrange_buff_icons(&mut self, container: WindowId) -> Vec<WindowId> {
        let Some(c) = self.get(container) else { return Vec::new() };
        let (client, right, now) = (c.client, c.has_flag("AlignBuffsRight"), self.time());
        let (mut done, mut row) = (Vec::new(), Vec::new());
        for (id, b) in self.buff_icons(container) {
            let left = SWELL - (now - b.since) as f32;
            match b.gone {
                true if left < 0.0 => done.push(id),
                true => row.push((id, (left / SWELL * client.height()).trunc())),
                false => row.push((id, client.height())),
            }
        }
        let total: f32 = row.iter().map(|r| r.1).sum();
        let mut at = if right { (client.width() - total).max(0.0) } else { 0.0 };
        for (id, width) in row {
            let offsets = [at, 0.0, at + width, 0.0];
            if self.get(id).is_some_and(|w| w.anchor_offsets != offsets) {
                self.get_mut(id).unwrap().anchor_offsets = offsets;
            }
            at += width;
        }
        done
    }
}

/// How far an icon has swelled `age` seconds after it came or its buff went, of its most.
fn swell(age: f32) -> f32 {
    let half = SWELL / 2.0;
    match age {
        a if a < half => a / half,
        a if a < SWELL => 1.0 - (a - half) / half,
        _ => 0.0,
    }
}

/// `FUN_1405b98a0`: the icon in a square 2 pixels inside the window, its border, the time left at the bottom right and the
/// count at the top left when there is more than one. **PROVISIONAL**: `PulseWhenExpiring` is not acted on; no stock form
/// sets it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_buff(
    w: &Window,
    b: &BuffIcon,
    now: f64,
    res: &mut UiResources,
    opacity: f32,
    t: f32,
    clip: &Rect,
    out: &mut DrawList,
) {
    let inner = w.client.inset(2.0, 2.0, 2.0, 2.0);
    let spare = (inner.width() - inner.height()) * 0.5;
    let square = inner.inset(spare.max(0.0), (-spare).max(0.0), spare.max(0.0), (-spare).max(0.0));
    let font = res.fonts.table.resolve(FONT);
    // PROVISIONAL: it swells by a number of the font's (vtable `+0x20`), taken as the line's height.
    let by = swell((now - b.since) as f32) * res.fonts.line_metrics(&font).2;
    let place = square.inset(-by, -by, -by, -by);
    draw_sprite(res, &b.icon, place, Color::WHITE, opacity, t, None, clip, out);
    if b.gone {
        return;
    }
    out.raise(1);
    let around = place.inset(-2.0, -2.0, -2.0, -2.0);
    for (sprite, classes) in [(&b.buff_border, BUFF_BORDER), (&b.debuff_border, DEBUFF_BORDER)] {
        if b.class & classes != 0 {
            draw_sprite(res, sprite, around, Color::WHITE, opacity, t, None, clip, out);
        }
    }
    out.raise(1);
    let style = TextStyle { font, color: Color::WHITE };
    if !b.time.is_empty() {
        let corner = TextFlags { right: true, bottom: true, ..TextFlags::default() };
        draw_text(res, &[(&b.time, &style)], place, corner, opacity, clip, out);
    }
    if b.count > 1 {
        draw_text(res, &[(&b.count.to_string(), &style)], place, TextFlags::default(), opacity, clip, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::TexRef;
    use crate::form::FormDoc;

    const FORM: &str = r#"<Forms><Form Class="Window" Name="Root" RAnchorOffset="400" BAnchorOffset="400">
        <Control Class="BuffContainerWindow" Name="Left" RAnchorOffset="200" BAnchorOffset="30" IgnoreMouse="1"
            IgnoreTooltipDelay="1"/>
        <Control Class="BuffContainerWindow" Name="Right" TAnchorOffset="50" RAnchorOffset="200" BAnchorOffset="80"
            AlignBuffsRight="1"/>
      </Form></Forms>"#;

    fn setup() -> (WindowTree, UiResources, WindowId, WindowId) {
        let mut res = UiResources::empty();
        let sprite = |n: &str| {
            format!(
                r#"<Sprite Name="{n}"><Frame Texture="{n}.tga" x0="0" x1="0" x2="10" x3="10" x4="10" x5="10"
                  y0="0" y1="0" y2="10" y3="10" y4="10" y5="10" Stretchy="1"/></Sprite>"#
            )
        };
        let sheet = format!("<Sprites>{}{}{}</Sprites>", sprite("Icon"), sprite("Good"), sprite("Bad"));
        res.sprites.load_sheet("T", &sheet, &res.colors.clone()).unwrap();
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let root = tree.create_form(&FormDoc::parse(FORM).unwrap().forms[0], Parent::Default, None, &res);
        tree.layout(&res);
        let (left, right) = (tree.find_child(root, "Left").unwrap(), tree.find_child(root, "Right").unwrap());
        (tree, res, left, right)
    }

    fn icon(id: u32) -> BuffIcon {
        let (buff_border, debuff_border) = ("Good".into(), "Bad".into());
        BuffIcon { id, icon: "Icon".into(), class: 0x05, count: 1, buff_border, debuff_border, ..Default::default() }
    }

    #[test]
    fn icons_stand_in_a_row_and_close_up_when_their_buff_goes() {
        let (mut tree, res, left, right) = setup();
        let lefts = |tree: &mut WindowTree, id: WindowId| {
            assert!(tree.arrange_buff_icons(id).is_empty());
            tree.layout(&res);
            let ids: Vec<_> = tree.buff_icons(id).iter().map(|(w, _)| *w).collect();
            ids.into_iter().map(|w| (tree.get(w).unwrap().rect.left, tree.get(w).unwrap().rect.width())).collect::<Vec<_>>()
        };
        for c in [left, right] {
            tree.add_buff_icon(c, icon(1));
            tree.add_buff_icon(c, icon(2));
        }
        assert_eq!(lefts(&mut tree, left), [(0.0, 30.0), (30.0, 30.0)]);
        assert_eq!(lefts(&mut tree, right), [(140.0, 30.0), (170.0, 30.0)]);
        let first = tree.buff_icons(left)[0].0;
        assert!(tree.get(first).unwrap().has_flag("IgnoreTooltipDelay"));
        assert_eq!(tree.hit_test(5.0, 5.0), Some(first), "it takes the mouse in a container that does not");
        tree.end_buff_icon(first);
        tree.advance(0.125);
        assert_eq!(lefts(&mut tree, left), [(0.0, 15.0), (15.0, 30.0)]);
        tree.advance(0.2);
        assert_eq!(tree.arrange_buff_icons(left), [first]);
    }

    #[test]
    fn an_icon_swells_as_it_comes_and_wears_its_border() {
        let (mut tree, mut res, left, _) = setup();
        let id = tree.add_buff_icon(left, icon(1)).unwrap();
        tree.arrange_buff_icons(left);
        tree.layout(&res);
        let drawn = |tree: &mut WindowTree, res: &mut UiResources| {
            let mut out = DrawList::default();
            tree.draw(res, &mut out);
            let textures = out.quads.iter().filter(|q| matches!(q.tex, TexRef::Texture(_)));
            textures.map(|q| (format!("{:?}", q.tex), q.dst)).collect::<Vec<_>>()
        };
        assert_eq!((swell(0.0), swell(0.125), swell(0.25), swell(9.0)), (0.0, 1.0, 0.0, 0.0));
        tree.advance(1.0);
        let q = drawn(&mut tree, &mut res);
        assert_eq!(q.len(), 2);
        assert!(q[0].0.contains("Icon") && q[1].0.contains("Good"), "{q:?}");
        assert_eq!((q[0].1, q[1].1), (Rect::new(2.0, 2.0, 28.0, 28.0), Rect::new(0.0, 0.0, 30.0, 30.0)));
        tree.with_buff_icon(id, |b| b.class = 0x12);
        assert!(drawn(&mut tree, &mut res)[1].0.contains("Bad"));
    }
}
