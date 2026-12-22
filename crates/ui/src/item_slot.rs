//! The `ItemSlotWindow` class (`Apollo.ItemSlotWindow`, vtable `0x140b71330`): one equipped slot and the item in it.
//! What the control does is written up in `spec/rules/item-slot-window.md`.
//!
//! It is a [`crate::bag`] of one cell: the script host (`openstar-lua`'s `item_slot_window`) fills the cell each
//! frame, and the mouse on it queues the same [`crate::BagAction`]s.

use crate::bag::{content_rect, BagCell, BAG_ITEM, RARITY_BORDERS};
use crate::color::Color;
use crate::draw::DrawList;
use crate::form::FormNode;
use crate::geom::Rect;
use crate::render::draw_sprite;
use crate::resources::UiResources;
use crate::tree::{Window, WindowId, WindowTree};

/// An ItemSlotWindow's state.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ItemSlotData {
    /// The equipped slot (`EquipmentSlot`, `+0x408`) and its item.
    pub cell: BagCell,
    /// `ItemFrame` (`+0xa18`), under the item.
    pub frame: String,
    /// `WhenEmpty` (`+0xa48`), in place of an item's icon.
    pub when_empty: String,
}

impl ItemSlotData {
    /// The form's attributes (`FUN_1406d9470`). A sprite the form does not name is none: the constructor's
    /// `HuddieNameplateFrame` does not outlast it. `LockedIcon` (`+0xa78`) is not kept, as nothing draws it.
    pub fn from_node(node: &FormNode) -> ItemSlotData {
        let sprite = |k: &str| node.attr(k).unwrap_or_default().to_owned();
        let slot = node.attr("EquipmentSlot").and_then(|v| v.trim().parse().ok()).unwrap_or(0);
        ItemSlotData {
            cell: BagCell { slot, item: None },
            frame: sprite("ItemFrame"),
            when_empty: sprite("WhenEmpty"),
        }
    }
}

impl WindowTree {
    /// Every item slot window on the screen and its equipped slot.
    pub fn shown_item_slots(&self) -> Vec<(WindowId, u32)> {
        self.shown_with(|w| w.item_slot.as_ref().map(|s| s.cell.slot))
    }

    /// `FUN_1406d8920`: the frame, the item or what shows without one, and the drag's marks.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_item_slot(
        &self,
        id: WindowId,
        w: &Window,
        s: &ItemSlotData,
        res: &mut UiResources,
        opacity: f32,
        t: f32,
        clip: &Rect,
        out: &mut DrawList,
    ) {
        // PROVISIONAL: FUN_140109900's -1 is read as no limit on the frame's border. No stock form gives a frame.
        let inner = content_rect(res, &s.frame, w.client, f32::INFINITY);
        let mut draw = |name: &str, r: Rect| draw_sprite(res, name, r, Color::WHITE, opacity, t, None, clip, out);
        draw(&s.frame, w.client);
        let drag = self.drag();
        match s.cell.item.as_ref().filter(|i| !i.icon.is_empty()) {
            None => draw(&s.when_empty, inner),
            Some(item) => {
                draw(&item.icon, inner);
                if let Some(border) = (item.quality as usize).checked_sub(1).and_then(|q| RARITY_BORDERS.get(q)) {
                    draw(&format!("UI_RarityBorder_{border}"), inner);
                }
                if drag.is_some_and(|d| d.source == id) {
                    draw("UI_BK3_ItemDrag_OriginalNoGlow", inner);
                }
            }
        }
        // The class's own answer to the drag (`FUN_1406d8c90`), whatever a handler gave.
        match drag.filter(|d| d.target == Some(id)) {
            Some(d) if d.kind == BAG_ITEM => draw("UI_BK3_ItemDrag_DestinationNoGlow", inner),
            Some(_) => draw("UI_BK3_ItemDrag_DestinationDeniedNoGlow", inner),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bag::BagItem;
    use crate::draw::TexRef;
    use crate::form::FormDoc;
    use crate::input::MouseButton;
    use crate::tree::Parent;
    use crate::BagAction;

    /// `Head` as in the stock Character form, and one with a frame that is 4 wide on the left and 3 at the bottom.
    const FORM: &str = r#"<Forms>
  <Form Class="Window" Name="Root" LAnchorPoint="0" TAnchorPoint="0" RAnchorPoint="1" BAnchorPoint="1">
    <Control Class="ItemSlotWindow" Name="Head" RAnchorOffset="48" BAnchorOffset="48" EquipmentSlot="2" WhenEmpty="Empty"/>
    <Control Class="ItemSlotWindow" Name="Framed" LAnchorOffset="100" RAnchorOffset="148" BAnchorOffset="48"
      ItemFrame="Frame" WhenEmpty="Empty" LockedIcon="Icon"/>
  </Form>
</Forms>"#;

    const NAMES: [&str; 6] = [
        "Empty",
        "Icon",
        "UI_RarityBorder_Green",
        "UI_BK3_ItemDrag_OriginalNoGlow",
        "UI_BK3_ItemDrag_DestinationNoGlow",
        "UI_BK3_ItemDrag_DestinationDeniedNoGlow",
    ];

    fn setup() -> (WindowTree, UiResources, WindowId, WindowId) {
        let mut res = UiResources::empty();
        let plain = NAMES.map(|n| {
            format!(
                r#"<Sprite Name="{n}"><Frame Texture="{n}.tga" x0="0" x1="0" x2="10" x3="10" x4="10" x5="10"
                  y0="0" y1="0" y2="10" y3="10" y4="10" y5="10" Stretchy="1"/></Sprite>"#
            )
        });
        let frame = r#"<Sprite Name="Frame"><Frame Texture="Frame.tga" x0="0" x1="4" x2="10" x3="10" x4="10" x5="10"
            y0="0" y1="0" y2="7" y3="7" y4="7" y5="10" Stretchy="1"/></Sprite>"#;
        let sheet = format!("<Sprites>{frame}{}</Sprites>", plain.concat());
        res.sprites.load_sheet("S", &sheet, &res.colors.clone()).unwrap();
        let doc = FormDoc::parse(FORM).unwrap();
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let root = tree.create_form(&doc.form("Root").unwrap(), Parent::Default, Some(1), &res);
        let (head, framed) = (tree.find_child(root, "Head").unwrap(), tree.find_child(root, "Framed").unwrap());
        tree.layout(&res);
        (tree, res, head, framed)
    }

    fn put(tree: &mut WindowTree, id: WindowId, quality: u32) {
        let item = BagItem { guid: 7, icon: "Icon".into(), quality, count: 1, ..BagItem::default() };
        tree.get_mut(id).unwrap().item_slot.as_mut().unwrap().cell.item = Some(item);
    }

    /// The textures drawn in window `id`, in order, and where the last went.
    fn drawn(tree: &mut WindowTree, res: &mut UiResources, id: WindowId) -> (Vec<String>, Rect) {
        let mut out = DrawList::default();
        let w = tree.get(id).unwrap();
        tree.draw_item_slot(id, w, w.item_slot.as_ref().unwrap(), res, 1.0, 0.0, &w.client, &mut out);
        let mut names: Vec<String> = Vec::new();
        for q in &out.quads {
            let TexRef::Texture(path) = &q.tex else { panic!("{q:?}") };
            let name = path.trim_end_matches(".tex").to_owned();
            if names.last() != Some(&name) {
                names.push(name);
            }
        }
        (names, out.quads.last().unwrap().dst)
    }

    #[test]
    fn the_form_names_the_slot_and_the_sprites() {
        let (tree, _, head, framed) = setup();
        let slot = |id| tree.get(id).unwrap().item_slot.clone().unwrap();
        assert_eq!((slot(head).cell.slot, slot(head).when_empty.as_str(), slot(head).frame.as_str()), (2, "Empty", ""));
        assert_eq!((slot(framed).cell.slot, slot(framed).frame.as_str()), (0, "Frame"));
        assert_eq!(tree.shown_item_slots(), [(head, 2), (framed, 0)]);
        assert!(tree.shown_bags().is_empty());
    }

    #[test]
    fn the_item_is_drawn_in_the_frame_with_its_border() {
        let (mut tree, mut res, head, framed) = setup();
        let inner = Rect::new(104.0, 0.0, 148.0, 45.0);
        assert_eq!(drawn(&mut tree, &mut res, framed), (vec!["Frame".into(), "Empty".into()], inner));
        put(&mut tree, framed, 3);
        let names = ["Frame", "Icon", "UI_RarityBorder_Green"].map(str::to_owned).to_vec();
        assert_eq!(drawn(&mut tree, &mut res, framed), (names, inner));
        // Without a frame, all of the client area; no border outside qualities 1 to 7.
        for quality in [0, 8] {
            put(&mut tree, head, quality);
            let all = Rect::new(0.0, 0.0, 48.0, 48.0);
            assert_eq!(drawn(&mut tree, &mut res, head), (vec!["Icon".into()], all));
        }
    }

    #[test]
    fn a_drag_marks_its_source_and_its_target() {
        let (mut tree, mut res, head, framed) = setup();
        put(&mut tree, head, 0);
        tree.begin_drag(head, BAG_ITEM, "", 2, "", false);
        tree.set_drag_target(Some(framed), crate::DragResult::Accept);
        assert_eq!(drawn(&mut tree, &mut res, head).0, ["Icon", "UI_BK3_ItemDrag_OriginalNoGlow"]);
        let target = |tree: &mut WindowTree, res: &mut UiResources| drawn(tree, res, framed).0.pop().unwrap();
        assert_eq!(target(&mut tree, &mut res), "UI_BK3_ItemDrag_DestinationNoGlow");
        tree.begin_drag(head, "DDNonCombat", "", 2, "", false);
        tree.set_drag_target(Some(framed), crate::DragResult::Invalid);
        assert_eq!(target(&mut tree, &mut res), "UI_BK3_ItemDrag_DestinationDeniedNoGlow");
    }

    #[test]
    fn the_mouse_acts_on_the_item_like_on_a_bags() {
        let (mut tree, _, head, _) = setup();
        let click = |tree: &mut WindowTree| {
            tree.mouse_button(MouseButton::Right, true);
            tree.mouse_button(MouseButton::Right, false);
            tree.take_bag_actions()
        };
        tree.mouse_move(20.0, 20.0);
        assert!(click(&mut tree).is_empty(), "no item");
        put(&mut tree, head, 1);
        let clicked = BagAction::Click { window: head, slot: 2, button: MouseButton::Right, modifiers: 0 };
        assert_eq!(click(&mut tree), [clicked]);
        assert!(!tree.bag_wheel(head, 1.0, 1), "the wheel is a bag's");
        tree.mouse_button(MouseButton::Left, true);
        tree.time += 0.2;
        tree.mouse_move(30.0, 20.0);
        assert_eq!(tree.take_bag_actions(), [BagAction::BeginDrag { window: head, slot: 2 }]);
    }
}
