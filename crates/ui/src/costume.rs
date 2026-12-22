//! The `CostumeWindow` class (vtable `0x140b69f70`, `spec/rules/costume-window.md`): what 3D model a window shows, how
//! it is looked at and how far it is turned. The window draws the model from a texture of its own
//! (`FUN_1404f6590`), which the client renders ([`TexRef::Preview`](crate::TexRef::Preview)); nothing here touches
//! the GPU.
//!
//! **PROVISIONAL**: what the mouse does (a left drag turns the model, the wheel zooms, unless `DisableRotate` /
//! `DisableZoom`) and how fast it and the spin buttons turn it. The class's mouse and update functions are not read.

use std::collections::BTreeMap;

use crate::input::MouseButton;
use crate::tree::{WindowId, WindowTree};

/// Degrees a second `ToggleLeftSpin` and `ToggleRightSpin` turn the model. **PROVISIONAL**.
pub const TOGGLE_SPIN: f32 = 120.0;
/// Degrees a dragged pixel turns the model. **PROVISIONAL**.
const DRAG_DEGREES: f32 = 0.5;
/// How much nearer the camera comes for a notch of the wheel, and the nearest it gets. **PROVISIONAL**.
const WHEEL_ZOOM: f32 = 0.1;

/// A costume window across the client's window trees (the in-game UI, the store, the Options screen).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PreviewId {
    /// [`WindowTree::id`].
    pub tree: u32,
    pub window: WindowId,
}

/// Whose model a costume window shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum CostumeSource {
    #[default]
    None,
    /// A unit, by id (`SetCostume`).
    Unit(u32),
    /// A `Creature2` row (`SetCostumeToCreatureId`).
    Creature(u32),
    /// A race's undressed figure (`SetCostumeToRaceGender`).
    Figure { race: u8, sex: u8 },
}

/// An item put on the model over what its source wears.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct CostumeItem {
    /// `ItemDisplay` id.
    pub display: u32,
    /// The packed dye word (bit 31 and three ramp indices), 0 for the item's own colours.
    pub dye: u32,
}

/// What the client needs to know to build a costume window's model: a change of it is another model.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct CostumeLook {
    pub source: CostumeSource,
    /// What `SetItem` and `SetAttachment` (an item) and `RemoveItem` (`None`) changed, by `ItemSlot`.
    pub items: BTreeMap<u16, Option<CostumeItem>>,
}

/// A costume window's state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CostumeData {
    pub look: CostumeLook,
    /// Counts the natives that set the model, each of which the window answers with `ModelLoaded`.
    pub generation: u32,
    /// `ModelCamera.EnumName` of the model's camera to look through, and the one for a model without it.
    pub camera: String,
    pub fallback_camera: String,
    /// `Animated`: whether the model's sequence runs.
    pub animated: bool,
    /// `SetModelSequence`: a `ModelSequence` id, the stand by default.
    pub sequence: Option<u16>,
    pub sheathed: bool,
    /// The texture or sprite whose alpha cuts the picture out.
    pub mask: String,
    /// How far the model is turned, degrees.
    pub turn: f32,
    /// `SetSpin`: degrees a second. **PROVISIONAL**: the unit.
    pub spin: f32,
    /// `ToggleLeftSpin` and `ToggleRightSpin`.
    pub spin_left: bool,
    pub spin_right: bool,
    /// How much nearer the camera is than the model's own: 0 not at all, below 1.
    pub zoom: f32,
    pub can_rotate: bool,
    pub can_zoom: bool,
    /// Where the mouse last was in the drag that turns the model.
    grab: Option<f32>,
}

impl CostumeData {
    /// From a form's attributes. A `CostumeWindow` with no `Camera` looks through the portrait camera
    /// (**PROVISIONAL**).
    pub fn from_attrs<'a>(a: impl Fn(&str) -> Option<&'a str>) -> CostumeData {
        let flag = |k: &str| a(k).is_some_and(|v| v.trim() == "1");
        let text = |k: &str| a(k).unwrap_or("").trim().to_owned();
        CostumeData {
            camera: Some(text("Camera")).filter(|c| !c.is_empty()).unwrap_or_else(|| "Portrait".to_owned()),
            fallback_camera: text("FallbackCamera"),
            animated: flag("Animated"),
            mask: text("Mask"),
            can_rotate: !flag("DisableRotate"),
            can_zoom: !flag("DisableZoom"),
            ..CostumeData::default()
        }
    }

    /// Show another model: what was put on the last one goes with it. **PROVISIONAL**: that `SetCostume` drops the
    /// items `SetItem` put on is read from the stock addons, which put them on again after it.
    pub fn show(&mut self, source: CostumeSource) {
        self.look = CostumeLook { source, ..CostumeLook::default() };
        self.sequence = None;
        self.generation = self.generation.wrapping_add(1);
    }

    /// `SetItem` / `RemoveItem`.
    pub fn set_item(&mut self, slot: u16, item: Option<CostumeItem>) {
        self.look.items.insert(slot, item);
    }

    /// `SetAttachment`: the `ItemDisplay` shown in an `ItemSlot` (65 to 69 on a mount), 0 for none.
    pub fn attach(&mut self, slot: u16, display: u32) {
        if display == 0 {
            self.look.items.remove(&slot);
        } else {
            self.set_item(slot, Some(CostumeItem { display, dye: 0 }));
        }
    }

    /// `ResetSpin`: facing the camera, still.
    pub fn reset_spin(&mut self) {
        (self.turn, self.spin, self.spin_left, self.spin_right) = (0.0, 0.0, false, false);
    }

    /// Turn the model for `dt` seconds.
    pub(crate) fn advance(&mut self, dt: f64) {
        let toggled = f32::from(i8::from(self.spin_right) - i8::from(self.spin_left)) * TOGGLE_SPIN;
        self.rotate((self.spin + toggled) * dt as f32);
    }

    fn rotate(&mut self, degrees: f32) {
        self.turn = (self.turn + degrees).rem_euclid(360.0);
    }

    pub fn set_zoom(&mut self, zoom: f32) {
        self.zoom = if zoom.is_finite() { zoom.clamp(0.0, 0.9) } else { 0.0 };
    }
}

/// One costume window as it was drawn this frame ([`crate::DrawList::previews`]).
#[derive(Debug, Clone, PartialEq)]
pub struct PreviewDraw {
    pub id: PreviewId,
    /// The size of its texture in pixels: its client rect's (`+0x428` x `+0x42c`).
    pub width: u32,
    pub height: u32,
    pub costume: CostumeData,
}

impl WindowTree {
    /// Costume window `id`'s state; `None` for a window of another class. Nothing it changes moves a window.
    pub fn costume_mut(&mut self, id: WindowId) -> Option<&mut CostumeData> {
        self.get_mut_unlaid(id)?.costume.as_mut()
    }

    /// Costume window `id`'s model of `generation` is on screen: its `ModelLoaded` event, unless it has been given
    /// another model since.
    pub fn model_loaded(&mut self, id: WindowId, generation: u32) {
        if self.get(id).and_then(|w| w.costume.as_ref()).is_some_and(|c| c.generation == generation) {
            self.push_event("ModelLoaded", id, Vec::new());
        }
    }

    /// A left press on a costume window takes hold of its model.
    pub(crate) fn costume_press(&mut self, id: WindowId, button: MouseButton) {
        let x = self.mouse.0;
        if let Some(c) = self.costume_mut(id) {
            c.grab = (button == MouseButton::Left && c.can_rotate).then_some(x);
        }
    }

    /// The mouse moved: turn the model it holds.
    pub(crate) fn costume_drag(&mut self) {
        let (Some((id, _)), x) = (self.pressed, self.mouse.0) else { return };
        let Some(c) = self.costume_mut(id) else { return };
        let Some(from) = c.grab else { return };
        c.grab = Some(x);
        c.rotate((x - from) * DRAG_DEGREES);
    }

    /// The wheel over a costume window; whether it took it.
    pub(crate) fn costume_wheel(&mut self, id: WindowId, notches: f32) -> bool {
        let Some(c) = self.costume_mut(id).filter(|c| c.can_zoom) else {
            return false;
        };
        c.set_zoom(c.zoom + notches * WHEEL_ZOOM);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::{Parent, Window};
    use crate::{DrawList, Rect, TexRef, UiResources};

    fn costume(tree: &mut WindowTree, attrs: &[(&str, &str)]) -> WindowId {
        let mut w = Window::new("CostumeWindow", "Costume");
        w.anchor_offsets = [10.0, 10.0, 110.0, 210.0];
        w.costume = Some(CostumeData::from_attrs(|k| attrs.iter().find(|a| a.0 == k).map(|a| a.1)));
        tree.insert(w, Parent::Default)
    }

    fn data(tree: &WindowTree, id: WindowId) -> &CostumeData {
        tree.get(id).unwrap().costume.as_ref().unwrap()
    }

    #[test]
    fn a_window_with_a_model_draws_its_own_texture() {
        let (mut tree, mut res, mut out) = (WindowTree::default(), UiResources::empty(), DrawList::default());
        let id = costume(&mut tree, &[("Camera", "Paperdoll"), ("Animated", "1")]);
        tree.layout(&res);
        tree.draw(&mut res, &mut out);
        assert!(out.previews.is_empty() && out.quads.is_empty(), "nothing to show yet");
        tree.get_mut(id).unwrap().costume.as_mut().unwrap().show(CostumeSource::Creature(7));
        tree.draw(&mut res, &mut out);
        let preview = PreviewId { tree: tree.id(), window: id };
        assert_eq!(out.previews.len(), 1);
        assert_eq!((out.previews[0].id, out.previews[0].width, out.previews[0].height), (preview, 100, 200));
        assert_eq!(out.previews[0].costume.camera, "Paperdoll");
        assert_eq!(out.quads.len(), 1);
        assert_eq!(out.quads[0].tex, TexRef::Preview { id: preview, mask: None });
        assert_eq!(out.quads[0].src, Rect::new(0.0, 0.0, 100.0, 200.0));
        // Hidden, it is not rendered.
        tree.get_mut(id).unwrap().shown = false;
        out.clear();
        tree.draw(&mut res, &mut out);
        assert!(out.previews.is_empty());
    }

    #[test]
    fn trees_have_their_own_ids() {
        assert_ne!(WindowTree::default().id(), WindowTree::default().id());
    }

    #[test]
    fn another_source_drops_the_items_put_on() {
        let mut c = CostumeData::default();
        c.show(CostumeSource::Unit(1));
        c.set_item(3, None);
        c.attach(65, 12);
        c.attach(66, 13);
        c.attach(66, 0);
        let board = CostumeItem { display: 12, dye: 0 };
        assert_eq!(c.look.items.iter().collect::<Vec<_>>(), [(&3, &None), (&65, &Some(board))]);
        c.show(CostumeSource::Unit(1));
        assert_eq!(c.look, CostumeLook { source: CostumeSource::Unit(1), ..Default::default() });
        assert_eq!(c.generation, 2);
    }

    #[test]
    fn spins_with_time_and_resets() {
        let mut tree = WindowTree::default();
        let id = costume(&mut tree, &[]);
        tree.get_mut(id).unwrap().costume.as_mut().unwrap().spin = 30.0;
        tree.advance(2.0);
        assert!((data(&tree, id).turn - 60.0).abs() < 1e-3);
        let c = tree.get_mut(id).unwrap().costume.as_mut().unwrap();
        c.reset_spin();
        c.spin_left = true;
        tree.advance(0.5);
        assert!((data(&tree, id).turn - (360.0 - TOGGLE_SPIN * 0.5)).abs() < 1e-3);
        let c = tree.get_mut(id).unwrap().costume.as_mut().unwrap();
        c.spin_right = true;
        let turn = c.turn;
        tree.advance(1.0);
        assert_eq!(data(&tree, id).turn, turn, "both buttons cancel out");
    }

    #[test]
    fn a_drag_turns_the_model_and_the_wheel_zooms_unless_disabled() {
        for (attrs, moves) in [(&[][..], true), (&[("DisableRotate", "1"), ("DisableZoom", "1")][..], false)] {
            let (mut tree, res) = (WindowTree::default(), UiResources::empty());
            let id = costume(&mut tree, attrs);
            tree.layout(&res);
            tree.mouse_move(50.0, 50.0);
            tree.mouse_button(MouseButton::Left, true);
            tree.mouse_move(70.0, 50.0);
            assert_eq!(data(&tree, id).turn != 0.0, moves);
            tree.mouse_button(MouseButton::Left, false);
            let turn = data(&tree, id).turn;
            tree.mouse_move(90.0, 50.0);
            assert_eq!(data(&tree, id).turn, turn, "let go");
            tree.mouse_wheel(2.0, 0);
            assert_eq!(data(&tree, id).zoom > 0.0, moves);
        }
    }

    #[test]
    fn model_loaded_is_for_the_model_shown_now() {
        let mut tree = WindowTree::default();
        let id = costume(&mut tree, &[]);
        tree.get_mut(id).unwrap().costume.as_mut().unwrap().show(CostumeSource::Creature(1));
        tree.get_mut(id).unwrap().costume.as_mut().unwrap().show(CostumeSource::Creature(2));
        tree.take_events();
        tree.model_loaded(id, 1);
        assert!(tree.take_events().is_empty());
        tree.model_loaded(id, 2);
        assert_eq!(tree.take_events()[0].name, "ModelLoaded");
    }
}
