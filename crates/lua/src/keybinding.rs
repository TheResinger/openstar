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
//! `InputMap_Base.xml`); the server's 0x056F bindings are not laid over it (the generated 0x056F codec does not
//! decode its entries yet), nor is a copy of the map in the user's folder read.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use mlua::{Lua, Table};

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
    actions: HashMap<String, Vec<Key>>,
    texts: KeyTexts,
    /// `InputAction.tbl` in table order.
    pub list: Vec<InputAction>,
    /// `InputActionCategory.tbl` in table order.
    pub categories: Vec<InputActionCategory>,
    /// World `+0x7590`, the current keyset; `None` until 0x025E CharacterInitialize or `SetCurrInputKeySet` sets it.
    current: Cell<Option<i32>>,
    /// The owners (0 the account, else a character id) of the keysets 0x056F has delivered (world `+0x7920`).
    delivered: RefCell<HashSet<u64>>,
    /// The manager's `+0x5c`, set by `PauseGameActionInput`.
    pub(crate) paused: Cell<bool>,
    /// Each slot's event type and context condition, by action name (lower case) like `actions`.
    pub(crate) slot_info: HashMap<String, Vec<SlotInfo>>,
    /// The manager's key and action state (`spec/rules/key-bindings.md` §6).
    pub(crate) input: RefCell<crate::input_dispatch::InputState>,
}

/// What a binding slot reacts to besides its key: `EventType`, and the context mask and value it needs
/// (`MouseOverInteractive`, `MouseOverHostile`, `AutomaticMouseMode`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct SlotInfo {
    pub event: EventType,
    pub mask: u32,
    pub value: u32,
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

/// The context bits a binding can ask for. PROVISIONAL: our own bits; the client's are not traced.
pub(crate) const CONTEXT_MOUSE_OVER_INTERACTIVE: u32 = 1;
pub(crate) const CONTEXT_MOUSE_OVER_HOSTILE: u32 = 2;
pub(crate) const CONTEXT_AUTOMATIC_MOUSE_MODE: u32 = 4;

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
                for (attr, bit) in [
                    ("MouseOverInteractive", CONTEXT_MOUSE_OVER_INTERACTIVE),
                    ("MouseOverHostile", CONTEXT_MOUSE_OVER_HOSTILE),
                    ("AutomaticMouseMode", CONTEXT_AUTOMATIC_MOUSE_MODE),
                ] {
                    if let Some(v) = key.attribute(attr) {
                        info.mask |= bit;
                        if v.eq_ignore_ascii_case("True") {
                            info.value |= bit;
                        }
                    }
                }
                infos[slot] = info;
            }
            actions.insert(name.to_lowercase(), slots);
            slot_info.insert(name.to_lowercase(), infos);
        }
        Ok(KeyBindings { actions, texts, slot_info, ..Default::default() })
    }

    /// Slot `slot` of the action named `name`, if the action exists (a missing slot is unbound).
    pub fn key(&self, name: &str, slot: usize) -> Option<Key> {
        self.actions.get(&name.to_lowercase()).map(|s| s.get(slot).copied().unwrap_or_default())
    }

    /// `GetKeyBinding(name)`: slot 0 named short, or "Error !" for an unknown action.
    pub fn short_text(&self, name: &str) -> String {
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
        out.push_str(&name);
        out
    }

    /// The action whose `InputAction.tbl` `ID` is `id` (`vtable+0x150`, `FUN_1407a8420`: the record's `+0x00`).
    pub fn action_by_id(&self, id: u32) -> Option<&InputAction> {
        self.list.iter().find(|a| a.id == id)
    }

    /// `GetKeyBindingByEnum(id)`: the action's slot 0 named short, or "Error !" for an unknown action.
    pub fn short_text_by_id(&self, id: u32) -> String {
        match self.action_by_id(id) {
            Some(a) => self.key_text(self.key(&a.name, 0).unwrap_or_default()),
            None => self.texts.get(ERROR_TEXT),
        }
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

    /// `FUN_1404db630` (+ `FUN_1404d7330` with `param_3 = 1`): loads `key_set` and says whether it is complete.
    /// The stock keysets are the base map; the account's and the character's are complete once 0x056F has
    /// delivered them, and otherwise 0x0570 asks for them (on every miss, as the client does) and the answer is
    /// false. PROVISIONAL: with the character's id not yet known the character's keyset is reported incomplete
    /// without a request.
    pub(crate) fn load_key_set(&self, key_set: i32) -> bool {
        if key_set != KEY_SET_ACCOUNT && key_set != KEY_SET_CHARACTER {
            return true;
        }
        let Some(owner_id) = self.key_set_owner(key_set) else { return false };
        if self.key_bindings.delivered.borrow().contains(&owner_id) {
            return true;
        }
        self.push_request(ClientRequest::KeySetRequest(openstar_wire::InputKeySetRequest { owner_id }));
        false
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

    /// 0x056F (`FUN_1404d7090`): caches the keyset under its owner (`FUN_1404d7130`) and, if it is the current
    /// keyset's (3 with owner 0, 4 with the character's id), reloads it and fires `KeyBindingUpdated`.
    /// PROVISIONAL: the generated codec reads no entries, so a message with entries is not understood and is
    /// dropped.
    pub(crate) fn key_set_delivered(&self, m: &openstar_wire::InputKeySet) {
        if m.binding_count != 0 {
            log::warn!("0x056F: {} key binding entries, which are not decoded yet; ignored", m.binding_count);
            return;
        }
        self.key_bindings.delivered.borrow_mut().insert(m.owner_id);
        let current = self.input_key_set();
        if (current == KEY_SET_ACCOUNT || current == KEY_SET_CHARACTER)
            && self.key_set_owner(current) == Some(m.owner_id)
        {
            self.fire("KeyBindingUpdated", Vec::new());
        }
    }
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
/// is used. `iInputKeyLookupGroup` (record `+0x98`) is not read from the data yet and is 0.
fn get_key_bindings(lua: &Lua, _: mlua::MultiValue) -> mlua::Result<Table> {
    match units(lua) {
        Some(u) => binding_list(lua, &u.key_bindings),
        None => lua.create_table(),
    }
}

/// `FUN_1406f5730`: the list `GetKeyBindings` and `GetInputKeySet` give. Every keyset is the base map here, so
/// lists 0 and 2 hold the same bindings.
fn binding_list(lua: &Lua, b: &KeyBindings) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    for a in b.list.iter().filter(|a| a.category.wrapping_sub(1) & !8 != 0) {
        let t = lua.create_table()?;
        t.set("strAction", a.name.as_str())?;
        t.set("strActionLocalized", a.localized.as_str())?;
        t.set("idAction", a.id)?;
        t.set("idCategory", a.category)?;
        t.set("nDisplayIndex", a.display_index)?;
        t.set("iInputKeyLookupGroup", 0)?;
        let inputs = lua.create_table()?;
        for slot in 0..BINDING_SLOTS {
            let k = b.key(&a.name, slot).unwrap_or_default();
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
        lua.create_function(|lua, name: String| Ok(units(lua).map(|u| u.key_bindings.short_text(&name))))?,
    )?;
    t.set("GetInputKeyNameText", lua.create_function(get_input_key_name_text)?)?;
    // `FUN_1406f5050`: by the action's id, cut to 63 characters.
    t.set(
        "GetKeyBindingByEnum",
        lua.create_function(|lua, id: f64| {
            Ok(units(lua).map(|u| clip63(u.key_bindings.short_text_by_id(id as i64 as u32))))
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
            if !u.load_key_set(check_int(n)) {
                return Ok(mlua::MultiValue::new());
            }
            Ok(mlua::MultiValue::from_iter([mlua::Value::Table(binding_list(lua, &u.key_bindings)?)]))
        })?,
    )?;
    t.set(
        "IsKeyBindable",
        lua.create_function(|_, (code, modifier): (f64, f64)| {
            Ok(is_key_bindable(check_int(code) as u32, check_int(modifier)))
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
