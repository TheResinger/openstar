//! The window system's Lua side: `Apollo.LoadForm`, `XmlDoc`,
//! `WindowLocation`, the `Window` library and the window userdata with the
//! 151 base methods (table 0x140c56a80) plus the `Button`, `EditBox`,
//! `MLWindow`, `GridWindow`, `ProgressBar` and `SliderBar` class methods.
//!
//! The windows themselves live in an [`openstar_ui::WindowTree`] the client
//! owns and draws; a Lua window is a handle (`Wnd`) to a [`WindowId`]. Each
//! live window has one userdata, so windows compare equal and work as table
//! keys. Methods on a destroyed window do nothing and return nil
//! (`IsValid` returns false).
//!
//! Window events (`ButtonSignal`, `EditBoxReturn`, ...) queue in the tree and
//! are dispatched by [`dispatch`]: each event goes to the first window from
//! the target up whose form binds it (`<Event Name Function/>`), and calls
//! `tHandler[Function](tHandler, wndHandler, wndControl, ...)`, where
//! `tHandler` is the table given to `Apollo.LoadForm` (docs/LUA_API.md section 3.5,
//! FUN_14011cf30).
//!
//! A drag (`Apollo.BeginDragDrop` / `BeginClickStick`) is kept in the tree
//! ([`openstar_ui::drag`]); [`dispatch`] asks the hovered windows'
//! `QueryDragDrop` handlers for the target and delivers the drops and cancels
//! the mouse queued, with the handlers' return values deciding whether the
//! drag ends (`DragDropClear`, then the Apollo event `DragDropSysEnd`).
//!
//! Methods of the other window classes (`ComboBox`, the rest of `CostumeWindow`, ...) are
//! not modelled yet: calling one logs once and returns nil
//! ([`crate::window_catalog`]). Behaviour not confirmed by decompilation is
//! marked **PROVISIONAL**.

use crate::stored::Stored;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use mlua::{
    Function, IntoLua, Lua, MetaMethod, MultiValue, Table, UserData,
    UserDataMethods, Value, Variadic,
};
use openstar_ui::aml::{self, Paragraph, Run};
use openstar_ui::cash_input::CashDenomination;
use openstar_ui::render::{cash_count_width, COIN_GAP, COIN_SIZE};
use openstar_ui::tree::{CashCoin, Pixie, ShortcutCooldown, ShortcutState, TextFlags};
use openstar_ui::fade::Opacity;
use openstar_ui::{
    Color, DisplaySize, DragAction, DragResult, EventArg, FormDoc, FormNode, Parent, ProgressData, UiFiles, UiResources,
    resources::USER_ADDONS, Window, WindowId, WindowTree,
};

use crate::addon::normalize;
use crate::color::ApolloColor;
use crate::host::{host, AddonId};
use crate::window_catalog::{is_window_method, stubbed};
use crate::ApiModule;

/// A grid's cells' Lua data, by (row, column).
type GridCells = HashMap<(usize, usize), Stored>;

/// The window system attached to a Lua state (mlua app data).
pub struct UiHost {
    pub tree: Rc<RefCell<WindowTree>>,
    pub res: Rc<RefCell<UiResources>>,
    files: Rc<dyn UiFiles>,
    /// Parsed form files by lower-cased path.
    docs: RefCell<HashMap<String, Rc<FormDoc>>>,
    /// The form files whose own sheets and templates are read ([`load_form_s_files`]).
    with_files: RefCell<HashSet<String>>,
    /// `LoadForm` handler tables; a window's `handler` key is index + 1.
    handlers: RefCell<Vec<(Table, Option<AddonId>)>>,
    /// `Window:SetData`.
    data: RefCell<HashMap<WindowId, Stored>>,
    /// Other per-window values scripts set and read back.
    props: RefCell<HashMap<WindowId, HashMap<&'static str, Stored>>>,
    /// Each grid's cells' Lua data, by (row, column), 1-based.
    cells: RefCell<HashMap<WindowId, GridCells>>,
    /// The userdata of each live window, in the registry (`stored`): there can be more windows than mlua has
    /// reference slots.
    cache: RefCell<HashMap<WindowId, mlua::RegistryKey>>,
    /// `XmlDoc:RegisterCallback` calls waiting for the next dispatch.
    doc_callbacks: RefCell<Vec<(Table, String, Option<AddonId>)>>,
    warned: RefCell<HashSet<String>>,
    /// The unit each `BuffContainerWindow` shows (`window + 0x400`, `SetUnit` = `FUN_1405bac80`).
    pub(crate) buff_units: RefCell<HashMap<WindowId, u32>>,
    /// What each `WorldFixedWindow` follows ([`crate::world_window`]).
    pub(crate) world_windows: RefCell<HashMap<WindowId, crate::world_window::WorldWindow>>,
    /// What each `ActorFixedWindow` hangs from ([`crate::stage`]).
    pub(crate) actor_windows: RefCell<HashMap<WindowId, crate::stage::ActorWindow>>,
    /// The world tooltip container (`*(world + 0x7340) + 0xe80`, `GameLib.SetWorldTooltipContainer`).
    world_tooltip_container: std::cell::Cell<Option<WindowId>>,
    /// The cell (row and column from 0) each grid last made a tooltip for (`+0x418` / `+0x41c`).
    tooltip_cells: RefCell<HashMap<WindowId, (i64, i64)>>,
    /// The amounts each CashWindow last made a tooltip for. **PROVISIONAL**: the client keeps a flag (`+0x434`), taken
    /// to be cleared when they change.
    tooltip_cash: RefCell<HashMap<WindowId, [openstar_ui::tree::CashSlot; 2]>>,
    /// What `SetActionData` gave each `ActionConfirmButton` (`+0x5b8` / `+0x5c0`, [`crate::confirm`]).
    pub(crate) action_data: RefCell<HashMap<WindowId, crate::confirm::ActionData>>,
    /// Each BagWindow's comparer and sorting ([`crate::bag_window`]).
    pub(crate) bags: RefCell<HashMap<WindowId, crate::bag_window::BagState>>,
    /// The item (its guid) each BagWindow last made a tooltip for.
    pub(crate) tooltip_items: RefCell<HashMap<WindowId, u64>>,
    /// What each ZoneMapWindow keeps ([`crate::zone_map`]).
    pub(crate) zone_maps: RefCell<HashMap<WindowId, crate::zone_map::MapState>>,
    /// What each IconButton stands for ([`crate::icon_button`]).
    pub(crate) icon_buttons: RefCell<HashMap<WindowId, crate::icon_button::Content>>,
    /// What the links in each EditBox stand for, by their numbers ([`openstar_ui::edit_links`]).
    edit_links: RefCell<HashMap<WindowId, HashMap<u32, Stored>>>,
}

impl UiHost {
    pub fn new(
        tree: Rc<RefCell<WindowTree>>,
        res: Rc<RefCell<UiResources>>,
        files: Rc<dyn UiFiles>,
    ) -> Self {
        Self {
            tree,
            res,
            files,
            docs: RefCell::default(),
            with_files: RefCell::default(),
            handlers: RefCell::default(),
            data: RefCell::default(),
            props: RefCell::default(),
            cells: RefCell::default(),
            cache: RefCell::default(),
            doc_callbacks: RefCell::default(),
            warned: RefCell::default(),
            buff_units: RefCell::default(),
            world_windows: RefCell::default(),
            actor_windows: RefCell::default(),
            world_tooltip_container: Default::default(),
            tooltip_cells: RefCell::default(),
            tooltip_cash: RefCell::default(),
            action_data: RefCell::default(),
            bags: RefCell::default(),
            tooltip_items: RefCell::default(),
            zone_maps: RefCell::default(),
            icon_buttons: RefCell::default(),
            edit_links: RefCell::default(),
        }
    }

    /// Drop the Lua state of destroyed windows.
    pub fn forget(&self, ids: &[WindowId]) {
        if ids.is_empty() {
            return;
        }
        fn drop_of<T>(map: &RefCell<HashMap<WindowId, T>>, ids: &[WindowId]) {
            let mut map = map.borrow_mut();
            if !map.is_empty() {
                ids.iter().for_each(|id| drop(map.remove(id)));
            }
        }
        drop_of(&self.cache, ids);
        drop_of(&self.data, ids);
        drop_of(&self.props, ids);
        drop_of(&self.cells, ids);
        // The destructor (FUN_1405bab80) leaves the buff manager.
        drop_of(&self.buff_units, ids);
        drop_of(&self.world_windows, ids);
        drop_of(&self.actor_windows, ids);
        drop_of(&self.tooltip_cells, ids);
        drop_of(&self.tooltip_cash, ids);
        drop_of(&self.action_data, ids);
        drop_of(&self.bags, ids);
        drop_of(&self.zone_maps, ids);
        drop_of(&self.icon_buttons, ids);
        drop_of(&self.edit_links, ids);
        drop_of(&self.tooltip_items, ids);
    }

    /// Whether a `BuffContainerWindow` shows `unit`, which lets that unit's buff events through
    /// (`FUN_1405bbc70`).
    pub fn shows_buffs_of(&self, unit: u32) -> bool {
        self.buff_units.borrow().values().any(|&u| u == unit)
    }

    fn handler_key(&self, table: Option<Table>, addon: Option<AddonId>) -> Option<u32> {
        let table = table?;
        let mut handlers = self.handlers.borrow_mut();
        if let Some(i) = handlers.iter().position(|(t, _)| *t == table) {
            return Some(i as u32 + 1);
        }
        handlers.push((table, addon));
        Some(handlers.len() as u32)
    }

    /// A data file's text. One that is not UTF-8 is taken as Latin-1 (`UI/eula.xml` has a bare 0xAE).
    pub(crate) fn read_text(&self, path: &str) -> Option<String> {
        let bytes = self.files.read(path)?;
        Some(String::from_utf8(bytes).unwrap_or_else(|e| e.as_bytes().iter().map(|b| char::from(*b)).collect()))
    }

    /// Read and parse a form file (cached).
    fn doc(&self, path: &str) -> Option<Rc<FormDoc>> {
        let key = path.to_ascii_lowercase();
        if let Some(d) = self.docs.borrow().get(&key) {
            return Some(Rc::clone(d));
        }
        let bytes = self.files.read(path)?;
        let text = String::from_utf8_lossy(&bytes);
        match FormDoc::parse(&text) {
            Ok(d) => {
                let d = Rc::new(d);
                self.docs.borrow_mut().insert(key, Rc::clone(&d));
                Some(d)
            }
            Err(e) => {
                log::warn!(target: "ui", "{path}: {e}");
                None
            }
        }
    }

    pub(crate) fn warn_once(&self, what: &str) {
        if self.warned.borrow_mut().insert(what.to_owned()) {
            log::debug!(target: "ui", "not modelled yet: {what}");
        }
    }
}

/// FUN_1400ed370: destroys each top-level window (every stratum's roots) whose `LoadForm` handler table is one of
/// `tables` (FUN_140134c00 compares the window's handler with the addon instance's table). Nothing without a UI.
pub(crate) fn destroy_windows_of(lua: &Lua, tables: &[Table]) {
    let Ok(ui) = ui(lua) else { return };
    let owned: Vec<u32> = {
        let handlers = ui.handlers.borrow();
        handlers.iter().enumerate().filter(|(_, (t, _))| tables.contains(t)).map(|(i, _)| i as u32 + 1).collect()
    };
    if owned.is_empty() {
        return;
    }
    let roots = ui.tree.borrow().roots();
    let mut gone = Vec::new();
    for root in roots {
        let mine = ui.tree.borrow().get(root).and_then(|w| w.handler).is_some_and(|k| owned.contains(&k));
        if mine {
            gone.extend(ui.tree.borrow_mut().destroy(root));
        }
    }
    ui.forget(&gone);
}

pub(crate) fn ui(lua: &Lua) -> mlua::Result<Rc<UiHost>> {
    lua.app_data_ref::<Rc<UiHost>>()
        .map(|r| Rc::clone(&r))
        .ok_or_else(|| mlua::Error::runtime("the window system is not attached to this Lua state"))
}

/// The `Spell4` row an AbilityItemWindow shows of ability `base_id` (`FUN_1403bad30`): its tier in the current spec,
/// or tier 1 of one not active in it; `None` when the Ability Book lacks it. Its tooltip shows the pet's ability while
/// the pet it summoned lives ([`crate::unit::Units::pet_switched`]).
fn ability_spell(u: &crate::unit::Units, base_id: u32) -> Option<u32> {
    let tier = crate::ability_book::record_tier(u, base_id).filter(|_| base_id != 0)?;
    u.spells.spell4_for(base_id, tier)
}

/// What the button of `spell` shows of its state (`FUN_1405c8600`, `FUN_1405c8ec0`, `FUN_1405c8130`; `spec/rules/action-bar-button.md`
/// §6 to §8); `other` is the unit that casts it instead of the player ([`crate::unit::Units::cast_by_other`]). The flashes `before` go on; `events` start new ones at `now`.
fn shortcut_state(
    u: &crate::unit::Units,
    spell: u32,
    other: Option<u32>,
    queue_max_ms: u32,
    events: &crate::cast_check::ShortcutEvents,
    now: f64,
    before: &ShortcutState,
) -> ShortcutState {
    let failure = match other {
        Some(caster) => u.others_check(caster, spell, queue_max_ms).failures.last().copied(),
        None => u.shown_failure(spell, queue_max_ms),
    };
    let look = crate::unit::Units::refused_look(failure);
    let charges = u.spells().get(spell).and_then(|s| u.shown_charges(s));
    let prompt = failure.is_none().then(|| u.prompt(spell)).flatten().map(|art| {
        let [r, g, b, a] = art.tint;
        (art.sprite.clone(), Color::rgba(r, g, b, a), art.rate)
    });
    let started = |starts: bool, before: Option<f64>| if starts { Some(now) } else { before };
    ShortcutState {
        refused: failure.is_some(),
        darkened: look.darkened,
        saturation: look.saturation,
        casting: u.current_cast().is_some_and(|c| c.spell4_id == spell),
        pressed: false,
        prompt,
        count: charges.map(|(left, _, _)| left.to_string()).unwrap_or_default(),
        recharge: charges.map_or(0.0, |(_, _, recharge)| recharge),
        ready_at: started(events.ready, before.ready_at),
        off_cooldown_at: started(u.off_cooldown(spell, events), before.off_cooldown_at),
        interrupted_at: started(events.interrupted.contains(&spell), before.interrupted_at),
        refused_at: before.refused_at,
    }
}

/// Each ActionBarButton's frame update (`FUN_1406c7e60`), the part that loads its icon: with a shortcut
/// (FUN_1406c5440, [`crate::unit::Units::button_shortcut`]) the shortcut refreshes (vtable `+0x30`; for a `GCBar`
/// built-in, [`crate::gc_bar::refresh`]) and the icon sprite (`+0x708`) is loaded
/// (`FUN_140109710`) from the shortcut's icon name (display `+0x08`); without one it is dropped. Nothing happens
/// without a window system or for windows of other classes.
///
/// The key its paint writes under the icon ([`crate::action_bar::button_action`]'s, named by
/// [`crate::keybinding::KeyBindings::button_key`]) is read here too, so a rebind and a change of the automatic mouse
/// mode show on the next frame.
///
/// The shortcut's own text (display `+0x28`) becomes the window's (vtable `+0x50`). No shortcut's refresh fills it, so a
/// button with a shortcut loses the text of its form, as the quest tracker's `CRB_T`.
///
/// **PROVISIONAL**: the condition on `+0x718` that keeps the sprite of a button without a shortcut is not modelled. A button whose icon changes drops its tooltip,
/// which the next mouse move makes again; where the client drops it is not traced.
pub(crate) fn update_action_buttons(lua: &Lua) {
    let Ok(ui) = ui(lua) else { return };
    let units = crate::unit::units(lua);
    let queue_max_ms = crate::action_bar::ActionBarSettings::read(&crate::host::host(lua).cvars).queue_max_ms;
    let mut changed = Vec::new();
    // Taken by the first button: the Store and the Options screen run this on the same units, and have none.
    let mut taken = None;
    let now = ui.tree.borrow().time();
    let keys = units.as_deref().map(crate::unit::Units::key_bindings);
    if let Some(keys) = keys {
        keys.forget_given();
    }
    ui.tree.borrow_mut().for_each_window_mut(|id, w| {
        if let Some(key) = w.key_text.as_ref().filter(|k| k.text == w.text).and_then(|k| keys?.key_text_now(k)) {
            set_text(w, key.text.clone());
            w.key_text = Some(key);
        }
        // FUN_1406da8d0: an AbilityItemWindow whose ability is not in the Ability Book loses its icon and text.
        if w.class == "AbilityItemWindow" && !w.shortcut_icon.is_empty() {
            if units.as_deref().and_then(|u| ability_spell(u, w.ability_id)).is_none() {
                w.shortcut_icon.clear();
                set_text(w, String::new());
                changed.push(id);
            }
            return;
        }
        if w.class != "ActionBarButton" {
            return;
        }
        let events = &*taken
            .get_or_insert_with(|| units.as_deref().map(crate::unit::Units::take_shortcut_events).unwrap_or_default());
        if let Some((u, id)) = units.as_deref().and_then(|u| Some((u, u.button_builtin_unfiltered(&w.content_type, w.content_id)?))) {
            crate::gc_bar::refresh(lua, u, id);
        }
        if let Some((u, slot)) = units.as_deref().and_then(|u| Some((u, u.button_bar_slot(&w.content_type, w.content_id)?))) {
            if slot.kind == crate::pet::ITEM {
                crate::gc_bar::refresh_bar_item(lua, u, slot.object);
            }
        }
        let shortcut = units.as_deref().and_then(|u| Some((u, u.button_shortcut(&w.content_type, w.content_id)?)));
        let key = shortcut
            .as_ref()
            .and_then(|(u, _)| {
                let action = crate::action_bar::button_action(&w.content_type, w.content_id)?;
                Some(u.key_bindings().button_key(action, u.auto_look()))
            })
            .unwrap_or_default();
        (w.shortcut_hotkey, w.shortcut_mouse_key, w.shortcut_pad) = (key.text, key.mouse, key.pad);
        let item = shortcut.as_ref().and_then(|(_, s)| s.item);
        let spell = shortcut.as_ref().and_then(|(u, s)| Some((*u, s.spell4_id.or(item.and_then(|i| i.spell4_id))?)));
        let before = w.shortcut_state.refused_at;
        w.shortcut_state = match spell {
            Some((u, spell)) => ShortcutState {
                pressed: u.button_key_held(&w.content_type, w.content_id),
                ..shortcut_state(u, spell, u.cast_by_other(&w.content_type, w.content_id), queue_max_ms, events, now, &w.shortcut_state)
            },
            None => ShortcutState::default(),
        };
        if let Some(item) = item {
            w.shortcut_state.count = item.count_text();
            if item.count == 0 {
                let look = crate::unit::Units::refused_look(Some(crate::item_use::NO_CHARGES));
                let state = &mut w.shortcut_state;
                (state.refused, state.darkened, state.saturation, state.prompt) = (true, look.darkened, look.saturation, None);
            }
        } else if shortcut.is_some() && w.content_type == "GCBar" && w.content_id == crate::gc_bar::GADGET as i32 {
            // `FUN_14077e150`: without a gadget the icon is darkened.
            w.shortcut_state.darkened = true;
        }
        let shaken = shortcut.as_ref().and_then(|(u, _)| u.button_shaken(&w.content_type, w.content_id));
        let starts = shaken.is_some_and(|s| events.refused.contains(&s));
        w.shortcut_state.refused_at = if starts { Some(now) } else { before.filter(|_| shortcut.is_some()) };
        let shown = spell.map(|(u, spell)| u.shown_cooldown(spell)).unwrap_or_default();
        w.shortcut_cooldown = ShortcutCooldown {
            gone: shown.fraction,
            global: shown.global,
            text: crate::bag_window::cooldown_text(if shown.global { 0 } else { shown.remaining_ms }),
        };
        if shortcut.is_some() && !w.text.is_empty() {
            set_text(w, String::new());
        }
        let icon = shortcut.map(|(_, s)| s.icon).unwrap_or_default();
        if w.shortcut_icon != icon {
            w.shortcut_icon = icon;
            changed.push(id);
        }
    });
    for id in changed {
        let gone = ui.tree.borrow_mut().set_tooltip_doc(id, false, None);
        ui.forget(&gone);
    }
}

// --- window handles ---

/// A window userdata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wnd(pub WindowId);

/// The userdata for `id` (one per window), or nil if it no longer exists.
pub fn wnd_value(lua: &Lua, id: WindowId) -> mlua::Result<Value> {
    let ui = ui(lua)?;
    if !ui.tree.borrow().contains(id) {
        return Ok(Value::Nil);
    }
    if let Some(key) = ui.cache.borrow().get(&id) {
        return lua.registry_value(key);
    }
    let ud = lua.create_userdata(Wnd(id))?;
    ui.cache.borrow_mut().insert(id, lua.create_registry_value(&ud)?);
    Ok(Value::UserData(ud))
}

/// `GameLib.SetWorldTooltipContainer` (`FUN_140704c00`) and `GetWorldTooltipContainer` (`FUN_140704ce0`): the
/// window the in-game UI (`world + 0x7340`) shows world tooltips in. Both act only for a caller in that UI's Lua
/// state, which every in-game addon is; a value that is not a window clears it. **PROVISIONAL**: what
/// `FUN_1400d42f0(window, 1, 1, 4.0)` does to the new container is not modelled.
pub(crate) fn add_world_tooltip_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "SetWorldTooltipContainer",
        lua.create_function(|lua, v: Value| {
            if let Ok(ui) = ui(lua) {
                ui.world_tooltip_container.set(wnd_arg(&v));
            }
            Ok(())
        })?,
    )?;
    t.set(
        "GetWorldTooltipContainer",
        lua.create_function(|lua, ()| {
            let Ok(ui) = ui(lua) else { return Ok(Value::Nil) };
            match ui.world_tooltip_container.get() {
                Some(id) => wnd_value(lua, id),
                None => Ok(Value::Nil),
            }
        })?,
    )?;
    Ok(())
}

pub(crate) fn wnd_arg(v: &Value) -> Option<WindowId> {
    match v {
        Value::UserData(ud) => ud.borrow::<Wnd>().ok().map(|w| w.0),
        _ => None,
    }
}

pub(crate) fn read<R>(lua: &Lua, id: WindowId, f: impl FnOnce(&Window) -> R) -> mlua::Result<Option<R>> {
    let ui = ui(lua)?;
    let t = ui.tree.borrow();
    Ok(t.get(id).map(f))
}

pub(crate) fn write(lua: &Lua, id: WindowId, f: impl FnOnce(&mut Window)) -> mlua::Result<()> {
    let ui = ui(lua)?;
    let mut t = ui.tree.borrow_mut();
    if let Some(w) = t.get_mut(id) {
        f(w);
    }
    Ok(())
}

/// Whether `id` is an `ActorFixedWindow`.
fn actor_fixed(lua: &Lua, id: WindowId) -> mlua::Result<bool> {
    Ok(read(lua, id, |w| w.class == crate::stage::WINDOW_CLASS)?.unwrap_or(false))
}

/// Whether `id` is a `WorldFixedWindow`; another class's `method` is not modelled, which is logged once.
fn world_fixed(lua: &Lua, id: WindowId, method: &str) -> mlua::Result<bool> {
    let class = read(lua, id, |w| w.class.clone())?.unwrap_or_default();
    let ours = class == crate::world_window::CLASS;
    if !ours {
        ui(lua)?.warn_once(&format!("{class}:{method}"));
    }
    Ok(ours)
}

/// Lay the tree out, then read `id`.
pub(crate) fn laid_out<R>(
    lua: &Lua,
    id: WindowId,
    f: impl FnOnce(&WindowTree, &Window) -> R,
) -> mlua::Result<Option<R>> {
    let ui = ui(lua)?;
    let mut t = ui.tree.borrow_mut();
    t.layout(&ui.res.borrow());
    let t: &WindowTree = &t;
    Ok(t.get(id).map(|w| f(t, w)))
}

/// A scroll bar's range, over what the window holds now: 0 without the bar's flag.
fn scroll_range(lua: &Lua, id: WindowId, vertical: bool) -> mlua::Result<Option<i32>> {
    with_tree(lua, |t, ui| {
        t.layout(&ui.res.borrow());
        t.measure_scrolled_text(id, &mut ui.res.borrow_mut());
        t.get(id).map(|w| match vertical {
            true if w.vscroll_enabled => w.vbar.range,
            false if w.hscroll_enabled => w.hbar.range,
            _ => 0,
        })
    })
}

/// `Set(V|H)ScrollPos`: kept within the range (`FUN_1400deb70`).
pub(crate) fn set_scroll_pos(lua: &Lua, id: WindowId, vertical: bool, pos: f32) -> mlua::Result<()> {
    scroll_range(lua, id, vertical)?;
    with_tree(lua, |t, _| {
        t.scroll_to(id, vertical, pos as i32);
    })
}

fn with_tree<R>(lua: &Lua, f: impl FnOnce(&mut WindowTree, &UiHost) -> R) -> mlua::Result<R> {
    let ui = ui(lua)?;
    let mut t = ui.tree.borrow_mut();
    Ok(f(&mut t, &ui))
}

fn get_prop(lua: &Lua, id: WindowId, key: &'static str) -> mlua::Result<Value> {
    ui(lua)?.props.borrow().get(&id).and_then(|p| p.get(key)).map_or(Ok(Value::Nil), |v| v.get(lua))
}

fn set_prop(lua: &Lua, id: WindowId, key: &'static str, v: Value) -> mlua::Result<()> {
    let ui = ui(lua)?;
    if ui.tree.borrow().contains(id) {
        let v = Stored::new(lua, v)?;
        ui.props.borrow_mut().entry(id).or_default().insert(key, v);
    }
    Ok(())
}

/// Sorts grid `id` by `column`; the cells' Lua data goes with the rows.
fn sort_grid(lua: &Lua, id: WindowId, column: Option<usize>, ascending: bool) -> mlua::Result<()> {
    let order = write_grid(lua, id, |g| {
        (g.sort_column, g.sort_ascending) = (column, ascending);
        g.sort_rows()
    })?;
    if let (Some(order), Some(cells)) = (order, ui(lua)?.cells.borrow_mut().get_mut(&id)) {
        let old = std::mem::take(cells);
        let row = |r: usize| order.iter().position(|&o| o + 1 == r).map_or(r, |new| new + 1);
        cells.extend(old.into_iter().map(|((r, c), v)| ((row(r), c), v)));
    }
    Ok(())
}

/// Changes a grid's data, `None` for another window.
fn write_grid<R>(lua: &Lua, id: WindowId, f: impl FnOnce(&mut openstar_ui::tree::GridData) -> Option<R>) -> mlua::Result<Option<R>> {
    with_tree(lua, |t, _| f(t.get_mut(id)?.grid.as_mut()?))
}

/// `FUN_140116d40`: a mouse button let go over an MLWindow's text or image. Its element's `Link` is followed
/// ([`follow_link`]), unless the window has `IgnoreLinks`, then `MLNodeClick(strNode, tAttributes, eMouseButton)` gives the
/// element's name and its own attributes, as strings. Returns whether its handler took the click (returned true): the
/// window's `MouseButtonUp` is then not raised. The chat log opens the menu of a speaker and the tooltip of a linked item
/// so.
///
/// **PROVISIONAL**: a `BrowserLink`, which opens the account's web pages, is not followed.
fn node_click(lua: &Lua, id: WindowId, button: i64) -> mlua::Result<(usize, bool)> {
    let clicked = {
        let host = ui(lua)?;
        let tree = host.tree.borrow();
        let (x, y) = tree.mouse();
        let mut res = host.res.borrow_mut();
        let of = |w| Some((openstar_ui::render::run_at(&mut res, w, x, y)?.node?, w.has_flag("IgnoreLinks")));
        tree.get(id).and_then(of)
    };
    let Some((node, ignore_links)) = clicked else { return Ok((0, false)) };
    let attributes = lua.create_table()?;
    for (name, value) in &node.attributes {
        if name == "Link" && !ignore_links {
            follow_link(lua, value)?;
        }
        attributes.set(name.as_str(), value.as_str())?;
    }
    let args = vec![node.name.as_str().into_lua(lua)?, Value::Table(attributes), Value::Integer(button)];
    let (calls, out) = deliver(lua, id, "MLNodeClick", args)?;
    Ok((calls, returned_true(&out)))
}

/// `FUN_140431a00`: a click on a link in a window's text. `Location:<WorldLocation2 id>` shows the place on the zone map
/// (`crate::map_overlay`), `Schematic:<id>` fires `WorkOrderLocate(nSchematicId)` and `Archive:<title>` asks for the article
/// (`crate::galactic_archive`). The value goes without the blanks around it.
fn follow_link(lua: &Lua, link: &str) -> mlua::Result<()> {
    let (kind, rest) = link.split_once(':').unwrap_or((link, ""));
    let rest = rest.trim_matches([' ', '\r', '\n']);
    // `_wtol`.
    let digits = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    let id: u32 = rest[..digits].parse().unwrap_or(0);
    match kind {
        "Location" => crate::map_overlay::show_location(lua, id)?,
        "Schematic" => {
            host(lua).fire(lua, "WorkOrderLocate", &MultiValue::from_vec(vec![Value::Integer(id.into())]));
        }
        "Archive" => {
            if let Some(u) = crate::unit::units(lua) {
                u.archive_link(rest);
            }
        }
        _ => {}
    }
    Ok(())
}

/// The clicks on the grids' headers: a sort by that column, the other way round when it is by it already, then
/// `GridSort(iCol)`.
fn run_grid_sorts(lua: &Lua) -> mlua::Result<()> {
    let clicks = ui(lua)?.tree.borrow_mut().take_grid_sorts();
    for (id, column) in clicks {
        let ascending = write_grid(lua, id, |g| Some(g.sort_column != Some(column) || !g.sort_ascending))?;
        if let Some(ascending) = ascending {
            sort_grid(lua, id, Some(column), ascending)?;
            ui(lua)?.tree.borrow_mut().push_event("GridSort", id, vec![EventArg::Int(column as i64 + 1)]);
        }
    }
    Ok(())
}

/// Keep `v` for the cell (row, column) of the grid `id`.
fn set_cell(lua: &Lua, id: WindowId, at: (usize, usize), v: Value) -> mlua::Result<()> {
    let v = Stored::new(lua, v)?;
    ui(lua)?.cells.borrow_mut().entry(id).or_default().insert(at, v);
    Ok(())
}

// --- conversions ---

/// A colour argument: a name or `AARRGGBB` string, an `ApolloColor`, or a
/// `{ r, g, b, a }` table.
pub(crate) fn color_arg(lua: &Lua, v: &Value) -> Option<Color> {
    match v {
        Value::String(s) => {
            let s = s.to_str().ok()?;
            ui(lua).ok()?.res.borrow().colors.resolve(&s)
        }
        Value::UserData(ud) => ud.borrow::<ApolloColor>().ok().map(|c| {
            let [r, g, b, a] = c.rgba;
            Color { r, g, b, a }
        }),
        Value::Table(t) => Some(Color {
            r: t.get::<Option<f32>>("r").ok()??,
            g: t.get::<Option<f32>>("g").ok()??,
            b: t.get::<Option<f32>>("b").ok()??,
            a: t.get::<Option<f32>>("a").ok().flatten().unwrap_or(1.0),
        }),
        _ => None,
    }
}

fn color_value(lua: &Lua, c: Color) -> mlua::Result<Value> {
    lua.create_userdata(ApolloColor {
        name: None,
        rgba: c.to_array(),
    })
    .map(Value::UserData)
}

fn arg_value(lua: &Lua, a: &EventArg) -> mlua::Result<Value> {
    Ok(match a {
        EventArg::Int(i) => Value::Integer(*i),
        EventArg::Num(n) => Value::Number(*n),
        EventArg::Bool(b) => Value::Boolean(*b),
        EventArg::Str(s) => Value::String(lua.create_string(s)?),
        EventArg::Color(c) => color_value(lua, *c)?,
    })
}

fn quad(t: &Table) -> mlua::Result<[f32; 4]> {
    Ok([t.get(1)?, t.get(2)?, t.get(3)?, t.get(4)?])
}

fn quad_table(lua: &Lua, q: [f32; 4]) -> mlua::Result<Table> {
    lua.create_sequence_from(q)
}

fn rect_table(lua: &Lua, l: f32, t: f32, r: f32, b: f32) -> mlua::Result<Table> {
    let tb = lua.create_table()?;
    tb.set("nLeft", l)?;
    tb.set("nTop", t)?;
    tb.set("nRight", r)?;
    tb.set("nBottom", b)?;
    tb.set("nWidth", r - l)?;
    tb.set("nHeight", b - t)?;
    Ok(tb)
}

/// `Apollo.GetDisplaySize`'s table.
pub(crate) fn display_table(lua: &Lua, d: &DisplaySize) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.set("nWidth", d.width)?;
    t.set("nHeight", d.height)?;
    t.set("nRawWidth", d.raw_width)?;
    t.set("nRawHeight", d.raw_height)?;
    t.set("fScale", d.scale)?;
    Ok(t)
}

impl crate::LuaRuntime {
    /// The UI went from the size `old` to `new`: `ApplicationWindowSizeChanged(tSize)`, whose table has the old size, the
    /// new one, the picture's and the scale (`FUN_1400e74a0`, `0x1400e7676`).
    pub fn fire_display_changed(&self, old: &DisplaySize, new: &DisplaySize) -> crate::Result<()> {
        let t = display_table(self.lua(), new)?;
        t.set("nOldWidth", old.width)?;
        t.set("nOldHeight", old.height)?;
        self.fire_event("ApplicationWindowSizeChanged", t)?;
        Ok(())
    }
}

fn point_table(lua: &Lua, x: f32, y: f32) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.set("x", x)?;
    t.set("y", y)?;
    Ok(t)
}

fn set_flag(flags: &mut TextFlags, name: &str, on: bool) -> bool {
    let f = match name {
        "DT_CENTER" => &mut flags.center,
        "DT_VCENTER" => &mut flags.vcenter,
        "DT_RIGHT" => &mut flags.right,
        "DT_BOTTOM" => &mut flags.bottom,
        "DT_WORDBREAK" => &mut flags.wordbreak,
        "DT_SINGLELINE" => &mut flags.singleline,
        _ => return false,
    };
    *f = on;
    true
}

/// Set a window's text the way each class shows it.
pub(crate) fn set_text(w: &mut Window, text: String) {
    if let Some(e) = &mut w.edit {
        let n = text.chars().count();
        e.cursor = n;
        e.anchor = n;
        e.links.clear();
    }
    if w.ml.is_some() {
        w.ml_document = false;
        // An MLWindow's SetText takes markup too: CharacterSelect.lua:306
        // builds the realm label as `<P Align="Center"><T ...>` and passes it
        // to `RealmLabel:SetText` (RealmLabel is an MLWindow).
        if text.trim_start().starts_with('<') {
            w.ml = Some(aml::parse(&text));
            w.ml_source = text.clone();
            w.text = aml::plain_text(&text);
            return;
        }
        w.ml = Some(plain_paragraphs(&text));
        w.ml_source = text.clone();
    }
    w.text = text;
}

fn plain_paragraphs(text: &str) -> Vec<Paragraph> {
    text.split('\n')
        .map(|line| Paragraph {
            runs: if line.is_empty() {
                Vec::new()
            } else {
                vec![Run {
                    text: line.to_owned(),
                    ..Run::default()
                }]
            },
            ..Paragraph::default()
        })
        .collect()
}

/// Map a style name to the window state it controls. Unmapped styles are
/// only recorded. **PROVISIONAL**: names taken from the form attributes.
fn apply_style(w: &mut Window, name: &str, on: bool) {
    match name {
        "IgnoreMouse" => (w.ignore_mouse, w.passes_mouse) = (on, false),
        "Moveable" => w.moveable = on,
        "Sizable" => w.sizable = on,
        "RequireMetaKeyToMove" => w.require_meta_key_to_move = on,
        "Escapable" => w.escapable = on,
        "NoClip" => w.no_clip = on,
        "NewWindowDepth" => w.new_window_depth = on,
        "Picture" => w.draw_sprite = on,
        "Border" => w.border = on,
        "UseTemplateBG" => w.template_bg = on,
        "VScroll" => w.vscroll_enabled = on,
        "HScroll" => w.hscroll_enabled = on,
        _ => {
            set_flag(&mut w.flags, name, on);
        }
    }
    if let Some(p) = &mut w.progress {
        p.set_flag(name, on);
    }
    w.set_style(name, on);
    w.refresh_auto_fade();
}

fn style_on(w: &Window, name: &str) -> bool {
    match &w.progress {
        Some(p) if openstar_ui::progress::FLAGS.contains(&name) => p.flag(name),
        _ => w.has_flag(name),
    }
}

// --- WindowLocation ---

/// `WindowLocation` (library 0x140c57b30, methods 0x140c57b60): anchor
/// points and offsets, `{ fPoints = {l,t,r,b}, nOffsets = {l,t,r,b} }`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WindowLocation {
    pub points: [f32; 4],
    pub offsets: [f32; 4],
}

impl WindowLocation {
    fn from_table(t: &Table) -> mlua::Result<Self> {
        let q = |k: &str| -> mlua::Result<[f32; 4]> {
            match t.get::<Option<Table>>(k)? {
                Some(t) => quad(&t),
                None => Ok([0.0; 4]),
            }
        };
        Ok(Self {
            points: q("fPoints")?,
            offsets: q("nOffsets")?,
        })
    }

    fn to_table(self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        t.set("fPoints", quad_table(lua, self.points)?)?;
        t.set("nOffsets", quad_table(lua, self.offsets)?)?;
        Ok(t)
    }
}

fn loc_arg(v: &Value) -> mlua::Result<WindowLocation> {
    match v {
        Value::UserData(ud) => Ok(*ud.borrow::<WindowLocation>()?),
        Value::Table(t) => WindowLocation::from_table(t),
        _ => Err(mlua::Error::runtime("expected a WindowLocation")),
    }
}

impl UserData for WindowLocation {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method_mut("SetPoints", |_, this, (l, t, r, b): (f32, f32, f32, f32)| {
            this.points = [l, t, r, b];
            Ok(())
        });
        m.add_method("GetPoints", |_, this, ()| {
            let [l, t, r, b] = this.points;
            Ok((l, t, r, b))
        });
        m.add_method_mut("SetOffsets", |_, this, (l, t, r, b): (f32, f32, f32, f32)| {
            this.offsets = [l, t, r, b];
            Ok(())
        });
        m.add_method("GetOffsets", |_, this, ()| {
            let [l, t, r, b] = this.offsets;
            Ok((l, t, r, b))
        });
        m.add_method("ToTable", |lua, this, ()| this.to_table(lua));
    }
}

pub struct WindowLocationLib;

impl ApiModule for WindowLocationLib {
    fn name(&self) -> &'static str {
        "WindowLocation"
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        let new = lua.create_function(|_, v: Option<Table>| match v {
            Some(t) => WindowLocation::from_table(&t),
            None => Ok(WindowLocation::default()),
        })?;
        t.set("new", &new)?;
        // PROVISIONAL: ReadLocation (0x140001ba0) is assumed to read a table too.
        t.set("ReadLocation", new)?;
        Ok(t)
    }
}

// --- XmlDoc ---

/// An `XmlDoc`: a form document, or a document built line by line for tooltips (`StartTooltip`, `AddLine`,
/// `AppendText`), kept as the markup the client's elements amount to ([`aml`]).
#[derive(Default)]
pub struct XmlDoc {
    pub forms: Rc<FormDoc>,
    pub path: String,
    /// Each `<P>`: its start tag and its content.
    lines: RefCell<Vec<(String, String)>>,
    /// `StartTooltip`'s width (the `Tooltip` element's `Width`).
    width: std::cell::Cell<Option<f32>>,
}

/// `text` as the content of a text node.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// ` name="value"`, nothing for an empty value.
fn xml_attr(name: &str, value: &str) -> String {
    if value.is_empty() {
        return String::new();
    }
    format!(" {name}=\"{}\"", escape(value).replace('"', "&quot;"))
}

/// A document's colour argument: a name or number as given, a colour as `AARRGGBB` (`FUN_140142e30`).
fn doc_color(lua: &Lua, v: Option<&Value>) -> Option<String> {
    match v {
        Some(Value::String(_) | Value::Integer(_) | Value::Number(_)) => Some(string_arg(v)),
        Some(v) => color_arg(lua, v).map(|c| {
            let byte = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
            format!("{:02X}{:02X}{:02X}{:02X}", byte(c.a), byte(c.r), byte(c.g), byte(c.b))
        }),
        None => None,
    }
}

impl XmlDoc {
    /// The document's markup.
    fn text(&self) -> String {
        self.lines.borrow().iter().map(|(tag, body)| format!("{tag}{body}</P>")).collect()
    }

    fn tooltip_doc(&self) -> openstar_ui::TooltipDoc {
        let width = self.width.get().unwrap_or(openstar_ui::tooltip::DEFAULT_WIDTH);
        openstar_ui::TooltipDoc::from_aml(&self.text(), width)
    }

    /// `AddLine(strText, crColor, strFont, strAlign)` (`FUN_14012ac90`), from `args`: a `<P>` with the text, which
    /// is markup. The colour is `FFFFFFFF`, the font `Default` and the alignment `Left` unless given. Nothing for a
    /// nil text.
    pub(crate) fn add_line(&self, lua: &Lua, args: &[Value]) {
        if matches!(args.first(), Some(Value::Nil)) {
            return;
        }
        let or = |i: usize, d: &str| match args.get(i) {
            None | Some(Value::Nil) => d.to_owned(),
            v => string_arg(v),
        };
        let color = doc_color(lua, args.get(1)).unwrap_or_else(|| "FFFFFFFF".to_owned());
        let tag = format!(
            "<P{}{}{}>",
            xml_attr("TextColor", &color),
            xml_attr("Font", &or(2, "Default")),
            xml_attr("Align", &or(3, "Left"))
        );
        self.lines.borrow_mut().push((tag, string_arg(args.first())));
    }

    /// `AppendText(strText[, crColor[, strFont[, tAttributes[, strNode]]]])` (`FUN_14012b670`), from `args`: an element
    /// `strNode`, `Text` without one, with the text, which is plain, onto the last line, or a first one. It has the
    /// attributes of the table too, which a click on it gives back ([`node_click`]). Nothing for a nil text.
    /// **PROVISIONAL**: without a colour or a font the run takes the line's; the client's default colour
    /// (`DAT_140c777d0`) is not read.
    pub(crate) fn append_text(&self, lua: &Lua, args: &[Value]) {
        if matches!(args.first(), Some(Value::Nil)) {
            return;
        }
        let color = doc_color(lua, args.get(1)).unwrap_or_default();
        let node = Some(string_arg(args.get(4))).filter(|n| !n.is_empty()).unwrap_or_else(|| "Text".to_owned());
        let mut attributes = String::new();
        if let Some(Value::Table(t)) = args.get(3) {
            for (name, value) in t.clone().pairs::<Value, Value>().flatten() {
                attributes += &xml_attr(&string_arg(Some(&name)), &string_arg(Some(&value)));
            }
        }
        self.append(&format!(
            "<{node}{}{}{attributes}>{}</{node}>",
            xml_attr("TextColor", &color),
            xml_attr("Font", &string_arg(args.get(2))),
            escape(&string_arg(args.first()))
        ));
    }

    /// `AppendImage(strSprite, nWidth, nHeight)` (`FUN_14012bbd0`): an `<IMG>` onto the last line, or a first one.
    /// Nothing for a nil sprite.
    pub(crate) fn append_image(&self, sprite: &str, width: &str, height: &str) {
        let attributes = [("Image", sprite), ("Width", width), ("Height", height)].map(|(k, v)| xml_attr(k, v));
        self.append(&format!("<IMG{}/>", attributes.concat()));
    }

    /// Markup onto the last line, or a first one.
    pub(crate) fn append(&self, run: &str) {
        let mut lines = self.lines.borrow_mut();
        match lines.last_mut() {
            Some((_, body)) => body.push_str(run),
            None => lines.push(("<P>".to_owned(), run.to_owned())),
        }
    }
}

fn node_table(lua: &Lua, node: &FormNode, tag: &str) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.set("__XmlNode", tag)?;
    for (k, v) in node.attrs.iter() {
        t.set(k.as_str(), v.as_str())?;
    }
    let mut i = 1;
    for (event, function) in &node.events {
        let e = lua.create_table()?;
        e.set("__XmlNode", "Event")?;
        e.set("Name", event.as_str())?;
        e.set("Function", function.as_str())?;
        t.set(i, e)?;
        i += 1;
    }
    for c in &node.children {
        t.set(i, node_table(lua, c, "Control")?)?;
        i += 1;
    }
    Ok(t)
}

impl UserData for XmlDoc {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_14012f270: the callback runs once the document has loaded; ours
        // load synchronously, so it is queued for the next dispatch.
        m.add_method(
            "RegisterCallback",
            |lua, _, (function, handler): (String, Table)| {
                let ui = ui(lua)?;
                let addon = host(lua).current_addon();
                ui.doc_callbacks.borrow_mut().push((handler, function, addon));
                Ok(())
            },
        );
        m.add_method("IsLoaded", |_, _, ()| Ok(true));
        // PROVISIONAL: the table shape (`__XmlNode` + attributes + children).
        m.add_method("ToTable", |lua, this, ()| {
            let t = lua.create_table()?;
            t.set("__XmlNode", "Forms")?;
            for (i, f) in this.forms.forms.iter().enumerate() {
                t.set(i + 1, node_table(lua, f, "Form")?)?;
            }
            Ok(t)
        });
        m.add_method("ToTableGeneric", |lua, this, ()| {
            let t = lua.create_table()?;
            for (i, f) in this.forms.forms.iter().enumerate() {
                t.set(i + 1, node_table(lua, f, "Form")?)?;
            }
            Ok(t)
        });
        m.add_method("ToString", |_, this, ()| Ok(this.text()));
        // FUN_14012ab80: only in an empty document.
        m.add_method("StartTooltip", |_, this, width: Option<f64>| {
            if this.lines.borrow().is_empty() && this.width.get().is_none() {
                this.width.set(width.map(|w| w as i64 as f32).filter(|w| *w > 0.0));
            }
            Ok(())
        });
        m.add_method("AddLine", |lua, this, args: Variadic<Value>| {
            this.add_line(lua, &args);
            Ok(())
        });
        m.add_method("AppendText", |lua, this, args: Variadic<Value>| {
            this.append_text(lua, &args);
            Ok(())
        });
        m.add_method("AppendImage", |_, this, args: Variadic<Value>| {
            if !matches!(args.first(), Some(Value::Nil)) {
                let [sprite, width, height] = [0, 1, 2].map(|i| string_arg(args.get(i)));
                this.append_image(&sprite, &width, &height);
            }
            Ok(())
        });
        for name in [
            "AppendDoc",
            "AddTable",
            "AddTableRow",
            "AddTableData",
        ] {
            stub(m, "XmlDoc", name);
        }
    }
}

pub struct XmlDocLib;

impl ApiModule for XmlDocLib {
    fn name(&self) -> &'static str {
        "XmlDoc"
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        t.set(
            "CreateFromFile",
            lua.create_function(|lua, path: String| {
                let Some((path, forms)) = load_doc(lua, &path)? else {
                    return Ok(Value::Nil);
                };
                lua.create_userdata(XmlDoc { forms, path, ..XmlDoc::default() })
                .map(Value::UserData)
            })?,
        )?;
        let empty = |lua: &Lua| lua.create_userdata(XmlDoc::default());
        t.set("new", lua.create_function(move |lua, _: Variadic<Value>| empty(lua))?)?;
        // PROVISIONAL: building a document from a table is not modelled.
        t.set(
            "CreateFromTable",
            lua.create_function(move |lua, _: Variadic<Value>| empty(lua))?,
        )?;
        t.set(
            "is",
            lua.create_function(|_, v: Value| {
                Ok(matches!(v, Value::UserData(ud) if ud.is::<XmlDoc>()))
            })?,
        )?;
        Ok(t)
    }
}

/// Resolve a form path the way `XmlDoc.CreateFromFile` does (relative to the
/// running addon's folder, FUN_14012d680), falling back to a data-root path
/// (`"UI\\Pregame\\ErrorScreen\\Status.xml"` in Login.lua).
fn load_doc(lua: &Lua, path: &str) -> mlua::Result<Option<(String, Rc<FormDoc>)>> {
    let ui = ui(lua)?;
    let path = normalize(path);
    let h = host(lua);
    let folder = h
        .current_addon()
        .and_then(|id| h.addons.borrow().get(id).map(|a| a.folder.clone()));
    let mut candidates = Vec::new();
    if let Some(f) = folder {
        candidates.push(format!("{f}/{path}"));
    }
    candidates.push(path.clone());
    for c in candidates {
        if let Some(d) = ui.doc(&c) {
            return Ok(Some((c, d)));
        }
    }
    log::warn!(target: "ui", "Asset does not exist: {path}");
    Ok(None)
}

// --- LoadForm and dispatch ---

/// Find `A:B:C` (a top-level form, then nested controls) in a document.
fn with_form<R>(doc: &FormDoc, name: &str, then: impl FnOnce(&FormNode) -> R) -> Option<R> {
    let mut parts = name.split(':');
    let top = doc.form(parts.next()?)?;
    let mut node: &FormNode = &top;
    for part in parts {
        node = node
            .children
            .iter()
            .find(|c| c.name == part)
            .or_else(|| node.find(part))?;
    }
    Some(then(node))
}

/// Read the sprite sheets and the window templates that the form file at `path` names, from the file's folder: only for a
/// user addon's, and only when `LoadForm` is given the file's name rather than an `XmlDoc` (FUN_1400f52e0, FUN_1400f5890).
/// The client reads them at each such `LoadForm`, which gives the same as once.
fn load_form_s_files(ui: &UiHost, path: &str, doc: &FormDoc) {
    let Some((folder, _)) = path.rsplit_once('/').filter(|(folder, _)| folder.starts_with(USER_ADDONS)) else { return };
    if !ui.with_files.borrow_mut().insert(path.to_ascii_lowercase()) {
        return;
    }
    let mut res = ui.res.borrow_mut();
    for name in &doc.sprite_files {
        res.load_sprite_sheet(&*ui.files, &format!("{folder}/{name}"), Some(folder), None);
    }
    for name in &doc.template_files {
        res.load_templates(&*ui.files, &format!("{folder}/{name}"), Some(folder));
    }
}

/// `Apollo.LoadForm(xmlDocOrFile, strForm, parent, tHandler)` (FUN_14011cf30).
pub fn load_form(
    lua: &Lua,
    source: Value,
    form: &str,
    parent: Value,
    handler: Option<Table>,
) -> mlua::Result<Option<WindowId>> {
    let ui = ui(lua)?;
    let doc = match &source {
        Value::UserData(ud) if ud.is::<XmlDoc>() => Some(Rc::clone(&ud.borrow::<XmlDoc>()?.forms)),
        Value::String(s) => load_doc(lua, &s.to_str()?)?.map(|(path, d)| {
            load_form_s_files(&ui, &path, &d);
            d
        }),
        _ => return Err(mlua::Error::runtime("LoadForm: expected an XmlDoc or a file name")),
    };
    let Some(doc) = doc else { return Ok(None) };
    if with_form(&doc, form, |_| ()).is_none() {
        log::warn!(target: "ui", "LoadForm: no form `{form}`");
        return Ok(None);
    }
    let addon = host(lua).current_addon();
    let key = ui.handler_key(handler, addon);

    let mut tree = ui.tree.borrow_mut();
    let parent_name;
    let parent = match &parent {
        Value::UserData(_) => match wnd_arg(&parent) {
            Some(p) => Parent::Window(p),
            None => Parent::Default,
        },
        Value::String(s) => {
            parent_name = s.to_str()?.to_owned();
            // A stratum name, or else a top-level window's name. PROVISIONAL.
            if tree.strata().any(|n| n.eq_ignore_ascii_case(&parent_name)) {
                Parent::Stratum(&parent_name)
            } else if let Some(w) = tree
                .roots()
                .into_iter()
                .find(|r| tree.get(*r).is_some_and(|w| w.name == parent_name))
            {
                Parent::Window(w)
            } else {
                Parent::Stratum(&parent_name)
            }
        }
        _ => Parent::Default,
    };
    let made = with_form(&doc, form, |node| tree.create_form(node, parent, key, &ui.res.borrow()));
    let Some(id) = made else { return Ok(None) };
    // PROVISIONAL: WindowLoad is queued rather than called during LoadForm.
    let mut subclassed = Vec::new();
    let mut cash_inputs = Vec::new();
    for d in tree.descendants(id) {
        let Some(w) = tree.get(d) else { continue };
        if w.is_cash_input() {
            cash_inputs.push(d);
        }
        let load = w.event_function("WindowLoad").is_some();
        if let Some(name) = w.attr("Subclass").filter(|n| !n.is_empty()) {
            subclassed.push((d, name.to_owned()));
        }
        if load {
            tree.push_event("WindowLoad", d, Vec::new());
        }
    }
    drop(tree);
    for d in cash_inputs {
        refresh_cash_coins(lua, d)?;
    }
    // A control whose form names a registered subclass gets it as it is
    // created (FUN_1400c6ff0, called from window creation at 0x1400f7115).
    // PROVISIONAL: no form passes a subclass parameter, so strParam is nil.
    for (d, name) in subclassed {
        subclass_window(lua, d, &name, Value::Nil)?;
    }
    Ok(Some(id))
}

/// Give window `id` the subclass registered as `name` (FUN_1400c6ff0): the
/// current subclass, if another, gets `OnDetached(wnd)` and is dropped, then
/// the registrar's `SubclassWindow(wnd, strName, strParam)` runs, which is
/// expected to call `wnd:SetWindowSubclass(obj, strParam)`. True when the
/// window then has a subclass object.
fn subclass_window(lua: &Lua, id: WindowId, name: &str, param: Value) -> mlua::Result<bool> {
    let h = host(lua);
    let Some(sub) = h.window_subclasses.borrow().get(name).cloned() else {
        return Ok(false);
    };
    if let Value::String(cur) = get_prop(lua, id, "subclass_name")? {
        if cur.to_str()? == name {
            return Ok(true);
        }
        call_subclass(lua, id, "OnDetached", vec![wnd_value(lua, id)?])?;
        set_prop(lua, id, "subclass", Value::Nil)?;
    }
    set_prop(lua, id, "subclass_name", Value::String(lua.create_string(name)?))?;
    let args = vec![wnd_value(lua, id)?, Value::String(lua.create_string(name)?), param];
    let label = format!("{name}:SubclassWindow");
    let ran = h
        .invoke(lua, sub.addon, &label, Some(&sub.registrar), "SubclassWindow", &MultiValue::from_vec(args))
        .is_some();
    if !ran || get_prop(lua, id, "subclass")?.is_nil() {
        set_prop(lua, id, "subclass_name", Value::Nil)?;
        return Ok(false);
    }
    Ok(true)
}

/// Call `obj:function(args...)` on window `id`'s subclass object, if it has
/// one with that method (FUN_1400c85f0).
fn call_subclass(lua: &Lua, id: WindowId, function: &str, args: Vec<Value>) -> mlua::Result<()> {
    let Value::Table(obj) = get_prop(lua, id, "subclass")? else { return Ok(()) };
    if !matches!(obj.get::<Value>(function)?, Value::Function(_)) {
        return Ok(());
    }
    let h = host(lua);
    let addon = match get_prop(lua, id, "subclass_name")? {
        Value::String(n) => h.window_subclasses.borrow().get(&*n.to_str()?).and_then(|s| s.addon),
        _ => None,
    };
    h.invoke(lua, addon, function, Some(&obj), function, &MultiValue::from_vec(args));
    Ok(())
}

/// The subclass method bound to window event `event` on window `id`, from
/// the `tEventHandlers` its subclass was registered with.
fn subclass_handler(lua: &Lua, id: WindowId, event: &str) -> mlua::Result<Option<String>> {
    let Value::String(name) = get_prop(lua, id, "subclass_name")? else { return Ok(None) };
    let h = host(lua);
    let subs = h.window_subclasses.borrow();
    Ok(subs.get(&*name.to_str()?).and_then(|s| {
        s.handlers.iter().find(|(e, _)| e == event).map(|(_, f)| f.clone())
    }))
}

/// Runs the queued `XmlDoc:RegisterCallback` callbacks (and those they queue in turn); returns how many ran.
///
/// The client's RegisterCallback (FUN_14012f270) asks the document whether it has loaded (FUN_14012a290) and, if
/// it has, queues the callbacks as a job (FUN_140195960 with FUN_14012a180), which the UI's next tick runs. When that is
/// against the messages of a login is [`crate::ui_event::DocumentsAt`].
pub fn run_doc_callbacks(lua: &Lua) -> mlua::Result<usize> {
    let ui = ui(lua)?;
    let h = host(lua);
    let none = MultiValue::new();
    let mut calls = 0;
    for _ in 0..8 {
        let callbacks = std::mem::take(&mut *ui.doc_callbacks.borrow_mut());
        if callbacks.is_empty() {
            break;
        }
        for (table, function, addon) in callbacks {
            h.invoke(lua, addon, &function, Some(&table), &function, &none);
            calls += 1;
        }
    }
    Ok(calls)
}

/// Deliver queued window events and `OnDocLoaded` callbacks. Handlers may
/// queue more; those run too, up to a few rounds. Returns the number of
/// handler calls.
pub fn dispatch(lua: &Lua) -> mlua::Result<usize> {
    let ui = ui(lua)?;
    let h = host(lua);
    let mut calls = 0;
    for _ in 0..8 {
        calls += crate::bag_window::run_actions(lua)?;
        crate::action_bar::run_mouse_signals(lua)?;
        crate::item_use::run_shortcut_uses(lua);
        run_zone_map_wheels(lua)?;
        run_zone_map_presses(lua)?;
        crate::mini_map::run_presses(lua)?;
        run_grid_sorts(lua)?;
        calls += ability_actions(lua)?;
        calls += drag_update(lua)?;
        calls += tooltip_update(lua)?;
        let callbacks = std::mem::take(&mut *ui.doc_callbacks.borrow_mut());
        let events = ui.tree.borrow_mut().take_events();
        if callbacks.is_empty() && events.is_empty() {
            break;
        }
        let none = MultiValue::new();
        for (table, function, addon) in callbacks {
            h.invoke(lua, addon, &function, Some(&table), &function, &none);
            calls += 1;
        }
        for ev in events {
            if let ("MouseButtonUp", Some(EventArg::Int(button))) = (ev.name.as_str(), ev.args.first()) {
                let (n, taken) = node_click(lua, ev.target, *button)?;
                calls += n;
                if taken {
                    continue;
                }
            }
            let extra = if ev.name == "AmountChanged" {
                amount_changed(lua, &ev)?
            } else {
                ev.args.iter().map(|a| arg_value(lua, a)).collect::<mlua::Result<Vec<_>>>()?
            };
            let moved = (ev.name == "WindowMove").then(|| extra.clone());
            let (n, out) = deliver(lua, ev.target, &ev.name, extra)?;
            calls += n;
            if let Some(rect) = moved {
                top_level_moved(lua, ev.target, rect)?;
            }
            match ev.name.as_str() {
                "SliderBarChanging" => slider_changing_done(lua, &ev, out)?,
                "MouseButtonDown" if !returned_true(&out) => ui.tree.borrow_mut().press_through(ev.target),
                "MouseButtonUp" => {
                    if let Some(EventArg::Int(button)) = ev.args.first() {
                        crate::buff_window::mouse_up(lua, ev.target, *button);
                    }
                }
                "ButtonSignal" => {
                    let confirm = ui.tree.borrow().get(ev.target).is_some_and(|w| w.class == "ActionConfirmButton");
                    if confirm {
                        crate::confirm::clicked(lua, ev.target)?;
                    }
                }
                // FUN_140161f20, arguments `iiiii>b`: the return is bAllowChange, as for the slider.
                "GridSelChanging" => {
                    let ok = out.is_none() || returned_true(&out);
                    ui.tree.borrow_mut().grid_select_done(ev.target, ok);
                }
                _ => {}
            }
        }
    }
    calls += world_tooltip_update(lua)?;
    tooltip_settings(lua)?;
    Ok(calls)
}

/// The Apollo event `TopLevelWindowMove(wndControl, nLeft, nTop, nRight, nBottom)` when a window without a parent moved,
/// which the Options addon keeps the windows' places by and the FriendsList addon lays its buttons out anew at.
/// **PROVISIONAL**: `FUN_1400eaa10` only fires the manager's events by number (2, in the names at `0x140c2c4d0`, is this
/// one); what calls it with 2 was not read. Here it goes with each `WindowMove`, after it and with its rect.
fn top_level_moved(lua: &Lua, id: WindowId, rect: Vec<Value>) -> mlua::Result<()> {
    if ui(lua)?.tree.borrow().get(id).is_none_or(|w| w.parent().is_some()) {
        return Ok(());
    }
    let mut args = vec![wnd_value(lua, id)?];
    args.extend(rect);
    host(lua).fire(lua, "TopLevelWindowMove", &MultiValue::from_vec(args));
    Ok(())
}

/// After a mouse move: each window under the mouse, topmost first, makes its tooltip and is offered as the one to
/// show (`FUN_1400d23b0`, `openstar_ui::tooltip`).
fn tooltip_update(lua: &Lua) -> mlua::Result<usize> {
    let ui = ui(lua)?;
    let chain = ui.tree.borrow_mut().take_tooltip_chain();
    let mut calls = 0;
    for id in chain {
        calls += generate_tooltip(lua, id)?;
        ui.tree.borrow_mut().offer_tooltip(id);
    }
    Ok(calls)
}

/// Gives the tree `ui.TooltipDelay` and the nav text anchor, as the handlers left them.
fn tooltip_settings(lua: &Lua) -> mlua::Result<()> {
    let h = host(lua);
    let nav = h.nav_text_anchor.get().unwrap_or_default();
    let delay = match h.cvars.borrow().value("ui.TooltipDelay") {
        Some(crate::host::CVar::Number(n)) => *n,
        _ => 0.2,
    };
    ui(lua)?.tree.borrow_mut().set_tooltip_settings(
        delay,
        openstar_ui::NavAnchor {
            points: nav.points,
            offsets: nav.offsets.map(|o| o as f32),
            grow_right: nav.flags & crate::apollo::NavTextAnchor::X_FLAG != 0,
            grow_down: nav.flags & crate::apollo::NavTextAnchor::Y_FLAG != 0,
        },
    );
    Ok(())
}

/// `Tooltip.TooltipGenerateType_*`.
pub(crate) mod generate {
    pub const DEFAULT: i64 = 0;
    pub const GRID: i64 = 1;
    pub const ITEM_DATA: i64 = 2;
    pub const ITEM_INSTANCE: i64 = 3;
    pub const SPELL: i64 = 4;
    pub const GAME_COMMAND: i64 = 5;
    pub const MAP: i64 = 6;
    pub const UNIT_OR_PROP: i64 = 7;
    pub const MACRO: i64 = 8;
    pub const MONEY: i64 = 10;
    pub const PET_COMMAND: i64 = 13;
}

/// The `GenerateTooltip` type, number and name of a macro's (`"iS"`) or a pet command's (`"iiS"`) shortcut in a bar
/// (`FUN_1405c8bb0`, `FUN_1405c6000`): `Some(None)` for a unit's command when the unit is not known, which has no tooltip,
/// and `None` for any other shortcut.
#[allow(clippy::type_complexity)]
fn bar_tooltip(u: &crate::unit::Units, content_type: &str, content_id: i32) -> Option<Option<(i64, Option<i64>, String)>> {
    let slot = u.button_bar_slot(content_type, content_id)?;
    if slot.kind == crate::pet::MACRO {
        return Some(Some((generate::MACRO, None, u.macro_by_id(slot.object)?.name)));
    }
    slot.command_icon()?;
    if slot.kind == crate::pet::UNIT_PET_COMMAND && u.get(slot.unit).is_none() {
        return Some(None);
    }
    let text = crate::pet::PET_COMMAND_TEXTS.get(slot.object as usize);
    let name = text.map_or("Unknown pet command".to_owned(), |&id| u.ui_text(id));
    Some(Some((generate::PET_COMMAND, Some(slot.object.into()), name)))
}

/// What a window under the mouse does for its tooltip (vtable `+0x80`): `GenerateTooltip(eType, ...)`, with
/// - the mouse in the window (`FUN_1400cde40`), unless it has a tooltip;
/// - an ActionBarButton's spell, item, macro or pet command, or the game command of a built-in shortcut with none (`FUN_1406c8860`,
///   `FUN_1405c8bb0`, `FUN_1405b31f0`), unless it has a tooltip; without a shortcut its tooltip goes;
/// - an AbilityItemWindow's spell, also when it has a tooltip (`FUN_1406da6a0`), and nothing without an ability;
/// - a grid's row and column from 0 when the mouse enters another cell (`FUN_1401625a0`); over the header its
///   tooltip goes. **PROVISIONAL**: the tooltips of a cell's own document and of a cut-off text are not built;
/// - a CashWindow's two amounts, once for each (`FUN_140505e40`);
/// - a BagWindow's item when the mouse enters its cell (`FUN_1406d31c0`); off the items its tooltips go;
/// - a MiniMapWindow's point, `(eType, x, y)`, unless it has a tooltip. **PROVISIONAL**: the client's is not read; the
///   stock addon wants the type and the two;
/// - an ItemSlotWindow's item, nil without one, at every move in its client area (`FUN_1406d9120`), then the first
///   event of this list if it still has no tooltip;
/// - an IconButton's item, money or spell ([`crate::icon_button`]), unless it has a tooltip;
/// - a buff's icon's spell, also when it has a tooltip (`FUN_1405b9fa0`), and nothing without a buff.
///
/// **PROVISIONAL**: an item shortcut's and a pet command's tooltips are not built.
fn generate_tooltip(lua: &Lua, id: WindowId) -> mlua::Result<usize> {
    enum Kind {
        Plain,
        Map,
        Button(String, i32),
        Ability(u32),
        Grid(Option<(i64, i64)>),
        Cash([openstar_ui::tree::CashSlot; 2]),
        Bag(Option<u64>),
    }
    if let Some(spell) = crate::buff_window::spell(lua, id) {
        let Some(spell) = spell else { return Ok(0) };
        let spell = lua.create_userdata(crate::buff::LuaSpell(spell))?;
        let args = vec![Value::Integer(generate::SPELL), Value::UserData(spell)];
        return Ok(deliver(lua, id, "GenerateTooltip", args)?.0);
    }
    let ui = ui(lua)?;
    if let Some(args) = crate::icon_button::tooltip_args(lua, id)? {
        let has = ui.tree.borrow().has_tooltip(id);
        return if has { Ok(0) } else { Ok(deliver(lua, id, "GenerateTooltip", args)?.0) };
    }
    let (kind, mut has, (x, y), item_slot) = {
        let t = ui.tree.borrow();
        let Some(w) = t.get(id) else { return Ok(0) };
        let kind = if w.class == "ActionBarButton" {
            Kind::Button(w.content_type.clone(), w.content_id)
        } else if w.class == "AbilityItemWindow" {
            Kind::Ability(w.ability_id)
        } else if w.grid.is_some() {
            match t.grid_hit(id) {
                Some((row, col)) => Kind::Grid(row.map(|r| (r as i64, col as i64))),
                None => return Ok(0),
            }
        } else if let Some(c) = &w.cash {
            Kind::Cash(c.slots)
        } else if w.mini_map.is_some() {
            Kind::Map
        } else if w.bag.is_some() {
            Kind::Bag(t.bag_cell(id).and_then(|c| c.item.as_ref()).map(|i| i.guid))
        } else {
            Kind::Plain
        };
        (kind, t.has_tooltip(id), t.mouse_in(id), w.item_slot.is_some() && t.bag_cell(id).is_some())
    };
    let clear = |secondary: bool| {
        let gone = ui.tree.borrow_mut().set_tooltip_doc(id, secondary, None);
        ui.forget(&gone);
    };
    let mut calls = 0;
    if item_slot {
        let item = crate::item_slot_window::item(lua, id).map(|i| crate::item::LuaItem::Instance(i.guid));
        // Format `iOi`. PROVISIONAL: the last is the low half of the slot's place, its location, 0.
        let args = vec![Value::Integer(generate::ITEM_INSTANCE), item.into_lua(lua)?, Value::Integer(0)];
        calls += deliver(lua, id, "GenerateTooltip", args)?.0;
        has = ui.tree.borrow().has_tooltip(id);
    }
    let args = match kind {
        Kind::Plain | Kind::Map if has => return Ok(calls),
        Kind::Plain | Kind::Map => {
            let of = if matches!(kind, Kind::Map) { generate::MAP } else { generate::DEFAULT };
            vec![Value::Integer(of), Value::Integer(x as i64), Value::Integer(y as i64)]
        }
        Kind::Ability(base_id) => {
            let spell = crate::unit::units(lua).and_then(|u| Some(u.pet_switched(ability_spell(&u, base_id)?)));
            let Some(spell) = spell else { return Ok(0) };
            let spell = lua.create_userdata(crate::buff::LuaSpell(spell))?;
            vec![Value::Integer(generate::SPELL), Value::UserData(spell)]
        }
        Kind::Button(content_type, content_id) => {
            let units = crate::unit::units(lua);
            let shortcut = units.as_deref().and_then(|u| Some((u, u.button_shortcut(&content_type, content_id)?)));
            match shortcut {
                None => {
                    clear(false);
                    return Ok(0);
                }
                Some(_) if has => return Ok(0),
                Some((_, crate::gc_bar::Builtin { spell4_id: Some(spell), .. })) => {
                    let spell = lua.create_userdata(crate::buff::LuaSpell(spell))?;
                    vec![Value::Integer(generate::SPELL), Value::UserData(spell)]
                }
                // FUN_1405c8bb0: the first stack held and its location, else the item's data.
                Some((u, crate::gc_bar::Builtin { item: Some(item), .. })) => {
                    let (kind, item, last) = match u.first_stack(item.item_id) {
                        Some(held) => (generate::ITEM_INSTANCE, crate::item::LuaItem::Instance(held.guid), held.location.into()),
                        None => (generate::ITEM_DATA, crate::item::LuaItem::Data(item.item_id), 1),
                    };
                    vec![Value::Integer(kind), item.into_lua(lua)?, Value::Integer(last)]
                }
                Some((u, _)) if bar_tooltip(u, &content_type, content_id).is_some() => {
                    let Some(Some((kind, number, name))) = bar_tooltip(u, &content_type, content_id) else {
                        clear(false);
                        return Ok(0);
                    };
                    let name = Value::String(lua.create_string(&name)?);
                    [Some(Value::Integer(kind)), number.map(Value::Integer), Some(name)].into_iter().flatten().collect()
                }
                Some((u, _)) => {
                    let command = u.button_builtin(&content_type, content_id).unwrap_or(content_id);
                    let name = crate::game_command::command_name(u, command as u32);
                    vec![
                        Value::Integer(generate::GAME_COMMAND),
                        Value::Integer(i64::from(command)),
                        Value::String(lua.create_string(&name)?),
                    ]
                }
            }
        }
        Kind::Grid(cell) => {
            if ui.tooltip_cells.borrow().get(&id).copied() == cell {
                return Ok(0);
            }
            match cell {
                None => {
                    ui.tooltip_cells.borrow_mut().remove(&id);
                    clear(false);
                    clear(true);
                    return Ok(0);
                }
                Some((row, col)) => {
                    ui.tooltip_cells.borrow_mut().insert(id, (row, col));
                    vec![Value::Integer(generate::GRID), Value::Integer(row), Value::Integer(col)]
                }
            }
        }
        Kind::Bag(None) => {
            crate::bag_window::clear_tooltips(lua, id);
            return Ok(0);
        }
        Kind::Bag(Some(guid)) => {
            if ui.tooltip_items.borrow_mut().insert(id, guid) == Some(guid) {
                return Ok(0);
            }
            let item = lua.create_userdata(crate::item::LuaItem::Instance(guid))?;
            vec![Value::Integer(generate::ITEM_INSTANCE), Value::UserData(item)]
        }
        Kind::Cash(slots) => {
            if ui.tooltip_cash.borrow_mut().insert(id, slots) == Some(slots) {
                return Ok(0);
            }
            let mut args = vec![Value::Integer(generate::MONEY)];
            for s in &slots {
                args.push(Value::UserData(lua.create_userdata(slot_money(s, s.amount))?));
            }
            args
        }
    };
    Ok(calls + deliver(lua, id, "GenerateTooltip", args)?.0)
}

/// The in-game UI's world tooltip, each frame (`FUN_140425570`): while no window shows or blocks one, the container
/// gets `GenerateTooltip(TooltipGenerateType_UnitOrProp, unit, strPropName)` with the unit under the mouse, and is
/// offered. **PROVISIONAL**: the prop name is always "", as props are not picked; a unit of kind 7's remap
/// (`FUN_14045b6b0`) is not modelled.
fn world_tooltip_update(lua: &Lua) -> mlua::Result<usize> {
    let ui = ui(lua)?;
    let Some(id) = ui.world_tooltip_container.get().filter(|id| ui.tree.borrow().contains(*id)) else { return Ok(0) };
    if !ui.tree.borrow().world_tooltip_allowed() {
        return Ok(0);
    }
    let unit = match crate::unit::units(lua) {
        Some(u) if u.mouse_over() != 0 => crate::unit::push_unit(lua, &u, u.mouse_over())?,
        _ => Value::Nil,
    };
    let args = vec![Value::Integer(generate::UNIT_OR_PROP), unit, Value::String(lua.create_string("")?)];
    let (calls, _) = deliver(lua, id, "GenerateTooltip", args)?;
    ui.tree.borrow_mut().offer_tooltip(id);
    Ok(calls)
}

/// Deliver window event `name` on `target` with `extra` after `wndHandler, wndControl`: the target's subclass
/// handler, then the form handler of the first window from the target up that binds it. Returns the number of
/// handler calls and what the form handler returned.
pub(crate) fn deliver(
    lua: &Lua,
    target: WindowId,
    name: &str,
    extra: Vec<Value>,
) -> mlua::Result<(usize, Option<MultiValue>)> {
    let ui = ui(lua)?;
    let h = host(lua);
    let mut calls = 0;
    let found = {
        let tree = ui.tree.borrow();
        let mut cur = Some(target);
        let mut found = None;
        while let Some(c) = cur {
            let Some(w) = tree.get(c) else { break };
            if let (Some(f), Some(k)) = (w.event_function(name), w.handler) {
                found = Some((c, f.to_owned(), k));
                break;
            }
            cur = w.parent();
        }
        found
    };
    // PROVISIONAL: a subclassed target's own handler for the event
    // runs before the form's handler; the order is not confirmed.
    if let Some(function) = subclass_handler(lua, target, name)? {
        let mut args = vec![wnd_value(lua, target)?, wnd_value(lua, target)?];
        args.extend(extra.iter().cloned());
        call_subclass(lua, target, &function, args)?;
        calls += 1;
    }
    let Some((handler_wnd, function, key)) = found else { return Ok((calls, None)) };
    let Some((table, addon)) = ui.handlers.borrow().get(key as usize - 1).cloned() else {
        return Ok((calls, None));
    };
    // Window events go through the same call as the Apollo events (FUN_1400d4070 -> FUN_1400c85f0 ->
    // FUN_1400f3040): a form naming a function its addon does not have (ChatLog's `OnWindowMove`) is not handled.
    if crate::host::handler_missing(lua, Some(&table), &function) {
        return Ok((calls, None));
    }
    let mut args = vec![wnd_value(lua, handler_wnd)?, wnd_value(lua, target)?];
    args.extend(extra);
    let label = format!("{name}:{function}");
    let out = h.invoke(lua, addon, &label, Some(&table), &function, &MultiValue::from_vec(args));
    Ok((calls + 1, out))
}

/// After `SliderBarChanging` (FUN_1401749f0, arguments `ff>b`): the handler's return is `bOkToChange`, true
/// with no handler; an allowed change is stored and `SliderBarChanged` queued. **PROVISIONAL**: a handler that
/// returns nothing refuses, as `lua_toboolean(nil)` would (the stock handler returns true).
fn slider_changing_done(lua: &Lua, ev: &openstar_ui::UiEvent, out: Option<MultiValue>) -> mlua::Result<()> {
    let ok = match &out {
        None => true,
        Some(_) => returned_true(&out),
    };
    let num = |i: usize| match ev.args.get(i) {
        Some(EventArg::Num(n)) => *n,
        _ => 0.0,
    };
    if ok {
        ui(lua)?.tree.borrow_mut().apply_slider_change(ev.target, num(0), num(1));
    }
    Ok(())
}

// --- drag and drop (`openstar_ui::drag`) ---

/// A string argument as the client reads it (`lua_tolstring`): a string or a number, else "".
pub(crate) fn string_arg(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.to_string_lossy(),
        Some(Value::Integer(n)) => n.to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

/// `Apollo.BeginDragDrop` (`FUN_14011d310` -> `FUN_1400e9500`) and `BeginClickStick` (`FUN_14011d590` ->
/// `FUN_1400e9780`): `(wndSource, strType, strSprite, iData[, strText])`. With no window nothing happens (the
/// client only asserts). Any current drag ends first; then `DragDropSysBegin(wndSource, strType, iData)` fires.
fn begin_drag(lua: &Lua, args: MultiValue, click_stick: bool) -> mlua::Result<()> {
    let args: Vec<Value> = args.into_iter().collect();
    let Some(source) = args.first().and_then(wnd_arg) else { return Ok(()) };
    if !ui(lua)?.tree.borrow().contains(source) {
        return Ok(());
    }
    let kind = string_arg(args.get(1));
    let sprite = string_arg(args.get(2));
    // lua_tointeger: a table (MountCustomization passes its data table) is 0.
    let data = args.get(3).map_or(0, |v| crate::costume::to_integer(lua, v));
    let text = string_arg(args.get(4));
    start_drag(lua, source, &kind, &sprite, data, &text, click_stick)
}

/// `FUN_1400e9500` / `FUN_1400e9780`: ends any current drag and starts one out of `source`.
pub(crate) fn start_drag(
    lua: &Lua,
    source: WindowId,
    kind: &str,
    sprite: &str,
    data: i64,
    text: &str,
    click_stick: bool,
) -> mlua::Result<()> {
    end_drag(lua)?;
    if !ui(lua)?.tree.borrow_mut().begin_drag(source, kind, sprite, data, text, click_stick) {
        return Ok(());
    }
    let sys = vec![wnd_value(lua, source)?, Value::String(lua.create_string(kind)?), Value::Integer(data)];
    host(lua).fire(lua, "DragDropSysBegin", &MultiValue::from_vec(sys));
    Ok(())
}

/// `(strType, iData)` of the drag in progress.
fn drag_args(lua: &Lua, d: &openstar_ui::DragDrop) -> mlua::Result<Vec<Value>> {
    Ok(vec![Value::String(lua.create_string(&d.kind)?), Value::Integer(d.data)])
}

/// Whether a handler's first return value is true.
pub(crate) fn returned_true(out: &Option<MultiValue>) -> bool {
    out.as_ref().and_then(|m| m.front()).is_some_and(|v| !matches!(v, Value::Nil | Value::Boolean(false)))
}

/// `FUN_1400e9a00`: the source's `DragDropClear(strType, iData)`, then the state cleared and
/// `DragDropSysEnd(strType, iData)` fired. Nothing without a drag.
pub(crate) fn end_drag(lua: &Lua) -> mlua::Result<usize> {
    let Some(d) = ui(lua)?.tree.borrow().drag().cloned() else { return Ok(0) };
    let (calls, _) = deliver(lua, d.source, "DragDropClear", drag_args(lua, &d)?)?;
    ui(lua)?.tree.borrow_mut().end_drag();
    host(lua).fire(lua, "DragDropSysEnd", &MultiValue::from_vec(drag_args(lua, &d)?));
    Ok(calls)
}

/// `FUN_1400e9b10`: the source's `DragDropEnd(strType, iData)`; unless it returns true, the drag ends.
pub(crate) fn drag_end_or_keep(lua: &Lua, d: &openstar_ui::DragDrop) -> mlua::Result<usize> {
    let (calls, out) = deliver(lua, d.source, "DragDropEnd", drag_args(lua, d)?)?;
    Ok(calls + if returned_true(&out) { 0 } else { end_drag(lua)? })
}

/// What the mouse did to the abilities' windows: `AbilitySelected`, or a drag of type `DDSpellbookItem` with the ability's icon
/// and its index in the ability list (`FUN_1406da4c0`, `FUN_1406da7b0`, `FUN_1406da570`). One not in the list does nothing.
fn ability_actions(lua: &Lua) -> mlua::Result<usize> {
    use openstar_ui::AbilityAction;
    let ui = ui(lua)?;
    let mut calls = 0;
    let actions = ui.tree.borrow_mut().take_ability_actions();
    for action in actions {
        let (AbilityAction::Selected(id) | AbilityAction::Drag(id) | AbilityAction::Stick(id)) = action;
        let Some((ability, icon)) = ui.tree.borrow().get(id).map(|w| (w.ability_id, w.shortcut_icon.clone())) else { continue };
        let Some(index) = crate::unit::units(lua).and_then(|u| u.ability_index(ability)) else { continue };
        match action {
            AbilityAction::Selected(_) => calls += deliver(lua, id, "AbilitySelected", Vec::new())?.0,
            AbilityAction::Drag(_) => start_drag(lua, id, "DDSpellbookItem", &icon, index.into(), "", false)?,
            AbilityAction::Stick(_) => start_drag(lua, id, "DDSpellbookItem", &icon, index.into(), "", true)?,
        }
    }
    Ok(calls)
}

/// The drag's target (`FUN_1400d0f30`, when the mouse or the hovered window changed), then the drops and
/// cancels the mouse queued (`FUN_1400e67a0`).
fn drag_update(lua: &Lua) -> mlua::Result<usize> {
    let ui = ui(lua)?;
    let mut calls = 0;
    let target = |ui: &UiHost| ui.tree.borrow().drag().map(|d| d.target);
    let before = target(&ui);
    let chain = ui.tree.borrow_mut().drag_query_chain();
    let mut decided = chain.is_empty();
    for id in chain {
        let Some(d) = ui.tree.borrow().drag().cloned() else { return Ok(calls) };
        let (inside, ignore_mouse, (x, y)) = {
            let t = ui.tree.borrow();
            (t.mouse_over(id), t.get(id).is_some_and(|w| w.has_flag("IgnoreMouse")), t.mouse_in(id))
        };
        // FUN_1400d27a0: Ignore, or PassOn for a window that takes no mouse (PROVISIONAL: `+0x290` bit 14 read as
        // IgnoreMouse); a handler's number replaces it. Outside its rect a window ignores the drag.
        let result = if inside {
            let mut extra = vec![Value::Integer(x as i64), Value::Integer(y as i64), wnd_value(lua, d.source)?];
            extra.extend(drag_args(lua, &d)?);
            let (n, out) = deliver(lua, id, "QueryDragDrop", extra)?;
            calls += n;
            let returned = match out.as_ref().and_then(|m| m.front()) {
                Some(Value::Integer(i)) => DragResult::from_i64(*i),
                Some(Value::Number(f)) => DragResult::from_i64(*f as i64),
                _ => None,
            };
            // A BagWindow answers for itself (FUN_1406d48c0), and so does an ItemSlotWindow (FUN_1406d8c90).
            let returned = returned.or_else(|| crate::bag_window::query(lua, id, &d));
            returned.unwrap_or(if ignore_mouse { DragResult::PassOn } else { DragResult::Ignore })
        } else {
            DragResult::Ignore
        };
        if result != DragResult::PassOn {
            ui.tree.borrow_mut().set_drag_target(Some(id), result);
            decided = true;
            break;
        }
    }
    if !decided {
        ui.tree.borrow_mut().set_drag_target(None, DragResult::Invalid);
    }
    // `0x1400e7040`: the window the drag left and the one it came to get `DragDropTargetNotify(bIsTarget)`.
    if let (Some(old), Some(new)) = (before, target(&ui)) {
        for (id, is_target) in [(old, false), (new, true)] {
            if let Some(id) = id.filter(|_| old != new) {
                calls += deliver(lua, id, "DragDropTargetNotify", vec![Value::Boolean(is_target)])?.0;
            }
        }
    }
    let actions = ui.tree.borrow_mut().take_drag_actions();
    for action in actions {
        let Some(d) = ui.tree.borrow().drag().cloned() else { break };
        match action {
            // The target's DragDrop(nX, nY, wndSource, strType, iData); unless it returns true, FUN_1400e9b10.
            DragAction::Drop { target, x, y } => {
                let mut extra = vec![Value::Integer(x as i64), Value::Integer(y as i64), wnd_value(lua, d.source)?];
                extra.extend(drag_args(lua, &d)?);
                let (n, out) = deliver(lua, target, "DragDrop", extra)?;
                calls += n;
                if d.result != DragResult::Invalid && !returned_true(&out) {
                    crate::bag_window::drop_on(lua, target, &d)?;
                }
                if !returned_true(&out) {
                    calls += drag_end_or_keep(lua, &d)?;
                }
            }
            // The source's DragDropCancel(strType, iData, eReason); unless it returns true, the drag ends.
            DragAction::Cancel { reason } => {
                let mut extra = drag_args(lua, &d)?;
                extra.push(Value::Integer(reason));
                let (n, out) = deliver(lua, d.source, "DragDropCancel", extra)?;
                calls += n;
                // An item slot window takes the drag up again whatever its handler answered.
                if !crate::item_slot_window::restick(lua, d.source, reason)? && !returned_true(&out) {
                    calls += end_drag(lua)?;
                }
            }
        }
    }
    Ok(calls)
}

/// The `Apollo` functions that need the window system.
pub(crate) fn install_apollo(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set("BeginDragDrop", lua.create_function(|lua, args: MultiValue| begin_drag(lua, args, false))?)?;
    t.set("BeginClickStick", lua.create_function(|lua, args: MultiValue| begin_drag(lua, args, true))?)?;
    t.set(
        "LoadForm",
        lua.create_function(
            |lua, (source, form, parent, handler): (Value, String, Value, Value)| {
                // The stock Crafting addon hands `Tooltip.GetItemTooltipForm` its window for itself: that handles nothing.
                let handler = handler.as_table().cloned();
                match load_form(lua, source, &form, parent, handler)? {
                    Some(id) => wnd_value(lua, id),
                    None => Ok(Value::Nil),
                }
            },
        )?,
    )?;
    t.set(
        "GetMouse",
        lua.create_function(|lua, ()| {
            let (x, y) = ui(lua)?.tree.borrow().mouse();
            point_table(lua, x, y)
        })?,
    )?;
    // FUN_14011bd90: the UI's size (`ui + 0x50`, `+ 0x54`), as two numbers.
    t.set(
        "GetScreenSize",
        lua.create_function(|lua, ()| {
            let r = ui(lua)?.tree.borrow().screen();
            Ok((r.width(), r.height()))
        })?,
    )?;
    // FUN_14011c3f0: the UI's size, the picture's in pixels and the scale between them (`ui + 0x58`, which
    // `FUN_1400e63a0` works out: `openstar_ui::scale`).
    t.set(
        "GetDisplaySize",
        lua.create_function(|lua, ()| {
            let d = ui(lua)?.tree.borrow().display();
            display_table(lua, &d)
        })?,
    )?;
    t.set(
        "GetMouseTargetWindow",
        lua.create_function(|lua, ()| {
            let hover = ui(lua)?.tree.borrow().hover();
            match hover {
                Some(id) => wnd_value(lua, id),
                None => Ok(Value::Nil),
            }
        })?,
    )?;
    t.set(
        "FindWindowByName",
        lua.create_function(|lua, name: String| {
            let found = with_tree(lua, |t, _| {
                t.all_windows()
                    .into_iter()
                    .find(|id| t.get(*id).is_some_and(|w| w.name == name))
            })?;
            match found {
                Some(id) => wnd_value(lua, id),
                None => Ok(Value::Nil),
            }
        })?,
    )?;
    t.set(
        "GetStrata",
        lua.create_function(|lua, ()| {
            let names: Vec<String> =
                ui(lua)?.tree.borrow().strata().map(str::to_owned).collect();
            Ok(names)
        })?,
    )?;
    t.set(
        "GetWindowsInStratum",
        lua.create_function(|lua, name: String| {
            let ids = with_tree(lua, |t, _| {
                t.roots()
                    .into_iter()
                    .filter(|r| t.stratum_of(*r).is_some_and(|s| s.eq_ignore_ascii_case(&name)))
                    .collect::<Vec<_>>()
            })?;
            let out = lua.create_table()?;
            for (i, id) in ids.into_iter().enumerate() {
                out.set(i + 1, wnd_value(lua, id)?)?;
            }
            Ok(out)
        })?,
    )?;
    // FUN_14011fc40: the font's name or a window, whose font it is, and the text. Anything but a text measures 0:
    // Nameplates hands over a unit's affiliation unchecked, which is nil for a unit without one.
    t.set(
        "GetTextWidth",
        lua.create_function(|lua, (font, text): (Value, Value)| {
            let ui = ui(lua)?;
            let font = match wnd_arg(&font) {
                Some(id) => ui.tree.borrow().get(id).map(|w| w.font.clone()),
                None => lua.coerce_string(font)?.map(|s| s.to_string_lossy()),
            };
            let (Some(font), Some(text)) = (font, lua.coerce_string(text)?) else { return Ok(0.0) };
            let width = ui.res.borrow_mut().fonts.pen_after(&text.to_string_lossy(), &font);
            Ok(width)
        })?,
    )?;
    let exists = lua.create_function(|lua, name: String| {
        Ok(ui(lua)?.res.borrow().sprites.get(&name).is_some())
    })?;
    t.set("DoesSpriteExist", &exists)?;
    t.set("IsSpriteLoaded", exists)?;
    t.set(
        "LoadSprites",
        // FUN_14011c970: a file or an `XmlDoc`, and the sheet its sprites go in, one without a name if left out.
        lua.create_function(|lua, (source, sheet): (Value, Option<String>)| {
            let ui = ui(lua)?;
            let path = match &source {
                Value::UserData(ud) if ud.is::<XmlDoc>() => ud.borrow::<XmlDoc>()?.path.clone(),
                Value::String(s) => s.to_str()?.to_owned(),
                _ => return Err(mlua::Error::runtime("LoadSprites: expected an XmlDoc or a file name")),
            };
            // A document made in Lua has no file, and nothing in it yet that could be a sprite.
            if path.is_empty() {
                return Ok(());
            }
            let h = host(lua);
            let folder = h
                .current_addon()
                .and_then(|id| h.addons.borrow().get(id).map(|a| a.folder.clone()));
            let sheet = sheet.unwrap_or_default();
            ui.res.borrow_mut().load_sprite_sheet(&*ui.files, &normalize(&path), folder.as_deref(), Some(&sheet));
            Ok(())
        })?,
    )?;
    t.set(
        "CloseEscapableWindows",
        lua.create_function(|lua, ()| {
            with_tree(lua, |t, _| {
                for id in t.all_windows() {
                    if t.get(id).is_some_and(|w| w.escapable && w.shown) {
                        t.get_mut(id).unwrap().shown = false;
                        t.push_event("WindowClosed", id, Vec::new());
                    }
                }
            })
        })?,
    )?;
    Ok(())
}

// --- the Window library ---

/// `Window` (preload; FUN_1400d5450): `is` and the layout enums.
pub struct WindowLib;

impl ApiModule for WindowLib {
    fn name(&self) -> &'static str {
        "Window"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // 0x1400d6390: whether its metatable is `Apollo.Window` itself, not another window class's. The character
        // creation tells a plain window with a button in it from a button so.
        t.set(
            "is",
            lua.create_function(|lua, v: Value| {
                let Some(id) = wnd_arg(&v) else { return Ok(false) };
                Ok(read(lua, id, |w| w.class == "Window")?.unwrap_or(true))
            })?,
        )?;
        crate::apollo::set_enum(
            lua,
            &t,
            "CodeEnumArrangeOrigin",
            &[("LeftOrTop", 0), ("Middle", 1), ("RightOrBottom", 2)],
        )?;
        let methods: Vec<(&str, i64)> = [
            "Nothing", "Simple", "EaseInSine", "EaseOutSine", "EaseInOutSine", "EaseInQuad",
            "EaseOutQuad", "EaseInOutQuad", "EaseInCubic", "EaseOutCubic", "EaseInOutCubic",
            "EaseInQuart", "EaseOutQuart", "EaseInOutQuart", "EaseInQuint", "EaseOutQuint",
            "EaseInOutQuint", "EaseInExpo", "EaseOutExpo", "EaseInOutExpo", "EaseInCirc",
            "EaseOutCirc", "EaseInOutCirc", "EaseInBack", "EaseOutBack", "EaseInOutBack",
        ]
        .iter()
        .enumerate()
        .map(|(i, n)| (*n, i as i64))
        .collect();
        crate::apollo::set_enum(lua, &t, "MoveMethod", &methods)?;
        Ok(t)
    }
}

// --- pixies ---

fn pixie_from_table(lua: &Lua, t: &Table, mut p: Pixie) -> mlua::Result<Pixie> {
    if let Some(s) = t.get::<Option<String>>("strSprite")? {
        p.sprite = s;
    }
    // `FUN_1400dbbb0`: a line has a width and no sprite or rotation, anything else those and no width.
    if t.get::<Option<bool>>("bLine")?.unwrap_or(p.line.is_some()) {
        let width = t.get::<Option<f32>>("fWidth")?.or(p.line).unwrap_or(1.0);
        (p.line, p.rotation) = (Some(width), 0.0);
        p.sprite.clear();
    } else {
        p.line = None;
        if let Some(r) = t.get::<Option<f32>>("fRotation")? {
            p.rotation = r;
        }
    }
    if let Some(c) = color_arg(lua, &t.get::<Value>("cr")?) {
        p.bg_color = c;
    }
    if let Some(s) = t.get::<Option<String>>("strText")? {
        p.text = s;
    }
    if let Some(s) = t.get::<Option<String>>("strFont")? {
        p.font = s;
    }
    if let Some(c) = color_arg(lua, &t.get::<Value>("crText")?) {
        p.text_color = c;
    }
    if let Some(loc) = t.get::<Option<Table>>("loc")? {
        let l = WindowLocation::from_table(&loc)?;
        p.points = l.points;
        p.offsets = l.offsets;
    }
    if let Some(flags) = t.get::<Option<Table>>("flagsText")? {
        for pair in flags.pairs::<String, bool>() {
            let (k, v) = pair?;
            set_flag(&mut p.flags, &k, v);
        }
    }
    Ok(p)
}

fn pixie_table(lua: &Lua, p: &Pixie) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.set("id", p.id)?;
    t.set("strSprite", p.sprite.as_str())?;
    t.set("fRotation", p.rotation)?;
    t.set("cr", color_value(lua, p.bg_color)?)?;
    t.set("strText", p.text.as_str())?;
    t.set("strFont", p.font.as_str())?;
    t.set("crText", color_value(lua, p.text_color)?)?;
    t.set(
        "loc",
        WindowLocation {
            points: p.points,
            offsets: p.offsets,
        }
        .to_table(lua)?,
    )?;
    Ok(t)
}

fn default_pixie() -> Pixie {
    Pixie {
        id: 0,
        points: [0.0; 4],
        offsets: [0.0; 4],
        sprite: String::new(),
        bg_color: Color::WHITE,
        rotation: 0.0,
        line: None,
        text: String::new(),
        font: "Default".into(),
        text_color: Color::WHITE,
        flags: TextFlags::default(),
    }
}

// --- radio groups ---

/// Buttons of `group` under `scope` (or anywhere, for global groups), in
/// tree order. **PROVISIONAL**: the client's numbering of a group.
fn radio_buttons(t: &WindowTree, scope: WindowId, group: &str, global: bool) -> Vec<WindowId> {
    let ids = if global {
        t.all_windows()
    } else {
        t.descendants(scope)
    };
    ids.into_iter()
        .filter(|id| {
            t.get(*id).and_then(|w| w.button.as_ref()).is_some_and(|b| {
                if global {
                    b.global_radio_group == group
                } else {
                    b.radio_group == group
                }
            })
        })
        .collect()
}

fn radio_sel(t: &WindowTree, buttons: &[WindowId]) -> Option<(usize, WindowId)> {
    buttons.iter().enumerate().find_map(|(i, id)| {
        t.is_checked(*id).then_some((i + 1, *id))
    })
}

fn radio_set(t: &mut WindowTree, buttons: &[WindowId], sel: Option<WindowId>) {
    for id in buttons {
        t.set_checked(*id, Some(*id) == sel);
    }
}

// --- arranging ---

/// `ArrangeChildren*` arguments: an optional origin number and an optional
/// sort function, in either position.
fn arrange_args(args: &Variadic<Value>) -> (u8, Option<Function>) {
    let mut origin = 0;
    let mut sort = None;
    for a in args.iter() {
        match a {
            Value::Integer(i) => origin = *i as u8,
            Value::Number(n) => origin = *n as u8,
            Value::Function(f) => sort = Some(f.clone()),
            _ => {}
        }
    }
    (origin, sort)
}

/// Reorder `id`'s children with a Lua comparator (`fn(a, b) -> a before b`).
fn sort_children(lua: &Lua, id: WindowId, sort: &Function) -> mlua::Result<()> {
    let kids: Vec<WindowId> = read(lua, id, |w| w.children().to_vec())?.unwrap_or_default();
    let mut items: Vec<(WindowId, Value)> = Vec::with_capacity(kids.len());
    for k in kids {
        items.push((k, wnd_value(lua, k)?));
    }
    // Insertion sort: stable, and the comparator may fail without panicking.
    for i in 1..items.len() {
        let mut j = i;
        while j > 0 {
            let before: bool = sort.call((items[j].1.clone(), items[j - 1].1.clone()))?;
            if !before {
                break;
            }
            items.swap(j, j - 1);
            j -= 1;
        }
    }
    let order: Vec<WindowId> = items.into_iter().map(|(k, _)| k).collect();
    with_tree(lua, |t, _| t.reorder_children(id, &order))
}

/// Size the window to its AML content (`MLWindow:SetHeightToContentHeight`).
fn content_size(lua: &Lua, id: WindowId) -> mlua::Result<Option<(f32, f32)>> {
    let ui = ui(lua)?;
    let mut tree = ui.tree.borrow_mut();
    tree.layout(&ui.res.borrow());
    let Some(w) = tree.get(id) else { return Ok(None) };
    let doc = w.ml.clone().unwrap_or_else(|| plain_paragraphs(&w.text));
    let (font, color, width) = (w.font.clone(), w.text_color, w.client.width());
    let mut res = ui.res.borrow_mut();
    let layouts = openstar_ui::render::layout_aml(&mut res, &doc, &font, color, width);
    let h: f32 = layouts.iter().map(|(l, _)| l.height).sum();
    let wmax = layouts.iter().map(|(l, _)| l.width).fold(0.0, f32::max);
    Ok(Some((wmax, h)))
}

// --- the window userdata ---

/// A method of `class` that is not built: it logs once and answers nothing ([`crate::window_catalog`]).
fn stub<T, M: UserDataMethods<T>>(m: &mut M, class: &'static str, name: &'static str) {
    stubbed(class, name);
    m.add_method(name, move |lua, _, _: Variadic<Value>| {
        ui(lua)?.warn_once(&format!("{class}:{name}"));
        Ok(())
    });
}

impl UserData for Wnd {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        add_base_methods(m);
        add_button_methods(m);
        add_edit_methods(m);
        add_ml_methods(m);
        add_grid_methods(m);
        add_progress_methods(m);
        add_cash_methods(m);
        add_zone_map_methods(m);
        crate::mini_map::add_methods(m);
        add_matrix_methods(m);
        add_ability_methods(m);
        add_tab_methods(m);
        crate::bag_window::add_bag_methods(m);
        crate::item_slot_window::add_item_slot_methods(m);
        crate::costume_window::add_costume_methods(m);
        crate::customize::add_methods(m);
        crate::movie_window::add_movie_methods(m);
        crate::icon_button::add_methods(m);
        add_color_methods(m);
        // The CostumeWindow and the MatrixWindow both have these; each does nothing on a window of another class.
        m.add_method("SetZoom", |lua, this, args: Variadic<Value>| {
            crate::costume_window::set_zoom(lua, this.0, Some(&args))?;
            crate::primal_matrix::set_zoom(lua, this.0, Some(&args))
        });
        m.add_method("ResetZoom", |lua, this, _args: Variadic<Value>| {
            crate::costume_window::set_zoom(lua, this.0, None)?;
            crate::primal_matrix::set_zoom(lua, this.0, None)
        });

        m.add_meta_method(MetaMethod::Eq, |_, this, other: Value| {
            Ok(wnd_arg(&other) == Some(this.0))
        });
        m.add_meta_method(MetaMethod::ToString, |lua, this, ()| {
            let name = read(lua, this.0, |w| format!("{} ({})", w.name, w.class))?;
            Ok(format!("Window: {}", name.unwrap_or_else(|| "<destroyed>".into())))
        });
        // Methods of classes not modelled yet resolve to a logged no-op.
        m.add_meta_method(MetaMethod::Index, |lua, _, key: Value| {
            let Value::String(s) = &key else { return Ok(Value::Nil) };
            let name = s.to_str()?.to_owned();
            if !is_window_method(&name) {
                return Ok(Value::Nil);
            }
            let f = lua.create_function(move |lua, _: Variadic<Value>| {
                ui(lua)?.warn_once(&format!("Window:{name}"));
                Ok(())
            })?;
            Ok(Value::Function(f))
        });
    }
}

fn add_base_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    // --- events ---
    m.add_method(
        "AddEventHandler",
        |lua, this, (event, function, handler): (String, String, Option<Table>)| {
            let ui = ui(lua)?;
            let key = ui.handler_key(handler, host(lua).current_addon());
            write(lua, this.0, |w| {
                w.events.retain(|(e, _)| *e != event);
                w.events.push((event, function));
                if key.is_some() {
                    w.handler = key;
                }
            })
        },
    );
    m.add_method("RemoveEventHandler", |lua, this, (event, _h): (String, Value)| {
        write(lua, this.0, |w| w.events.retain(|(e, _)| *e != event))
    });

    // --- hierarchy ---
    m.add_method("BringChildToTop", |lua, _, child: Value| {
        if let Some(c) = wnd_arg(&child) {
            with_tree(lua, |t, _| t.bring_to_top(c))?;
        }
        Ok(())
    });
    m.add_method("BringDescendantToTop", |lua, this, d: Value| {
        if let Some(mut c) = wnd_arg(&d) {
            with_tree(lua, |t, _| {
                while c != this.0 {
                    t.bring_to_top(c);
                    match t.get(c).and_then(Window::parent) {
                        Some(p) => c = p,
                        None => break,
                    }
                }
            })?;
        }
        Ok(())
    });
    m.add_method("SendChildToBottom", |lua, this, child: Value| {
        if let Some(c) = wnd_arg(&child) {
            with_tree(lua, |t, _| t.send_child_to_bottom(this.0, c))?;
        }
        Ok(())
    });
    m.add_method("ToFront", |lua, this, ()| {
        with_tree(lua, |t, _| {
            let root = t.root_of(this.0);
            t.bring_to_top(root);
            t.bring_to_top(this.0);
        })
    });
    m.add_method("Contains", |lua, this, other: Value| {
        let Some(o) = wnd_arg(&other) else { return Ok(false) };
        with_tree(lua, |t, _| o == this.0 || t.is_ancestor(this.0, o))
    });
    m.add_method("ContainsMouse", |lua, this, ()| {
        Ok(laid_out(lua, this.0, |t, w| {
            let (x, y) = t.mouse();
            w.rect.contains(x, y)
        })?
        .unwrap_or(false))
    });
    m.add_method("Destroy", |lua, this, ()| {
        let ui = ui(lua)?;
        let gone = ui.tree.borrow_mut().destroy(this.0);
        ui.forget(&gone);
        Ok(())
    });
    m.add_method("DestroyChildren", |lua, this, ()| {
        let ui = ui(lua)?;
        let kids = read(lua, this.0, |w| w.children().to_vec())?.unwrap_or_default();
        let mut gone = Vec::new();
        for k in kids {
            gone.extend(ui.tree.borrow_mut().destroy(k));
        }
        ui.forget(&gone);
        Ok(())
    });
    // `"A:B:C"` finds A, then B under it, ... (Character.lua uses paths).
    // FUN_1400d6bc0: a name with a `:` is a path (`FUN_1400d3830`), else a search from the window itself
    // (`FUN_1400d3940`; the client also logs a hint when the match is not a direct child).
    m.add_method("FindChild", |lua, this, name: String| {
        let found = with_tree(lua, |t, _| {
            if name.contains(':') {
                t.find_path(this.0, &name)
            } else {
                t.find_window(this.0, &name)
            }
        })?;
        match found {
            Some(id) => wnd_value(lua, id),
            None => Ok(Value::Nil),
        }
    });
    m.add_method("FindChildByUserData", |lua, this, data: Value| {
        let ui = ui(lua)?;
        let ids = ui.tree.borrow().descendants(this.0);
        let found = {
            let map = ui.data.borrow();
            let mut found = None;
            for id in ids.into_iter().skip(1) {
                if let Some(v) = map.get(&id) {
                    if v.get(lua)? == data {
                        found = Some(id);
                        break;
                    }
                }
            }
            found
        };
        match found {
            Some(id) => wnd_value(lua, id),
            None => Ok(Value::Nil),
        }
    });
    m.add_method("GetChildren", |lua, this, ()| {
        let kids = read(lua, this.0, |w| w.children().to_vec())?.unwrap_or_default();
        let t = lua.create_table()?;
        for (i, k) in kids.into_iter().enumerate() {
            t.set(i + 1, wnd_value(lua, k)?)?;
        }
        Ok(t)
    });
    m.add_method("GetParent", |lua, this, ()| {
        match read(lua, this.0, Window::parent)?.flatten() {
            Some(p) => wnd_value(lua, p),
            None => Ok(Value::Nil),
        }
    });
    m.add_method("GetId", |_, this, ()| Ok(this.0.to_bits() as i64));
    m.add_method("GetName", |lua, this, ()| read(lua, this.0, |w| w.name.clone()));
    // `BuffContainerWindow:SetUnit` (FUN_1405bac80): the window shows that unit's buffs, and the unit's buff events
    // fire while it does; nil clears it. `WorldFixedWindow:SetUnit` hangs the window from the unit
    // ([`crate::world_window`]), `ActorFixedWindow:SetUnit` from a PreGame actor ([`crate::stage`]). Other classes'
    // `SetUnit` (costume windows and the like) is not modelled.
    m.add_method("SetUnit", |lua, this, (unit, attachment): (Value, Option<f64>)| {
        let ui = ui(lua)?;
        let class = read(lua, this.0, |w| w.class.clone())?;
        if class.as_deref() == Some(crate::world_window::CLASS) {
            return crate::world_window::set_unit(lua, this.0, &unit, attachment);
        }
        if class.as_deref() == Some(crate::stage::WINDOW_CLASS) {
            return crate::stage::hang_window(lua, this.0, &unit, attachment);
        }
        if class.as_deref() != Some(crate::buff_window::CONTAINER) {
            ui.warn_once(&format!("{}:SetUnit", class.unwrap_or_default()));
            return Ok(());
        }
        let id = match &unit {
            Value::UserData(ud) => ud.borrow::<crate::unit::LuaUnit>().ok().map(|u| u.0),
            _ => None,
        };
        crate::buff_window::set_unit(lua, this.0, id)
    });
    // `WorldFixedWindow`'s own (its method table `0x140c5e430`) and `ActorFixedWindow`'s (`0x140c562c0`); the other
    // classes with these names are not modelled.
    m.add_method("GetUnit", |lua, this, ()| {
        if actor_fixed(lua, this.0)? {
            return crate::stage::window_actor(lua, this.0);
        }
        match world_fixed(lua, this.0, "GetUnit")? {
            true => crate::world_window::unit_of(lua, this.0),
            false => Ok(Value::Nil),
        }
    });
    // FUN_1406c36b0.
    m.add_method("SetNowhere", |lua, this, ()| {
        if actor_fixed(lua, this.0)? {
            return crate::stage::hang_window(lua, this.0, &Value::Nil, None);
        }
        match world_fixed(lua, this.0, "SetNowhere")? {
            true => crate::world_window::set_unit(lua, this.0, &Value::Nil, None),
            false => Ok(()),
        }
    });
    m.add_method("IsOnScreen", |lua, this, ()| {
        // FUN_1400013d0 answers `+0x42d`, which nothing read here sets.
        if actor_fixed(lua, this.0)? {
            return Ok(Some(false));
        }
        Ok(match world_fixed(lua, this.0, "IsOnScreen")? {
            true => Some(crate::world_window::is_on_screen(lua, this.0)?),
            false => None,
        })
    });
    // FUN_1406c3660: `+0x43e`, what the GPU's occlusion query last said. PROVISIONAL: always false, as no occlusion
    // is asked for here ([`crate::world_window`]).
    m.add_method("IsOccluded", |lua, this, ()| Ok(world_fixed(lua, this.0, "IsOccluded")?.then_some(false)));
    m.add_method("SetName", |lua, this, name: String| write(lua, this.0, |w| w.name = name));
    m.add_method("IsValid", |lua, this, ()| Ok(ui(lua)?.tree.borrow().contains(this.0)));

    // --- data ---
    m.add_method("GetData", |lua, this, ()| {
        ui(lua)?.data.borrow().get(&this.0).map_or(Ok(Value::Nil), |v| v.get(lua))
    });
    m.add_method("SetData", |lua, this, v: Value| {
        let ui = ui(lua)?;
        if ui.tree.borrow().contains(this.0) {
            ui.data.borrow_mut().insert(this.0, Stored::new(lua, v)?);
        }
        Ok(())
    });

    // --- visibility and state ---
    m.add_method("Show", |lua, this, (show, _immediate): (bool, Value)| {
        write(lua, this.0, |w| w.shown = show)
    });
    // `Close` (0x1400d7b40 -> FUN_1400ca0f0) does nothing unless the window
    // and every ancestor are shown (`+0x288 > 0`, FUN_1400d1a60): closing a
    // hidden window raises no `WindowClosed` (event 0xe). Handlers that
    // close their own hidden popups rely on this to not call themselves.
    m.add_method("Close", |lua, this, ()| {
        with_tree(lua, |t, _| {
            if t.is_visible(this.0) {
                if let Some(w) = t.get_mut(this.0) {
                    w.shown = false;
                }
                t.interrupt(this.0, false);
                t.sound(this.0, |s| &s.close);
                t.push_event("WindowClosed", this.0, Vec::new());
            }
        })
    });
    // `Invoke` (0x1400d7ab0 -> FUN_1400ca060): PROVISIONAL that it shows the window and brings it to the front; the
    // window makes its sound even if it was there.
    m.add_method("Invoke", |lua, this, ()| {
        with_tree(lua, |t, _| {
            if let Some(w) = t.get_mut(this.0) {
                w.shown = true;
                if w.interrupt_control {
                    t.interrupt(this.0, true);
                }
            }
            t.sound(this.0, |s| &s.invoke);
            let root = t.root_of(this.0);
            t.bring_to_top(root);
        })
    });
    m.add_method("IsShown", |lua, this, ()| Ok(read(lua, this.0, |w| w.shown)?.unwrap_or(false)));
    m.add_method("IsVisible", |lua, this, ()| with_tree(lua, |t, _| t.is_visible(this.0)));
    m.add_method("Enable", |lua, this, on: bool| write(lua, this.0, |w| w.enabled = on));
    m.add_method("IsEnabled", |lua, this, ()| {
        Ok(read(lua, this.0, |w| w.enabled)?.unwrap_or(false))
    });
    m.add_method("IsMouseTarget", |lua, this, ()| {
        Ok(ui(lua)?.tree.borrow().hover() == Some(this.0))
    });
    m.add_method("IsChildOfMouseTarget", |lua, this, ()| {
        with_tree(lua, |t, _| t.hover().is_some_and(|h| t.is_ancestor(h, this.0)))
    });
    m.add_method("IsParentOfMouseTarget", |lua, this, ()| {
        with_tree(lua, |t, _| t.hover().is_some_and(|h| t.is_ancestor(this.0, h)))
    });
    m.add_method("SetFocus", |lua, this, ()| with_tree(lua, |t, _| t.set_focus(Some(this.0))));
    m.add_method("ClearFocus", |lua, this, ()| {
        with_tree(lua, |t, _| {
            if t.focus() == Some(this.0) {
                t.set_focus(None);
            }
        })
    });
    m.add_method("SetLoaded", |_, _, _: Variadic<Value>| Ok(()));
    m.add_method("Reposition", |lua, _, ()| with_tree(lua, |t, _| t.mark_dirty()));
    m.add_method("RecalculateContentExtents", |lua, _, ()| {
        with_tree(lua, |t, ui| {
            t.mark_dirty();
            t.layout(&ui.res.borrow());
        })
    });

    // --- text ---
    // "" for a window whose text came from `SetAML` (checked against the real client on 2026-12-29).
    m.add_method("GetText", |lua, this, ()| read(lua, this.0, |w| if w.ml_document { String::new() } else { w.text.clone() }));
    m.add_method("SetText", |lua, this, text: Option<String>| {
        let mut text = text.unwrap_or_default();
        let units = crate::unit::units(lua);
        let key = units.as_ref().and_then(|u| u.key_bindings().key_text_of(&text));
        if let Some(key) = key.as_ref().filter(|_| units.is_some_and(|u| u.key_bindings().pad_used())) {
            // HUDInteract shows a key in one window and, when it changes, writes the new one into the window around that,
            // which would then be there twice: the inner one follows by itself.
            let ui = ui(lua)?;
            let tree = ui.tree.borrow();
            let inner = tree.get(this.0).map(|w| w.children()).unwrap_or_default();
            let same = |w: &Window| w.key_text.as_ref().is_some_and(|k| k.text == w.text && k.action.eq_ignore_ascii_case(&key.action));
            if inner.iter().filter_map(|&c| tree.get(c)).any(same) {
                text.clear();
            }
        }
        write(lua, this.0, |w| {
            set_text(w, text);
            w.key_text = key;
        })
    });
    m.add_method("SetTextRaw", |lua, this, text: Option<String>| {
        write(lua, this.0, |w| set_text(w, text.unwrap_or_default()))
    });
    m.add_method("GetTextColor", |lua, this, ()| {
        match read(lua, this.0, |w| w.text_color)? {
            Some(c) => color_value(lua, c),
            None => Ok(Value::Nil),
        }
    });
    m.add_method("SetTextColor", |lua, this, c: Value| {
        let c = color_arg(lua, &c);
        write(lua, this.0, |w| {
            if let Some(c) = c {
                w.text_color = c;
            }
        })
    });
    m.add_method("SetTextFlags", |lua, this, (flag, on): (String, bool)| {
        write(lua, this.0, |w| {
            set_flag(&mut w.flags, &flag, on);
        })
    });
    m.add_method("GetFont", |lua, this, ()| read(lua, this.0, |w| w.font.clone()));
    m.add_method("SetFont", |lua, this, font: String| write(lua, this.0, |w| w.font = font));

    // --- colours, opacity, sprites ---
    // The opacities animate ([`openstar_ui::fade`]): a script's change moves at its rate, 1 per second without one.
    m.add_method("GetBGColor", |lua, this, ()| match read(lua, this.0, |w| w.bg_color)? {
        Some(c) => color_value(lua, c),
        None => Ok(Value::Nil),
    });
    m.add_method("SetBGColor", |lua, this, c: Value| {
        let c = color_arg(lua, &c);
        write(lua, this.0, |w| {
            if let Some(c) = c {
                w.bg_color = c;
            }
        })
    });
    m.add_method("SetOpacity", |lua, this, (o, rate): (Option<f32>, Option<f32>)| {
        let rate = openstar_ui::fade::script_rate(rate);
        with_tree(lua, |t, _| t.set_opacity(this.0, Opacity::Window, o.unwrap_or(1.0).clamp(0.0, 1.0), rate))
    });
    m.add_method("GetOpacity", |lua, this, ()| read(lua, this.0, |w| w.opacity));
    m.add_method("SetBGOpacity", |lua, this, (o, rate): (Option<f32>, Option<f32>)| {
        let rate = openstar_ui::fade::script_rate(rate);
        with_tree(lua, |t, _| t.set_opacity(this.0, Opacity::Background, o.unwrap_or(1.0).clamp(0.0, 1.0), rate))
    });
    m.add_method("GetBGOpacity", |lua, this, ()| read(lua, this.0, |w| w.bg_opacity));
    m.add_method("SetNCOpacity", |lua, this, (o, rate): (Option<f32>, Option<f32>)| {
        let rate = openstar_ui::fade::script_rate(rate);
        with_tree(lua, |t, _| t.set_opacity(this.0, Opacity::Frame, o.unwrap_or(1.0).clamp(0.0, 1.0), rate))
    });
    m.add_method("GetNCOpacity", |lua, this, ()| read(lua, this.0, |w| w.nc_opacity));
    m.add_method("SetSprite", |lua, this, sprite: Option<String>| {
        with_tree(lua, |t, _| {
            let now = t.time();
            if let Some(w) = t.get_mut(this.0) {
                // FUN_1400d2d60 only sets the sprite: whether the window draws it stays up to its `Picture` flag.
                w.sprite = sprite.unwrap_or_default();
                w.sprite_start = now;
            }
        })
    });
    m.add_method("GetSprite", |lua, this, ()| read(lua, this.0, |w| w.sprite.clone()));
    m.add_method("SetClientSprite", |lua, this, s: Value| set_prop(lua, this.0, "client_sprite", s));
    for name in [
        "SetSpriteRate",
        "SetSpriteProgress",
        "SetSpriteTime",
        "SetSpriteTargetDuration",
    ] {
        stub(m, "Window", name);
    }
    m.add_method("GetScale", |lua, this, ()| read(lua, this.0, |w| w.scale));
    m.add_method("SetScale", |lua, this, s: f32| write(lua, this.0, |w| w.scale = s));
    m.add_method("GetRotation", |lua, this, ()| read(lua, this.0, |w| w.rotation));
    m.add_method("SetRotation", |lua, this, r: f32| write(lua, this.0, |w| w.rotation = r));

    // --- geometry ---
    m.add_method("GetHeight", |lua, this, ()| laid_out(lua, this.0, |_, w| w.rect.height()));
    m.add_method("GetWidth", |lua, this, ()| laid_out(lua, this.0, |_, w| w.rect.width()));
    // FUN_1400cb3d0: relative to the parent's whole rect, its template's border included.
    m.add_method("GetRect", |lua, this, ()| {
        let r = laid_out(lua, this.0, |t, w| {
            let base = t.parent_rect(this.0);
            w.rect.translate(-base.left, -base.top)
        })?
        .unwrap_or_default();
        Ok((r.left, r.top, r.right, r.bottom))
    });
    m.add_method("GetPos", |lua, this, ()| {
        let r = laid_out(lua, this.0, |t, w| {
            let base = t.parent_rect(this.0);
            w.rect.translate(-base.left, -base.top)
        })?
        .unwrap_or_default();
        Ok((r.left, r.top))
    });
    m.add_method("GetClientRect", |lua, this, ()| {
        let (c, r) = laid_out(lua, this.0, |_, w| (w.client, w.rect))?.unwrap_or_default();
        rect_table(
            lua,
            c.left - r.left,
            c.top - r.top,
            c.right - r.left,
            c.bottom - r.top,
        )
    });
    m.add_method("GetMouse", |lua, this, ()| {
        let (x, y) = laid_out(lua, this.0, |t, w| {
            let (mx, my) = t.mouse();
            (mx - w.rect.left, my - w.rect.top)
        })?
        .unwrap_or_default();
        point_table(lua, x, y)
    });
    m.add_method("WindowPointToClientPoint", |lua, this, (x, y): (f32, f32)| {
        let (dx, dy) = laid_out(lua, this.0, |_, w| {
            (w.client.left - w.rect.left, w.client.top - w.rect.top)
        })?
        .unwrap_or_default();
        point_table(lua, x - dx, y - dy)
    });
    m.add_method("ClientPointToWindowPoint", |lua, this, (x, y): (f32, f32)| {
        let (dx, dy) = laid_out(lua, this.0, |_, w| {
            (w.client.left - w.rect.left, w.client.top - w.rect.top)
        })?
        .unwrap_or_default();
        point_table(lua, x + dx, y + dy)
    });
    m.add_method("GetAnchorOffsets", |lua, this, ()| {
        let [l, t, r, b] = read(lua, this.0, |w| w.anchor_offsets)?.unwrap_or_default();
        Ok((l, t, r, b))
    });
    m.add_method(
        "SetAnchorOffsets",
        |lua, this, (l, t, r, b): (f32, f32, f32, f32)| {
            write(lua, this.0, |w| {
                w.anchor_offsets = [l, t, r, b];
                w.transition = None;
            })
        },
    );
    m.add_method("GetAnchorPoints", |lua, this, ()| {
        let [l, t, r, b] = read(lua, this.0, |w| w.anchor_points)?.unwrap_or_default();
        Ok((l, t, r, b))
    });
    m.add_method(
        "SetAnchorPoints",
        |lua, this, (l, t, r, b): (f32, f32, f32, f32)| {
            write(lua, this.0, |w| {
                w.anchor_points = [l, t, r, b];
                w.transition = None;
            })
        },
    );
    stub(m, "Window", "SetNamedAnchor");
    stub(m, "Window", "SetSelfAnchor");
    // PROVISIONAL: Move(x, y, w, h) pins the window to its parent's top-left.
    m.add_method("Move", |lua, this, (x, y, wd, ht): (f32, f32, f32, f32)| {
        write(lua, this.0, |w| {
            w.anchor_points = [0.0; 4];
            w.anchor_offsets = [x, y, x + wd, y + ht];
            w.transition = None;
        })
    });
    let move_to = |lua: &Lua, this: &Wnd, loc: Value| {
        let l = loc_arg(&loc)?;
        write(lua, this.0, |w| {
            w.anchor_points = l.points;
            w.anchor_offsets = l.offsets;
            w.transition = None;
        })
    };
    m.add_method("MoveToLocation", move_to);
    m.add_method("MoveToLoc", move_to);
    // `0x1400d8eb0`: where the window is, or is moving to while it moves (its transition's `+0x70`).
    m.add_method("GetLocation", |lua, this, ()| {
        read(lua, this.0, |w| {
            let (points, offsets) =
                w.transition.as_ref().map_or((w.anchor_points, w.anchor_offsets), |t| t.to);
            WindowLocation { points, offsets }
        })
    });
    m.add_method("GetOriginalLocation", |lua, this, ()| {
        read(lua, this.0, |w| WindowLocation {
            points: w.original_points,
            offsets: w.original_offsets,
        })
    });
    // `0x1400d8e40`: where it is right now, on its way or not (`+0x40`). `Credits.lua` drops a line once it is off
    // the top.
    m.add_method("GetTransLocation", |lua, this, ()| {
        read(lua, this.0, |w| WindowLocation { points: w.anchor_points, offsets: w.anchor_offsets })
    });
    m.add_method(
        "TransitionMove",
        |lua, this, (loc, seconds, _method): (Value, Option<f64>, Value)| {
            let l = loc_arg(&loc)?;
            with_tree(lua, |t, _| {
                t.transition_move(this.0, (l.points, l.offsets), seconds.unwrap_or(0.0))
            })
        },
    );
    // PROVISIONAL: moves from `loc` back to the current location.
    m.add_method(
        "TransitionMoveFrom",
        |lua, this, (loc, seconds, _method): (Value, Option<f64>, Value)| {
            let l = loc_arg(&loc)?;
            with_tree(lua, |t, _| {
                let Some(w) = t.get_mut(this.0) else { return };
                let to = (w.anchor_points, w.anchor_offsets);
                w.anchor_points = l.points;
                w.anchor_offsets = l.offsets;
                t.transition_move(this.0, to, seconds.unwrap_or(0.0));
            })
        },
    );
    m.add_method("SetSizingMinimum", |lua, this, (x, y): (f32, f32)| {
        write(lua, this.0, |w| w.sizing_min = (x, y))
    });
    m.add_method("GetSizingMinimum", |lua, this, ()| {
        let (x, y) = read(lua, this.0, |w| w.sizing_min)?.unwrap_or_default();
        Ok((x, y))
    });
    m.add_method("SetSizingMaximum", |lua, this, (x, y): (f32, f32)| {
        write(lua, this.0, |w| w.sizing_max = (x, y))
    });
    m.add_method("GetSizingMaximum", |lua, this, ()| {
        let (x, y) = read(lua, this.0, |w| w.sizing_max)?.unwrap_or_default();
        Ok((x, y))
    });
    // FUN_1400dfa90: turns sizing handle `nHandle` (1..8, `openstar_ui::window_move`) on, or off for a nil or false
    // `bCan`; another handle number does nothing.
    m.add_method("SetCanResize", |lua, this, (handle, can): (i64, Value)| {
        if !(1..=8).contains(&handle) {
            return Ok(());
        }
        let bit = 1u8 << (handle - 1);
        let on = !matches!(can, Value::Nil | Value::Boolean(false));
        write(lua, this.0, |w| if on { w.sizing_handles |= bit } else { w.sizing_handles &= !bit })
    });

    // --- arranging and scrolling ---
    for (name, kind) in [
        ("ArrangeChildrenVert", 0u8),
        ("ArrangeChildrenHorz", 1),
        ("ArrangeChildrenTiles", 2),
    ] {
        m.add_method(name, move |lua, this, args: Variadic<Value>| {
            let (origin, sort) = arrange_args(&args);
            if let Some(f) = &sort {
                sort_children(lua, this.0, f)?;
            }
            with_tree(lua, |t, ui| {
                let res = ui.res.borrow();
                match kind {
                    0 => t.arrange_vert(this.0, origin, &res),
                    1 => t.arrange_horz(this.0, origin, &res),
                    _ => t.arrange_tiles(this.0, &res),
                }
            })
        });
    }
    m.add_method("EnsureChildVisible", |lua, this, child: Value| {
        if let Some(c) = wnd_arg(&child) {
            with_tree(lua, |t, ui| t.ensure_child_visible(this.0, c, &ui.res.borrow()))?;
        }
        Ok(())
    });
    m.add_method("GetVScrollPos", |lua, this, ()| read(lua, this.0, |w| w.vscroll));
    m.add_method("SetVScrollPos", |lua, this, v: f32| set_scroll_pos(lua, this.0, true, v));
    m.add_method("GetVScrollRange", |lua, this, ()| scroll_range(lua, this.0, true));
    m.add_method("GetHScrollPos", |lua, this, ()| read(lua, this.0, |w| w.hscroll));
    m.add_method("SetHScrollPos", |lua, this, v: f32| set_scroll_pos(lua, this.0, false, v));
    m.add_method("GetHScrollRange", |lua, this, ()| scroll_range(lua, this.0, false));
    stub(m, "Window", "SetVScrollInfo");
    stub(m, "Window", "SetHScrollInfo");

    // --- radio groups ---
    let get_sel = |global: bool| {
        move |lua: &Lua, this: &Wnd, group: String| {
            with_tree(lua, |t, _| {
                let b = radio_buttons(t, this.0, &group, global);
                radio_sel(t, &b).map_or(0, |(i, _)| i)
            })
        }
    };
    m.add_method("GetRadioSel", get_sel(false));
    m.add_method("GetGlobalRadioSel", get_sel(true));
    let get_sel_button = |global: bool| {
        move |lua: &Lua, this: &Wnd, group: String| {
            let sel = with_tree(lua, |t, _| {
                let b = radio_buttons(t, this.0, &group, global);
                radio_sel(t, &b).map(|(_, id)| id)
            })?;
            match sel {
                Some(id) => wnd_value(lua, id),
                None => Ok(Value::Nil),
            }
        }
    };
    m.add_method("GetRadioSelButton", get_sel_button(false));
    m.add_method("GetGlobalRadioSelButton", get_sel_button(true));
    let set_sel = |global: bool| {
        move |lua: &Lua, this: &Wnd, (group, n): (String, i64)| {
            with_tree(lua, |t, _| {
                let b = radio_buttons(t, this.0, &group, global);
                let sel = usize::try_from(n - 1).ok().and_then(|i| b.get(i).copied());
                radio_set(t, &b, sel);
            })
        }
    };
    m.add_method("SetRadioSel", set_sel(false));
    m.add_method("SetGlobalRadioSel", set_sel(true));
    m.add_method("SetRadioSelButton", |lua, this, (group, button): (String, Value)| {
        let sel = wnd_arg(&button);
        with_tree(lua, |t, _| {
            let b = radio_buttons(t, this.0, &group, false);
            radio_set(t, &b, sel);
        })
    });

    // --- pixies ---
    m.add_method("AddPixie", |lua, this, t: Table| {
        let p = pixie_from_table(lua, &t, default_pixie())?;
        let ui = ui(lua)?;
        let mut tree = ui.tree.borrow_mut();
        Ok(tree.get_mut(this.0).map(|w| w.add_pixie(p)))
    });
    m.add_method("UpdatePixie", |lua, this, (id, t): (u32, Table)| {
        let old = read(lua, this.0, |w| w.pixies.iter().find(|p| p.id == id).cloned())?.flatten();
        let Some(old) = old else { return Ok(()) };
        let p = pixie_from_table(lua, &t, old)?;
        write(lua, this.0, |w| {
            if let Some(slot) = w.pixies.iter_mut().find(|q| q.id == id) {
                *slot = p;
            }
        })
    });
    m.add_method("GetPixieInfo", |lua, this, id: u32| {
        match read(lua, this.0, |w| w.pixies.iter().find(|p| p.id == id).cloned())?.flatten() {
            Some(p) => Ok(Value::Table(pixie_table(lua, &p)?)),
            None => Ok(Value::Nil),
        }
    });
    m.add_method("DestroyPixie", |lua, this, id: u32| {
        write(lua, this.0, |w| w.pixies.retain(|p| p.id != id))
    });
    m.add_method("DestroyAllPixies", |lua, this, ()| write(lua, this.0, |w| w.pixies.clear()));
    stub(m, "Window", "RestartPixieSprite");

    // --- styles ---
    for (name, on) in [("AddStyle", true), ("RemoveStyle", false), ("AddStyleEx", true), ("RemoveStyleEx", false)] {
        m.add_method(name, move |lua, this, style: String| {
            write(lua, this.0, |w| apply_style(w, &style, on))
        });
    }
    for name in ["SetStyle", "SetStyleEx"] {
        m.add_method(name, |lua, this, (style, on): (String, bool)| {
            write(lua, this.0, |w| apply_style(w, &style, on))
        });
    }
    for name in ["IsStyleOn", "IsStyleExOn"] {
        m.add_method(name, |lua, this, style: String| {
            Ok(read(lua, this.0, |w| style_on(w, &style))?.unwrap_or(false))
        });
    }

    // --- tooltips (`openstar_ui::tooltip`) ---
    m.add_method("SetTooltip", |lua, this, s: Option<String>| {
        let gone = with_tree(lua, |t, _| t.set_tooltip_text(this.0, &s.unwrap_or_default()))?;
        ui(lua)?.forget(&gone);
        Ok(())
    });
    m.add_method("SetTooltipType", |lua, this, v: Value| {
        // PROVISIONAL: a number that names no type changes nothing.
        match openstar_ui::TooltipType::from_i64(crate::costume::to_integer(lua, &v)) {
            Some(kind) => write(lua, this.0, |w| w.tooltip_type = kind),
            None => Ok(()),
        }
    });
    for (name, secondary) in [("SetTooltipDoc", false), ("SetTooltipDocSecondary", true)] {
        // PROVISIONAL: the document as it is now; the client keeps the document itself.
        m.add_method(name, move |lua, this, doc: Value| {
            let doc = match &doc {
                Value::UserData(ud) => ud.borrow::<XmlDoc>().ok().map(|d| d.tooltip_doc()),
                _ => None,
            };
            let gone = with_tree(lua, |t, _| t.set_tooltip_doc(this.0, secondary, doc))?;
            ui(lua)?.forget(&gone);
            Ok(())
        });
    }
    for (name, secondary) in [("SetTooltipForm", false), ("SetTooltipFormSecondary", true)] {
        m.add_method(name, move |lua, this, form: Value| {
            let (set, gone) = with_tree(lua, |t, _| t.set_tooltip_form(this.0, secondary, wnd_arg(&form)))?;
            ui(lua)?.forget(&gone);
            Ok(set)
        });
    }
    // FUN_1400d80e0: a top-level form in the default stratum, set as the tooltip form.
    for (name, secondary) in [("LoadTooltipForm", false), ("LoadTooltipFormSecondary", true)] {
        m.add_method(name, move |lua, this, (source, form, handler): (Value, String, Value)| {
            // As `Apollo.LoadForm`'s.
            let handler = handler.as_table().cloned();
            let Some(id) = load_form(lua, source, &form, Value::Nil, handler)? else {
                return Ok(Value::Nil);
            };
            let (_, gone) = with_tree(lua, |t, _| t.set_tooltip_form(this.0, secondary, Some(id)))?;
            ui(lua)?.forget(&gone);
            wnd_value(lua, id)
        });
    }
    // FUN_1400dd550: the other window's documents.
    m.add_method("SetTooltipToWindow", |lua, this, other: Value| {
        let Some(other) = wnd_arg(&other) else { return Ok(()) };
        let gone = with_tree(lua, |t, _| {
            let Some((doc, doc2)) = t.get(other).map(|w| (w.tooltip.doc.clone(), w.tooltip.doc2.clone())) else {
                return Vec::new();
            };
            let mut gone = t.set_tooltip_doc(this.0, false, doc);
            if doc2.is_some() {
                gone.extend(t.set_tooltip_doc(this.0, true, doc2));
            }
            gone
        })?;
        ui(lua)?.forget(&gone);
        Ok(())
    });
    m.add_method("HasTooltip", |lua, this, ()| with_tree(lua, |t, _| t.has_tooltip(this.0)));
    m.add_method("HasTooltipSecondary", |lua, this, ()| with_tree(lua, |t, _| t.has_tooltip_secondary(this.0)));

    // --- animations (not modelled) ---
    for name in [
        "AttachAnim",
        "DetachAnim",
        "PlayAnim",
        "UnpauseAnim",
        "PauseAnim",
        "SetAnimElapsedTime",
        "SetAnimPlaybackRate",
    ] {
        stub(m, "Window", name);
    }
    m.add_method("SetInterrupt", |lua, this, ()| with_tree(lua, |t, _| t.interrupt(this.0, true)));
    m.add_method("ClearInterrupt", |lua, this, ()| with_tree(lua, |t, _| t.interrupt(this.0, false)));
    m.add_method("IsAnimPlaying", |_, _, _: Variadic<Value>| Ok(false));
    m.add_method("GetAnimElapsedTime", |_, _, _: Variadic<Value>| Ok(0.0));
    stub(m, "Window", "GetFrame");

    // --- subclasses and templates ---
    // FUN_1400df760: returns nothing when the window already has a subclass
    // object, false unless `obj` is a table, else keeps it, calls
    // `obj:OnAttached(wnd, strParam)` and returns true.
    m.add_method("SetWindowSubclass", |lua, this, (obj, param): (Value, Value)| {
        if !get_prop(lua, this.0, "subclass")?.is_nil() {
            return Ok(Value::Nil);
        }
        if !matches!(obj, Value::Table(_)) {
            return Ok(Value::Boolean(false));
        }
        set_prop(lua, this.0, "subclass", obj)?;
        call_subclass(lua, this.0, "OnAttached", vec![wnd_value(lua, this.0)?, param])?;
        Ok(Value::Boolean(true))
    });
    // FUN_1400df9e0.
    m.add_method("GetWindowSubclass", |lua, this, ()| get_prop(lua, this.0, "subclass"));
    // FUN_1400df690: `ResetSubclass(strSubclass, strParam)` subclasses the
    // window again with a registered subclass (FUN_1400c6ff0).
    m.add_method("ResetSubclass", |lua, this, (name, param): (Option<String>, Value)| {
        subclass_window(lua, this.0, name.as_deref().unwrap_or(""), param)
    });
    m.add_method("SetWindowTemplate", |lua, this, name: String| {
        write(lua, this.0, |w| w.template = name)
    });
}

fn add_button_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    m.add_method("ChangeArt", |lua, this, base: String| {
        write(lua, this.0, |w| {
            if let Some(b) = &mut w.button {
                b.base = base;
            }
        })
    });
    // FUN_140131880: the state, then the attached window shown to match.
    m.add_method("SetCheck", |lua, this, on: bool| with_tree(lua, |t, _| t.set_checked(this.0, on)));
    // FUN_140131e90: a different window replaces the attached one. From then on the button is checked while that
    // window is shown ([`WindowTree::is_checked`]).
    m.add_method("AttachWindow", |lua, this, wnd: Value| {
        let Some(other) = wnd_arg(&wnd).filter(|o| *o != this.0) else { return Ok(()) };
        write(lua, this.0, |w| {
            if let Some(b) = &mut w.button {
                b.attached = Some(other);
            }
        })
    });
    m.add_method("IsChecked", |lua, this, ()| {
        with_tree(lua, |t, _| t.is_checked(this.0))
    });
    for (name, i) in [
        ("SetNormalTextColor", 0usize),
        ("SetPressedTextColor", 1),
        ("SetFlybyTextColor", 2),
        ("SetPressedFlybyTextColor", 3),
        ("SetDisabledTextColor", 4),
    ] {
        m.add_method(name, move |lua, this, c: Value| {
            let c = color_arg(lua, &c);
            write(lua, this.0, |w| {
                if let Some(b) = &mut w.button {
                    b.text_colors[i] = c;
                }
            })
        });
    }
    // FUN_1401316d0 / FUN_1401317d0: the content type (`+0x5b8`, nil while empty) and id (`+0x5d8`, a number).
    m.add_method("GetContentType", |lua, this, ()| {
        let t = read(lua, this.0, |w| w.content_type.clone())?.unwrap_or_default();
        Ok((!t.is_empty()).then_some(t))
    });
    m.add_method("GetContentId", |lua, this, ()| Ok(read(lua, this.0, |w| w.content_id)?.unwrap_or(0)));
    m.add_method("SetContentType", |lua, this, t: Option<String>| {
        write(lua, this.0, |w| w.content_type = t.unwrap_or_default())
    });
    // FUN_140131810 (`Button:SetContentId`) sets the id. FUN_1406ca350 (`ActionBarButton:SetContentId`) clears it
    // first and, for a number, sets it unless the button is an `ABar` one and the number is below 12.
    // For an object it sets the content type too: a quest's spell shortcut (`TSQBar`), with an index its objective's
    // (`TSQOBar`), a path mission's (`TSMBar`), a public event objective's (`TSPEOBar`) and a challenge's (`TSCBar`).
    m.add_method("SetContentId", |lua, this, (v, index): (Value, Option<f64>)| {
        let n = match v {
            Value::Integer(i) => Some(i as i32),
            Value::Number(f) => Some(f as i64 as i32),
            _ => None,
        };
        let object = content_object(lua, &v, index);
        write(lua, this.0, |w| {
            // 0x140001ba0 (`ItemSlotWindow:SetContentId`): nothing.
            if w.item_slot.is_some() {
                return;
            }
            if w.class == "ActionBarButton" {
                w.content_id = 0;
                if let Some((content_type, id)) = object {
                    w.content_type = content_type.to_owned();
                    w.content_id = id as i32;
                }
                if let Some(n) = n.filter(|&n| w.content_type != "ABar" || n as u32 > 11) {
                    w.content_id = n;
                }
            } else {
                w.content_id = n.unwrap_or(0);
            }
        })
    });
    // FUN_1406ca170 (`ActionBarButton:GetContent`): `strType` is the content type (`+0x5b8`, as `GetContentType`
    // reads it). With a shortcut (FUN_1406c5440, [`Units::button_shortcut`]) it adds the shortcut's display
    // record (vtable `+0x78`, the shortcut's `+0x10`): `strText` (`+0x28`), `strIcon` (`+0x08`, the
    // `Spell4Base.icon` the refresh FUN_1405c8600 copies in through FUN_1405645b0) and `bReady` (`+0xac` clear),
    // then `spell`, its spell (vtable `+0x80` with 0) as a `Game.Spell`. Without one: empty `strIcon` / `strText`
    // and `bReady = false`. **PROVISIONAL**: an ability shortcut's text is taken as empty and `+0xac` as clear.
    m.add_method("GetContent", |lua, this, ()| {
        let t = lua.create_table()?;
        let (kind, id) = read(lua, this.0, |w| (w.content_type.clone(), w.content_id))?.unwrap_or_default();
        let units = crate::unit::units(lua);
        let shortcut = units.as_deref().and_then(|u| u.button_shortcut(&kind, id));
        // The ability's own spell, also while the icon is its pet's ability's (`FUN_1405a4b80` with 0).
        let own = units.as_deref().and_then(|u| u.button_shortcut_spell(&kind, id, false));
        t.set("strType", (!kind.is_empty()).then_some(kind))?;
        t.set("strText", "")?;
        let spell = shortcut.as_ref().and_then(|s| own.or(s.spell4_id));
        t.set("strIcon", shortcut.map(|s| s.icon).unwrap_or_default())?;
        t.set("bReady", spell.is_some())?;
        if let Some(spell4_id) = spell {
            t.set("spell", crate::buff::LuaSpell(spell4_id))?;
        }
        Ok(t)
    });
    stub(m, "Button", "SetInnerMargin");
}

/// The content type and id `ActionBarButton:SetContentId` gives a button for an object (`FUN_1406ca350`, `FUN_1405278c0`,
/// `FUN_140527b60`, `FUN_140527cb0`).
fn content_object(lua: &Lua, v: &Value, index: Option<f64>) -> Option<(&'static str, u32)> {
    if let Some(quest) = crate::quest::quest_of(v) {
        return match index.filter(|&i| i >= 0.0) {
            Some(i) => Some(("TSQOBar", crate::unit::units(lua)?.quest_objective_id(quest, i as u32)?)),
            None => Some(("TSQBar", quest)),
        };
    }
    let mission = crate::path_episode::mission_of(v).map(|id| ("TSMBar", id));
    mission
        .or_else(|| crate::public_event_object::objective_of(v).map(|o| ("TSPEOBar", o.0)))
        .or_else(|| crate::challenge::challenge_of(v).map(|c| ("TSCBar", c.0)))
}

/// `Apollo.AbilityItemWindow` (methods table `0x140c5e830`): an ability's icon in the ability builder.
/// What the mouse does to one is [`ability_actions`]. **PROVISIONAL**: `SetSelected` and its highlight (`+0x440`) are not
/// built.
fn add_ability_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    // FUN_1406daa20 (FUN_1406da200): 0 empties the window. Only an ability in the player's list (`world + 0xA90`) shows its
    // icon, and without `ListItem` its tier as text.
    m.add_method("SetAbilityId", |lua, this, id: Option<f64>| {
        let id = id.unwrap_or(-1.0) as i64 as u32;
        let found = crate::unit::units(lua).and_then(|u| {
            let s = ability_spell(&u, id)?;
            let (base, tier) = u.spells.get(s).map(|s| (s.base_id, s.tier))?;
            Some((base, u.ability_index(base).map(|_| (u.spells.icon(s).to_string(), tier))))
        });
        write(lua, this.0, |w| {
            w.ability_id = 0;
            match found {
                Some((base, shown)) => {
                    w.ability_id = base;
                    let Some((icon, tier)) = shown else { return };
                    w.shortcut_icon = icon;
                    if w.attrs.get("ListItem").map(|v| v.trim()) != Some("1") {
                        set_text(w, tier.to_string());
                    }
                }
                None if id == 0 => w.shortcut_icon.clear(),
                None => {}
            }
        })?;
        let ui = ui(lua)?;
        let gone = ui.tree.borrow_mut().set_tooltip_doc(this.0, false, None);
        ui.forget(&gone);
        Ok(())
    });
    // FUN_1406daa90.
    m.add_method("GetAbilityId", |lua, this, ()| Ok(read(lua, this.0, |w| w.ability_id)?.unwrap_or(0)));
    // FUN_1406daae0: the `Spell4` id, 0 without an ability.
    m.add_method("GetAbilityTierId", |lua, this, ()| {
        let id = read(lua, this.0, |w| w.ability_id)?.unwrap_or(0);
        Ok(crate::unit::units(lua).and_then(|u| ability_spell(&u, id)).unwrap_or(0))
    });
    // FUN_1406dab50 / FUN_1406dac50: "" without an ability.
    m.add_method("GetAbilityName", |lua, this, ()| {
        ability_text(lua, this.0, |u, s| u.spell_text(s.name_text_id).to_string())
    });
    m.add_method("GetAbilityDescription", |lua, this, ()| {
        ability_text(lua, this.0, |u, s| u.spell_text_formatted(s.description_text_id))
    });
}

fn ability_text(
    lua: &Lua,
    id: WindowId,
    f: impl FnOnce(&crate::unit::Units, &openstar_rules::cast::SpellCast) -> String,
) -> mlua::Result<String> {
    let id = read(lua, id, |w| w.ability_id)?.unwrap_or(0);
    let Some(u) = crate::unit::units(lua) else { return Ok(String::new()) };
    Ok(ability_spell(&u, id).and_then(|s| u.spells.get(s)).map_or(String::new(), |s| f(&u, s)))
}

/// The `TabWindow` natives (table at `0x140c583d0`, [`openstar_ui::tab`]). Each does nothing, and returns nothing,
/// on a window that is not a tab window (`+0x1b0` bit 12).
fn add_tab_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    // `0x14017ad90`: the third argument selects the new tab unless it is nil, missing or false.
    m.add_method("AttachTab", |lua, this, (other, select): (Value, Value)| {
        let select = !matches!(select, Value::Nil | Value::Boolean(false));
        if let Some(o) = wnd_arg(&other) {
            with_tree(lua, |t, _| t.attach_tab(this.0, o, select))?;
        }
        Ok(())
    });
    m.add_method("Detach", |lua, this, ()| with_tree(lua, |t, _| t.detach_tab(this.0)));
    m.add_method("IsAttached", |lua, this, ()| {
        Ok(ui(lua)?.tree.borrow().tab_group(this.0).map(|g| !g.is_empty()))
    });
    m.add_method("IsAttachedToTab", |lua, this, other: Value| {
        let Some(o) = wnd_arg(&other) else { return Ok(None) };
        Ok(ui(lua)?.tree.borrow().is_attached_to_tab(this.0, o))
    });
    // PROVISIONAL: the lock only keeps its flag; it would stop the tabs being dragged, which is not modelled.
    m.add_method("Lock", |lua, this, lock: Option<bool>| {
        write(lua, this.0, |w| {
            if let Some(t) = w.tabs.as_mut() {
                t.locked = lock.unwrap_or(false);
            }
        })
    });
    m.add_method("IsLocked", |lua, this, ()| Ok(read(lua, this.0, |w| w.tabs.as_ref().map(|t| t.locked))?.flatten()));
}

fn add_edit_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    m.add_method("ClearText", |lua, this, ()| write(lua, this.0, |w| set_text(w, String::new())));
    // `0x140114cd0` reads both as integers defaulting to -1 and `FUN_140111750` clamps them: a negative start is 0,
    // the end is compared unsigned (so -1, or none, is the text's end) and is at least the start; the caret goes to
    // the end and the selection's anchor to the start. `SetSel(n, -1)` puts the caret at `n`, `SetSel(-1)` selects all.
    m.add_method("SetSel", |lua, this, (start, end): (Option<i64>, Option<i64>)| {
        write(lua, this.0, |w| {
            let n = w.text.chars().count() as u64;
            let (start, end) = (start.unwrap_or(-1), end.unwrap_or(-1) as u64);
            let (start, end) = if start < 0 {
                (0, end.min(n))
            } else {
                let start = (start as u64).min(n);
                (start, if end < start { start } else { end.min(n) })
            };
            if let Some(e) = &mut w.edit {
                e.anchor = start as usize;
                e.cursor = end as usize;
            }
        })
    });
    // `0x140114ae0`: characters from 0; the anchor is the end of the selection the caret is not at, -1 with nothing selected.
    m.add_method("GetSel", |lua, this, ()| {
        let sel = read(lua, this.0, |w| w.edit.as_ref().map(|e| (e.anchor, e.cursor)))?;
        let (anchor, caret) = sel.flatten().unwrap_or_default();
        let t = lua.create_table()?;
        t.set("cpBegin", anchor.min(caret))?;
        t.set("cpEnd", anchor.max(caret))?;
        t.set("cpCaret", caret)?;
        t.set("cpAnchor", if anchor == caret { -1 } else { anchor as i64 })?;
        Ok(t)
    });
    // `0x140115070`: as typed text, with its `EditBoxChanged`.
    m.add_method("InsertText", |lua, this, s: String| with_tree(lua, |t, _| t.insert_text(this.0, &s)).map(|_| ()));
    m.add_method("SetPrompt", |lua, this, s: Option<String>| {
        write(lua, this.0, |w| {
            if let Some(e) = &mut w.edit {
                e.prompt = s.unwrap_or_default();
            }
        })
    });
    m.add_method("SetPromptColor", |lua, this, c: Value| {
        let c = color_arg(lua, &c);
        write(lua, this.0, |w| {
            if let (Some(e), Some(c)) = (&mut w.edit, c) {
                e.prompt_color = c;
            }
        })
    });
    m.add_method("SetMaxTextLength", |lua, this, n: usize| {
        write(lua, this.0, |w| {
            if let Some(e) = &mut w.edit {
                e.max_len = (n > 0).then_some(n);
            }
        })
    });
    m.add_method("GetMaxTextLength", |lua, this, ()| {
        Ok(read(lua, this.0, |w| w.edit.as_ref().and_then(|e| e.max_len))?.flatten().unwrap_or(0))
    });
    // The box's string list, which Up and Down go through ([`WindowTree::key_down`]).
    m.add_method("AddHistoryString", |lua, this, s: Option<String>| {
        write(lua, this.0, |w| {
            if let (Some(e), Some(s)) = (&mut w.edit, s.filter(|s| !s.is_empty())) {
                e.history.push(s);
            }
        })
    });
    m.add_method("ClearHistoryStrings", |lua, this, ()| {
        write(lua, this.0, |w| {
            if let Some(e) = &mut w.edit {
                e.history.clear();
            }
        })
    });
    m.add_method("GetHistoryStrings", |lua, this, ()| {
        let lines = read(lua, this.0, |w| w.edit.as_ref().map(|e| e.history.clone()))?.flatten().unwrap_or_default();
        lua.create_sequence_from(lines)
    });
    stub(m, "EditBox", "PasteTextFromClipboard");
    // The links in the text (`openstar_ui::edit_links`): `AddLink(nPos, strText, data)` (`FUN_140115320`) puts the text in at
    // a character from 0 with a link over it, `GetAllLinks()` (`FUN_140115690`) lists them as `{ iMin, iLim, data }`, the
    // characters from 1 and `iLim` the one after the last, and `RemoveLinks([nFrom[, nTo]])` (`FUN_1401155e0`) drops those
    // whole in that part, all of them without one; their text stays.
    m.add_method("AddLink", |lua, this, (at, text, data): (Value, String, Value)| {
        let at = usize::try_from(int_arg(Some(&at))).unwrap_or(usize::MAX);
        let ui = ui(lua)?;
        let mut all = ui.edit_links.borrow_mut();
        let links = all.entry(this.0).or_default();
        let id = links.keys().max().map_or(0, |id| id + 1);
        if ui.tree.borrow_mut().add_edit_link(this.0, at, &text, id) {
            links.insert(id, Stored::new(lua, data)?);
        }
        // Those the edit took out.
        let live = read(lua, this.0, |w| w.edit.as_ref().map(|e| e.links.clone()))?.flatten().unwrap_or_default();
        links.retain(|id, _| live.iter().any(|l| l.id == *id));
        Ok(())
    });
    m.add_method("GetAllLinks", |lua, this, ()| {
        let list = lua.create_table()?;
        let links = read(lua, this.0, |w| w.edit.as_ref().map(|e| e.links.clone()))?.flatten().unwrap_or_default();
        let all = ui(lua)?;
        let all = all.edit_links.borrow();
        for l in links {
            let t = lua.create_table()?;
            t.set("iMin", l.start + 1)?;
            t.set("iLim", l.end + 1)?;
            let data = all.get(&this.0).and_then(|links| links.get(&l.id));
            t.set("data", data.map_or(Ok(Value::Nil), |d| d.get(lua))?)?;
            list.raw_push(t)?;
        }
        Ok(list)
    });
    m.add_method("RemoveLinks", |lua, this, (from, to): (Option<Value>, Option<Value>)| {
        // Without an end the client takes 0x7c00.
        let [from, to] = [(from, 0), (to, 0x7c00)].map(|(v, none)| v.filter(|v| !v.is_nil()).map_or(none, |v| int_arg(Some(&v))));
        write(lua, this.0, |w| {
            if let Some(e) = &mut w.edit {
                e.remove_links(from.max(0) as usize, to.max(0) as usize);
            }
        })
    });
    // One method for the two classes.
    stubbed("GridWindow", "HitTest");
    stub(m, "EditBox", "HitTest");
}

/// `ColorPicker` (table `0x140c58540`, [`openstar_ui::color_picker`]): `SetColor(cr)` (`FUN_1401820b0`), whose markers need
/// the window's place, and `GetColor()` (`FUN_140182160`). A value that is no colour is black (`0x140c777d0`).
fn add_color_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    m.add_method("SetColor", |lua, this, c: Value| {
        let c = color_arg(lua, &c).unwrap_or(Color::rgba(0.0, 0.0, 0.0, 1.0));
        with_tree(lua, |t, ui| {
            t.layout(&ui.res.borrow());
            let Some(w) = t.get_mut(this.0) else { return };
            let client = w.client;
            if let Some(p) = &mut w.color_picker {
                p.set(c, client);
            }
        })
    });
    m.add_method("GetColor", |lua, this, ()| {
        let c = read(lua, this.0, |w| w.color_picker.as_ref().map(|p| p.color))?.flatten();
        c.map_or(Ok(Value::Nil), |c| color_value(lua, c))
    });
}

fn add_ml_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    m.add_method("SetAML", |lua, this, s: Option<String>| {
        let s = s.unwrap_or_default();
        write(lua, this.0, |w| {
            w.ml = Some(aml::parse(&s));
            w.ml_document = true;
            w.text = aml::plain_text(&s);
            w.ml_source = s;
        })
    });
    // `FUN_140526610`, the `ActionConfirmButton`'s action (`crate::confirm`).
    m.add_method("SetActionData", |lua, this, (kind, args): (f64, MultiValue)| {
        let answer = crate::confirm::set_action_data(lua, this.0, kind as i64, args)?;
        Ok(answer.into_iter().collect::<Variadic<bool>>())
    });
    m.add_method("SetDoc", |lua, this, doc: Value| {
        let text = match &doc {
            Value::UserData(ud) => ud.borrow::<XmlDoc>().map(|d| d.text()).unwrap_or_default(),
            _ => String::new(),
        };
        write(lua, this.0, |w| {
            w.ml = Some(aml::parse(&text));
            w.ml_document = true;
            w.text = aml::plain_text(&text);
            w.ml_source = text;
        })
    });
    m.add_method("GetContentSize", |lua, this, ()| {
        let (w, h) = content_size(lua, this.0)?.unwrap_or_default();
        Ok((w, h))
    });
    // `FUN_140116830`: the bottom offset becomes the top offset plus the content's height and the
    // optional extra, whatever the edges are anchored to. Returns the content's width and that height.
    m.add_method("SetHeightToContentHeight", |lua, this, extra: Option<f32>| {
        let Some((cw, h)) = content_size(lua, this.0)? else { return Ok((0.0, 0.0)) };
        let h = h.trunc() + extra.unwrap_or(0.0).trunc();
        with_tree(lua, |t, _| {
            let Some(w) = t.get_mut(this.0) else { return };
            w.anchor_offsets[3] = w.anchor_offsets[1] + h;
        })?;
        Ok((cw, h))
    });
    // `BeginDoogie([nRate])` (`FUN_140117cc0`) writes the text out along its lines from the start, `nRate` pixels a second or
    // 50 (`openstar_ui::tree::Doogie`), and `StopDoogie` (`0x140117e40`) shows the whole of it.
    m.add_method("BeginDoogie", |lua, this, rate: Value| {
        let rate = number_arg(&rate).unwrap_or(50.0) as f32;
        with_tree(lua, |t, _| {
            let start = t.time();
            if let Some(w) = t.get_mut(this.0).filter(|w| w.ml.is_some()) {
                w.doogie = Some(openstar_ui::tree::Doogie { start, rate });
            }
        })
    });
    m.add_method("StopDoogie", |lua, this, ()| write(lua, this.0, |w| w.doogie = None));
    // `0x140117dc0` sets a flag (`+0x761`) that the writing out (`FUN_140116940`) does not look at.
    m.add_method("PauseDoogie", |_, _, _: Value| Ok(()));
    m.add_method("IsReadyToDraw", |_, _, ()| Ok(true));
    // A buff's icon (`FUN_1405ba2f0`): its text ([`crate::unit::Units::buff_text`]), "" without a buff.
    m.add_method("GetBuffTooltip", |lua, this, ()| Ok(crate::buff_window::tooltip(lua, this.0)));
}

fn grid_cell<R>(
    lua: &Lua,
    id: WindowId,
    row: usize,
    col: usize,
    f: impl FnOnce(&mut openstar_ui::tree::GridCell) -> R,
) -> mlua::Result<Option<R>> {
    let ui = ui(lua)?;
    let mut t = ui.tree.borrow_mut();
    let Some(g) = t.get_mut(id).and_then(|w| w.grid.as_mut()) else { return Ok(None) };
    let cols = g.columns.len().max(col);
    let Some(r) = row.checked_sub(1).and_then(|r| g.rows.get_mut(r)) else { return Ok(None) };
    if r.cells.len() < cols {
        r.cells.resize(cols, Default::default());
    }
    Ok(col.checked_sub(1).and_then(|c| r.cells.get_mut(c)).map(f))
}

/// Takes the row `row`, from 1, out of a grid with its cells' Lua data.
fn delete_grid_row(lua: &Lua, id: WindowId, row: usize) -> mlua::Result<()> {
    let removed = with_tree(lua, |t, _| {
        let g = t.get_mut(id)?.grid.as_mut()?;
        (row >= 1 && row <= g.rows.len()).then(|| {
            g.row_removed(row - 1);
            g.rows.remove(row - 1)
        })
    })?;
    if removed.is_some() {
        if let Some(cells) = ui(lua)?.cells.borrow_mut().get_mut(&id) {
            let moved: Vec<_> = cells.keys().filter(|k| k.0 >= row).copied().collect();
            let mut keep = Vec::new();
            for k in moved {
                let v = cells.remove(&k).unwrap();
                if k.0 > row {
                    keep.push(((k.0 - 1, k.1), v));
                }
            }
            cells.extend(keep);
        }
    }
    Ok(())
}

fn add_grid_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    m.add_method(
        "AddRow",
        |lua, this, (text, image, data): (Option<String>, Option<String>, Value)| {
            let row = with_tree(lua, |t, _| {
                let g = t.get_mut(this.0)?.grid.as_mut()?;
                let mut cells = vec![Default::default(); g.columns.len().max(1)];
                let c: &mut openstar_ui::tree::GridCell = &mut cells[0];
                c.text = text.unwrap_or_default();
                c.image = image.unwrap_or_default();
                g.rows.push(openstar_ui::tree::GridRow::new(cells, g.row_height));
                Some(g.rows.len())
            })?;
            if let (Some(r), false) = (row, data.is_nil()) {
                set_cell(lua, this.0, (r, 1), data)?;
            }
            Ok(row)
        },
    );
    m.add_method("AddCol", |lua, this, (title, width): (Option<String>, Option<f32>)| {
        write(lua, this.0, |w| {
            if let Some(g) = &mut w.grid {
                let col = openstar_ui::tree::GridColumn::new(title.unwrap_or_default(), width.unwrap_or(100.0));
                g.columns.push(col);
            }
        })
    });
    let clear = |cols: bool| {
        move |lua: &Lua, this: &Wnd, ()| {
            ui(lua)?.cells.borrow_mut().remove(&this.0);
            write(lua, this.0, |w| {
                if let Some(g) = &mut w.grid {
                    g.clear_rows();
                    if cols {
                        g.columns.clear();
                    }
                }
            })
        }
    };
    m.add_method("DeleteAll", clear(false));
    m.add_method("DeleteAllRowsAndColumns", clear(true));
    m.add_method("DeleteRow", |lua, this, row: usize| delete_grid_row(lua, this.0, row));
    // `FUN_140167610`: each row whose first cell's Lua data equals the argument, as `==` compares.
    m.add_method("DeleteRowsByData", |lua, this, data: Value| {
        let mut row = 1;
        while row <= read(lua, this.0, |w| w.grid.as_ref().map_or(0, |g| g.rows.len()))?.unwrap_or(0) {
            let cell = {
                let ui = ui(lua)?;
                let cells = ui.cells.borrow();
                cells.get(&this.0).and_then(|c| c.get(&(row, 1))).map_or(Ok(Value::Nil), |v| v.get(lua))?
            };
            if cell.equals(&data)? {
                delete_grid_row(lua, this.0, row)?;
            } else {
                row += 1;
            }
        }
        Ok(())
    });
    // `FUN_1401677a0`: a row and a column from 1; one the grid does not have, such as the 0 the guild roster gives for the
    // column, leaves that direction as it is. The windows are laid out first, for the grid's scroll range.
    m.add_method("EnsureCellVisible", |lua, this, (row, col): (Value, Value)| {
        let [row, col] = [row, col].map(|v| usize::try_from(int_arg(Some(&v))).ok()?.checked_sub(1));
        with_tree(lua, |t, ui| {
            t.layout(&ui.res.borrow());
            t.ensure_cell_visible(this.0, row, col);
        })
    });
    m.add_method("GetRowCount", |lua, this, ()| {
        Ok(read(lua, this.0, |w| w.grid.as_ref().map_or(0, |g| g.rows.len()))?.unwrap_or(0))
    });
    m.add_method("GetColumnCount", |lua, this, ()| {
        Ok(read(lua, this.0, |w| w.grid.as_ref().map_or(0, |g| g.columns.len()))?.unwrap_or(0))
    });
    m.add_method("GetColumnWidth", |lua, this, col: usize| {
        Ok(read(lua, this.0, |w| {
            w.grid.as_ref().and_then(|g| g.columns.get(col.wrapping_sub(1))).map(|c| c.width)
        })?
        .flatten())
    });
    m.add_method("SetColumnWidth", |lua, this, (col, width): (usize, f32)| {
        write(lua, this.0, |w| {
            if let Some(c) = w.grid.as_mut().and_then(|g| g.columns.get_mut(col.wrapping_sub(1))) {
                c.width = width;
            }
        })
    });
    m.add_method("SetColumnText", |lua, this, (col, text): (usize, String)| {
        write(lua, this.0, |w| {
            if let Some(c) = w.grid.as_mut().and_then(|g| g.columns.get_mut(col.wrapping_sub(1))) {
                c.title = text;
            }
        })
    });
    m.add_method("GetCurrentRow", |lua, this, ()| {
        Ok(read(lua, this.0, |w| w.grid.as_ref().and_then(|g| g.current_row).map(|r| r + 1))?
            .flatten())
    });
    m.add_method("SetCurrentRow", |lua, this, row: Option<usize>| {
        write(lua, this.0, |w| {
            if let Some(g) = &mut w.grid {
                g.current_row = row.and_then(|r| r.checked_sub(1)).filter(|r| *r < g.rows.len());
            }
        })
    });
    m.add_method("SelectCell", |lua, this, (row, _col): (Option<usize>, Value)| {
        write(lua, this.0, |w| {
            if let Some(g) = &mut w.grid {
                g.current_row = row.and_then(|r| r.checked_sub(1)).filter(|r| *r < g.rows.len());
            }
        })
    });
    m.add_method("IsCellSelected", |lua, this, (row, _col): (usize, Value)| {
        Ok(read(lua, this.0, |w| {
            w.grid.as_ref().is_some_and(|g| g.current_row == row.checked_sub(1))
        })?
        .unwrap_or(false))
    });
    m.add_method("GetCurrentColumn", |lua, this, ()| {
        Ok(read(lua, this.0, |w| w.grid.as_ref().and_then(|g| g.current_col).map(|c| c + 1))?
            .flatten())
    });
    m.add_method("SetCurrentColumn", |lua, this, col: Option<usize>| {
        write(lua, this.0, |w| {
            if let Some(g) = &mut w.grid {
                g.current_col = col.and_then(|c| c.checked_sub(1)).filter(|c| *c < g.columns.len());
            }
        })
    });
    m.add_method("EnableRow", |lua, this, (row, on): (usize, Option<bool>)| {
        write(lua, this.0, |w| {
            if let Some(r) = w.grid.as_mut().and_then(|g| g.rows.get_mut(row.wrapping_sub(1))) {
                r.enabled = on.unwrap_or(false);
            }
        })
    });
    m.add_method("SetCellImageColor", |lua, this, (row, col, color): (usize, usize, Value)| {
        let c = color_arg(lua, &color);
        grid_cell(lua, this.0, row, col, |cell| cell.image_color = c).map(|_| ())
    });
    m.add_method("GetSortColumn", |lua, this, ()| {
        Ok(read(lua, this.0, |w| w.grid.as_ref().and_then(|g| g.sort_column).map(|c| c + 1))?
            .flatten())
    });
    m.add_method("SetSortColumn", |lua, this, (col, asc): (Option<usize>, Option<bool>)| {
        sort_grid(lua, this.0, col.and_then(|c| c.checked_sub(1)), asc.unwrap_or(true))
    });
    m.add_method("IsSortAscending", |lua, this, ()| {
        Ok(read(lua, this.0, |w| w.grid.as_ref().is_some_and(|g| g.sort_ascending))?
            .unwrap_or(true))
    });
    m.add_method("GetCellText", |lua, this, (row, col): (usize, usize)| {
        grid_cell(lua, this.0, row, col, |c| c.text.clone())
    });
    m.add_method("SetCellText", |lua, this, (row, col, text): (usize, usize, Option<String>)| {
        grid_cell(lua, this.0, row, col, |c| {
            c.text = text.unwrap_or_default();
            c.doc.clear();
        })
        .map(|_| ())
    });
    // AML in the cell, in place of its text (the guild's news and roster, the circles' members, the achievements'
    // checklists). **PROVISIONAL**: that each of the two takes the other's place was not read.
    m.add_method("SetCellDoc", |lua, this, (row, col, text): (usize, usize, Option<String>)| {
        grid_cell(lua, this.0, row, col, |c| {
            c.doc = aml::parse(&text.unwrap_or_default());
            c.text.clear();
        })
        .map(|_| ())
    });
    m.add_method("SetCellSortText", |lua, this, (row, col, text): (usize, usize, Option<String>)| {
        grid_cell(lua, this.0, row, col, |c| c.sort_text = text.unwrap_or_default()).map(|_| ())
    });
    m.add_method("SetCellImage", |lua, this, (row, col, img): (usize, usize, Option<String>)| {
        grid_cell(lua, this.0, row, col, |c| c.image = img.unwrap_or_default()).map(|_| ())
    });
    // SetCellData(row, col, strText, strImage, data). PROVISIONAL argument order.
    m.add_method(
        "SetCellData",
        |lua, this, (row, col, text, image, data): (usize, usize, Option<String>, Option<String>, Value)| {
            let ok = grid_cell(lua, this.0, row, col, |c| {
                if let Some(t) = text {
                    c.text = t;
                }
                if let Some(i) = image {
                    c.image = i;
                }
            })?;
            if ok.is_some() && !data.is_nil() {
                set_cell(lua, this.0, (row, col), data)?;
            }
            Ok(())
        },
    );
    m.add_method("SetCellLuaData", |lua, this, (row, col, data): (usize, usize, Value)| {
        set_cell(lua, this.0, (row, col), data)
    });
    for name in ["GetCellData", "GetCellLuaData"] {
        m.add_method(name, |lua, this, (row, col): (usize, usize)| {
            ui(lua)?.cells.borrow().get(&this.0).and_then(|c| c.get(&(row, col))).map_or(Ok(Value::Nil), |v| v.get(lua))
        });
    }
    for name in [
        "EnableCell",
        "SelectCellByData",
        "SetCellIconOverlays",
        "SetCellBGBase",
        "SetHeaderBGBase",
    ] {
        stub(m, "GridWindow", name);
    }
    m.add_method("GetFocusRow", |lua, this, ()| {
        Ok(read(lua, this.0, |w| w.grid.as_ref().and_then(|g| g.focus_row).map(|r| r + 1))?.flatten())
    });
    m.add_method("GetFocusColumn", |lua, this, ()| {
        Ok(read(lua, this.0, |w| w.grid.as_ref().and_then(|g| g.focus_col).map(|c| c + 1))?.flatten())
    });
}

fn add_progress_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    // ProgressBar (`openstar_ui::progress`), whose numbers are single floats.
    let progress = |f: fn(&mut ProgressData, f32)| {
        move |lua: &Lua, this: &Wnd, v: Option<f64>| {
            write(lua, this.0, |w| {
                if let Some(p) = &mut w.progress {
                    f(p, v.unwrap_or(0.0) as f32);
                }
            })
        }
    };
    // FUN_14016b210: what shows stays, also past a lower maximum.
    m.add_method("SetMax", progress(|p, v| p.max = v));
    m.add_method("GetMax", |lua, this, ()| {
        read(lua, this.0, |w| {
            w.progress
                .as_ref()
                .map(|p| f64::from(p.max))
                .or(w.slider.as_ref().map(|s| s.max))
                .or(w.spinner.as_ref().map(|s| s.max))
        })
        .map(Option::flatten)
    });
    m.add_method("SetProgress", |lua, this, (v, rate): (Option<f64>, Option<f64>)| {
        write(lua, this.0, |w| {
            if let Some(p) = &mut w.progress {
                p.set_progress(v.unwrap_or(0.0) as f32, rate.unwrap_or(0.0) as f32);
                if let Some(text) = p.text() {
                    set_text(w, text);
                }
            }
        })
    });
    // FUN_14016b4f0: what shows now, not where it is going.
    m.add_method("GetProgress", |lua, this, ()| {
        read(lua, this.0, |w| w.progress.as_ref().map(|p| f64::from(p.shown))).map(Option::flatten)
    });
    m.add_method("SetFloor", progress(|p, v| p.floor = v));
    m.add_method("GetFloor", |lua, this, ()| {
        read(lua, this.0, |w| w.progress.as_ref().map(|p| f64::from(p.floor))).map(Option::flatten)
    });
    // FUN_14016b070, FUN_14016b140: degrees.
    m.add_method("SetRadialMin", progress(|p, v| p.radial_min = v.to_radians()));
    m.add_method("SetRadialMax", progress(|p, v| p.radial_max = v.to_radians()));
    type Sprite = fn(&mut ProgressData) -> &mut String;
    let sprites: [(&str, Sprite); 4] = [
        ("SetFullSprite", |p| &mut p.full_sprite),
        ("SetFillSprite", |p| &mut p.fill_sprite),
        ("SetEmptySprite", |p| &mut p.empty_sprite),
        ("SetGlowSprite", |p| &mut p.glow_sprite),
    ];
    for (name, sprite) in sprites {
        m.add_method(name, move |lua, this, s: Option<String>| {
            write(lua, this.0, |w| {
                if let Some(p) = &mut w.progress {
                    *sprite(p) = s.unwrap_or_default();
                }
            })
        });
    }
    m.add_method("SetBarColor", |lua, this, c: Value| {
        let c = color_arg(lua, &c);
        write(lua, this.0, |w| {
            if let (Some(p), Some(c)) = (&mut w.progress, c) {
                p.bar_color = c;
            }
        })
    });
    // FUN_14016ba60: anything but nil and false.
    m.add_method("EnableGlow", |lua, this, on: Value| {
        let on = !matches!(on, Value::Nil | Value::Boolean(false));
        write(lua, this.0, |w| {
            if let Some(p) = &mut w.progress {
                p.set_flag("EdgeGlow", on);
            }
        })
    });
    // FUN_14016bb20: the sprite of a tick the bar has reached, and the one of the others.
    m.add_method("SetTickSprites", |lua, this, (on, off): (Option<String>, Option<String>)| {
        write(lua, this.0, |w| {
            if let Some(p) = &mut w.progress {
                (p.tick_on, p.tick_off) = (on.unwrap_or_default(), off.unwrap_or_default());
            }
        })
    });
    // FUN_14016bcc0: how many, then the values, of which the first lower than the one before ends the list.
    m.add_method("SetTickLocations", |lua, this, (count, values): (Option<f64>, Variadic<Option<f64>>)| {
        write(lua, this.0, |w| {
            if let Some(p) = &mut w.progress {
                let count = (count.unwrap_or(0.0).max(0.0) as usize).min(openstar_ui::progress::MAX_TICKS);
                p.ticks.clear();
                for i in 0..count {
                    let v = values.get(i).copied().flatten().unwrap_or(0.0) as f32;
                    if p.ticks.last().is_some_and(|&last| last > v) {
                        break;
                    }
                    p.ticks.push(v);
                }
            }
        })
    });
    // FUN_14016c0c0: a list of the four corners, `{ nX, nY }` each.
    m.add_method("GetClipPoints", |lua, this, ()| {
        let corners = read(lua, this.0, |w| w.progress.as_ref().map(|p| p.corners))?.flatten().unwrap_or_default();
        let list = lua.create_table()?;
        for (i, (x, y)) in corners.into_iter().enumerate() {
            let point = lua.create_table()?;
            point.set("nX", f64::from(x))?;
            point.set("nY", f64::from(y))?;
            list.set(i + 1, point)?;
        }
        Ok(list)
    });
    // FUN_14016c430: four of them, an argument each.
    m.add_method("SetClipPoints", |lua, this, points: Variadic<Value>| {
        let mut corners = [(0.0, 0.0); 4];
        for (c, p) in corners.iter_mut().zip(points.iter()) {
            if let Value::Table(p) = p {
                *c = (p.get::<Option<f32>>("nX")?.unwrap_or(0.0), p.get::<Option<f32>>("nY")?.unwrap_or(0.0));
            }
        }
        write(lua, this.0, |w| {
            if let Some(p) = &mut w.progress {
                p.corners = corners;
            }
        })
    });

    // SliderBar and Spinner
    m.add_method("GetValue", |lua, this, ()| {
        read(lua, this.0, |w| w.slider.as_ref().map(|s| s.value).or(w.spinner.as_ref().map(|s| s.value)))
            .map(Option::flatten)
    });
    m.add_method("GetMin", |lua, this, ()| {
        read(lua, this.0, |w| w.slider.as_ref().map(|s| s.min).or(w.spinner.as_ref().map(|s| s.min)))
            .map(Option::flatten)
    });
    m.add_method("SetMinMax", |lua, this, (min, max, tick): (f64, f64, Option<f64>)| {
        write(lua, this.0, |w| {
            if let Some(s) = &mut w.spinner {
                s.set_min_max(min, max);
            }
            if let Some(s) = &mut w.slider {
                s.min = min;
                s.max = max;
                if let Some(t) = tick {
                    s.tick = t;
                }
                s.value = s.value.clamp(min.min(max), max.max(min));
            }
        })
    });
    m.add_method("SetValue", |lua, this, v: f64| {
        write(lua, this.0, |w| {
            if let Some(s) = &mut w.spinner {
                s.set_value(v);
            }
            if let Some(s) = &mut w.slider {
                // FUN_140174900: clamped, then snapped with DiscreteTicks.
                s.set_value(v);
            }
        })
    });
    m.add_method("IsThumbDragging", |lua, this, ()| {
        read(lua, this.0, |w| w.slider.as_ref().is_some_and(|s| s.is_thumb_dragging()))
    });
}

// --- CashWindow ---

/// The attached currency data; empty when none is.
pub(crate) fn currency_data(lua: &Lua) -> Rc<crate::money::CurrencyData> {
    lua.app_data_ref::<Rc<crate::money::CurrencyData>>().map(|d| Rc::clone(&d)).unwrap_or_default()
}

/// The `Game.Money` a value is.
fn money_arg(v: &Value) -> Option<crate::money::Money> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<crate::money::Money>().ok().map(|m| *m)
}

/// A Lua number argument (`FUN_140056c40`, `lua_tonumber`): numbers, and strings that convert.
pub(crate) fn number_arg(v: &Value) -> Option<f64> {
    match v {
        Value::Integer(i) => Some(*i as f64),
        Value::Number(n) => Some(*n),
        Value::String(s) => s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok()),
        _ => None,
    }
}

/// An integer argument (`FUN_140056d60`, `lua_tointeger`): 0 when it is not a number.
pub(crate) fn int_arg(v: Option<&Value>) -> i32 {
    v.and_then(number_arg).map_or(0, |n| n as i64 as i32)
}

/// A double as the client converts it to an amount (`(ulonglong)dVar`).
fn to_amount(n: f64) -> u64 {
    if n >= 9.223_372_036_854_776e18 { (n - 9.223_372_036_854_776e18) as i64 as u64 ^ (1 << 63) } else { n as i64 as u64 }
}

/// The amount index argument at `i` (`FUN_1405075a0` and the other getters): 0 when not given, `None` when it is
/// not 0 or 1 (the getter then answers nil).
fn slot_arg(args: &[Value], i: usize) -> Option<usize> {
    match args.get(i) {
        None => Some(0),
        Some(v) => {
            let n = number_arg(v).map_or(0, |n| to_amount(n) as u32);
            (n < 2).then_some(n as usize)
        }
    }
}

/// `FUN_140505bb0`: sets an amount's currency.
fn set_currency(slot: &mut openstar_ui::tree::CashSlot, m: &crate::money::Money) {
    slot.money_type = m.money_type;
    slot.alt_type = m.alt_type;
    slot.exchange_item = m.exchange_item;
    slot.account_currency = m.account_currency;
}

fn slot_money(slot: &openstar_ui::tree::CashSlot, amount: u64) -> crate::money::Money {
    crate::money::Money {
        amount: amount as i64,
        money_type: slot.money_type,
        alt_type: slot.alt_type,
        exchange_item: slot.exchange_item,
        account_currency: slot.account_currency,
    }
}

/// Runs `f` on a CashWindow's or CashInput's state; `None` (and a logged no-op) for every other class, as the methods
/// share their names with others not modelled.
fn with_cash<R>(
    lua: &Lua,
    id: WindowId,
    name: &str,
    f: impl FnOnce(&mut openstar_ui::tree::CashData) -> R,
) -> mlua::Result<Option<R>> {
    let ui = ui(lua)?;
    let mut t = ui.tree.borrow_mut();
    match t.get_mut(id) {
        Some(w) => match &mut w.cash {
            Some(c) => Ok(Some(f(c))),
            None => {
                let class = w.class.clone();
                drop(t);
                ui.warn_once(&format!("{class}:{name}"));
                Ok(None)
            }
        },
        None => Ok(None),
    }
}

/// The coins of one amount: its denominations, largest first, each shown (with `skip_zero`) only when it has some,
/// the smallest also when nothing else was (`FUN_140506750`).
fn cash_coins(lua: &Lua, money: &crate::money::Money, skip_zero: bool) -> Vec<CashCoin> {
    let data = currency_data(lua);
    let denoms = money.denominations(&data);
    let counts = money.split(&denoms);
    let mut coins: Vec<CashCoin> = Vec::new();
    for (d, &count) in denoms.iter().zip(&counts).rev() {
        if skip_zero && count == 0 && !(d.rate == 1 && coins.is_empty()) {
            continue;
        }
        coins.push(CashCoin { count, sprite: d.sprite.clone() });
    }
    coins
}

/// The alignments of [`cash_paragraph`] by number; any but 1 and 2 is on the left.
const ALIGN: [&str; 4] = ["Left", "Center", "Right", "Left"];

/// An amount as markup (`FUN_140504780`): its denominations (`FUN_1405043e0`), largest first, each its count and its coin.
/// Without its zeroes a zero amount has none at all, unlike what the window draws ([`cash_coins`]).
fn cash_paragraph(
    lua: &Lua,
    money: &crate::money::Money,
    skip_zero: bool,
    (align, color, font): (&str, &str, &str),
) -> String {
    let denoms = money.denominations(&currency_data(lua));
    let counts = money.split(&denoms);
    // As the client writes it, with no blank before the second attribute.
    let mut out = format!("<P Align=\"{align}\"TextColor=\"{color}\" Font=\"{font}\" >");
    for (d, count) in denoms.iter().zip(counts).rev().filter(|(_, count)| *count > 0 || !skip_zero) {
        out += &count.to_string();
        if !d.sprite.is_empty() {
            let size = COIN_SIZE as i32;
            out += &format!("<IMG Image=\"{}\" Width=\"{size}\" Height=\"{size}\"/>", d.sprite);
        }
    }
    out + "</P>"
}

/// A colour as `FUN_140504780` writes it: ARGB in hexadecimal, without zeroes in front.
fn argb(c: Color) -> String {
    let byte = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    format!("{:x}", byte(c.a) << 24 | byte(c.r) << 16 | byte(c.g) << 8 | byte(c.b))
}

/// The font argument at `i`, `Default` without one.
fn cash_font(args: &[Value], i: usize) -> String {
    Some(string_arg(args.get(i))).filter(|f| !f.is_empty()).unwrap_or_else(|| "Default".to_owned())
}

/// The integer argument at `i`, `none` when it is not given.
fn optional_int(args: &[Value], i: usize, none: i32) -> i32 {
    args.get(i).filter(|v| !v.is_nil()).map_or(none, |v| int_arg(Some(v)))
}

/// The number argument at `i` of `method` (`luaL_optnumber`): an error for anything else.
fn optional_number(args: &[Value], i: usize, method: &str) -> mlua::Result<Option<f64>> {
    match args.get(i) {
        None | Some(Value::Nil) => Ok(None),
        Some(v) => number_arg(v).map(Some).ok_or_else(|| {
            mlua::Error::runtime(format!("bad argument #{} to '{method}' (number expected, got {})", i + 2, v.type_name()))
        }),
    }
}

/// `FUN_140506750`'s width of one amount: each coin takes 2 + its count's text width + the 16-pixel coin.
fn cash_amount_width(lua: &Lua, money: &crate::money::Money, font: &str, skip_zero: bool) -> mlua::Result<i64> {
    let coins = cash_coins(lua, money, skip_zero);
    let ui = ui(lua)?;
    let mut res = ui.res.borrow_mut();
    Ok(coins.iter().map(|c| (COIN_GAP + cash_count_width(&mut res, c.count, font) + COIN_SIZE) as i64).sum())
}

/// Makes a CashWindow's coins again after its amounts or currency changed: the first amount's, and the second's when
/// it has one. A CashInput has boxes in place of the coins ([`refresh_cash_input`]).
fn refresh_cash_coins(lua: &Lua, id: WindowId) -> mlua::Result<()> {
    if is_cash_input(lua, id)? {
        return refresh_cash_input(lua, id);
    }
    let Some(cash) = read(lua, id, |w| w.cash.clone())?.flatten() else { return Ok(()) };
    let coins: [Vec<CashCoin>; 2] = std::array::from_fn(|i| {
        let slot = &cash.slots[i];
        if i > 0 && slot.amount == 0 {
            return Vec::new();
        }
        cash_coins(lua, &slot_money(slot, slot.amount), cash.skip_zeroes)
    });
    write(lua, id, |w| {
        if let Some(c) = &mut w.cash {
            c.coins = coins;
        }
    })?;
    Ok(())
}

fn is_cash_input(lua: &Lua, id: WindowId) -> mlua::Result<bool> {
    Ok(read(lua, id, |w| w.is_cash_input())?.unwrap_or(false))
}

/// The form a `CashInput` has once for each denomination, and its file (`0x1406de010`..`0x1406dedb4`).
const CASH_INPUT_FILE: &str = "UI/Controls/CashInput.xml";
const CASH_INPUT_FORM: &str = "Denomination";

/// Gives a `CashInput` the boxes of its currency's denominations, with its amount in them.
fn refresh_cash_input(lua: &Lua, id: WindowId) -> mlua::Result<()> {
    let Some(slot) = read(lua, id, |w| w.cash.as_ref().map(|c| c.slots[0]))?.flatten() else { return Ok(()) };
    let denominations: Vec<CashDenomination> = slot_money(&slot, 0)
        .denominations(&currency_data(lua))
        .into_iter()
        .rev()
        .map(|d| CashDenomination { rate: d.rate.max(1) as u64, cap: d.cap, sprite: d.sprite })
        .collect();
    let ui = ui(lua)?;
    let Some(doc) = ui.doc(CASH_INPUT_FILE) else {
        ui.warn_once(CASH_INPUT_FILE);
        return Ok(());
    };
    let mut tree = ui.tree.borrow_mut();
    let gone = with_form(&doc, CASH_INPUT_FORM, |node| {
        tree.set_cash_denominations(id, node, &denominations, &ui.res.borrow())
    });
    tree.show_cash_input(id);
    drop(tree);
    ui.forget(&gone.unwrap_or_default());
    Ok(())
}

/// The arguments of `AmountChanged(monNew, monOld)`, after the player typed in a `CashInput`: its amounts in its
/// currency.
fn amount_changed(lua: &Lua, ev: &openstar_ui::UiEvent) -> mlua::Result<Vec<Value>> {
    refresh_cash_coins(lua, ev.target)?;
    let Some(slot) = read(lua, ev.target, |w| w.cash.as_ref().map(|c| c.slots[0]))?.flatten() else {
        return Ok(Vec::new());
    };
    let amounts = ev.args.iter().filter_map(|a| match a {
        EventArg::Int(n) => Some(*n as u64),
        _ => None,
    });
    amounts.map(|n| Ok(Value::UserData(lua.create_userdata(slot_money(&slot, n))?))).collect()
}

/// The `ZoneMapWindow` class (catalogue table `0x140c59f40`, built by `FUN_1405379e0`); its methods find the zone
/// map behind the window with `FUN_14052e9b0`. Here are the display mode, the loaded zone and the projection; what the
/// map draws and the natives about it are in [`crate::zone_map`] and [`crate::zone_map_marks`].
///
/// The constructor (`FUN_140528bd0`) sets the display mode (`+0x4f0`) to 3 (Scaled), its minimum (`+0x4f4`) to 1
/// and its maximum (`+0x4f8`) to 5, with no map zone (`+0x480`) and no continent (`+0x4a8`).
fn add_zone_map_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    crate::zone_map::add_methods(m);
    crate::zone_map_marks::add_methods(m);
    // FUN_140531000: the display mode; 3 when the window is not a zone map.
    m.add_method("GetDisplayMode", |lua, this, ()| {
        Ok(if is_zone_map(lua, this.0)? { zone_map_int(lua, this.0, "zone_map_mode", 3)? } else { 3 })
    });
    // FUN_140530dd0: the argument (0 when not a number) held to the maximum, then to the minimum. The player
    // indicator (`FUN_140529ff0`, `+0x534`) is worked out again. It leaves the pan alone; see [`zone_map_keep_pan`].
    m.add_method("SetDisplayMode", |lua, this, args: Variadic<Value>| {
        if is_zone_map(lua, this.0)? {
            let n = int_arg(args.first()).min(zone_map_int(lua, this.0, "zone_map_max", 5)? as i32);
            let n = n.max(zone_map_int(lua, this.0, "zone_map_min", 1)? as i32);
            set_prop(lua, this.0, "zone_map_mode", Value::Integer(n.into()))?;
            zone_map_keep_pan(lua, this.0, n.into())?;
            crate::zone_map::player_indicator(lua, this.0)?;
        }
        Ok(())
    });
    // FUN_140530ec0 / FUN_140530f60: the minimum, at least 1, and the maximum, at most 5. The mode is not clamped.
    m.add_method("SetMinDisplayMode", |lua, this, args: Variadic<Value>| {
        if is_zone_map(lua, this.0)? {
            set_prop(lua, this.0, "zone_map_min", Value::Integer(int_arg(args.first()).max(1).into()))?;
        }
        Ok(())
    });
    m.add_method("SetMaxDisplayMode", |lua, this, args: Variadic<Value>| {
        if is_zone_map(lua, this.0)? {
            set_prop(lua, this.0, "zone_map_max", Value::Integer(int_arg(args.first()).min(5).into()))?;
        }
        Ok(())
    });
    // FUN_14052ed40 / FUN_14052e3d0: in the panning modes (1, 2) over a loaded zone, the pan becomes the player's
    // map pixel (FUN_14052ab00 of `+0x520`) less half the drawn rect, held by FUN_14052e280; the drift (`+0x4e8`) is
    // zeroed. `+0x520` is the player's position as the map's frame update (FUN_14052a8c0, FUN_140529e90) last stored
    // it, which is where they are.
    m.add_method("CenterOnPlayer", |lua, this, _args: Variadic<Value>| zone_map_center(lua, this.0));
    // FUN_14052feb0: the continent's zones (the argument, -1 when absent), nothing for a window that is not a
    // zone map.
    m.add_method("GetContinentZoneInfo", |lua, this, args: Variadic<Value>| {
        if !is_zone_map(lua, this.0)? {
            return Ok(MultiValue::new());
        }
        let id = match args.first() {
            None | Some(Value::Nil) => u32::MAX,
            v => int_arg(v) as u32,
        };
        Ok(MultiValue::from_vec(vec![Value::Table(crate::map_zone::continent_zone_tables(lua, id)?)]))
    });
    // FUN_14052ea60: the argument (-1 when absent), unless it is the loaded zone's id, becomes the loaded zone
    // through the map-zone manager (`FUN_140448420`, one record per `MapZone.tbl` row, `map_zone`): none for an
    // unknown id (`FUN_140529b60`). Loading one also sets the continent (`+0x4a8`) when known, and it is never
    // cleared; here a map without a zone has no continent either.
    m.add_method("SetZone", |lua, this, args: Variadic<Value>| {
        if !is_zone_map(lua, this.0)? {
            return Ok(());
        }
        let id = match args.first() {
            None | Some(Value::Nil) => -1,
            v => int_arg(v),
        };
        let loaded = get_prop(lua, this.0, "zone_map_zone")?;
        if matches!(loaded, Value::Integer(z) if z == i64::from(id)) {
            return Ok(());
        }
        let known = u32::try_from(id).ok().is_some_and(|id| {
            crate::unit::units(lua).is_some_and(|u| u.map_zones().get(id).is_some())
        });
        if known {
            set_prop(lua, this.0, "zone_map_zone", Value::Integer(id.into()))?;
        } else {
            set_prop(lua, this.0, "zone_map_zone", Value::Nil)?;
        }
        crate::zone_map::player_indicator(lua, this.0)
    });
    // FUN_140531360: `{ x, y = 0, z }` of the point (two integers, 0 when not numbers) through FUN_14052af60; nil
    // for a window that is not a zone map. With no zone loaded (and, in the Continent mode, no continent) the point
    // is the world's minimum corner `DAT_140c7d6c0`, which a static initializer (at 0x1409421a0) sets to
    // `-(32768, 2048, 32768)` from `DAT_140c461c8` / `DAT_140c46228`. Over a loaded zone the modes 1..3 are built
    // ([`zone_map_world_loc`]; the panning modes over the pan `CenterOnPlayer` sets). For the others see
    // [`world_loc_at`].
    m.add_method("GetWorldLocAtPoint", |lua, this, args: Variadic<Value>| {
        let Some((x, z)) = world_loc_at(lua, this.0, int_arg(args.first()), int_arg(args.get(1)))? else {
            return Ok(Value::Nil);
        };
        let t = lua.create_table()?;
        t.set("x", x)?;
        t.set("y", 0)?;
        t.set("z", z)?;
        Ok(Value::Table(t))
    });
    // FUN_140531050: `{ x, y }`, the hex (`FUN_14052ad50`: `map_zone::hex_at`) under the point's world location
    // (FUN_14052af60, as `GetWorldLocAtPoint`); nil for a window that is not a zone map. In the Continent mode with a
    // continent also `strZone`, `idZone`, `nLabelX` and `nLabelY` of the zone there ([`crate::zone_map::add_zone_label`]).
    m.add_method("GetHexAtPoint", |lua, this, args: Variadic<Value>| {
        let Some((x, z)) = world_loc_at(lua, this.0, int_arg(args.first()), int_arg(args.get(1)))? else {
            return Ok(Value::Nil);
        };
        let (hx, hy) = crate::map_zone::hex_at(x, z);
        let t = lua.create_table()?;
        t.set("x", hx)?;
        t.set("y", hy)?;
        crate::zone_map::add_zone_label(lua, this.0, (hx, hy), &t)?;
        Ok(Value::Table(t))
    });
}

/// FUN_14052af60: the world (x, z) under the point (`px`, `py`) of the zone map `id`, `None` when `id` is not a zone
/// map (see `GetWorldLocAtPoint`). Over a continent it goes by the part of the art its hexes cover (`FUN_140528300`).
/// **PROVISIONAL**: in the World mode, where the client reads a map size it never sets, it is the world's corner, the
/// client's answer without a zone or continent. The stock addon asks at every move of the mouse, in every mode.
pub(crate) fn world_loc_at(lua: &Lua, id: WindowId, px: i32, py: i32) -> mlua::Result<Option<(f32, f32)>> {
    if !is_zone_map(lua, id)? {
        return Ok(None);
    }
    let mode = zone_map_int(lua, id, "zone_map_mode", 3)?;
    if mode == 4 {
        return Ok(Some(crate::zone_map::continent_world_at(lua, id, px, py)?.unwrap_or((-32768.0, -32768.0))));
    }
    Ok(Some(match zone_map_view(lua, id)?.filter(|_| mode < 4) {
        Some((row, client)) => zone_map_world_loc(&row, client, mode, zone_map_pan(lua, id)?, px, py),
        None => (-32768.0, -32768.0),
    }))
}

/// The wheel over a zone map (vtable `+0x150`, `FUN_14052e4a0`): a turn down takes the display mode one up, at most
/// to the maximum (`+0x4f8`), and a turn up one down, at least to the minimum (`+0x4f4`). When that changes it, a
/// panning mode (1, 2) centres the map on the place that was under the mouse (its map pixel, `FUN_14052ab00`, less
/// half the drawn rect, held by `FUN_14052e280`) and the Scaled mode (3) zeroes the pan, on a turn up over the zone of
/// the continent that was under the mouse ([`zone_map_enter`]); then `ZoneMapWindowModeChange` fires with the mode.
/// `ZoneMapWindowChange` does not: the client compares the zone with the loaded one only after loading it.
///
/// **PROVISIONAL**: class flag bit 0 (`+0x298`), which turns the wheel off, has no known attribute. `FUN_140529f90`, called before the event, is not read; the player indicator is worked out
/// again, as `SetDisplayMode` does.
fn run_zone_map_wheels(lua: &Lua) -> mlua::Result<()> {
    let wheels = ui(lua)?.tree.borrow_mut().take_zone_map_wheels();
    for (id, notches, (x, y)) in wheels {
        if !is_zone_map(lua, id)? {
            continue;
        }
        let mode = zone_map_int(lua, id, "zone_map_mode", 3)?;
        let to = if notches < 0.0 {
            (mode + 1).min(zone_map_int(lua, id, "zone_map_max", 5)?)
        } else {
            (mode - 1).max(zone_map_int(lua, id, "zone_map_min", 1)?)
        };
        if to == mode {
            continue;
        }
        let place = world_loc_at(lua, id, x, y)?;
        set_prop(lua, id, "zone_map_mode", Value::Integer(to))?;
        let mut pan = None;
        if to < 3 {
            if let (Some((wx, wz)), Some((row, client))) = (place, zone_map_view(lua, id)?) {
                let (px, py) = zone_map_pixel(&row, client, to, wx, wz);
                let [l, t, r, b] = zone_map_drawn_rect(&row, client, to);
                let at = (px as f32 - (r - l) as f32 * 0.5, py as f32 - (b - t) as f32 * 0.5);
                pan = Some(zone_map_clamp_pan(&row, client, to, at));
            }
        } else if to == 3 {
            if notches > 0.0 {
                zone_map_enter(lua, id, place)?;
            }
            pan = Some((0.0, 0.0));
        }
        if let Some((pan_x, pan_y)) = pan {
            set_prop(lua, id, "zone_map_pan_x", Value::Number(pan_x.into()))?;
            set_prop(lua, id, "zone_map_pan_y", Value::Number(pan_y.into()))?;
        }
        crate::zone_map::player_indicator(lua, id)?;
        host(lua).fire(lua, "ZoneMapWindowModeChange", &MultiValue::from_vec(vec![Value::Integer(to)]));
    }
    Ok(())
}

/// Loads the zone at `place` of the loaded zone's continent (`FUN_140449420`, `FUN_140529b60`): whether there is one, and
/// then whether it is another than before.
fn zone_map_enter(lua: &Lua, id: WindowId, place: Option<(f32, f32)>) -> mlua::Result<Option<bool>> {
    let (Some(u), Some((x, z)), Some(row)) = (crate::unit::units(lua), place, zone_map_row(lua, id)?) else {
        return Ok(None);
    };
    let Some(zone) = u.map_zones().zone_under(row.continent, crate::map_zone::hex_at(x, z)) else { return Ok(None) };
    set_prop(lua, id, "zone_map_zone", Value::Integer(zone.into()))?;
    Ok(Some(zone != row.id))
}

/// The left button going down on a zone map (`FUN_14052e790`): in the Continent mode, with a minimum below it, the
/// zone under the mouse is loaded and the mode becomes Scaled. For another zone than the loaded one
/// `ZoneMapWindowChange` fires with the continent's name and the zone's id, then `ZoneMapWindowModeChange`.
fn run_zone_map_presses(lua: &Lua) -> mlua::Result<()> {
    let presses = ui(lua)?.tree.borrow_mut().take_zone_map_presses();
    for (id, (x, y)) in presses {
        let continent = is_zone_map(lua, id)?
            && zone_map_int(lua, id, "zone_map_mode", 3)? == 4
            && zone_map_int(lua, id, "zone_map_min", 1)? < 4;
        if !continent {
            continue;
        }
        let Some(another) = zone_map_enter(lua, id, world_loc_at(lua, id, x, y)?)? else { continue };
        set_prop(lua, id, "zone_map_mode", Value::Integer(3))?;
        set_prop(lua, id, "zone_map_pan_x", Value::Number(0.0))?;
        set_prop(lua, id, "zone_map_pan_y", Value::Number(0.0))?;
        crate::zone_map::player_indicator(lua, id)?;
        if let (true, Some(row), Some(u)) = (another, zone_map_row(lua, id)?, crate::unit::units(lua)) {
            let name = u.map_zones().continent(row.continent).map_or("", |c| c.name.as_str());
            let args = vec![Value::String(lua.create_string(name)?), Value::Integer(row.id.into())];
            host(lua).fire(lua, "ZoneMapWindowChange", &MultiValue::from_vec(args));
        }
        host(lua).fire(lua, "ZoneMapWindowModeChange", &MultiValue::from_vec(vec![Value::Integer(3)]));
    }
    Ok(())
}

/// What becomes of the pan when a script sets the display mode. None from the Scaled mode on, so that a panning mode after
/// it starts at the map's top left, as the real client's does (checked against it on 2026-12-29). **PROVISIONAL**: what
/// zeroes it there is not read; `SetDisplayMode` itself does not. Between the panning modes it is held on the map, which is
/// a deliberate deviation: the client keeps a pan made for the map of twice the size, which can leave the window empty.
fn zone_map_keep_pan(lua: &Lua, id: WindowId, mode: i64) -> mlua::Result<()> {
    let (x, y) = match zone_map_view(lua, id)?.filter(|_| mode < 3) {
        Some((row, client)) => zone_map_clamp_pan(&row, client, mode, zone_map_pan(lua, id)?),
        None => (0.0, 0.0),
    };
    set_prop(lua, id, "zone_map_pan_x", Value::Number(x.into()))?;
    set_prop(lua, id, "zone_map_pan_y", Value::Number(y.into()))
}

/// `CenterOnPlayer`, which the map also does whenever the player moves (`FUN_14052e160`).
pub(crate) fn zone_map_center(lua: &Lua, id: WindowId) -> mlua::Result<()> {
    if !is_zone_map(lua, id)? {
        return Ok(());
    }
    let mode = zone_map_int(lua, id, "zone_map_mode", 3)?;
    if mode >= 3 {
        return Ok(());
    }
    let Some((row, client)) = zone_map_view(lua, id)? else { return Ok(()) };
    let [x, _, z] = crate::unit::units(lua).map_or([0.0; 3], |u| u.player_position.get());
    let (px, py) = zone_map_pixel(&row, client, mode, x, z);
    let [l, t, r, b] = zone_map_drawn_rect(&row, client, mode);
    let pan = (px as f32 - (r - l) as f32 * 0.5, py as f32 - (b - t) as f32 * 0.5);
    let (pan_x, pan_y) = zone_map_clamp_pan(&row, client, mode, pan);
    set_prop(lua, id, "zone_map_pan_x", Value::Number(pan_x.into()))?;
    set_prop(lua, id, "zone_map_pan_y", Value::Number(pan_y.into()))
}

/// The world units per map pixel over the loaded zone `row` (`FUN_14052b130`): the zone's edges
/// (`FUN_14044a3b0`) are `W` wide and `D` deep, and the map is 2048 pixels on its longer side, so a pixel is
/// `max(W, D) / 2048` (it takes `W` when `D <= W`).
pub(crate) fn zone_map_base_scale(row: &crate::map_zone::MapZoneRow) -> f32 {
    let [west, north, east, south] = crate::map_zone::zone_edges(row);
    let (w, d) = (east - west, south - north);
    if d <= w { w * (1.0 / 2048.0) } else { d * (1.0 / 2048.0) }
}

/// The zone's size in map pixels (`FUN_14052b810`): it covers the centred rect `[m, 2048 - m)` with
/// `m = (int)((2048 - size / scale) / 2)` per axis.
pub(crate) fn zone_map_size(row: &crate::map_zone::MapZoneRow) -> (i32, i32) {
    let [west, north, east, south] = crate::map_zone::zone_edges(row);
    let scale = zone_map_base_scale(row);
    let mx = ((2048.0 - (east - west) * (1.0 / scale)) * 0.5) as i32;
    let my = ((2048.0 - (south - north) * (1.0 / scale)) * 0.5) as i32;
    (2048 - 2 * mx, 2048 - 2 * my)
}

/// The rect the zone is drawn in (`FUN_14052b440`), from the window's client rect `client` (`+0x2cc..+0x2d8`, in
/// window coordinates), in the display modes 1..3. In the panning modes (1, 2), and in the Scaled mode (3) when the
/// zone's map size fits both ways, the rect is centred on each axis it fits on and keeps the client's edges on the
/// others. When it does not fit in the Scaled mode, the client rect is letterboxed to the map's aspect, keeping the
/// margin (not the client's left / top plus the margin) as the new left or top, as the client does.
pub(crate) fn zone_map_drawn_rect(row: &crate::map_zone::MapZoneRow, client: [i32; 4], mode: i64) -> [i32; 4] {
    let [l, t, r, b] = client;
    let [west, north, east, south] = crate::map_zone::zone_edges(row);
    if r <= l || b <= t || east <= west || south <= north {
        return client;
    }
    fit_map(client, zone_map_size(row), mode < 3)
}

/// [`zone_map_drawn_rect`] for a map of `map_w` x `map_h` pixels: the zone's, or in the Continent mode (4) the
/// continent's image (`+0x40` / `+0x44`). `panning` keeps it at its own size however large it is.
pub(crate) fn fit_map(client: [i32; 4], (map_w, map_h): (i32, i32), panning: bool) -> [i32; 4] {
    let [mut l, mut t, mut r, mut b] = client;
    if panning || (map_w <= r - l && map_h <= b - t) {
        if map_w <= r - l {
            l += ((r - l) - map_w) / 2;
            r = l + map_w;
        }
        if map_h <= b - t {
            t += ((b - t) - map_h) / 2;
            b = t + map_h;
        }
    } else {
        let (cw, ch) = ((r - l) as f32, (b - t) as f32);
        let aspect = (1.0 / map_h as f32) * map_w as f32;
        if cw / ch > aspect {
            l = ((cw - (1.0 / map_h as f32) * ch * map_w as f32) * 0.5) as i32;
            r -= l;
        } else if cw / ch < aspect {
            t = ((ch - (cw / map_w as f32) * map_h as f32) * 0.5) as i32;
            b -= t;
        }
    }
    [l, t, r, b]
}

/// The drawn rect's top-left corner and the world units per pixel in the display modes 1..3, as `FUN_14052af60`
/// sets them up: the Scaled mode (3) divides the base scale by the drawn rect's longer side over 2048; the panning
/// modes (1, 2) move the corner by the pan (`+0x4e0`, truncated to integers), and SuperPanning (1) halves the scale.
fn zone_map_frame(row: &crate::map_zone::MapZoneRow, client: [i32; 4], mode: i64, pan: (f32, f32)) -> (i32, i32, f32) {
    let [l, t, r, b] = zone_map_drawn_rect(row, client, mode);
    let mut scale = zone_map_base_scale(row);
    match mode {
        3 if r - l < b - t => (l, t, scale / ((b - t) as f32 / 2048.0)),
        3 => (l, t, scale / ((r - l) as f32 / 2048.0)),
        _ => {
            if mode == 1 {
                scale *= 0.5;
            }
            (l - pan.0 as i32, t - pan.1 as i32, scale)
        }
    }
}

/// FUN_14052af60 in the display modes 1..3 over the loaded zone `row`: the point's offset from the drawn rect's
/// corner ([`zone_map_frame`]), times the scale, added to the zone's minimum hex corner (`FUN_14044a2d0`).
pub(crate) fn zone_map_world_loc(
    row: &crate::map_zone::MapZoneRow,
    client: [i32; 4],
    mode: i64,
    pan: (f32, f32),
    px: i32,
    py: i32,
) -> (f32, f32) {
    let (l, t, scale) = zone_map_frame(row, client, mode, pan);
    let (ox, oz) = crate::map_zone::hex_corner(row.hex_min.0, row.hex_min.1);
    (ox + (px - l) as f32 * scale, oz + (py - t) as f32 * scale)
}

/// FUN_14052ab00 in the display modes 1..3: the map pixel of the world location (`x`, `z`), from the drawn rect's
/// unpanned corner, rounded half up.
pub(crate) fn zone_map_pixel(row: &crate::map_zone::MapZoneRow, client: [i32; 4], mode: i64, x: f32, z: f32) -> (i32, i32) {
    let (l, t, scale) = zone_map_frame(row, client, mode, (0.0, 0.0));
    let (ox, oz) = crate::map_zone::hex_corner(row.hex_min.0, row.hex_min.1);
    (((x - ox) * (1.0 / scale) + 0.5) as i32 + l, ((z - oz) * (1.0 / scale) + 0.5) as i32 + t)
}

/// FUN_14052e280: the pan held to `[0, map size - drawn size]` per axis (the map size from `FUN_14052b810`, doubled
/// in SuperPanning), the upper bound first.
fn zone_map_clamp_pan(row: &crate::map_zone::MapZoneRow, client: [i32; 4], mode: i64, pan: (f32, f32)) -> (f32, f32) {
    let (mut w, mut h) = zone_map_size(row);
    if mode == 1 {
        w *= 2;
        h *= 2;
    }
    let [l, t, r, b] = zone_map_drawn_rect(row, client, mode);
    let (max_x, max_y) = ((w as f32) - (r - l) as f32, (h as f32) - (b - t) as f32);
    let x = if max_x <= pan.0 { max_x } else { pan.0 };
    let y = if max_y <= pan.1 { max_y } else { pan.1 };
    (if 0.0 <= x { x } else { 0.0 }, if 0.0 <= y { y } else { 0.0 })
}

/// The loaded zone's row.
pub(crate) fn zone_map_row(lua: &Lua, id: WindowId) -> mlua::Result<Option<Arc<crate::map_zone::MapZoneRow>>> {
    let zone = match get_prop(lua, id, "zone_map_zone")? {
        Value::Integer(z) => u32::try_from(z).ok(),
        _ => None,
    };
    Ok(zone.and_then(|z| crate::unit::units(lua).and_then(|u| u.map_zones().get(z).cloned())))
}

/// The loaded zone's row and the window's client rect, when both are known.
pub(crate) fn zone_map_view(lua: &Lua, id: WindowId) -> mlua::Result<Option<(Arc<crate::map_zone::MapZoneRow>, [i32; 4])>> {
    let Some(row) = zone_map_row(lua, id)? else { return Ok(None) };
    let client = laid_out(lua, id, |_, w| {
        [w.client.left - w.rect.left, w.client.top - w.rect.top, w.client.right - w.rect.left, w.client.bottom - w.rect.top]
            .map(|v| v as i32)
    })?;
    Ok(client.map(|c| (row, c)))
}

/// The pan (`+0x4e0`, `+0x4e4`), zero from the constructor.
pub(crate) fn zone_map_pan(lua: &Lua, id: WindowId) -> mlua::Result<(f32, f32)> {
    let f = |v: Value| match v {
        Value::Number(n) => n as f32,
        Value::Integer(n) => n as f32,
        _ => 0.0,
    };
    Ok((f(get_prop(lua, id, "zone_map_pan_x")?), f(get_prop(lua, id, "zone_map_pan_y")?)))
}

/// The `MatrixWindow` class (catalogue table `0x140c5e970`, the Primal Matrix).
fn add_matrix_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    // FUN_1406ecd40: the Primal Matrix's currency conversions; any window will do (FUN_1406e8880 only checks the
    // argument is one).
    m.add_method("GetResourceConversions", |lua, _this, _args: Variadic<Value>| {
        crate::resource_conversion::resource_conversions(lua)
    });
    // FUN_1406eb610: the nodes' rewards by `CodeEnumPrimalMatrixRewardType` (`crate::primal_matrix::all_rewards`).
    m.add_method("GetAllRewards", |lua, _this, _args: Variadic<Value>| crate::primal_matrix::all_rewards(lua));
    crate::primal_matrix::add_graph_methods(m);
}

/// Whether `id` is a zone map window (`FUN_14052e9b0`).
pub(crate) fn is_zone_map(lua: &Lua, id: WindowId) -> mlua::Result<bool> {
    Ok(ui(lua)?.tree.borrow().get(id).is_some_and(|w| w.class == "ZoneMapWindow"))
}

/// A zone map's integer field, `default` until it is set.
pub(crate) fn zone_map_int(lua: &Lua, id: WindowId, key: &'static str, default: i64) -> mlua::Result<i64> {
    Ok(match get_prop(lua, id, key)? {
        Value::Integer(n) => n,
        _ => default,
    })
}

/// The `CashWindow` class (catalogue table `0x140c59930`); each method first checks the window is one
/// (`FUN_140506ea0`). Amounts change at once: the count-up animation (`+0x430` timer, `+0x448` shown amount) is
/// not modelled.
///
/// `CashInput` (`0x140c5e920`) has five of its own (`FUN_1406df230`, `FUN_1406df310`, `FUN_1406df3d0`, `FUN_1406df4a0`,
/// `FUN_1406df560`) for its one amount (`+0x400`), limit (`+0x408`) and currency (`+0x498`): `GetAmount` and
/// `GetAmountLimit` give a `Game.Money`, `SetAmountLimit` only keeps the limit, and `SetMoneySystem` makes the amount 0.
/// The client's `SetAmountLimit(nil)` reads through a null pointer; here it does nothing. `SetAmount` does not hold the
/// amount to the limit (`FUN_1406de650`), only typing does (`openstar_ui::cash_input`).
fn add_cash_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    use crate::money::{currency_type, Money};

    // FUN_1405071c0: a number (or numeric string) is slot 0's amount; a Game.Money also sets its currency; a table
    // of Game.Money fills slots 0 and 1 in turn. The amount is held to slot 0's limit. The third argument (instant)
    // only skips the animation.
    m.add_method("SetAmount", |lua, this, args: Variadic<Value>| {
        let v = args.first().cloned().unwrap_or(Value::Nil);
        let mut list = Vec::new();
        if let Value::Table(t) = &v {
            for pair in t.clone().pairs::<Value, Value>() {
                if let Some(m) = money_arg(&pair?.1) {
                    list.push(m);
                }
            }
        }
        let input = is_cash_input(lua, this.0)?;
        with_cash(lua, this.0, "SetAmount", |c| {
            if matches!(v, Value::Table(_)) {
                // FUN_140505d60 per amount. PROVISIONAL: held to that slot's limit as slot 0's is.
                for (slot, m) in c.slots.iter_mut().zip(list) {
                    set_currency(slot, &m);
                    slot.amount = (m.amount as u64).min(slot.limit);
                }
                return;
            }
            let amount = match number_arg(&v) {
                Some(n) => to_amount(n),
                None => match money_arg(&v) {
                    Some(m) => {
                        set_currency(&mut c.slots[0], &m);
                        m.amount as u64
                    }
                    None => 0,
                },
            };
            c.slots[0].amount = if input { amount } else { amount.min(c.slots[0].limit) };
        })?;
        refresh_cash_coins(lua, this.0)
    });
    // FUN_1405075a0. A CashInput's (0x1406df310) is a Game.Money: the stock scripts ask it for its `GetAmount`.
    m.add_method("GetAmount", |lua, this, args: Variadic<Value>| {
        if is_cash_input(lua, this.0)? {
            let money = with_cash(lua, this.0, "GetAmount", |c| slot_money(&c.slots[0], c.slots[0].amount))?;
            return money.map(|m| lua.pack(m)).transpose().map(|m| m.unwrap_or(Value::Nil));
        }
        let Some(i) = slot_arg(&args, 0) else { return Ok(Value::Nil) };
        let amount = with_cash(lua, this.0, "GetAmount", |c| c.slots[i].amount as f64)?;
        Ok(amount.map_or(Value::Nil, Value::Number))
    });
    // FUN_1405078f0: a Game.Money of the amount, in slot 0's currency (whichever amount is asked for).
    m.add_method("GetCurrency", |lua, this, args: Variadic<Value>| {
        let Some(i) = slot_arg(&args, 0) else { return Ok(Value::Nil) };
        match with_cash(lua, this.0, "GetCurrency", |c| slot_money(&c.slots[0], c.slots[i].amount))? {
            Some(m) => Ok(Value::UserData(lua.create_userdata(m)?)),
            None => Ok(Value::Nil),
        }
    });
    // FUN_140507640: SetAmountLimit(limit, [index]); nil lifts it. A limit other than 0 then holds the amount to
    // it; the client reads slot 0's amount for that whichever slot is named.
    m.add_method("SetAmountLimit", |lua, this, args: Variadic<Value>| {
        let Some(i) = slot_arg(&args, 1) else { return Ok(()) };
        let limit = match args.first() {
            None | Some(Value::Nil) if is_cash_input(lua, this.0)? => return Ok(()),
            None | Some(Value::Nil) => u64::MAX,
            Some(v) => match number_arg(v) {
                Some(n) => to_amount(n),
                None => match money_arg(v) {
                    Some(m) => m.amount as u64,
                    None => return Err(mlua::Error::runtime("bad argument #2 to 'SetAmountLimit' (Game.Money expected)")),
                },
            },
        };
        if is_cash_input(lua, this.0)? {
            with_cash(lua, this.0, "SetAmountLimit", |c| c.slots[0].limit = limit)?;
            return Ok(());
        }
        with_cash(lua, this.0, "SetAmountLimit", |c| {
            c.slots[i].limit = limit;
            if limit != 0 {
                c.slots[i].amount = c.slots[0].amount.min(limit);
            }
        })?;
        // PROVISIONAL: a window nothing has been set on stays empty.
        if read(lua, this.0, |w| w.cash.as_ref().is_some_and(|c| !c.coins[0].is_empty()))?.unwrap_or(false) {
            refresh_cash_coins(lua, this.0)?;
        }
        Ok(())
    });
    // FUN_140507850.
    m.add_method("GetAmountLimit", |lua, this, args: Variadic<Value>| {
        if is_cash_input(lua, this.0)? {
            let money = with_cash(lua, this.0, "GetAmountLimit", |c| {
                slot_money(&c.slots[0], c.slots[0].limit.min(i64::MAX as u64))
            })?;
            return money.map(|m| lua.pack(m)).transpose().map(|m| m.unwrap_or(Value::Nil));
        }
        let Some(i) = slot_arg(&args, 0) else { return Ok(Value::Nil) };
        let limit = with_cash(lua, this.0, "GetAmountLimit", |c| c.slots[i].limit as f64)?;
        Ok(limit.map_or(Value::Nil, Value::Number))
    });
    // FUN_140506f50: SetMoneySystem(eType, [eAltType], [itemExchange], [eAccountCurrency]) sets slot 0's
    // currency and clears the second amount.
    m.add_method("SetMoneySystem", |lua, this, args: Variadic<Value>| {
        let given = |i: usize| args.get(i).filter(|v| !v.is_nil());
        let m = Money {
            amount: 0,
            money_type: int_arg(args.first()),
            alt_type: int_arg(given(1)),
            exchange_item: given(2).and_then(|v| crate::item::data_id(lua, v)).unwrap_or(0),
            account_currency: int_arg(given(3)),
        };
        let input = is_cash_input(lua, this.0)?;
        with_cash(lua, this.0, "SetMoneySystem", |c| {
            set_currency(&mut c.slots[0], &m);
            if input {
                c.slots[0].amount = 0;
            }
            c.slots[1].amount = 0;
        })?;
        refresh_cash_coins(lua, this.0)
    });
    // FUN_1405070d0: the currency becomes the item (group currency 15 with its id); the second amount clears.
    m.add_method("SetExchangeItem", |lua, this, v: Option<Value>| {
        let item = v.and_then(|v| crate::item::data_id(lua, &v)).unwrap_or(0);
        let m = Money { exchange_item: item, ..Money::new(currency_type::GROUP_CURRENCY) };
        with_cash(lua, this.0, "SetExchangeItem", |c| {
            set_currency(&mut c.slots[0], &m);
            c.slots[1].amount = 0;
        })?;
        refresh_cash_coins(lua, this.0)
    });
    // FUN_1405079b0: GetAMLDocForAmount([nAmount[, bSkipZeroes[, crText[, strFont[, nAlign]]]]]), the markup of an amount
    // in the window's currency; not of its own amount. White, `Default` and right (2; 1 is centred, 0 left) unless given.
    m.add_method("GetAMLDocForAmount", |lua, this, args: Variadic<Value>| {
        let Some(slot) = with_cash(lua, this.0, "GetAMLDocForAmount", |c| c.slots[0])? else { return Ok(None) };
        let amount = optional_number(&args, 0, "GetAMLDocForAmount")?.map_or(0, to_amount);
        let skip = matches!(args.get(1), Some(Value::Boolean(true)));
        let color = args.get(2).and_then(|c| color_arg(lua, c)).unwrap_or(Color::WHITE);
        let align = ALIGN[usize::try_from(optional_int(&args, 4, 2)).unwrap_or(0).min(3)];
        let paragraph = cash_paragraph(lua, &slot_money(&slot, amount), skip, (align, &argb(color), &cash_font(&args, 3)));
        Ok(Some(format!("<Doc>{paragraph}</Doc>")))
    });
    // FUN_140507c60: GetAMLDocForPrice([nAmount1[, eType1[, nAmount2[, eType2[, bGrey[, strFont[, nAlign]]]]]]]), a line for
    // each of two amounts there is, without its zeroes: red where the player has less of the currency, else white, or both
    // grey. Only the first is aligned as asked, the second is on the right.
    m.add_method("GetAMLDocForPrice", |lua, this, args: Variadic<Value>| {
        if with_cash(lua, this.0, "GetAMLDocForPrice", |_| ())?.is_none() {
            return Ok(None);
        }
        let grey = matches!(args.get(4), Some(Value::Boolean(true)));
        let (font, wallet) = (cash_font(&args, 5), crate::unit::units(lua).map(|u| u.wallet()));
        let aligned = ALIGN[usize::try_from(optional_int(&args, 6, 2)).unwrap_or(0).min(3)];
        let mut doc = String::from("<Doc>");
        for (i, align) in [(0, aligned), (2, "Right")] {
            let amount = optional_number(&args, i, "GetAMLDocForPrice")?.map_or(0, to_amount) as i64;
            let currency = optional_int(&args, i + 1, currency_type::CREDITS);
            if amount == 0 {
                continue;
            }
            let short = wallet.as_ref().is_some_and(|w| (w.currency(currency) as i64) < amount);
            let color = if grey { "ffb0b0b0" } else if short { "ffff0000" } else { "ffffffff" };
            // The amount is a 32-bit integer from here on.
            let money = Money { amount: i64::from(amount as i32), ..Money::new(currency) };
            doc += &cash_paragraph(lua, &money, true, (align, color, &font));
        }
        Ok(Some(doc + "</Doc>"))
    });
    // FUN_140508000: the width of slot 0, and of slot 1 when it has an amount, each followed by a spacer unless
    // flag 0x298 bit 0 is set (then only the first is counted). PROVISIONAL: that bit is never set (the form
    // attribute behind it is not known), and the spacer, `(int)(font metric +0x14 + 1.0)`, is taken as the
    // font's space width plus one.
    m.add_method("GetDisplayWidth", |lua, this, ()| {
        let Some((cash, font)) = read(lua, this.0, |w| w.cash.clone().map(|c| (c, w.font.clone())))?.flatten() else {
            let class = read(lua, this.0, |w| w.class.clone())?.unwrap_or_default();
            ui(lua)?.warn_once(&format!("{class}:GetDisplayWidth"));
            return Ok(None);
        };
        let spacer = {
            let ui = ui(lua)?;
            let mut res = ui.res.borrow_mut();
            let def = res.fonts.table.resolve(&font);
            res.fonts.space_width(&def) as i64 + 1
        };
        let mut width = 0;
        for (i, slot) in cash.slots.iter().enumerate() {
            if i > 0 && slot.amount == 0 {
                continue;
            }
            width += cash_amount_width(lua, &slot_money(slot, slot.amount), &font, cash.skip_zeroes)?;
            width += spacer;
        }
        Ok(Some(width as f64))
    });
}

/// Convert anything `IntoLua` (helper for the client's native handler tables).
pub fn to_value(lua: &Lua, v: impl IntoLua) -> mlua::Result<Value> {
    v.into_lua(lua)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiler::ProfilerConfig;
    use crate::LuaRuntime;

    struct Files(HashMap<String, String>);

    impl UiFiles for Files {
        fn read(&self, path: &str) -> Option<Vec<u8>> {
            self.0
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(path))
                .map(|(_, v)| v.as_bytes().to_vec())
        }
        fn list(&self, _dir: &str) -> Vec<String> {
            Vec::new()
        }
    }

    const FORMS: &str = r#"<Forms>
  <Form Class="Window" Name="Main" LAnchorPoint="0" TAnchorPoint="0" RAnchorPoint="0" BAnchorPoint="0"
        LAnchorOffset="10" TAnchorOffset="20" RAnchorOffset="210" BAnchorOffset="120">
    <Control Class="Button" Name="Ok" LAnchorOffset="0" TAnchorOffset="0" RAnchorOffset="50" BAnchorOffset="20">
      <Event Name="ButtonSignal" Function="OnOk"/>
    </Control>
    <Control Class="Window" Name="Inner" LAnchorOffset="0" TAnchorOffset="30" RAnchorOffset="100" BAnchorOffset="60">
      <Control Class="EditBox" Name="Name" LAnchorOffset="0" TAnchorOffset="0" RAnchorOffset="100" BAnchorOffset="20"/>
    </Control>
    <Event Name="EditBoxReturn" Function="OnReturn"/>
    <Event Name="WindowClosed" Function="OnClosed"/>
  </Form>
  <Form Class="Movie" Name="Clip" Movie="Art/First.bk2" Looping="1" LAnchorOffset="0" TAnchorOffset="0" RAnchorOffset="100" BAnchorOffset="60">
    <Event Name="MovieFinished" Function="OnMovieFinished"/>
  </Form>
  <Form Class="Window" Name="Holder">
    <Control Class="Window" Name="Row" Text="row"/>
  </Form>
</Forms>"#;

    fn runtime() -> (LuaRuntime, Rc<RefCell<WindowTree>>) {
        let mut rt = LuaRuntime::with_profiler(ProfilerConfig::default()).unwrap();
        let tree = Rc::new(RefCell::new(WindowTree::new(&["Top", "DefaultStratum"])));
        let res = Rc::new(RefCell::new(UiResources::empty()));
        let files = Files(HashMap::from([("UI/Test/Test.xml".to_owned(), FORMS.to_owned())]));
        rt.attach_ui(Rc::clone(&tree), res, Rc::new(files));
        (rt, tree)
    }

    #[test]
    fn an_addon_s_sprite_sheets_are_read() {
        let mut rt = LuaRuntime::with_profiler(ProfilerConfig::default()).unwrap();
        let tree = Rc::new(RefCell::new(WindowTree::new(&["Top", "DefaultStratum"])));
        let res = Rc::new(RefCell::new(UiResources::empty()));
        let sheet = |name: &str| format!(r#"<Sprites><Sprite Name="{name}"><Frame Texture="a.tga" x5="4" y5="4"/></Sprite></Sprites>"#);
        let forms = FORMS.replacen("<Forms>", r#"<Forms><SpriteFile Name="Own.xml"/><TemplateFile Name="Frames.xml"/>"#, 1);
        let files = [
            ("Plates.xml", forms),
            ("Own.xml", sheet("Bar")),
            ("Icons.xml", sheet("Icon")),
            ("Frames.xml", r#"<WindowTemplates><WindowTemplate Name="Thin" UseMargins="1" LeftMargin="3"/></WindowTemplates>"#.into()),
        ];
        let files = files.map(|(name, xml)| (format!("User/Addons/Plates/{name}"), xml));
        rt.attach_ui(tree, Rc::clone(&res), Rc::new(Files(HashMap::from(files))));
        rt.exec(
            "Test",
            "t.lua",
            br#"
            assert(#{ Apollo.LoadSprites("Plates\\Icons.xml", "Mine") } == 0)
            assert(Apollo.DoesSpriteExist("Mine:Icon") and Apollo.DoesSpriteExist("Icon"))
            Apollo.LoadSprites("Plates\\Icons.xml")
            local path = "User/Addons/Plates/Plates.xml"
            assert(Apollo.LoadForm(XmlDoc.CreateFromFile(path), "Main", nil, {}))
            assert(not Apollo.DoesSpriteExist("Bar"), "a document's files are not read")
            assert(Apollo.LoadForm(path, "Main", nil, {}))
            assert(Apollo.DoesSpriteExist("Own:Bar"))
            "#,
        )
        .unwrap();
        let res = res.borrow();
        assert!(res.sprites.has_sheet("Mine") && res.sprites.has_sheet("") && !res.sprites.has_sheet("Icons"));
        assert_eq!(res.template_margins("Thin")[0], 3.0);
    }

    fn eval_bool(rt: &LuaRuntime, src: &str) -> bool {
        rt.eval("test", src).unwrap().into_iter().next().unwrap().as_boolean().unwrap()
    }

    #[test]
    fn load_form_and_query() {
        let (rt, _tree) = runtime();
        rt.exec(
            "Test",
            "t.lua",
            br#"
            H = {}
            local xml = XmlDoc.CreateFromFile("UI/Test/Test.xml")
            W = Apollo.LoadForm(xml, "Main", nil, H)
            assert(W:GetName() == "Main")
            local l, t, r, b = W:GetAnchorOffsets()
            assert(l == 10 and b == 120)
            assert(W:GetWidth() == 200 and W:GetHeight() == 100)
            local edit = W:FindChild("Name")       -- a grandchild
            assert(edit ~= nil and edit:GetParent():GetName() == "Inner")
            assert(W:FindChild("Ok") == W:FindChild("Ok"))
            local seen = {}; seen[W:FindChild("Ok")] = true
            assert(seen[W:FindChild("Ok")])
            edit:SetText("abc")
            assert(edit:GetText() == "abc")
            W:SetData({ n = 5 })
            assert(W:GetData().n == 5)
            assert(#W:GetChildren() == 2)
            local row = Apollo.LoadForm(xml, "Holder:Row", W, H)
            assert(row:GetText() == "row" and row:GetParent() == W)
            "#,
        )
        .unwrap();
    }

    #[test]
    fn action_bar_content_without_a_shortcut() {
        let (rt, _tree) = runtime();
        rt.exec(
            "Test",
            "t.lua",
            br#"
            local b = Apollo.LoadForm("UI/Test/Test.xml", "Main", nil, {}):FindChild("Ok")
            b:SetContentType("LASBar")
            b:SetContentId(3)
            local c = b:GetContent()
            assert(c.strType == "LASBar" and c.strIcon == "" and c.strText == "" and c.bReady == false)
            assert(c.spell == nil)
            "#,
        )
        .unwrap();
    }

    #[test]
    fn world_tooltip_container() {
        let (rt, _tree) = runtime();
        let t = rt.lua().create_table().unwrap();
        super::add_world_tooltip_natives(rt.lua(), &t).unwrap();
        rt.lua().globals().set("G", t).unwrap();
        rt.exec(
            "Test",
            "t.lua",
            br#"
            assert(G.GetWorldTooltipContainer() == nil)
            local w = Apollo.LoadForm("UI/Test/Test.xml", "Main", nil, {})
            G.SetWorldTooltipContainer(w)
            assert(G.GetWorldTooltipContainer() == w)
            G.SetWorldTooltipContainer(nil)
            assert(G.GetWorldTooltipContainer() == nil)
            "#,
        )
        .unwrap();
    }

    #[test]
    fn events_reach_the_handler() {
        let (rt, tree) = runtime();
        rt.exec(
            "Test",
            "t.lua",
            br#"
            H = { hits = 0 }
            function H:OnOk(wndHandler, wndControl, eButton)
                self.hits = self.hits + 1
                self.button = eButton
                self.same = wndHandler == wndControl
            end
            function H:OnReturn(wndHandler, wndControl, strText)
                self.text = strText
                self.handler = wndHandler:GetName()
                self.control = wndControl:GetName()
            end
            W = Apollo.LoadForm("UI/Test/Test.xml", "Main", nil, H)
            "#,
        )
        .unwrap();
        {
            let mut t = tree.borrow_mut();
            t.layout(&UiResources::empty());
            t.mouse_move(15.0, 25.0);
            t.mouse_button(openstar_ui::MouseButton::Left, true);
            t.mouse_button(openstar_ui::MouseButton::Left, false);
        }
        rt.dispatch_ui_events();
        assert!(eval_bool(&rt, "return H.hits == 1 and H.button == 0 and H.same"));

        {
            let mut t = tree.borrow_mut();
            let edit = t.all_windows().into_iter().find(|id| t.get(*id).unwrap().name == "Name").unwrap();
            t.set_focus(Some(edit));
            t.text_input("hi");
            t.key_down(openstar_ui::Key::Enter);
        }
        rt.dispatch_ui_events();
        // EditBoxReturn bubbles from the edit box to the form's root.
        assert!(eval_bool(
            &rt,
            "return H.text == 'hi' and H.handler == 'Main' and H.control == 'Name'"
        ));
        // SetSel's -1s: the caret at the end (ChatLog's OnWindowGainedFocus), everything, and an end before the start.
        assert!(eval_bool(
            &rt,
            r#"local e = W:FindChild("Name")
            e:SetSel(e:GetText():len(), -1)
            local s = e:GetSel() local a, b = s.cpBegin, s.cpEnd
            e:SetSel(-1)
            local s = e:GetSel() local c, d = s.cpBegin, s.cpEnd
            e:SetSel(1, 0)
            local s = e:GetSel() local f, g = s.cpBegin, s.cpEnd
            return a == 2 and b == 2 and c == 0 and d == 2 and f == 1 and g == 1"#
        ));
    }

    #[test]
    fn edit_box_string_list() {
        let (rt, _tree) = runtime();
        rt.exec(
            "Test",
            "t.lua",
            br#"
            local e = Apollo.LoadForm("UI/Test/Test.xml", "Main", nil, {}):FindChild("Name")
            assert(#e:GetHistoryStrings() == 0)
            e:AddHistoryString("/p hi")
            e:AddHistoryString("yo")
            local t = e:GetHistoryStrings()
            assert(#t == 2 and t[1] == "/p hi" and t[2] == "yo")
            e:ClearHistoryStrings()
            assert(#e:GetHistoryStrings() == 0)
            "#,
        )
        .unwrap();
    }

    #[test]
    fn close_raises_window_closed_only_for_a_shown_window() {
        let (rt, _tree) = runtime();
        rt.exec(
            "Test",
            "t.lua",
            br#"
            H = { closed = 0 }
            -- As the housing addons do: the handler closes the (now hidden) window again.
            function H:OnClosed(wndHandler, wndControl)
                self.closed = self.closed + 1
                W:Close()
            end
            W = Apollo.LoadForm("UI/Test/Test.xml", "Main", nil, H)
            W:Close()
            "#,
        )
        .unwrap();
        rt.dispatch_ui_events();
        rt.dispatch_ui_events();
        assert!(eval_bool(&rt, "return H.closed == 1 and not W:IsShown()"));
        // A shown child of a hidden window is not visible, so closing it does nothing either.
        assert!(eval_bool(&rt, "local i = W:FindChild('Inner') i:Close() return i:IsShown()"));
    }

    #[test]
    fn destroy_invalidates_handles() {
        let (rt, _tree) = runtime();
        let ok = eval_bool(
            &rt,
            r#"
            local w = Apollo.LoadForm("UI/Test/Test.xml", "Main", nil, {})
            local ok = w:FindChild("Ok")
            w:Destroy()
            return not w:IsValid() and not ok:IsValid() and w:GetName() == nil
            "#,
        );
        assert!(ok);
    }

    #[test]
    fn doc_loaded_callback_and_locations() {
        let (rt, tree) = runtime();
        rt.exec(
            "Test",
            "t.lua",
            br#"
            A = {}
            function A:OnDocLoaded() self.loaded = self.xml:IsLoaded() end
            A.xml = XmlDoc.CreateFromFile("UI/Test/Test.xml")
            A.xml:RegisterCallback("OnDocLoaded", A)
            W = Apollo.LoadForm(A.xml, "Main", "Top", A)
            local loc = WindowLocation.new({ fPoints = {0, 0, 0, 0}, nOffsets = {0, 0, 100, 50} })
            W:TransitionMove(loc, 1.0)
            "#,
        )
        .unwrap();
        rt.dispatch_ui_events();
        assert!(eval_bool(&rt, "return A.loaded == true"));
        tree.borrow_mut().advance(0.5);
        assert!(eval_bool(&rt, "local l, t, r, b = W:GetAnchorOffsets() return l == 5 and r == 155"));
        // On its way: where it goes, and where it is.
        assert!(eval_bool(
            &rt,
            "return W:GetLocation():ToTable().nOffsets[3] == 100 and W:GetTransLocation():ToTable().nOffsets[3] == 155"
        ));
        tree.borrow_mut().advance(1.0);
        assert!(eval_bool(
            &rt,
            "return W:GetLocation():ToTable().nOffsets[4] == 50 and W:GetTransLocation():ToTable().nOffsets[3] == 100"
        ));
    }

    #[test]
    fn document_callbacks_run_before_the_queued_world_events() {
        use openstar_wire::{AnyMessage, ChatChannelId, ChatChannelJoined};
        let (mut rt, _tree) = runtime();
        let row = crate::chat::ChatChannelRow { id: 9, flags: 0x68c, name: "Zone".into(), ..Default::default() };
        let units = Rc::new(crate::Units::new(openstar_rules::Formulas::from_rows([])).with_chat_channels(vec![row]));
        rt.attach_units(Rc::clone(&units));
        // As ChatLog does: the `ChatJoin` handler is registered once the document is ready.
        rt.exec(
            "Test",
            "t.lua",
            br#"
            A = { joins = 0 }
            function A:OnDocumentReady() Apollo.RegisterEventHandler("ChatJoin", "OnChatJoin", self) end
            function A:OnChatJoin(channel) self.joins = self.joins + 1 end
            A.xml = XmlDoc.CreateFromFile("UI/Test/Test.xml")
            A.xml:RegisterCallback("OnDocumentReady", A)
            "#,
        )
        .unwrap();
        // The channel was joined while the addons loaded.
        let joined = ChatChannelJoined { channel: ChatChannelId { r#type: 9, id: 1 }, ..Default::default() };
        units.apply(&AnyMessage::ChatChannelJoined(joined));
        assert_eq!(rt.fire_unit_events(), 1);
        assert!(eval_bool(&rt, "return A.joins == 1"));
    }

    #[test]
    fn a_login_s_own_events_come_before_the_documents() {
        use openstar_wire::{AnyMessage, ChatChannelId, ChatChannelJoined, QuestInit};
        let (mut rt, _tree) = runtime();
        let row = crate::chat::ChatChannelRow { id: 9, flags: 0x68c, name: "Zone".into(), ..Default::default() };
        let units = Rc::new(crate::Units::new(openstar_rules::Formulas::from_rows([])).with_chat_channels(vec![row]));
        rt.attach_units(Rc::clone(&units));
        let info = Rc::new(crate::GameInfo::default());
        rt.register(crate::GameLib::new(Rc::clone(&info))).unwrap();
        rt.exec(
            "Test",
            "t.lua",
            br#"
            require "GameLib"
            A = { log = "" }
            function A:OnDocumentReady()
                self.log = self.log .. "ready:" .. tostring(GameLib.IsCharacterLoaded()) .. " "
                Apollo.RegisterEventHandler("QuestInit", "OnQuestInit", self)
                Apollo.RegisterEventHandler("ChatJoin", "OnChatJoin", self)
            end
            function A:OnQuestInit() self.log = self.log .. "init " end
            function A:OnChatJoin() self.log = self.log .. "join" end
            A.xml = XmlDoc.CreateFromFile("UI/Test/Test.xml")
            A.xml:RegisterCallback("OnDocumentReady", A)
            "#,
        )
        .unwrap();
        // All in one frame: the quest log that came with the 0x00AD, then what the server answers the client with.
        units.apply(&AnyMessage::QuestInit(QuestInit::default()));
        units.entered_world();
        info.loaded.set(true);
        let joined = ChatChannelJoined { channel: ChatChannelId { r#type: 9, id: 1 }, ..Default::default() };
        units.apply(&AnyMessage::ChatChannelJoined(joined));
        rt.fire_unit_events();
        assert!(eval_bool(&rt, "return A.log == 'ready:false join'"));
        assert!(info.loaded.get());
    }

    #[test]
    fn a_movie_window_plays_what_it_is_given() {
        let (rt, tree) = runtime();
        rt.exec(
            "Test",
            "t.lua",
            br#"
            M = {}
            function M:OnMovieFinished(wndHandler, wndControl, strMovie) M.done = strMovie end
            w = Apollo.LoadForm("UI/Test/Test.xml", "Clip", nil, M)
            assert(w:IsPlaying(), "a form plays the movie it names")
            w:Finish()
            assert(not w:IsPlaying())
            w:SetMovie("Art\\Second.bk2")
            w:SetLooping(false)
            w:SetHoldLastFrame(true)
            w:SetAudioTrack("2")
            w:SetDefaultLanguageAudioTrack(nil)
            w:SetMaintainAspectRatio(false)
            w:SetMask("UI\\Mask.tex")
            w:SetOverlay("UI\\Over.tex")
            w:SetExpectedMovieWidth(200)
            assert(not w:IsPlaying())
            w:Play()
            w:Pause()
            assert(w:IsPlaying())
            local other = Apollo.LoadForm("UI/Test/Test.xml", "Main", nil, {})
            other:Play()
            assert(other:IsPlaying() == false)
            "#,
        )
        .unwrap();
        let (id, m) = tree.borrow().movies().map(|(id, m)| (id, m.clone())).next().unwrap();
        assert_eq!((m.start.movie.as_str(), m.start.audio_track.as_str()), ("Art\\Second.bk2", "2"));
        assert!(!m.start.looping && m.start.hold_last_frame && !m.start.default_language_track && !m.keep_aspect && m.paused);
        assert_eq!((m.mask.as_str(), m.overlay.as_str(), m.expected), ("UI\\Mask.tex", "UI\\Over.tex", (144, 200)));
        tree.borrow_mut().movie_finished(id, m.start.generation);
        rt.dispatch_ui_events();
        assert!(eval_bool(&rt, "return M.done == 'Art\\\\Second.bk2' and not w:IsPlaying()"));
    }

    #[test]
    fn unmodelled_methods_are_noops_and_unknown_ones_fail() {
        let (rt, _tree) = runtime();
        rt.exec(
            "Test",
            "t.lua",
            br#"
            local w = Apollo.LoadForm("UI/Test/Test.xml", "Main", nil, {})
            assert(w:SetQuality('') == nil)                -- CostumeWindow
            assert(not pcall(function() w:NoSuchMethod() end))
            local Window = require "Window"
            assert(Window.is(w) and not Window.is({}) and not Window.is(w:FindChild('Ok')))
            assert(Window.CodeEnumArrangeOrigin.Middle == 1)
            "#,
        )
        .unwrap();
    }

    #[test]
    fn radio_groups() {
        let (rt, _tree) = runtime();
        rt.exec(
            "Test",
            "t.lua",
            br#"
            local w = Apollo.LoadForm("UI/Test/Test.xml", "Main", nil, {})
            assert(w:GetRadioSel("G") == 0)
            "#,
        )
        .unwrap();
    }
}
