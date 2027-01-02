//! The input manager's dispatch: a key or mouse button pressed or released, through the bindings, to the input
//! actions it starts and ends (`spec/rules/key-bindings.md` §6).
//!
//! The window messages come in at `vtable+0x1a8` (`FUN_1407ac6f0`); a press is `FUN_1407ab6b0` → `FUN_1407ab780` per
//! lookup group, a release `FUN_1407aba80` → `FUN_1407abb30`, both finding bindings with `FUN_1407abd10` and
//! handing actions to the listeners through `FUN_1407ac2c0` (down) and `FUN_1407ac430` (up). The world's listener,
//! `FUN_1404d7a10`, is the caller's: this module only says which actions go down and up, and keeps each action's
//! down flag (record `+0x17c`) for what polls it.
//!
//! The mouse has its own press and release (`FUN_1407aaf60` → `FUN_1407ab070`, `FUN_1407ab3a0` → `FUN_1407ab450`)
//! and lookup (`FUN_1407abe40`), which differ from the keyboard's (§6.1): the lookup skips bindings of another event
//! type instead of stopping at them, the modifiers are not masked, a typed binding on a button can go down without
//! the listeners hearing of it, and a click's release is heard only when the camera was not dragged.
//!
//! PROVISIONAL: every action is enabled (`mgr + 0x6a888`); the bindings are linked in `InputAction.tbl` order; the
//! wheel's notches press and release buttons 5 and 6 with no hold (`can_hold` 0), and the other buttons hold.

use std::collections::{HashMap, HashSet};

use crate::keybinding::{
    EventType, KeyBindings, BINDING_SLOTS, DEVICE_KEYBOARD, DEVICE_MOUSE, MOD_ALT, MOD_CTRL, MOD_SHIFT,
};

/// `InputAction.tbl` 7, `Escape`: the one action a paused manager still finds.
pub const ACTION_ESCAPE: u32 = 7;
/// `InputAction.tbl` 33, `SprintModifier`.
pub const ACTION_SPRINT_MODIFIER: u32 = 33;

/// The modifier combinations a lookup tries, by the held ones (the table at `0x140b53390`, with
/// `input.cascadeModifiers` set).
const CASCADE: [&[u32]; 8] = [
    &[0],
    &[1, 0],
    &[2, 0],
    &[3, 2, 1, 0],
    &[4, 0],
    &[5, 4, 1, 0],
    &[6, 4, 2, 0],
    &[7, 6, 5, 3, 4, 2, 1, 0],
];

/// `(device, code, modifiers, group)` → the bindings, newest linked first.
type Index = HashMap<(u32, u32, u32, u8), Vec<Entry>>;

/// An action going down or up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionEvent {
    /// `InputAction.tbl` `ID`.
    pub action: u32,
    pub down: bool,
    /// The event type of the binding that dispatched it.
    pub event: EventType,
    /// A `Raw` binding's press that came within `input.doubleClickTime` of the last.
    pub double: bool,
}

impl ActionEvent {
    /// The state a built-in shortcut is activated with (`FUN_1404d7a10`, cases 0x25 and 0xc5): 1 as its key goes down, 0 as
    /// it comes up, and 0 at once for a binding that has no release (a click), which the default Mount key has.
    /// **PROVISIONAL**: the flag at `param_3 + 0x18` the listener tests is taken to be that.
    pub fn held_down(&self) -> bool {
        self.down && !self.is_click()
    }

    /// Whether the binding is a click, which has no release.
    pub fn is_click(&self) -> bool {
        matches!(self.event, EventType::Click | EventType::DoubleClick)
    }

    /// Whether the listeners are told of a double press held (type 4 at `info + 0xc`). A `Raw` binding, as the move
    /// keys have, is not told as one: its press is reported as 4 within `input.doubleClickTime` of the last and as 2
    /// otherwise (`FUN_1407ab780`, `FUN_1407ab070`).
    pub fn double_hold(&self) -> bool {
        self.down && (self.event == EventType::DoubleHold || (self.event == EventType::Raw && self.double))
    }
}

/// One binding in a key's list.
#[derive(Debug, Clone, Copy)]
struct Entry {
    action: u32,
    event: EventType,
    mask: u32,
    value: u32,
}

/// A key and modifier combination's record (`mgr + 0x10420 + (modifiers + code * 8) * 0x58`).
#[derive(Debug, Clone, Default)]
struct KeyRecord {
    /// The last three press times, newest first (`+0x1c`, `+0x20`, `+0x24`).
    presses: [Option<u32>; 3],
    /// The typed binding's event type found at the last press (`+0xc`).
    kind: Option<EventType>,
}

/// The mouse look the manager tracks for the button releases: `mgr + 0x6a874` and the look movement summed since
/// it began (`mgr + 0x6a7e0`).
#[derive(Debug, Clone, Copy, Default)]
struct MouseLook {
    active: bool,
    moved: [f32; 2],
}

/// A button's press as the release needs it (`mgr + 0x69f60`, `+0x6a77c`, `+0x6a7f0`).
#[derive(Debug, Clone, Copy)]
struct ButtonPress {
    mods: u32,
    context: u32,
    at_ms: u32,
    /// The look movement at the press, or 0 outside mouse look.
    look: [f32; 2],
}

/// The manager's dispatch state.
#[derive(Debug, Clone)]
pub struct InputState {
    /// `(device, code, modifiers, group)` → the bindings, newest linked first; built on first use.
    index: Option<Index>,
    /// `mgr + 0x64`: the modifiers a lookup sees (Sprint's modifier keys taken out).
    modifier_mask: u32,
    /// `input.cascadeModifiers`.
    pub cascade_modifiers: bool,
    /// `input.doubleClickTime`, in ms.
    pub double_click_ms: u32,
    /// `input.clickTime`, in ms: how long a click may be held before a drag of 5 pixels is too far for it.
    pub click_ms: u32,
    mouse_look: MouseLook,
    buttons: HashMap<u32, ButtonPress>,
    records: HashMap<(u32, u32, u32), KeyRecord>,
    /// `(device, code)` → the modifiers and context at its press (`mgr + 0x69760`, `+0x69f7c`).
    pressed: HashMap<(u32, u32), (u32, u32)>,
    /// The actions whose down flag (`+0x17c`) is set.
    down: HashSet<u32>,
}

impl InputState {
    /// Drops the bindings index, to be rebuilt from the active list at the next press: the manager relinks its
    /// key lists whenever a binding is applied (`vtable + 0x50`, as `FUN_1405212e0` and `FUN_1404d7330` do).
    pub(crate) fn bindings_changed(&mut self) {
        self.index = None;
    }
}

impl Default for InputState {
    fn default() -> InputState {
        InputState {
            index: None,
            modifier_mask: MOD_SHIFT | MOD_CTRL | MOD_ALT,
            // `FUN_14094b190` / `FUN_14094b0e0`: the defaults in every slot.
            cascade_modifiers: true,
            double_click_ms: 250,
            click_ms: 250,
            mouse_look: MouseLook::default(),
            buttons: HashMap::new(),
            records: HashMap::new(),
            pressed: HashMap::new(),
            down: HashSet::new(),
        }
    }
}

/// The lookup group of an action (record `+0x98`): 1 for actions 200..203, 0 for the rest.
pub(crate) fn group_of(action: u32) -> u8 {
    (200..=203).contains(&action) as u8
}

impl KeyBindings {
    /// Links every bound slot into its key's list (`FUN_1407a9150`), and works out `mgr + 0x64`.
    fn build_index(&self, state: &mut InputState) {
        let mut index = Index::new();
        let mut mask = MOD_SHIFT | MOD_CTRL | MOD_ALT;
        for a in &self.list {
            let name = a.name.to_lowercase();
            let infos = self.slot_info.get(&name);
            let columned = self.columned.borrow().contains(&name);
            for slot in 0..BINDING_SLOTS {
                let Some(k) = self.key(&a.name, slot) else { break };
                if k.device == 0 {
                    continue;
                }
                let info = infos.and_then(|i| i.get(slot)).copied().unwrap_or_default();
                let info = if columned { info.in_column(slot) } else { info };
                let entry = Entry { action: a.id, event: info.event, mask: info.mask, value: info.value };
                index.entry((k.device, k.code, k.modifiers, group_of(a.id))).or_default().push(entry);
                if a.id == ACTION_SPRINT_MODIFIER && k.device == DEVICE_KEYBOARD {
                    mask &= match k.code {
                        0x2a | 0x36 => !MOD_SHIFT,
                        0x1d | 0x11d => !MOD_CTRL,
                        0x38 | 0x138 => !MOD_ALT,
                        _ => !0,
                    };
                }
            }
        }
        // New entries go to the head of the list.
        for list in index.values_mut() {
            list.reverse();
        }
        state.index = Some(index);
        state.modifier_mask = mask;
    }

    /// `FUN_1407abd10`: the action bound to the key with event type `kind`, if the first binding that matches
    /// decides for it.
    #[allow(clippy::too_many_arguments)]
    fn find(
        &self,
        s: &InputState,
        device: u32,
        code: u32,
        mods: u32,
        kind: EventType,
        context: u32,
        group: u8,
    ) -> Option<u32> {
        let index = s.index.as_ref()?;
        let paused = self.paused.get();
        let combos: &[u32] = match s.cascade_modifiers {
            true => CASCADE[(mods & 7) as usize],
            false => std::slice::from_ref(&mods),
        };
        for &m in combos {
            let Some(list) = index.get(&(device, code, m, group)) else { continue };
            if let Some(e) = list.iter().find(|e| e.mask & context == e.value && (!paused || e.action == ACTION_ESCAPE)) {
                return (e.event == kind).then_some(e.action);
            }
        }
        None
    }

    /// `FUN_1407abe40`: the first binding of the button with event type `kind` whose context matches. Unlike the
    /// keyboard's lookup, a binding of another type is passed over.
    fn find_mouse(&self, s: &InputState, button: u32, mods: u32, kind: EventType, context: u32, group: u8) -> Option<u32> {
        let index = s.index.as_ref()?;
        let paused = self.paused.get();
        let combos: &[u32] = match s.cascade_modifiers {
            true => CASCADE[(mods & 7) as usize],
            false => std::slice::from_ref(&mods),
        };
        combos.iter().find_map(|&m| {
            index.get(&(DEVICE_MOUSE, button, m, group))?.iter().find_map(|e| {
                let found = e.event == kind && e.mask & context == e.value && (!paused || e.action == ACTION_ESCAPE);
                found.then_some(e.action)
            })
        })
    }

    /// A key or button pressed (`FUN_1407ab6b0`, for a button `FUN_1407aaf60`): the actions that go down. `held` is
    /// the Shift / Ctrl / Alt bits held, `context` the world's context bits (`keybinding::CONTEXT_*`), `now_ms` a
    /// millisecond clock. Buttons 5 and 6, the wheel's notches, cannot be held.
    pub fn press(&self, device: u32, code: u32, held: u32, context: u32, now_ms: u32) -> Vec<ActionEvent> {
        if device == DEVICE_MOUSE {
            return self.press_button(code, held, context, now_ms, code < 5);
        }
        let mut s = self.input.borrow_mut();
        if s.index.is_none() {
            self.build_index(&mut s);
        }
        let mods = held & s.modifier_mask;
        s.pressed.insert((device, code), (mods, context));
        let rec = s.records.entry((device, code, mods)).or_default();
        rec.presses = [Some(now_ms), rec.presses[0], rec.presses[1]];
        let presses = rec.presses;
        let window = s.double_click_ms;
        let within = |a: Option<u32>, b: Option<u32>| match (a, b) {
            (Some(a), Some(b)) => a.wrapping_sub(b) <= window,
            _ => false,
        };
        let double = within(presses[0], presses[1]);
        let rapid = double && within(presses[1], presses[2]);
        let mut out = Vec::new();
        for group in 0..2 {
            let raw = self.find(&s, device, code, mods, EventType::Raw, context, group);
            let mut kinds = Vec::new();
            if double {
                if rapid {
                    kinds.push(EventType::Rapid);
                }
                kinds.extend([EventType::DoubleClick, EventType::DoubleHold]);
            }
            kinds.extend([EventType::Click, EventType::Hold]);
            let typed =
                kinds.into_iter().find_map(|k| Some((self.find(&s, device, code, mods, k, context, group)?, k)));
            for (action, event) in raw.map(|a| (a, EventType::Raw)).into_iter().chain(typed) {
                if event != EventType::Raw {
                    s.records.entry((device, code, mods)).or_default().kind = Some(event);
                }
                s.down.insert(action);
                out.push(ActionEvent { action, down: true, event, double: double && event == EventType::Raw });
            }
        }
        out
    }

    /// `FUN_1407aaf60` and, per lookup group, `FUN_1407ab070`: button `button` pressed. The modifiers are taken
    /// unmasked (`mgr + 0x60`). The Raw binding goes down, its down flag set only when the button can be held; then
    /// the first typed binding found of Rapid (a third press), DoubleClick and DoubleHold (a second), Click and Hold,
    /// the holds only when the button can be held. A typed binding on a button that can be held goes down without an
    /// event when it is not a click and no mouse look is on.
    fn press_button(&self, button: u32, held: u32, context: u32, now_ms: u32, can_hold: bool) -> Vec<ActionEvent> {
        let mut s = self.input.borrow_mut();
        if s.index.is_none() {
            self.build_index(&mut s);
        }
        let mods = held & (MOD_SHIFT | MOD_CTRL | MOD_ALT);
        let look = if s.mouse_look.active { s.mouse_look.moved } else { [0.0; 2] };
        s.buttons.insert(button, ButtonPress { mods, context, at_ms: now_ms, look });
        let rec = s.records.entry((DEVICE_MOUSE, button, mods)).or_default();
        rec.presses = [Some(now_ms), rec.presses[0], rec.presses[1]];
        let presses = rec.presses;
        let window = s.double_click_ms;
        let within = |a: Option<u32>, b: Option<u32>| match (a, b) {
            (Some(a), Some(b)) => a.wrapping_sub(b) <= window,
            _ => false,
        };
        let double = within(presses[0], presses[1]);
        let rapid = double && within(presses[1], presses[2]);
        let mut out = Vec::new();
        for group in 0..2 {
            if let Some(action) = self.find_mouse(&s, button, mods, EventType::Raw, context, group) {
                if can_hold {
                    s.down.insert(action);
                }
                out.push(ActionEvent { action, down: true, event: EventType::Raw, double });
            }
            let mut kinds = Vec::new();
            if double {
                if rapid {
                    kinds.push(EventType::Rapid);
                }
                kinds.push(EventType::DoubleClick);
                if can_hold {
                    kinds.push(EventType::DoubleHold);
                }
            }
            kinds.push(EventType::Click);
            if can_hold {
                kinds.push(EventType::Hold);
            }
            let typed =
                kinds.into_iter().find_map(|k| Some((self.find_mouse(&s, button, mods, k, context, group)?, k)));
            if let Some((action, event)) = typed {
                s.records.entry((DEVICE_MOUSE, button, mods)).or_default().kind = Some(event);
                if can_hold {
                    s.down.insert(action);
                }
                let click = matches!(event, EventType::Click | EventType::DoubleClick);
                if s.mouse_look.active || click || !can_hold {
                    out.push(ActionEvent { action, down: true, event, double: false });
                }
            }
        }
        out
    }

    /// `FUN_1407ab3a0` and, per lookup group, `FUN_1407ab450`: button `button` released at `now_ms`. The bindings
    /// are found with the press's modifiers and context, the typed one (none after a Rapid) before the Raw one. A
    /// Click or DoubleClick binding is heard going up only when a mouse look is on and the look moved no further
    /// than `max(5, 5 / (held / (8 · input.clickTime)))` since the press; any other comes up with an event.
    fn release_button(&self, button: u32, now_ms: u32) -> Vec<ActionEvent> {
        let mut s = self.input.borrow_mut();
        let Some(press) = s.buttons.remove(&button) else { return Vec::new() };
        let kind = s.records.get(&(DEVICE_MOUSE, button, press.mods)).and_then(|r| r.kind);
        let held_ms = now_ms.wrapping_sub(press.at_ms) as f32;
        let ratio = 5.0 / (held_ms / (s.click_ms << 3) as f32);
        let limit = if ratio >= 5.0 { ratio } else { 5.0 };
        let drag = [press.look[0] - s.mouse_look.moved[0], press.look[1] - s.mouse_look.moved[1]];
        let still = s.mouse_look.active && drag[0] * drag[0] + drag[1] * drag[1] <= limit * limit;
        let mut out = Vec::new();
        for group in 0..2 {
            let typed = match kind {
                Some(EventType::Rapid) | None => None,
                Some(k) => self.find_mouse(&s, button, press.mods, k, press.context, group).map(|a| (a, k)),
            };
            if let Some((action, event)) = typed {
                let heard = !matches!(event, EventType::Click | EventType::DoubleClick) || still;
                if s.down.remove(&action) && heard {
                    out.push(ActionEvent { action, down: false, event, double: false });
                }
            }
            let raw = self.find_mouse(&s, button, press.mods, EventType::Raw, press.context, group);
            if let Some(action) = raw.filter(|a| s.down.remove(a)) {
                out.push(ActionEvent { action, down: false, event: EventType::Raw, double: false });
            }
        }
        out
    }

    /// A mouse look begins or ends (`mgr + 0x6a874`, set by the world through `vtable + 0x198` / `+0x190`,
    /// `FUN_1404d7830`); the look movement starts again from 0 when it begins.
    pub fn set_mouse_look(&self, active: bool) {
        let mut s = self.input.borrow_mut();
        if active && !s.mouse_look.active {
            s.mouse_look.moved = [0.0; 2];
        }
        s.mouse_look.active = active;
    }

    /// The mouse moved by `(dx, dy)` pixels; summed while a mouse look is on (`mgr + 0x6a7e0`).
    pub fn mouse_moved(&self, dx: f32, dy: f32) {
        let mut s = self.input.borrow_mut();
        if s.mouse_look.active {
            s.mouse_look.moved[0] += dx;
            s.mouse_look.moved[1] += dy;
        }
    }

    /// A key or button released at `now_ms` (`FUN_1407aba80`, for a button `FUN_1407ab3a0`): the actions that go
    /// up. The bindings are found with the modifiers and context of the press; on the keyboard, `Click` and
    /// `DoubleClick` actions clear their down flag without an up event, and `Rapid` ones are not released.
    pub fn release(&self, device: u32, code: u32, now_ms: u32) -> Vec<ActionEvent> {
        if device == DEVICE_MOUSE {
            return self.release_button(code, now_ms);
        }
        let mut s = self.input.borrow_mut();
        let Some((mods, context)) = s.pressed.remove(&(device, code)) else { return Vec::new() };
        let kind = s.records.get(&(device, code, mods)).and_then(|r| r.kind);
        let mut out = Vec::new();
        for group in 0..2 {
            let typed = match kind {
                Some(EventType::Rapid) | None => None,
                Some(k) => self.find(&s, device, code, mods, k, context, group).map(|a| (a, k)),
            };
            let raw = self.find(&s, device, code, mods, EventType::Raw, context, group).map(|a| (a, EventType::Raw));
            for (action, event) in typed.into_iter().chain(raw) {
                let up = !matches!(event, EventType::Click | EventType::DoubleClick);
                if s.down.remove(&action) && up {
                    out.push(ActionEvent { action, down: false, event, double: false });
                }
            }
        }
        out
    }

    /// A controller's button presses the action named `name` (its `InputAction.tbl` `enumName`, in any case): the event
    /// for the world's listener. It behaves as the base map's binding of the action does, and one the map leaves
    /// unbound as a key held, if it can be held, else a click. `None` for an unknown action, and for all but Escape while
    /// the manager is paused.
    ///
    /// **DELIBERATE DEVIATION**: the client has no controllers (`docs/CONTROLLER.md`). Nothing of this is in a keyset.
    pub fn press_action(&self, name: &str) -> Option<ActionEvent> {
        let a = self.list.iter().find(|a| a.name.eq_ignore_ascii_case(name))?;
        if self.paused.get() && a.id != ACTION_ESCAPE {
            return None;
        }
        let bound = self.default_key(&a.name, 0).is_some_and(|k| k.device != 0);
        let event = match self.slot_info.get(&a.name.to_lowercase()).and_then(|i| i.first()).filter(|_| bound) {
            Some(info) => info.event,
            None if a.up_down => EventType::Raw,
            None => EventType::Click,
        };
        self.input.borrow_mut().down.insert(a.id);
        Some(ActionEvent { action: a.id, down: true, event, double: false })
    }

    /// The button that [`pressed`](Self::press_action) an action, with the event that gave, comes up. A click ends with
    /// no event, and so does an action something else has let go of.
    pub fn release_action(&self, pressed: ActionEvent) -> Option<ActionEvent> {
        let was_down = self.input.borrow_mut().down.remove(&pressed.action);
        (was_down && !pressed.is_click()).then_some(ActionEvent { down: false, double: false, ..pressed })
    }

    /// The window lost the focus (`WM_ACTIVATEAPP`): every action's down flag is cleared, with no up events.
    pub fn release_all(&self) {
        let mut s = self.input.borrow_mut();
        s.down.clear();
        s.buttons.clear();
    }

    /// `input.cascadeModifiers`, `input.doubleClickTime` and `input.clickTime` (ms).
    pub fn input_settings(&self, cascade_modifiers: bool, double_click_ms: u32, click_ms: u32) {
        let mut s = self.input.borrow_mut();
        s.cascade_modifiers = cascade_modifiers;
        s.double_click_ms = double_click_ms;
        s.click_ms = click_ms;
    }

    /// `PauseGameActionInput`: the manager's `+0x5c`.
    pub fn set_game_action_input_paused(&self, paused: bool) {
        self.paused.set(paused);
    }

    /// Whether the action is down (its record's `+0x17c`).
    pub fn is_action_down(&self, action: u32) -> bool {
        self.input.borrow().down.contains(&action)
    }
}

/// The Apollo event the world's listener (`FUN_1404d7a10`) fires for an action, with no arguments: on every
/// dispatch, but `ChatReply` and `ChatReWhisper` only on the release. `ToggleCREDDExchangeWindow` is also held back
/// by a client flag (`DAT_140c635f0 + 0x1708`) not modelled here.
pub fn apollo_event(action: u32, down: bool) -> Option<&'static str> {
    Some(match action {
        2 => "InvokeOptionsDialog",
        3 => "ToggleCharacterWindow",
        4 => "ToggleInventory",
        5 => "ToggleQuestLog",
        110 => "ToggleFramerate",
        114 => "ToggleZoneMap",
        115 => "ToggleAbilitiesWindow",
        131 => "ToggleCodex",
        151 => "ToggleGroupFinder",
        168 if !down => "ChatReply",
        169 if !down => "ChatReWhisper",
        178 => "ToggleAchievementWindow",
        179 => "ToggleAuctionList",
        180 => "ToggleChallengesWindow",
        182 => "InvokeFriendsList",
        183 => "InterfaceMenu_ToggleLoreWindow",
        184 => "ToggleMailWindow",
        185 => "PlayerPathShow",
        187 => "ToggleSocialWindow",
        188 => "ToggleTradeskills",
        196 => "ToggleGhostModeMap",
        199 => "ToggleGuild",
        207 => "ToggleAccountInventoryWindow",
        208 => "ToggleCREDDExchangeWindow",
        209 => "ToggleCollectiblesWindow",
        210 => "ToggleContractsWindow",
        211 => "ToggleHoloWardrobeWindow",
        212 => "ToggleLevelUpUnlockWindow",
        214 => "ToggleWhoWindow",
        215 => "ToggleNonCombatAbilitiesWindow",
        216 => "ToggleMacrosWindow",
        217 => "ToggleReputationInterface",
        219 => "ToggleWelcomeWindow",
        221 => "ToggleLeaderboardsWindow",
        222 => "TogglePrimalMatrix",
        _ => return None,
    })
}
