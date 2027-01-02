//! `OpenstarControllerLib`: the controller's settings and bindings, for an addon that shows and changes them.
//!
//! **DELIBERATE DEVIATION**: the client has no controllers, and no such library (`docs/CONTROLLER.md`). The library is
//! described for addon authors in `docs/CONTROLLER_ADDON.md`; keep the two in step.
//!
//! The natives read the [`ControllerState`] the client gives each time it changes, and queue [`ControllerRequest`]s that it
//! takes the next frame. It answers with `OpenstarControllerChanged`, and a capture with `OpenstarControllerCaptured`.

use std::cell::{Cell, RefCell};
use std::sync::Arc;

use mlua::{Lua, Table, Value as LuaValue};

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// The action of [`ControllerState::bindings`] that is not in `InputAction.tbl`.
const CURSOR_MODE: &str = "CursorMode";

/// The button that is held for the second action of each of the others.
pub const LAYER: &str = "LB";

/// The buttons an action can have, each alone or after `LB+`.
pub const BUTTONS: [&str; 15] =
    ["A", "B", "X", "Y", "RB", "LT", "RT", "L3", "R3", "View", "Menu", "Up", "Down", "Left", "Right"];

/// Whose buttons there are pictures of: the sprites' names begin so, and the setting `glyphs` takes them too.
pub const FAMILIES: [&str; 3] = ["xbox", "playstation", "steamdeck"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Bool,
    Number(f64, f64),
    Choice(&'static [&'static str]),
}

/// What the crosshair does for targeting, the setting `crosshair_target`: nothing, the unit under it is what a button for the
/// nearest enemy and an attack take, or it is the target at once.
pub const CROSSHAIR_TARGET: [&str; 3] = ["off", "button", "auto"];

/// Every setting but the bindings, in the order an addon is to show them.
pub const SETTINGS: [(&str, Kind); 18] = [
    ("enabled", Kind::Bool),
    ("glyphs", Kind::Choice(&["auto", "xbox", "playstation", "steamdeck"])),
    ("dead_zone_left", Kind::Number(0.0, 0.9)),
    ("dead_zone_right", Kind::Number(0.0, 0.9)),
    ("trigger_point", Kind::Number(0.05, 0.95)),
    ("walk_below", Kind::Number(0.0, 1.0)),
    ("turn_speed_x", Kind::Number(10.0, 1000.0)),
    ("turn_speed_y", Kind::Number(10.0, 1000.0)),
    ("turn_curve", Kind::Number(0.2, 5.0)),
    ("invert_y", Kind::Bool),
    ("aim_speed", Kind::Number(1.0, 100.0)),
    ("cursor_speed", Kind::Number(0.1, 10.0)),
    ("cursor_slow", Kind::Number(0.1, 1.0)),
    ("scroll_speed", Kind::Number(1.0, 100.0)),
    ("target_cone", Kind::Number(10.0, 360.0)),
    ("target_range", Kind::Number(1.0, crate::targeting::TAB_RANGE as f64)),
    ("auto_target", Kind::Bool),
    ("crosshair_target", Kind::Choice(&CROSSHAIR_TARGET)),
];

#[derive(Debug, Clone, PartialEq)]
pub enum Setting {
    Bool(bool),
    Number(f64),
    Text(String),
}

/// What the client has in effect.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ControllerState {
    /// The values of [`SETTINGS`], in its order, and those a reset gives.
    pub settings: Vec<Setting>,
    pub defaults: Vec<Setting>,
    /// Action and buttons (`LB+Up`), by the action's name.
    pub bindings: Vec<(String, String)>,
    /// Whose buttons are shown, of [`FAMILIES`].
    pub family: &'static str,
    /// The controller was used last, not the keyboard or the mouse.
    pub active: bool,
    pub connected: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ControllerRequest {
    Set(&'static str, Setting),
    /// An action and its buttons, or `None` to leave it without.
    Bind(String, Option<String>),
    Reset,
    Capture(bool),
}

/// The library's side of [`Units`].
#[derive(Debug, Default)]
pub struct ControllerLink {
    state: RefCell<Arc<ControllerState>>,
    asked: RefCell<Vec<ControllerRequest>>,
    /// Where an addon has its crosshair, as shares of the screen's width and height; `None` while it shows none.
    crosshair: Cell<Option<(f32, f32)>>,
    /// The unit under it, 0 for none.
    crosshair_over: Cell<u32>,
}

impl Units {
    /// What is in effect now; the same `Arc` while nothing changed.
    pub fn set_controller_state(&self, state: &Arc<ControllerState>) {
        let was = self.controller.state.replace(Arc::clone(state));
        if !Arc::ptr_eq(&was, state) && was != *state {
            self.fire("OpenstarControllerChanged", Vec::new());
        }
    }

    pub fn take_controller_requests(&self) -> Vec<ControllerRequest> {
        self.controller.asked.take()
    }

    /// A capture ended, with the buttons pressed or with none.
    pub fn controller_captured(&self, buttons: Option<String>) {
        self.fire("OpenstarControllerCaptured", vec![buttons.map_or(EventArg::Nil, EventArg::Str)]);
    }

    /// Where the crosshair is, as shares of the screen's width and height.
    pub fn crosshair(&self) -> Option<(f32, f32)> {
        self.controller.crosshair.get()
    }

    /// The unit under the crosshair, 0 for none.
    pub fn crosshair_over(&self) -> u32 {
        let unit = self.controller.crosshair_over.get();
        if self.get(unit).is_some() { unit } else { 0 }
    }

    pub fn set_crosshair_over(&self, unit: u32) {
        self.controller.crosshair_over.set(unit);
    }

    /// `action` as the table spells it, if a button can be bound to it.
    fn controller_action(&self, action: &str) -> Option<String> {
        let listed = self.key_bindings.list.iter().map(|a| a.name.as_str()).chain([CURSOR_MODE]);
        listed.into_iter().find(|n| n.eq_ignore_ascii_case(action.trim())).map(str::to_owned)
    }
}

/// `text` as the settings file has it (`LB+Up`), if it names buttons an action can have.
pub fn buttons(text: &str) -> Option<String> {
    let (layer, name) = match text.split_once('+') {
        Some((with, name)) if with.trim().eq_ignore_ascii_case(LAYER) => (true, name),
        Some(_) => return None,
        None => (false, text),
    };
    let name = BUTTONS.iter().find(|b| b.eq_ignore_ascii_case(name.trim()))?;
    Some(if layer { format!("{LAYER}+{name}") } else { (*name).to_owned() })
}

/// The value `v` is for a setting of `kind`, a number brought within its bounds.
fn setting_of(kind: Kind, v: &LuaValue) -> Option<Setting> {
    match (kind, v) {
        (Kind::Bool, LuaValue::Boolean(b)) => Some(Setting::Bool(*b)),
        (Kind::Number(least, most), LuaValue::Integer(n)) => Some(Setting::Number((*n as f64).clamp(least, most))),
        (Kind::Number(least, most), LuaValue::Number(n)) if n.is_finite() => Some(Setting::Number(n.clamp(least, most))),
        (Kind::Choice(of), LuaValue::String(s)) => {
            let s = s.to_str().ok()?;
            of.iter().find(|c| c.eq_ignore_ascii_case(&s)).map(|c| Setting::Text((*c).into()))
        }
        _ => None,
    }
}

fn to_lua(lua: &Lua, v: &Setting) -> mlua::Result<LuaValue> {
    Ok(match v {
        Setting::Bool(b) => LuaValue::Boolean(*b),
        Setting::Number(n) => LuaValue::Number(*n),
        Setting::Text(s) => LuaValue::String(lua.create_string(s)?),
    })
}

fn state(lua: &Lua) -> Arc<ControllerState> {
    units(lua).map(|u| Arc::clone(&u.controller.state.borrow())).unwrap_or_default()
}

fn ask(lua: &Lua, request: ControllerRequest) -> bool {
    units(lua).map(|u| u.controller.asked.borrow_mut().push(request)).is_some()
}

/// The sprites of `buttons` for `family`, in the order they are held.
fn sprites(lua: &Lua, family: &str, text: &str) -> mlua::Result<Table> {
    lua.create_sequence_from(text.split('+').map(|b| format!("OpenstarPad:{family}_{b}")))
}

fn get_settings(lua: &Lua, _: mlua::MultiValue) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    for ((name, _), v) in SETTINGS.iter().zip(&state(lua).settings) {
        t.set(*name, to_lua(lua, v)?)?;
    }
    Ok(t)
}

fn get_setting_info(lua: &Lua, _: mlua::MultiValue) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let state = state(lua);
    for (i, (name, kind)) in SETTINGS.iter().enumerate() {
        let t = lua.create_table()?;
        t.set("strName", *name)?;
        match kind {
            Kind::Bool => t.set("strType", "boolean")?,
            Kind::Number(least, most) => {
                t.set("strType", "number")?;
                t.set("nMin", *least)?;
                t.set("nMax", *most)?;
            }
            Kind::Choice(of) => {
                t.set("strType", "choice")?;
                t.set("arChoices", lua.create_sequence_from(of.iter().copied())?)?;
            }
        }
        if let Some(v) = state.defaults.get(i) {
            t.set("default", to_lua(lua, v)?)?;
        }
        out.raw_push(t)?;
    }
    Ok(out)
}

fn set_setting(lua: &Lua, (name, value): (String, LuaValue)) -> mlua::Result<bool> {
    let Some((name, kind)) = SETTINGS.iter().find(|s| s.0 == name) else { return Ok(false) };
    Ok(setting_of(*kind, &value).is_some_and(|v| ask(lua, ControllerRequest::Set(name, v))))
}

fn get_bindings(lua: &Lua, _: mlua::MultiValue) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let state = state(lua);
    for (action, text) in &state.bindings {
        let t = lua.create_table()?;
        t.set("strAction", action.as_str())?;
        t.set("strButtons", text.as_str())?;
        t.set("arSprites", sprites(lua, state.family, text)?)?;
        out.raw_push(t)?;
    }
    Ok(out)
}

/// The actions the Keybind window lists (not categories 1 and 9), the bound ones whatever their category, Escape, which has no
/// button at first, and cursor mode.
fn get_actions(lua: &Lua, _: mlua::MultiValue) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(out) };
    let state = state(lua);
    let bound = |name: &str| state.bindings.iter().any(|b| b.0.eq_ignore_ascii_case(name));
    for a in u.key_bindings.list.iter().filter(|a| !matches!(a.category, 1 | 9) || a.name == "Escape" || bound(&a.name)) {
        let t = lua.create_table()?;
        t.set("strAction", a.name.as_str())?;
        t.set("strActionLocalized", a.localized.as_str())?;
        t.set("idCategory", a.category)?;
        t.set("nDisplayIndex", a.display_index)?;
        out.raw_push(t)?;
    }
    let t = lua.create_table()?;
    t.set("strAction", CURSOR_MODE)?;
    t.set("strActionLocalized", "Cursor Mode")?;
    t.set("idCategory", 0)?;
    t.set("nDisplayIndex", 0)?;
    out.raw_push(t)?;
    Ok(out)
}

/// `SetBinding(strAction, strButtons)`: whether it was taken, and the other action that had the buttons and is now without.
fn set_binding(lua: &Lua, (action, text): (String, Option<String>)) -> mlua::Result<(bool, Option<String>)> {
    let Some(action) = units(lua).and_then(|u| u.controller_action(&action)) else { return Ok((false, None)) };
    let text = text.filter(|t| !t.trim().is_empty());
    let chord = text.as_deref().and_then(buttons);
    if text.is_some() && chord.is_none() {
        return Ok((false, None));
    }
    let state = state(lua);
    let had = state.bindings.iter().find(|b| Some(&b.1) == chord.as_ref() && !b.0.eq_ignore_ascii_case(&action));
    Ok((ask(lua, ControllerRequest::Bind(action, chord)), had.map(|b| b.0.clone())))
}

fn get_sprites(lua: &Lua, (text, family): (String, Option<String>)) -> mlua::Result<Option<Table>> {
    let state = state(lua);
    let family = match &family {
        Some(name) => FAMILIES.iter().find(|f| f.eq_ignore_ascii_case(name)).copied(),
        None => Some(state.family),
    };
    // The layer alone has a picture, though no action can have it.
    let text = if text.trim().eq_ignore_ascii_case(LAYER) { Some(LAYER.into()) } else { buttons(&text) };
    family.zip(text).map(|(f, t)| sprites(lua, f, &t)).transpose()
}

/// `SetCrosshair(fX, fY)`: where the addon's crosshair is, or with nothing that it shows none.
fn set_crosshair(lua: &Lua, (x, y): (Option<f32>, Option<f32>)) -> mlua::Result<()> {
    let at = x.zip(y).filter(|(x, y)| (0.0..=1.0).contains(x) && (0.0..=1.0).contains(y));
    if let Some(u) = units(lua) {
        u.controller.crosshair.set(at);
    }
    Ok(())
}

/// `OpenstarControllerLib`.
#[derive(Default)]
pub struct ControllerLib;

impl ApiModule for ControllerLib {
    fn name(&self) -> &'static str {
        "OpenstarControllerLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        // The crosshair went with the addons that were there before.
        set_crosshair(lua, (None, None))?;
        let t = lua.create_table()?;
        t.set("SetCrosshair", lua.create_function(set_crosshair)?)?;
        t.set("GetSettings", lua.create_function(get_settings)?)?;
        t.set("GetSettingInfo", lua.create_function(get_setting_info)?)?;
        t.set("SetSetting", lua.create_function(set_setting)?)?;
        t.set("GetBindings", lua.create_function(get_bindings)?)?;
        t.set("GetActions", lua.create_function(get_actions)?)?;
        t.set("SetBinding", lua.create_function(set_binding)?)?;
        t.set("ResetToDefaults", lua.create_function(|lua, ()| Ok(ask(lua, ControllerRequest::Reset)))?)?;
        t.set("StartCapture", lua.create_function(|lua, ()| Ok(ask(lua, ControllerRequest::Capture(true))))?)?;
        t.set("StopCapture", lua.create_function(|lua, ()| Ok(ask(lua, ControllerRequest::Capture(false))))?)?;
        t.set("GetSprites", lua.create_function(get_sprites)?)?;
        t.set("GetFamily", lua.create_function(|lua, ()| Ok(state(lua).family))?)?;
        t.set("IsActive", lua.create_function(|lua, ()| Ok(state(lua).active))?)?;
        t.set("IsConnected", lua.create_function(|lua, ()| Ok(state(lua).connected))?)?;
        Ok(t)
    }
}
