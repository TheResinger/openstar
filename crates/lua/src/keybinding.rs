//! The input actions' key bindings and `GameLib.GetKeyBinding`.
//!
//! The world's input manager (world `+0x7588`, built by `FUN_1404d6e30`: class `FUN_1407a7780`, vtable
//! `0x140b78580`) loads `UI\InputMap_Base.xml` (`vtable+0x1b0`; a copy under the user's `NCSOFT\WildStar` folder
//! wins over the archive's) and then the current keyset (`FUN_1404db630`, world `+0x7590`; the file table at
//! `0x140b0a648`: `InputMap_Default1..3.xml`, `InputMap_Acc_%s.xml`, `InputMap_Char_%s.xml`). Each `<Input Name>`
//! names an `InputAction.tbl` `enumName`; its `<Key Order Device Code MetaKeys>` are the action's binding slots
//! (0x1C bytes each from the action's `+0x9c`: device, modifiers, code).
//!
//! `GetKeyBinding(strAction)` (`FUN_1406f4cd0`) finds the action by name (`vtable+0x158`, `FUN_1407a84c0`, a
//! case-blind compare `FUN_14018e2c0`) and formats slot 0 short (`vtable+0xf0` → `+0xf8`, `FUN_1407a9760`):
//! - keyboard (device 1): the 43 keys of the table at `0x140b52e30` by their short name text, any other key by
//!   Windows' `GetKeyNameTextW((code | 0x200) << 16)`, "Unknown" (text `0x96a6c`) if that fails;
//! - mouse (device 2): buttons 0..6 by their short name text;
//! - anything else: "Unbound" (text `0x7657a`);
//! - prefixed by the modifiers (`vtable+0x100`, `FUN_1407aa2b0`): Ctrl (2) "C-", Alt (4) "A-", Shift (1) "S-", in
//!   that order.
//!
//! An unknown action (or no manager) gives text 63, "Error !".
//!
//! `GetInputKeyNameText`, `GetKeyBindingByEnum`, `GetInputActionNameByEnum` and `CanEditKeySet` are
//! `spec/rules/key-bindings.md` §4: a key named long (`param_5 = 0`: long key texts, upper-cased long modifiers), and
//! the actions by their `InputAction.tbl` id.
//!
//! The keysets (`spec/rules/key-bindings.md` §5): `GetCurrInputKeySet` / `SetCurrInputKeySet` over world `+0x7590`
//! (0x025E CharacterInitialize sets it to its `+0xd0`, 3 unless that is 4), `GetInputKeySet`, the keysets the server
//! has sent (0x056F, world `+0x7920`) and the 0x0570 request for one it has not, `IsKeyBindable`,
//! `GetInputActionCategories` over `InputActionCategory.tbl`, and `PauseGameActionInput` (the manager's `+0x5c`).
//!
//! PROVISIONAL: keys the client names through `GetKeyNameTextW` follow the player's keyboard layout; Openstar gives
//! the US layout's names. `Order` is taken as the slot index, and `MetaKeys` as `CTRL` / `ALT` / `SHIFT` words
//! (only `CTRL` and `ALT` occur in the data). Every keyset starts from the base map (`FUN_1404db630` loads only
//! `InputMap_Base.xml`), with the server's 0x056F entries for the account's and the character's keysets laid over
//! it; a copy of the map in the user's folder is not read.
//!
//! Saving (`spec/rules/key-bindings.md` §5): the `SaveKeyBinding` confirm button (`crate::confirm`) hands its
//! records to [`Units::save_key_bindings`] (`FUN_1405212e0`), which applies them to the active list and sends the
//! keyset back as 0x056F (`FUN_1404db030`).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Arc;

use mlua::{Lua, Table};
use openstar_ui::tree::KeyText;

use crate::unit::{units, ClientRequest, Units};

/// The archive's base input map.
pub const BASE_INPUT_MAP: &str = "ClientData://UI/InputMap_Base.xml";

pub const DEVICE_KEYBOARD: u32 = 1;
pub const DEVICE_MOUSE: u32 = 2;
pub const MOD_SHIFT: u32 = 1;
pub const MOD_CTRL: u32 = 2;
pub const MOD_ALT: u32 = 4;

/// Text 63, what `GetKeyBinding` gives for an action it cannot find.
pub const ERROR_TEXT: u32 = 63;
const UNBOUND_TEXT: u32 = 0x7657a;
const UNKNOWN_TEXT: u32 = 0x96a6c;
/// The short modifier names: Ctrl, Alt, Shift (`FUN_1407aa2b0`, `param_4 != 0`).
const MODIFIER_TEXTS: [(u32, u32); 3] = [(MOD_CTRL, 0xb3d95), (MOD_ALT, 0xb3d97), (MOD_SHIFT, 0xb3d96)];
/// The long modifier names (`param_4 == 0`), each cut to 9 characters and upper-cased (`_wcsupr`).
const MODIFIER_LONG_TEXTS: [(u32, u32); 3] = [(MOD_CTRL, 0x6f362), (MOD_ALT, 0x6f363), (MOD_SHIFT, 0x6f360)];
/// Mouse buttons 0..6 by their long name (`param_5 == 0`): Left / Right / Middle Mouse Button, Mouse Button 4 / 5,
/// Mouse Wheel Up / Down.
const MOUSE_LONG_TEXTS: [u32; 7] = [0x95957, 0x9596c, 0x9596f, 0x95a2c, 0x96a6b, 0x95974, 0x9597b];
/// Mouse buttons 0..6 by their short name (`FUN_1407a9760`, `param_5 != 0`): LMB, RMB, MMB, MB4, MB5, MWUp, MWDn.
const MOUSE_TEXTS: [u32; 7] = [0x95956, 0x9596d, 0x9596e, 0x95970, 0x96a6a, 0x95971, 0x95975];
/// The keyboard keys the client names itself (`0x140b52e30`, 0x20 bytes each: code, long text, short text, the
/// fallbacks): code, long text and short text.
const SPECIAL_KEYS: [(u32, u32, u32); 43] = [
    (1, 626575, 736673),
    (15, 626578, 736674),
    (58, 626579, 736718),
    (42, 455520, 736676),
    (29, 455522, 736677),
    (56, 455523, 736678),
    (54, 455520, 736676),
    (285, 455522, 736677),
    (312, 455523, 736678),
    (347, 626582, 736679),
    (348, 626583, 736680),
    (14, 626584, 736681),
    (28, 626586, 736682),
    (349, 626588, 736683),
    (327, 626589, 736685),
    (338, 626592, 736686),
    (339, 626596, 736687),
    (335, 626597, 736688),
    (329, 626598, 736689),
    (337, 626599, 736690),
    (328, 626601, 736691),
    (336, 626602, 736692),
    (331, 626603, 736717),
    (333, 626604, 736693),
    (70, 626605, 736694),
    (69, 626606, 736695),
    (325, 626607, 736696),
    (78, 626608, 736697),
    (309, 626609, 736698),
    (55, 626610, 736699),
    (74, 626611, 736701),
    (82, 626612, 736702),
    (79, 626614, 736703),
    (80, 626615, 736704),
    (81, 626616, 736705),
    (75, 626617, 736706),
    (76, 626619, 736707),
    (77, 626620, 736708),
    (71, 626621, 736709),
    (72, 626623, 736710),
    (73, 626622, 736711),
    (83, 626624, 736712),
    (57, 634196, 736713),
];

/// One binding slot.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Key {
    /// 1 keyboard, 2 mouse, 0 none.
    pub device: u32,
    /// The scan code (keyboard, `0x100` set for extended keys) or the button (mouse).
    pub code: u32,
    /// [`MOD_SHIFT`] | [`MOD_CTRL`] | [`MOD_ALT`].
    pub modifiers: u32,
}

/// The texts the formatter uses, by id.
#[derive(Debug, Clone, Default)]
pub struct KeyTexts(HashMap<u32, String>);

impl KeyTexts {
    /// Every text id the formatter can use.
    pub fn ids() -> Vec<u32> {
        let mut ids = vec![ERROR_TEXT, UNBOUND_TEXT, UNKNOWN_TEXT];
        ids.extend(MODIFIER_TEXTS.iter().chain(&MODIFIER_LONG_TEXTS).map(|m| m.1));
        ids.extend(MOUSE_TEXTS.iter().chain(&MOUSE_LONG_TEXTS));
        ids.extend(SPECIAL_KEYS.iter().flat_map(|k| [k.1, k.2]));
        ids
    }

    /// The texts from a lookup (the language file).
    pub fn from_lookup(text: impl Fn(u32) -> String) -> KeyTexts {
        KeyTexts(Self::ids().into_iter().map(|id| (id, text(id))).collect())
    }

    fn get(&self, id: u32) -> String {
        self.0.get(&id).cloned().unwrap_or_default()
    }
}

/// An `InputAction.tbl` row: one of the input manager's actions (the record `GetKeyBindings` reads).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InputAction {
    /// `ID` (record `+0x00`).
    pub id: u32,
    /// `enumName` (record `+0x44`).
    pub name: String,
    /// `localizedTextId`'s text (record `+0x04`).
    pub localized: String,
    /// `inputActionCategoryId` (record `+0x84`).
    pub category: u32,
    /// `displayIndex` (record `+0x94`).
    pub display_index: u32,
    /// `canHaveUpDownState`: whether it can be held.
    pub up_down: bool,
}

/// The binding slots the manager keeps per action (`+0x9c`, 0x1C bytes each).
pub const BINDING_SLOTS: usize = 8;

/// `CodeEnumInputSets.Account`: the account's keyset, which the server keeps under owner 0.
pub const KEY_SET_ACCOUNT: i32 = 3;
/// `CodeEnumInputSets.Character`: the character's keyset, kept under the character's id.
pub const KEY_SET_CHARACTER: i32 = 4;

/// An `InputActionCategory.tbl` row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InputActionCategory {
    /// `ID` (record `+0x00`).
    pub id: u32,
    /// `localizedTextId`'s text (record `+0x04`).
    pub name: String,
}

/// The actions' binding slots by name (lower case), the actions themselves and the texts to name them, with the
/// keyset state.
#[derive(Debug, Clone, Default)]
pub struct KeyBindings {
    /// The base map's slots by action name (lower case): the defaults (`vtable+0x148(i)`, list 0 at load).
    base: HashMap<String, Vec<Key>>,
    /// The active list: the current keyset's slots by action name (lower case).
    active: RefCell<HashMap<String, Vec<Key>>>,
    texts: KeyTexts,
    /// `InputAction.tbl` in table order.
    pub list: Vec<InputAction>,
    /// `InputActionCategory.tbl` in table order.
    pub categories: Vec<InputActionCategory>,
    /// World `+0x7590`, the current keyset; `None` until 0x025E CharacterInitialize or `SetCurrInputKeySet` sets it.
    current: Cell<Option<i32>>,
    /// The keysets 0x056F has delivered or the client has saved, by owner (0 the account, else a character id):
    /// world `+0x7920`, each the actions whose first three slots differ from the base map.
    cache: RefCell<HashMap<u64, Vec<SavedBinding>>>,
    /// The manager's `+0x5c`, set by `PauseGameActionInput`.
    pub(crate) paused: Cell<bool>,
    /// What a controller's buttons are called, while one is the active device.
    pad: RefCell<Option<Arc<PadLabels>>>,
    /// Whether one has been.
    pad_used: Cell<bool>,
    /// The key texts the addons were given this frame, and the action each is of ([`Self::key_text_of`]).
    given: RefCell<HashMap<String, String>>,
    /// Each slot's event type and context condition, by action name (lower case) like `actions`.
    pub(crate) slot_info: HashMap<String, Vec<SlotInfo>>,
    /// The actions (lower case) a keyset or a save has laid its slots over: their first three slots answer by
    /// column ([`SlotInfo::in_column`]).
    pub(crate) columned: RefCell<std::collections::HashSet<String>>,
    /// The manager's key and action state (`spec/rules/key-bindings.md` §6).
    pub(crate) input: RefCell<crate::input_dispatch::InputState>,
}

/// A controller's button, or two held together, that an action is bound to.
///
/// **DELIBERATE DEVIATION**: the client has no controllers (`docs/CONTROLLER.md`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PadLabel {
    /// The characters that are drawn as the buttons ([`openstar_ui::font::Fonts::set_symbol`]).
    pub text: String,
    /// The sprite of each button.
    pub sprites: Arc<[String]>,
}

/// The labels by the action's name (lower case).
pub type PadLabels = HashMap<String, PadLabel>;

/// The key an ActionBarButton shows ([`KeyBindings::button_key`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ButtonKey {
    /// The key named short, or for one of [`BUTTON_MOUSE_SPRITES`] its modifiers alone.
    pub text: String,
    /// The mouse button's sprites, as it is and red.
    pub mouse: Option<[&'static str; 2]>,
    /// The sprites of a controller's buttons, in place of both.
    pub pad: Option<Arc<[String]>>,
}

/// What an ActionBarButton writes for an action with no key: a bullet between two apostrophes.
///
/// **DELIBERATE DEVIATION**, agreed with the owner on 2026-12-26. The client's literal (`0x140b39ff8`) has U+0095 there, the
/// bullet's byte in Windows-1252 kept as a code point. That is a control character, for which Uniscribe gives a blank
/// glyph without width, so the real client shows the two apostrophes alone (real-client capture of 2026-12-26). This is
/// U+2022, the bullet most likely meant (`spec/rules/action-bar-button.md` §3.2).
pub const BUTTON_NO_KEY: &str = "'\u{2022}'";

/// The mouse buttons and wheel turns an ActionBarButton draws a sprite for, by code, with the one it takes while its text
/// is not white (`FUN_1406c3de0`, `+0x9a8` to `+0xb58`).
const BUTTON_MOUSE_SPRITES: [(u32, [&str; 2]); 5] = [
    (0, ["BK3:UI_BK3_MouseKey_BottomBar_Izq", "BK3:UI_BK3_MouseKey_BottomBar_Izq1_Red"]),
    (1, ["BK3:UI_BK3_MouseKey_BottomBar_Rght", "BK3:UI_BK3_MouseKey_BottomBar_Rght_Red"]),
    (2, ["BK3:UI_BK3_MouseKey_BottomBar_Scrll", "BK3:UI_BK3_MouseKey_BottomBar_Scrll_Red"]),
    (5, ["BK3:UI_BK3_MouseKey_BottomBar_ScrUp", "BK3:UI_BK3_MouseKey_BottomBar_ScrUp_Red"]),
    (6, ["BK3:UI_BK3_MouseKey_BottomBar_ScrDwn", "BK3:UI_BK3_MouseKey_BottomBar_ScrDwn_Red"]),
];

/// The slots a keyset keeps for one action: a 0x056F `KeyBindingEntry` (slots 0..2 of the action's `+0x9c`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SavedBinding {
    /// The `InputAction.tbl` `ID`.
    pub action_id: u32,
    pub keys: [Key; SAVED_SLOTS],
}

/// The slots a keyset, the 0x056F entries and `SetActionData`'s records carry (`arInputs[1..3]`).
pub const SAVED_SLOTS: usize = 3;

impl SavedBinding {
    /// A 0x056F entry.
    pub fn from_wire(e: &openstar_wire::KeyBindingEntry) -> SavedBinding {
        let key = |device, code, modifiers| Key { device, code, modifiers };
        SavedBinding {
            action_id: e.action_id as u32,
            keys: [
                key(e.slot0_device, e.slot0_code, e.slot0_modifiers),
                key(e.slot1_device, e.slot1_code, e.slot1_modifiers),
                key(e.slot2_device, e.slot2_code, e.slot2_modifiers),
            ],
        }
    }

    /// The 0x056F entry (`FUN_1404db030`; the three words after the slots are left 0, PROVISIONAL).
    pub fn to_wire(&self) -> openstar_wire::KeyBindingEntry {
        let [a, b, c] = self.keys;
        openstar_wire::KeyBindingEntry {
            action_id: self.action_id as u16,
            slot0_device: a.device,
            slot1_device: b.device,
            slot2_device: c.device,
            slot0_code: a.code,
            slot1_code: b.code,
            slot2_code: c.code,
            slot0_modifiers: a.modifiers,
            slot1_modifiers: b.modifiers,
            slot2_modifiers: c.modifiers,
            reserved_28: 0,
            reserved_2c: 0,
            reserved_30: 0,
        }
    }
}

/// What a binding slot reacts to besides its key: `EventType`, and the context mask and value it needs
/// ([`CONTEXT_NAMES`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct SlotInfo {
    pub event: EventType,
    pub mask: u32,
    pub value: u32,
}

impl SlotInfo {
    /// The condition of slot `slot` of an action a keyset's entry or the `SaveKeyBinding` button has written
    /// (`FUN_1404d7330`, `FUN_1405212e0`): both take the manager's record and set bit 0x1000,
    /// `AutomaticMouseMode`, by column before they hand it back. Slot 0 loses the condition and answers either
    /// way, slot 1 answers with the mouse free (the Options screen's "Mouse Pointer") and slot 2 with the mouse
    /// held (its "Mouse Look"). The other bits and the event type stay the record's.
    pub(crate) fn in_column(self, slot: usize) -> SlotInfo {
        let bit = CONTEXT_AUTOMATIC_MOUSE_MODE;
        match slot {
            0 => SlotInfo { mask: self.mask & !bit, value: self.value & !bit, ..self },
            1 => SlotInfo { mask: self.mask | bit, value: self.value & !bit, ..self },
            2 => SlotInfo { mask: self.mask | bit, value: self.value | bit, ..self },
            _ => self,
        }
    }
}

/// A binding's event type: the index into the client's table at `0x140b52e00` (`spec/rules/key-bindings.md` §6.2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum EventType {
    /// Down on the press, up on the release.
    #[default]
    Raw = 0,
    /// Down on a single press; no up.
    Click = 1,
    /// Down on a single press, up on the release.
    Hold = 2,
    /// Down on a press within `input.doubleClickTime` of the last; no up.
    DoubleClick = 3,
    /// Down on a double press, up on the release.
    DoubleHold = 4,
    /// Down on a third quick press; no release.
    Rapid = 5,
}

impl EventType {
    /// `EventType` in an input map; unknown names read as `Raw` (PROVISIONAL: the parser was not traced).
    pub fn parse(s: &str) -> EventType {
        match s {
            "Click" => EventType::Click,
            "Hold" => EventType::Hold,
            "DoubleClick" => EventType::DoubleClick,
            "DoubleHold" => EventType::DoubleHold,
            "Rapid" => EventType::Rapid,
            _ => EventType::Raw,
        }
    }
}

/// The context conditions a binding can name, in the order of the client's table at `0x140b0a750`: the name at
/// index `i` is bit `1 << i` of the context (`FUN_1404d6d00` parses them, `FUN_1404d6d90` writes them). A binding
/// with the attribute asks for the bit in its mask, and for it set when the value starts with `T`.
pub const CONTEXT_NAMES: [&str; 13] = [
    "NoSoftTarget",
    "SoftTargetHostile",
    "SoftTargetFriendly",
    "SoftTargetNeutral",
    "Running",
    "Jumping",
    "Swimming",
    "Sitting",
    "LyingDown",
    "Sprinting",
    "MouseOverInteractive",
    "MouseOverHostile",
    "AutomaticMouseMode",
];
pub const CONTEXT_NO_SOFT_TARGET: u32 = 1 << 0;
pub const CONTEXT_SOFT_TARGET_HOSTILE: u32 = 1 << 1;
pub const CONTEXT_SOFT_TARGET_FRIENDLY: u32 = 1 << 2;
pub const CONTEXT_SOFT_TARGET_NEUTRAL: u32 = 1 << 3;
pub const CONTEXT_RUNNING: u32 = 1 << 4;
pub const CONTEXT_JUMPING: u32 = 1 << 5;
pub const CONTEXT_SWIMMING: u32 = 1 << 6;
pub const CONTEXT_SITTING: u32 = 1 << 7;
pub const CONTEXT_LYING_DOWN: u32 = 1 << 8;
pub const CONTEXT_SPRINTING: u32 = 1 << 9;
pub const CONTEXT_MOUSE_OVER_INTERACTIVE: u32 = 1 << 10;
pub const CONTEXT_MOUSE_OVER_HOSTILE: u32 = 1 << 11;
pub const CONTEXT_AUTOMATIC_MOUSE_MODE: u32 = 1 << 12;

impl KeyBindings {
    /// The bindings of an `InputMap_*.xml`.
    pub fn from_input_map(xml: &str, texts: KeyTexts) -> Result<KeyBindings, roxmltree::Error> {
        let doc = roxmltree::Document::parse(xml)?;
        let mut actions = HashMap::new();
        let mut slot_info = HashMap::new();
        for input in doc.root_element().children().filter(|n| n.has_tag_name("Input")) {
            let Some(name) = input.attribute("Name") else { continue };
            let mut slots: Vec<Key> = Vec::new();
            let mut infos: Vec<SlotInfo> = Vec::new();
            for (i, key) in input.children().filter(|n| n.has_tag_name("Key")).enumerate() {
                let slot = key.attribute("Order").and_then(|o| o.parse().ok()).unwrap_or(i);
                let device = match key.attribute("Device") {
                    Some(d) if d.eq_ignore_ascii_case("Keyboard") => DEVICE_KEYBOARD,
                    Some(d) if d.eq_ignore_ascii_case("Mouse") => DEVICE_MOUSE,
                    _ => 0,
                };
                let code = key.attribute("Code").and_then(|c| c.parse().ok()).unwrap_or(0);
                let modifiers = key.attribute("MetaKeys").map_or(0, modifier_bits);
                if slots.len() <= slot {
                    slots.resize(slot + 1, Key::default());
                    infos.resize(slot + 1, SlotInfo::default());
                }
                slots[slot] = Key { device, code, modifiers };
                let event = key.attribute("EventType").map(EventType::parse).unwrap_or_default();
                let mut info = SlotInfo { event, ..Default::default() };
                for (i, attr) in CONTEXT_NAMES.iter().enumerate() {
                    if let Some(v) = key.attribute(*attr) {
                        info.mask |= 1 << i;
                        if v.starts_with('T') {
                            info.value |= 1 << i;
                        }
                    }
                }
                infos[slot] = info;
            }
            actions.insert(name.to_lowercase(), slots);
            slot_info.insert(name.to_lowercase(), infos);
        }
        Ok(KeyBindings { active: RefCell::new(actions.clone()), base: actions, texts, slot_info, ..Default::default() })
    }

    /// Slot `slot` of the action named `name` in the active list, if the action exists (a missing slot is unbound).
    pub fn key(&self, name: &str, slot: usize) -> Option<Key> {
        slot_of(&self.active.borrow(), name, slot)
    }

    /// Slot `slot` of the action named `name` in the base map (its default).
    pub fn default_key(&self, name: &str, slot: usize) -> Option<Key> {
        slot_of(&self.base, name, slot)
    }

    /// The names (lower case) of the actions `saved` has entries for.
    fn names_of(&self, saved: &[SavedBinding]) -> std::collections::HashSet<String> {
        saved.iter().filter_map(|s| self.action_by_id(s.action_id)).map(|a| a.name.to_lowercase()).collect()
    }

    /// The base map with a keyset's saved slots laid over it (`FUN_1404db630`; PROVISIONAL: the entry for an
    /// action the base map does not bind adds it).
    fn layered(&self, saved: &[SavedBinding]) -> HashMap<String, Vec<Key>> {
        let mut map = self.base.clone();
        for s in saved {
            let Some(a) = self.action_by_id(s.action_id) else { continue };
            let slots = map.entry(a.name.to_lowercase()).or_default();
            if slots.len() < SAVED_SLOTS {
                slots.resize(SAVED_SLOTS, Key::default());
            }
            slots[..SAVED_SLOTS].copy_from_slice(&s.keys);
        }
        map
    }

    /// The first three slots of every action in the active list that differ from the base map, in action order
    /// (`FUN_1404db030`: `vtable+0x148(i, 0)` against the defaults).
    fn changed_from_base(&self) -> Vec<SavedBinding> {
        let mut out = Vec::new();
        for a in &self.list {
            let keys: [Key; SAVED_SLOTS] = std::array::from_fn(|i| self.key(&a.name, i).unwrap_or_default());
            let base: [Key; SAVED_SLOTS] = std::array::from_fn(|i| self.default_key(&a.name, i).unwrap_or_default());
            if keys != base {
                out.push(SavedBinding { action_id: a.id, keys });
            }
        }
        out
    }

    /// The button of the active controller that `name` is bound to.
    fn pad_label(&self, name: &str) -> Option<PadLabel> {
        self.pad.borrow().as_ref()?.get(&name.to_lowercase()).cloned()
    }

    /// `text`, which the addons were given for the key of action `name`.
    fn give(&self, name: &str, text: String) -> String {
        self.given.borrow_mut().insert(text.clone(), name.to_owned());
        text
    }

    /// The action whose key `text` is, if an addon asked for that key this frame: most ask just before they show it. Some
    /// write ` >` after it.
    ///
    /// **DELIBERATE DEVIATION**: the client does not know one text from another. Hardly any addon asks again on
    /// `KeyBindingKeyChanged`, so the client keeps such texts right itself when a controller comes into use or goes out of it.
    pub(crate) fn key_text_of(&self, text: &str) -> Option<KeyText> {
        let given = self.given.borrow();
        let (key, after) = text.strip_suffix(" >").map_or((text, ""), |key| (key, " >"));
        let action = given.get(key).filter(|_| !key.is_empty())?.clone();
        Some(KeyText { action, after, text: text.to_owned() })
    }

    /// What a window with the text `was` is to show now, if that is another.
    pub(crate) fn key_text_now(&self, was: &KeyText) -> Option<KeyText> {
        let text = self.pad_used.get().then(|| self.short_text(&was.action) + was.after)?;
        (text != was.text).then(|| KeyText { text, ..was.clone() })
    }

    /// Whether a controller has been the active device.
    pub(crate) fn pad_used(&self) -> bool {
        self.pad_used.get()
    }

    /// A frame is over: a text given in it is no longer taken for a key.
    pub(crate) fn forget_given(&self) {
        self.given.borrow_mut().clear();
    }

    /// `GetKeyBinding(name)`: slot 0 named short, or "Error !" for an unknown action. While a controller is the active
    /// device, its button for the action.
    pub fn short_text(&self, name: &str) -> String {
        if let Some(label) = self.pad_label(name) {
            return label.text;
        }
        match self.key(name, 0) {
            Some(k) => self.key_text(k),
            None => self.texts.get(ERROR_TEXT),
        }
    }

    /// A key named short with its modifiers (`FUN_1407a9760` with `param_5 = 1`).
    pub fn key_text(&self, k: Key) -> String {
        self.format_key(k, false)
    }

    /// A key named long with its modifiers (`FUN_1407a9760` with `param_5 = 0`), as `GetInputKeyNameText` gives it:
    /// "CTRL-Left Mouse Button".
    pub fn key_long_text(&self, k: Key) -> String {
        self.format_key(k, true)
    }

    fn format_key(&self, k: Key, long: bool) -> String {
        let mouse = if long { &MOUSE_LONG_TEXTS } else { &MOUSE_TEXTS };
        let name = match k.device {
            DEVICE_KEYBOARD => match SPECIAL_KEYS.iter().find(|s| s.0 == k.code) {
                Some(s) => self.texts.get(if long { s.1 } else { s.2 }),
                None => us_key_name(k.code).map_or_else(|| self.texts.get(UNKNOWN_TEXT), str::to_string),
            },
            DEVICE_MOUSE => match mouse.get(k.code as usize) {
                Some(&id) => self.texts.get(id),
                None => self.texts.get(UNKNOWN_TEXT),
            },
            // Not keyboard or mouse: "Unbound", without modifiers.
            _ => return self.texts.get(UNBOUND_TEXT),
        };
        self.modifier_text(k, long) + &name
    }

    /// The modifiers of a key, each with its dash (`vtable+0x100`).
    fn modifier_text(&self, k: Key, long: bool) -> String {
        let mut out = String::new();
        for (bit, id) in if long { MODIFIER_LONG_TEXTS } else { MODIFIER_TEXTS } {
            if k.modifiers & bit != 0 {
                let m = self.texts.get(id);
                match long {
                    true => out.extend(m.chars().take(9).flat_map(char::to_uppercase)),
                    false => out.push_str(&m),
                }
                out.push('-');
            }
        }
        out
    }

    /// The action whose `InputAction.tbl` `ID` is `id` (`vtable+0x150`, `FUN_1407a8420`: the record's `+0x00`).
    pub fn action_by_id(&self, id: u32) -> Option<&InputAction> {
        self.list.iter().find(|a| a.id == id)
    }

    /// `GetKeyBindingByEnum(id)`: the action's slot 0 named short, or "Error !" for an unknown action.
    pub fn short_text_by_id(&self, id: u32) -> String {
        match self.action_by_id(id) {
            Some(a) => match self.pad_label(&a.name) {
                Some(label) => label.text,
                None => self.key_text(self.key(&a.name, 0).unwrap_or_default()),
            },
            None => self.texts.get(ERROR_TEXT),
        }
    }

    /// The key an ActionBarButton shows for action `id` (`FUN_1406c5f80`): slot 1 when it is bound, else slot 0. In
    /// automatic mouse mode (`auto_look`) it is slot 2, whose bindings hold only then in the stock map, else slot 0.
    /// Asked on every paint, so a change of the mode shows at once. An unknown or unbound action has [`BUTTON_NO_KEY`]
    /// (`spec/rules/action-bar-button.md` §3.2).
    pub fn button_key(&self, id: u32, auto_look: bool) -> ButtonKey {
        if let Some(label) = self.action_by_id(id).and_then(|a| self.pad_label(&a.name)) {
            return ButtonKey { pad: Some(label.sprites), ..Default::default() };
        }
        let bound = |k: &Key| matches!(k.device, DEVICE_KEYBOARD | DEVICE_MOUSE);
        let slots = if auto_look { [2, 0] } else { [1, 0] };
        let key = self.action_by_id(id).and_then(|a| slots.into_iter().find_map(|slot| self.key(&a.name, slot).filter(bound)));
        let Some(key) = key else { return ButtonKey { text: BUTTON_NO_KEY.into(), ..Default::default() } };
        let sprite = (key.device == DEVICE_MOUSE).then(|| BUTTON_MOUSE_SPRITES.iter().find(|s| s.0 == key.code)).flatten();
        match sprite {
            Some(&(_, sprites)) => ButtonKey { text: self.modifier_text(key, false), mouse: Some(sprites), pad: None },
            None => ButtonKey { text: self.key_text(key), ..Default::default() },
        }
    }

    /// `$(keybinding=id)` (`FUN_1404de480`): the action's slot 0 named long, else its slot 1; `None` for an unknown
    /// action. PROVISIONAL: slot 1 is taken when slot 0 is not bound (when `vtable+0xf8` returns 0).
    pub fn token_text(&self, id: u32) -> Option<String> {
        let a = self.action_by_id(id)?;
        if let Some(label) = self.pad_label(&a.name) {
            return Some(label.text);
        }
        let key = |slot| self.key(&a.name, slot).unwrap_or_default();
        let bound = |k: &Key| matches!(k.device, DEVICE_KEYBOARD | DEVICE_MOUSE);
        Some(self.key_long_text(Some(key(0)).filter(bound).unwrap_or_else(|| key(1))))
    }

    /// `GetInputActionNameByEnum(id)`: the action's localized name, or "Error !" for an unknown action.
    pub fn action_name_by_id(&self, id: u32) -> String {
        match self.action_by_id(id) {
            Some(a) => a.localized.clone(),
            None => self.texts.get(ERROR_TEXT),
        }
    }
}

impl Units {
    /// The input manager's bindings and dispatch state.
    pub fn key_bindings(&self) -> &KeyBindings {
        &self.key_bindings
    }

    /// A controller became the active device, with these names for its buttons, or is it no longer. The addons hear of it as
    /// of keys bound anew (`KeyBindingKeyChanged`), for each action it names.
    pub fn set_pad_labels(&self, labels: Option<Arc<PadLabels>>) {
        let same = match (&*self.key_bindings.pad.borrow(), &labels) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        if same {
            return;
        }
        self.key_bindings.pad_used.set(true);
        let was = self.key_bindings.pad.replace(labels.clone());
        let named = |labels: &Option<Arc<PadLabels>>, name: &str| {
            labels.as_ref().and_then(|l| l.get(&name.to_lowercase())).map(|l| l.text.clone())
        };
        for a in self.key_bindings.list.iter().filter(|a| named(&was, &a.name) != named(&labels, &a.name)) {
            self.fire("KeyBindingKeyChanged", vec![crate::ui_event::EventArg::Str(a.name.clone())]);
        }
    }

    /// Adds the input actions' key bindings.
    pub fn with_key_bindings(mut self, bindings: KeyBindings) -> Units {
        self.key_bindings = bindings;
        self
    }

    /// The current keyset (world `+0x7590`). PROVISIONAL: before 0x025E CharacterInitialize sets it the value is
    /// not known; 3 (Account), what CharacterInitialize makes of any value but 4, is given.
    pub fn input_key_set(&self) -> i32 {
        self.key_bindings.current.get().unwrap_or(KEY_SET_ACCOUNT)
    }

    /// Whether `PauseGameActionInput(true)` holds the game's actions (the input manager's `+0x5c`).
    pub fn game_action_input_paused(&self) -> bool {
        self.key_bindings.paused.get()
    }

    /// The owner the server keeps `key_set` under: 0 for the account's, the character's id for the character's
    /// (`FUN_1404db630`: `DAT_140c635f0 + 0x16a0`). `None` for the stock keysets, which the client has itself, and
    /// for the character's while the player's character id is not known.
    fn key_set_owner(&self, key_set: i32) -> Option<u64> {
        match key_set {
            KEY_SET_ACCOUNT => Some(0),
            KEY_SET_CHARACTER => self.player_character().map(|(_, id)| id),
            _ => None,
        }
    }

    /// `FUN_1404db630` (+ `FUN_1404d7330` with `param_3 = 1`): `key_set`'s bindings, or `None` while it is
    /// incomplete. The stock keysets are the base map; the account's and the character's are the base map with
    /// the bindings 0x056F delivered (or the client saved) for their owner laid over it, and while the server has
    /// sent none 0x0570 asks for them (on every miss, as the client does). PROVISIONAL: with the character's id not
    /// yet known the character's keyset is reported incomplete without a request.
    fn key_set_bindings(&self, key_set: i32) -> Option<HashMap<String, Vec<Key>>> {
        let b = &self.key_bindings;
        if key_set != KEY_SET_ACCOUNT && key_set != KEY_SET_CHARACTER {
            return Some(b.base.clone());
        }
        let owner_id = self.key_set_owner(key_set)?;
        if let Some(saved) = b.cache.borrow().get(&owner_id) {
            return Some(b.layered(saved));
        }
        self.push_request(ClientRequest::KeySetRequest(openstar_wire::InputKeySetRequest { owner_id }));
        None
    }

    /// Loads `key_set` into the active list and says whether it was complete. PROVISIONAL: an incomplete keyset
    /// leaves the base map active until 0x056F delivers it.
    pub(crate) fn load_key_set(&self, key_set: i32) -> bool {
        let map = self.key_set_bindings(key_set);
        let complete = map.is_some();
        // The entries a keyset lays over the base map take their columns' conditions (`FUN_1404d7330`).
        let b = &self.key_bindings;
        let laid = match self.key_set_owner(key_set).filter(|_| complete && key_set >= KEY_SET_ACCOUNT) {
            Some(owner) => b.cache.borrow().get(&owner).map(|saved| b.names_of(saved)),
            None => None,
        };
        *b.columned.borrow_mut() = laid.unwrap_or_default();
        *self.key_bindings.active.borrow_mut() = map.unwrap_or_else(|| self.key_bindings.base.clone());
        self.key_bindings.input.borrow_mut().bindings_changed();
        complete
    }

    /// 0x025E CharacterInitialize `+0xd0` (`0x1403b6365`): kept if it is 3 or 4, else 3, and that keyset loaded
    /// into the active list (`FUN_1404db630(world, set, _, 0)`).
    pub(crate) fn init_input_key_set(&self, value: u32) {
        let key_set = match value as i32 {
            k @ (KEY_SET_ACCOUNT | KEY_SET_CHARACTER) => k,
            _ => KEY_SET_ACCOUNT,
        };
        self.key_bindings.current.set(Some(key_set));
        self.load_key_set(key_set);
    }

    /// The owner of the current keyset, if it is the account's or the character's.
    fn current_owner(&self) -> Option<u64> {
        let current = self.input_key_set();
        match current {
            KEY_SET_ACCOUNT | KEY_SET_CHARACTER => self.key_set_owner(current),
            _ => None,
        }
    }

    /// 0x056F (`FUN_1404d7090`): caches the keyset under its owner (`FUN_1404d7130`) and, if it is the current
    /// keyset's (3 with owner 0, 4 with the character's id), reloads it and fires `KeyBindingUpdated`.
    pub(crate) fn key_set_delivered(&self, m: &openstar_wire::KeyBindingSetData) {
        let saved = m.entries.iter().map(SavedBinding::from_wire).collect();
        self.key_bindings.cache.borrow_mut().insert(m.key_set_owner_id, saved);
        if self.current_owner() == Some(m.key_set_owner_id) {
            self.load_key_set(self.input_key_set());
            self.fire("KeyBindingUpdated", Vec::new());
        }
    }

    /// The `SaveKeyBinding` confirm button's click (`FUN_1405212e0`) over the records `SetActionData` stored. Each
    /// record's first three slots replace the action's in the active list, after any slot holding a key
    /// `IsKeyBindable` refuses is unbound (device 0), except for action 33 and the actions of category 1;
    /// `KeyBindingKeyChanged(strAction)` fires for each action whose slots changed. If any changed and the current
    /// keyset is the account's or the character's, the keyset is sent (`FUN_1404db030`, see [`Self::send_key_set`]).
    /// Returns whether any binding changed; the caller fires `KeyBindingSaved` on the button either way.
    ///
    /// PROVISIONAL: the client skips the whole save while `*(world + 0x78) + 0x2ac` is set, a flag not traced; it
    /// is not modelled. The category it tests is the record's `+0x84`, which `SetActionData`'s reader
    /// (`FUN_1406f4860`) does not fill; the action's own category is used.
    pub fn save_key_bindings(&self, records: &[SavedBinding]) -> bool {
        let b = &self.key_bindings;
        let mut any = false;
        for r in records {
            let Some(a) = b.action_by_id(r.action_id) else {
                log::warn!("SaveKeyBinding: no input action {}", r.action_id);
                continue;
            };
            let mut keys = r.keys;
            if a.category != 1 && a.id != 33 {
                for k in &mut keys {
                    if !is_key_bindable(k.code, k.modifiers as i32) {
                        k.device = 0;
                    }
                }
            }
            let name = a.name.to_lowercase();
            // Every record the button holds is written back by column, changed or not (`FUN_1405212e0`).
            b.columned.borrow_mut().insert(name.clone());
            let changed = {
                let mut active = b.active.borrow_mut();
                let slots = active.entry(name).or_default();
                if slots.len() < SAVED_SLOTS {
                    slots.resize(SAVED_SLOTS, Key::default());
                }
                let changed = slots[..SAVED_SLOTS] != keys;
                slots[..SAVED_SLOTS].copy_from_slice(&keys);
                changed
            };
            if changed {
                log::info!(target: "input", "key binding {}: {:?}", a.name, keys);
                self.fire("KeyBindingKeyChanged", vec![crate::ui_event::EventArg::Str(a.name.clone())]);
                any = true;
            }
        }
        b.input.borrow_mut().bindings_changed();
        if let Some(owner) = self.current_owner().filter(|_| any) {
            self.send_key_set(owner);
        }
        any
    }

    /// `FUN_1404db030`: sends 0x056F with the active list's bindings that differ from the base map, plus the
    /// owner's cached ones that no longer do (now as their defaults), so the server's copy follows; the cache
    /// keeps the bindings sent. `owner` is 0 for the account's keyset, the character's id for the character's.
    fn send_key_set(&self, owner: u64) {
        let b = &self.key_bindings;
        let mut entries = b.changed_from_base();
        if let Some(cached) = b.cache.borrow().get(&owner) {
            for c in cached {
                if entries.iter().any(|e| e.action_id == c.action_id) {
                    continue;
                }
                let Some(a) = b.action_by_id(c.action_id) else { continue };
                let keys = std::array::from_fn(|i| b.key(&a.name, i).unwrap_or_default());
                entries.push(SavedBinding { action_id: c.action_id, keys });
            }
        }
        let wire = openstar_wire::KeyBindingSetData {
            entries: entries.iter().map(SavedBinding::to_wire).collect(),
            key_set_owner_id: owner,
        };
        b.cache.borrow_mut().insert(owner, entries);
        self.push_request(ClientRequest::SaveKeySet(wire));
    }
}

/// Slot `slot` of the action named `name` in `map`, if the action exists (a missing slot is unbound).
fn slot_of(map: &HashMap<String, Vec<Key>>, name: &str, slot: usize) -> Option<Key> {
    map.get(&name.to_lowercase()).map(|s| s.get(slot).copied().unwrap_or_default())
}

/// `IsKeyBindable(nCode, eModifier)` (`FUN_1406f5d00`): every key but Enter (28), the Shift, Ctrl and Alt keys
/// (42, 54, 29, 285, 56, 312), `/` (53), and Alt-F4 (62 with modifier 4). The code is compared unsigned.
pub fn is_key_bindable(code: u32, modifier: i32) -> bool {
    const RESERVED: u64 = 0x0160_0400_3000_0000;
    let reserved = (code < 0x39 && (RESERVED >> code) & 1 != 0)
        || code == 0x11d
        || code == 0x138
        || (modifier == MOD_ALT as i32 && code == 0x3e);
    !reserved
}

/// `MetaKeys` as modifier bits.
fn modifier_bits(s: &str) -> u32 {
    s.split(|c: char| !c.is_ascii_alphabetic())
        .map(|w| match w.to_ascii_uppercase().as_str() {
            "SHIFT" => MOD_SHIFT,
            "CTRL" | "CONTROL" => MOD_CTRL,
            "ALT" => MOD_ALT,
            _ => 0,
        })
        .fold(0, |a, b| a | b)
}

/// What `GetKeyNameTextW` gives for a scan code on the US layout (PROVISIONAL: the client asks Windows, so its
/// names follow the player's layout).
fn us_key_name(code: u32) -> Option<&'static str> {
    const ROW1: [&str; 12] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "="];
    const ROW2: [&str; 12] = ["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "[", "]"];
    const ROW3: [&str; 12] = ["A", "S", "D", "F", "G", "H", "J", "K", "L", ";", "'", "`"];
    const ROW4: [&str; 10] = ["Z", "X", "C", "V", "B", "N", "M", ",", ".", "/"];
    const FKEYS: [&str; 10] = ["F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10"];
    let c = code as usize;
    Some(match c {
        2..=13 => ROW1[c - 2],
        16..=27 => ROW2[c - 16],
        30..=41 => ROW3[c - 30],
        43 | 86 => "\\",
        44..=53 => ROW4[c - 44],
        59..=68 => FKEYS[c - 59],
        87 => "F11",
        88 => "F12",
        _ => return None,
    })
}

/// `GameLib.GetKeyBindings` (`FUN_1406f5d80` -> `FUN_1406f5730` with list 0): for each of the manager's actions
/// (count `+0x90`, list `+0x88`) whose category is neither 1 nor 9, `{strAction, strActionLocalized, idAction,
/// idCategory, nDisplayIndex, iInputKeyLookupGroup, arInputs}`, `arInputs` holding the 8 slots as `{eDevice, nCode,
/// eModifier}`.
///
/// PROVISIONAL: the list's order is not known (the manager keeps three, `+0x68` / `+0x78` / `+0x88`); the table's
/// is used. `iInputKeyLookupGroup` is the record's `+0x98`: 1 for the Stun Breakout actions 200..203, 0 for the rest
/// (§6.2); the Keybind addon unbinds a duplicate key only within one group.
fn get_key_bindings(lua: &Lua, _: mlua::MultiValue) -> mlua::Result<Table> {
    match units(lua) {
        Some(u) => binding_list(lua, &u.key_bindings, &u.key_bindings.active.borrow()),
        None => lua.create_table(),
    }
}

/// `FUN_1406f5730`: the list `GetKeyBindings` and `GetInputKeySet` give. Every keyset is the base map here, so
/// lists 0 and 2 hold the same bindings.
fn binding_list(lua: &Lua, b: &KeyBindings, map: &HashMap<String, Vec<Key>>) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    for a in b.list.iter().filter(|a| a.category.wrapping_sub(1) & !8 != 0) {
        let t = lua.create_table()?;
        t.set("strAction", a.name.as_str())?;
        t.set("strActionLocalized", a.localized.as_str())?;
        t.set("idAction", a.id)?;
        t.set("idCategory", a.category)?;
        t.set("nDisplayIndex", a.display_index)?;
        t.set("iInputKeyLookupGroup", crate::input_dispatch::group_of(a.id))?;
        let inputs = lua.create_table()?;
        for slot in 0..BINDING_SLOTS {
            let k = slot_of(map, &a.name, slot).unwrap_or_default();
            let i = lua.create_table()?;
            i.set("eDevice", k.device)?;
            i.set("nCode", k.code)?;
            i.set("eModifier", k.modifiers)?;
            inputs.raw_push(i)?;
        }
        t.set("arInputs", inputs)?;
        out.raw_push(t)?;
    }
    Ok(out)
}

/// `GameLib.GetInputActionCategories()` (`FUN_1406f5d90`): `{nCategoryId, strName}` for each `InputActionCategory.tbl`
/// row in table order (`ID`, `localizedTextId`'s text) but IDs 1 and 9 (the unnamed one and Debug), numbered from 1.
/// The table comes from the game data, not the input manager, so it is listed with or without one.
fn get_input_action_categories(lua: &Lua, _: mlua::MultiValue) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(out) };
    for c in u.key_bindings.categories.iter().filter(|c| c.id.wrapping_sub(1) & !8 != 0) {
        let t = lua.create_table()?;
        t.set("nCategoryId", c.id)?;
        t.set("strName", c.name.as_str())?;
        out.raw_push(t)?;
    }
    Ok(out)
}

/// `luaL_checkinteger`, as the 32-bit value the client keeps.
fn check_int(v: f64) -> i32 {
    v as i64 as i32
}

/// The client's 64-character buffers keep 63 characters (`FUN_1406f4bd0`, `FUN_1406f5050`).
fn clip63(s: String) -> String {
    match s.char_indices().nth(63) {
        Some((i, _)) => s[..i].to_string(),
        None => s,
    }
}

/// `GameLib.GetInputKeyNameText(tInputKey)` (`FUN_1406f4bd0`): the table read by `FUN_1406f46d0` (`eDevice`, then,
/// for a device other than 0, `nCode` and `eModifier`; missing fields read as 0) named long (`vtable+0xf8` with
/// `param_5 = 0`). An empty string without the input manager.
fn get_input_key_name_text(lua: &Lua, t: Table) -> mlua::Result<String> {
    let Some(u) = units(lua) else { return Ok(String::new()) };
    let int = |k: &str| -> mlua::Result<u32> { Ok(t.get::<Option<f64>>(k)?.map_or(0, |v| v as i64 as u32)) };
    let device = int("eDevice")?;
    let k = match device {
        0 => Key::default(),
        _ => Key { device, code: int("nCode")?, modifiers: int("eModifier")? },
    };
    Ok(clip63(u.key_bindings.key_long_text(k)))
}

/// Adds `GetKeyBinding` and `GetKeyBindings` to `GameLib`.
pub(crate) fn add_keybinding_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set("GetKeyBindings", lua.create_function(get_key_bindings)?)?;
    t.set(
        "GetKeyBinding",
        lua.create_function(|lua, name: String| Ok(units(lua).map(|u| u.key_bindings.give(&name, u.key_bindings.short_text(&name)))))?,
    )?;
    t.set("GetInputKeyNameText", lua.create_function(get_input_key_name_text)?)?;
    // `FUN_1406f5050`: by the action's id, cut to 63 characters.
    t.set(
        "GetKeyBindingByEnum",
        lua.create_function(|lua, id: f64| {
            let id = id as i64 as u32;
            Ok(units(lua).map(|u| {
                let (keys, text) = (&u.key_bindings, clip63(u.key_bindings.short_text_by_id(id)));
                match keys.action_by_id(id) {
                    Some(a) => keys.give(&a.name, text),
                    None => text,
                }
            }))
        })?,
    )?;
    // `FUN_1406f53a0`: the action record's `+0x04` (its localized name), not cut.
    t.set(
        "GetInputActionNameByEnum",
        lua.create_function(|lua, id: f64| Ok(units(lua).map(|u| u.key_bindings.action_name_by_id(id as i64 as u32))))?,
    )?;
    // `FUN_1406f60c0`: keysets 0..2 are the stock `InputMap_Default1..3.xml`; only the account and character sets
    // (3, 4) can be edited.
    t.set("CanEditKeySet", lua.create_function(|_, n: f64| Ok(n as i64 > 2))?)?;
    add_key_set_natives(lua, t)
}

/// The keyset natives (`spec/rules/key-bindings.md` §5).
fn add_key_set_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    // `0x1406f5fb0`: world `+0x7590`.
    t.set("GetCurrInputKeySet", lua.create_function(|lua, ()| Ok(units(lua).map(|u| u.input_key_set())))?)?;
    // `FUN_1406f5fe0`: stores the keyset unchecked, loads it into the active list, sends 0x0571 with it and returns
    // whether the keyset was complete (false while the server's copy is still to come, then `KeyBindingUpdated`).
    t.set(
        "SetCurrInputKeySet",
        lua.create_function(|lua, n: f64| {
            let Some(u) = units(lua) else { return Ok(false) };
            let key_set = check_int(n);
            u.key_bindings.current.set(Some(key_set));
            let complete = u.load_key_set(key_set);
            u.push_request(ClientRequest::SetKeySet(openstar_wire::SetCurrentInputKeySet { key_set: key_set as u32 }));
            Ok(complete)
        })?,
    )?;
    // `FUN_1406f6060`: loads the keyset into list 2 (`FUN_1404db630(world, n, _, 2)`) and returns it shaped like
    // `GetKeyBindings`; nothing at all while it is incomplete (the request is sent as for `SetCurrInputKeySet`).
    t.set(
        "GetInputKeySet",
        lua.create_function(|lua, n: f64| {
            let Some(u) = units(lua) else { return Ok(mlua::MultiValue::new()) };
            let Some(map) = u.key_set_bindings(check_int(n)) else { return Ok(mlua::MultiValue::new()) };
            Ok(mlua::MultiValue::from_iter([mlua::Value::Table(binding_list(lua, &u.key_bindings, &map)?)]))
        })?,
    )?;
    // For a key that can be bound the client answers without pushing a value, so Lua gets the last argument back, the
    // modifier (0 is true in Lua), and nil for one that cannot (checked against the real client on 2026-12-29).
    t.set(
        "IsKeyBindable",
        lua.create_function(|_, (code, modifier): (f64, f64)| {
            let (code, modifier) = (check_int(code), check_int(modifier));
            Ok(is_key_bindable(code as u32, modifier).then_some(modifier))
        })?,
    )?;
    t.set("GetInputActionCategories", lua.create_function(get_input_action_categories)?)?;
    // `FUN_1406f4b60`: the first argument's truth (`nil` and `false` are false, a missing one too) into the input
    // manager's `+0x5c` (vtable `+0x90`, `0x1407a7760`); returns nothing.
    t.set(
        "PauseGameActionInput",
        lua.create_function(|lua, v: mlua::Value| {
            if let Some(u) = units(lua) {
                u.key_bindings.paused.set(!matches!(v, mlua::Value::Nil | mlua::Value::Boolean(false)));
            }
            Ok(())
        })?,
    )?;
    Ok(())
}
