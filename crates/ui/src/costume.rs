//! The `CostumeWindow` class (vtable `0x140b69f70`, `spec/rules/costume-window.md`): what 3D model a window shows, how
//! it is looked at and how far it is turned. The window draws the model from a texture of its own
//! (`FUN_1404f6590`), which the client renders ([`TexRef::Preview`](crate::TexRef::Preview)); nothing here touches
//! the GPU.

use std::collections::BTreeMap;
use std::f32::consts::TAU;
use std::hash::{BuildHasher, Hasher};

use crate::input::MouseButton;
use crate::tree::{WindowId, WindowTree};

/// Radians a second `ToggleLeftSpin` and `ToggleRightSpin` turn the model (`FUN_1404f6060`).
const TOGGLE_SPIN: f32 = 1.6;
/// Seconds a spin runs that was toggled with `true`, and with anything else (`FUN_1404f90c0`, `FUN_1404f9190`).
const SPIN_HELD: f32 = 99.0;
const SPIN_NUDGE: f32 = 0.3;
/// The part of the window's width a drag turns the model by a radian over (`FUN_1404f6750`).
const DRAG_WIDTH: f32 = 0.25;
/// What one turn of the wheel zooms by, however far (`FUN_1404f6670`).
const WHEEL_ZOOM: f32 = 0.1;
/// `ModelSequence` 278, `Default_Talk`: what `PlayTalkSequence` plays (`FUN_1404f8d90`).
const TALK: u16 = 278;

/// The `ModelCamera.tbl` id of the camera `name` (its `EnumName`): what `Camera`, `FallbackCamera` and `SetCamera`
/// give. `None` for a name the table does not have. **PROVISIONAL**: whatever its case.
pub fn model_camera(name: &str) -> Option<u16> {
    const NAMES: [(&str, u16); 20] = [
        ("Portrait", 1),
        ("Target", 2),
        ("Quest", 3),
        ("Datachron", 4),
        ("Paperdoll", 5),
        ("Cinematic", 6),
        ("FaceEditor", 27),
        ("HoverboardTarget", 48),
        ("Armor_Head", 49),
        ("Armor_Shoulders", 50),
        ("Armor_Boots", 51),
        ("Armor_Chest", 52),
        ("Armor_Gloves", 53),
        ("Armor_Pants", 54),
        ("Weapon_Sword2H", 55),
        ("Weapon_Pistols1H", 56),
        ("Weapon_Claws", 57),
        ("Weapon_Psyblade", 58),
        ("Weapon_Launcher", 59),
        ("Weapon_Resonator", 60),
    ];
    // `Cinematic_01` to `Cinematic_40`: the rows around `FaceEditor`'s.
    let cinematic = || {
        let (prefix, n) = name.split_at_checked(name.len().checked_sub(2)?)?;
        let n = n.parse::<u16>().ok().filter(|n| prefix.eq_ignore_ascii_case("Cinematic_") && (1..=40).contains(n))?;
        Some(if n <= 20 { n + 6 } else { n + 7 })
    };
    NAMES.iter().find(|n| n.0.eq_ignore_ascii_case(name)).map(|n| n.1).or_else(cinematic)
}

/// `Portrait`, the camera a window with none has (**PROVISIONAL**).
pub const PORTRAIT: u16 = 1;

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
    /// A race's figure: undressed (`SetCostumeToRaceGender`), or in what an actor of the PreGame stage or a character
    /// of the list wears ([`CostumeData::dress`]).
    Figure { race: u8, sex: u8 },
}

/// An item put on the model over what its source wears.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct CostumeItem {
    /// `ItemDisplay` id.
    pub display: u32,
    /// `ItemColorSet` id: the item's own colours, for the channels `dye` leaves at 0.
    pub color_set: u32,
    /// The packed dye word (bit 31 and three ramp indices), 0 for the item's own colours.
    pub dye: u32,
}

/// What the client needs to know to build a costume window's model: a change of it is another model.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct CostumeLook {
    pub source: CostumeSource,
    /// For a creature, the random number that picks its display and outfit from their groups (`FUN_1404846c0`): each
    /// `SetCostumeToCreatureId` draws another.
    pub pick: u32,
    /// What `SetItem` and `SetAttachment` (an item) and `RemoveItem` (`None`) changed, by `ItemSlot`.
    pub items: BTreeMap<u16, Option<CostumeItem>>,
    pub face: CostumeFace,
}

/// How a figure's face differs from its model, as `f32` bits.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CostumeFace {
    /// The create screen's sliders: `CustomizationParameter.tbl` id and value.
    Sliders(Vec<(u32, u32)>),
    /// The changes to the bones a character has on the wire.
    Bones(Vec<u32>),
}

impl Default for CostumeFace {
    fn default() -> CostumeFace {
        CostumeFace::Sliders(Vec::new())
    }
}

/// A costume window's state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CostumeData {
    pub look: CostumeLook,
    /// Counts the natives that set the model, each of which the window answers with `ModelLoaded`.
    pub generation: u32,
    /// The `ModelCamera` id of the model's camera to look through (`+0x820`), and the one for a model without it.
    pub camera: u16,
    pub fallback_camera: Option<u16>,
    /// `Animated`: whether the model's sequence runs.
    pub animated: bool,
    /// `SetModelSequence`: a `ModelSequence` id, the stand by default.
    pub sequence: Option<u16>,
    pub sheathed: bool,
    /// The texture or sprite whose alpha cuts the picture out.
    pub mask: String,
    /// How far the model is turned, radians (`+0x8f0`).
    pub turn: f32,
    /// The spin `ToggleLeftSpin` (`+0x8e4`) or `ToggleRightSpin` (`+0x8e8`) started, and the seconds it has left
    /// (`+0x8ec`).
    pub spin: Option<(Spin, f32)>,
    /// From 0, the model's own camera, to 1 (`+0x900`).
    pub zoom: f32,
    /// Not `DisableRotate` and not `DisableZoom` (class flags `+0x298`, bits 0 and 1).
    pub can_rotate: bool,
    pub can_zoom: bool,
    /// Whether a button holds the model (`+0x8fc`), and where the mouse was when it last turned it (`+0x8f4`).
    held: bool,
    grab: f32,
}

/// Which of the two spins turns the model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spin {
    /// `ToggleLeftSpin`: the way a drag to the right turns it.
    Left,
    Right,
}

impl CostumeData {
    /// From a form's attributes. A `CostumeWindow` with no `Camera` looks through the portrait camera
    /// (**PROVISIONAL**).
    pub fn from_attrs<'a>(a: impl Fn(&str) -> Option<&'a str>) -> CostumeData {
        let flag = |k: &str| a(k).is_some_and(|v| v.trim() == "1");
        let text = |k: &str| a(k).unwrap_or("").trim().to_owned();
        CostumeData {
            camera: model_camera(&text("Camera")).unwrap_or(PORTRAIT),
            fallback_camera: model_camera(&text("FallbackCamera")),
            animated: flag("Animated"),
            mask: text("Mask"),
            can_rotate: !flag("DisableRotate"),
            can_zoom: !flag("DisableZoom"),
            ..CostumeData::default()
        }
    }

    /// Show another model: what was put on the last one goes with it. **PROVISIONAL**: that `SetCostume` drops the
    /// items `SetItem` put on is read from the stock addons, which put them on again after it (`FUN_1404f69b0` is not
    /// read).
    pub fn show(&mut self, source: CostumeSource) {
        let pick = match source {
            CostumeSource::Creature(_) => std::hash::RandomState::new().build_hasher().finish() as u32,
            _ => 0,
        };
        self.look = CostumeLook { source, pick, ..CostumeLook::default() };
        self.sequence = None;
        self.generation = self.generation.wrapping_add(1);
    }

    /// A race's figure in these items, its body's own with the gear (`FUN_1404f75d0`).
    pub fn dress(&mut self, race: u8, sex: u8, items: impl IntoIterator<Item = (u16, CostumeItem)>, face: CostumeFace) {
        self.show(CostumeSource::Figure { race, sex });
        self.look.items = items.into_iter().map(|(slot, item)| (slot, Some(item))).collect();
        self.look.face = face;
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
            self.set_item(slot, Some(CostumeItem { display, ..CostumeItem::default() }));
        }
    }

    /// `SetCamera` (`FUN_1404f8870`): a name `ModelCamera.tbl` does not have leaves the camera as it is.
    pub fn set_camera(&mut self, name: &str) {
        self.camera = model_camera(name).unwrap_or(self.camera);
    }

    /// `PlayTalkSequence` (`FUN_1404f8d90`).
    pub fn talk(&mut self) {
        self.sequence = Some(TALK);
    }

    /// `SetSpin` (`FUN_1404f9000`): turn the model to `degrees`, whole ones. It does not go on turning.
    pub fn set_spin(&mut self, degrees: i32) {
        self.turn = (degrees as f32).to_radians();
    }

    /// `ToggleLeftSpin` (`FUN_1404f90c0`) and `ToggleRightSpin` (`FUN_1404f9190`): stop the spin `way` if it runs,
    /// else start it in place of the other, for good if a button is `held` or for a moment.
    pub fn toggle_spin(&mut self, way: Spin, held: bool) {
        self.spin = match self.spin {
            Some((running, _)) if running == way => None,
            _ => Some((way, if held { SPIN_HELD } else { SPIN_NUDGE })),
        };
    }

    /// `ResetSpin` (`FUN_1404f9260`): facing the camera, still.
    pub fn reset_spin(&mut self) {
        (self.turn, self.spin) = (0.0, None);
    }

    /// Turn the model for `dt` seconds (`FUN_1404f6060`), if there is one.
    pub(crate) fn advance(&mut self, dt: f64) {
        let Some((way, left)) = self.spin.filter(|_| self.look.source != CostumeSource::None) else { return };
        let dt = dt as f32;
        let speed = if way == Spin::Left { TOGGLE_SPIN } else { -TOGGLE_SPIN };
        // The last step turns by what goes past the end, not by what was left: the client's own slip.
        let step = if left >= dt { dt } else { dt - left };
        self.spin = (left >= dt).then_some((way, left - dt));
        self.turn = (self.turn + speed * step) % TAU;
    }

    /// `SetZoom` (`FUN_1404f92a0`).
    pub fn set_zoom(&mut self, zoom: f32) {
        self.zoom = if zoom.is_nan() { 0.0 } else { zoom.clamp(0.0, 1.0) };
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

    /// A press on a costume window takes hold of its model (`FUN_1404f6810`). Any button does, but only the left one
    /// says from where, so a drag with another starts by catching up with the mouse.
    pub(crate) fn costume_press(&mut self, id: WindowId, button: MouseButton) {
        let x = self.mouse.0;
        if let Some(c) = self.costume_mut(id) {
            c.held = c.can_rotate;
            if c.can_rotate && button == MouseButton::Left {
                c.grab = x;
            }
        }
    }

    /// The mouse moved: turn the model it holds (`FUN_1404f6750`).
    pub(crate) fn costume_drag(&mut self) {
        let (Some((id, _)), x) = (self.pressed, self.mouse.0) else { return };
        let width = self.get(id).map_or(0.0, |w| w.client.width());
        let Some(c) = self.costume_mut(id).filter(|c| c.held && width > 0.0) else { return };
        c.turn = (c.turn + (x - c.grab) / (width * DRAG_WIDTH)) % TAU;
        c.grab = x;
    }

    /// The wheel over a costume window; whether it took it (`FUN_1404f6670`).
    pub(crate) fn costume_wheel(&mut self, id: WindowId, notches: f32) -> bool {
        let Some(c) = self.costume_mut(id).filter(|c| c.can_zoom) else {
            return false;
        };
        c.set_zoom(c.zoom + if notches < 0.0 { -WHEEL_ZOOM } else { WHEEL_ZOOM });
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
        assert_eq!(out.previews[0].costume.camera, 5);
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
        let board = CostumeItem { display: 12, ..CostumeItem::default() };
        assert_eq!(c.look.items.iter().collect::<Vec<_>>(), [(&3, &None), (&65, &Some(board))]);
        c.show(CostumeSource::Unit(1));
        assert_eq!(c.look, CostumeLook { source: CostumeSource::Unit(1), ..Default::default() });
        assert_eq!(c.generation, 2);
    }

    #[test]
    fn set_spin_turns_to_an_angle_and_the_toggles_go_on_turning() {
        let mut tree = WindowTree::default();
        let id = costume(&mut tree, &[]);
        let near = |tree: &WindowTree, turn: f32| (data(tree, id).turn - turn).abs() < 1e-4;
        tree.costume_mut(id).unwrap().set_spin(30);
        tree.advance(2.0);
        assert!(near(&tree, 30f32.to_radians()), "it stays there");
        // With no model nothing spins.
        tree.costume_mut(id).unwrap().reset_spin();
        tree.costume_mut(id).unwrap().toggle_spin(Spin::Left, true);
        tree.advance(0.5);
        assert!(near(&tree, 0.0));
        tree.costume_mut(id).unwrap().show(CostumeSource::Creature(1));
        tree.advance(0.5);
        assert!(near(&tree, 0.8));
        // The other way takes over, and toggling it again stops it: a button's press and release.
        tree.costume_mut(id).unwrap().toggle_spin(Spin::Right, true);
        tree.advance(1.0);
        assert!(near(&tree, -0.8));
        tree.costume_mut(id).unwrap().toggle_spin(Spin::Right, false);
        tree.advance(1.0);
        assert!(near(&tree, -0.8));
        // Without `true` it is a nudge of 0.3 s.
        tree.costume_mut(id).unwrap().reset_spin();
        tree.costume_mut(id).unwrap().toggle_spin(Spin::Left, false);
        for _ in 0..8 {
            tree.advance(0.125);
        }
        assert!(near(&tree, 1.6 * (0.25 + 0.075)));
        assert_eq!(data(&tree, id).spin, None);
    }

    #[test]
    fn cameras_go_by_their_table_names() {
        let mut c = CostumeData::from_attrs(|k| (k == "FallbackCamera").then_some("Portrait"));
        assert_eq!((c.camera, c.fallback_camera), (PORTRAIT, Some(1)));
        c.set_camera("Armor_Chest");
        assert_eq!(c.camera, 52);
        c.set_camera("Chest");
        assert_eq!(c.camera, 52, "no such camera");
        assert_eq!(["Cinematic_01", "Cinematic_20", "Cinematic_21", "Cinematic_40", "Cinematic_41", ""].map(model_camera),
            [Some(7), Some(26), Some(28), Some(47), None, None]);
    }

    #[test]
    fn a_drag_turns_the_model_and_the_wheel_zooms_unless_disabled() {
        for (attrs, moves) in [(&[][..], true), (&[("DisableRotate", "1"), ("DisableZoom", "1")][..], false)] {
            let (mut tree, res) = (WindowTree::default(), UiResources::empty());
            let id = costume(&mut tree, attrs);
            tree.layout(&res);
            tree.mouse_move(50.0, 50.0);
            tree.mouse_button(MouseButton::Left, true);
            tree.mouse_move(75.0, 50.0);
            // A quarter of the window's width is a radian.
            assert_eq!(data(&tree, id).turn, if moves { 1.0 } else { 0.0 });
            tree.mouse_button(MouseButton::Left, false);
            let turn = data(&tree, id).turn;
            tree.mouse_move(90.0, 50.0);
            assert_eq!(data(&tree, id).turn, turn, "let go");
            tree.mouse_wheel(2.0, 0);
            assert_eq!(data(&tree, id).zoom, if moves { 0.1 } else { 0.0 });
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
