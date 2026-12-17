//! The Options screen's environment (FUN_140042520): its own Lua state and window tree, built once at client
//! startup (`FUN_14000b690`, the call at `0x14000d1a1`), which persists across worlds and reaches the current one
//! (`DAT_140c65898`) when it needs it. It loads one addon, `ProtectedAddons/Options` (`FUN_1401395d0(mgr,
//! L"ProtectedAddons", L"Options", 1, 2)` then `FUN_140139ae0`), whose toc.xml marks it `OptionsScreen="1"`, under an
//! addon manager of API version 0, and draws in the strata `OptionsDialogs` and `DefaultStratum`
//! ([`OPTIONS_STRATA`]).
//!
//! Besides the base libraries it has the 35 globals of `PTR_s_CallConfigure_140c567e0` ([`install`]), most of
//! which act on the in-game addon manager (world `+0x7340`, `+0x9c0`) through an [`AddonManager`], the
//! `OptionsScreen` enums, and an `AlienFxLib` of its own with `HasDevice`. **PROVISIONAL**: the `DemoSummary` window
//! class (FUN_140513c50), `AccountItemLib`'s enums (FUN_1404e7f60) and the two libraries FUN_1405271c0 and
//! FUN_1405379e0 also registered there are not.
//!
//! What the natives ask of the host (close the screen, reload the UI, camp, ...) is queued on the [`OptionsLink`] the
//! host and the environment share, as [`OptionsRequest`]s.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use mlua::{Function, Lua, MultiValue, Table, Value};

use crate::addon::{default_load, load_condition, load_level, load_type, LoadContext, LoadFacts};
use crate::host::{addon_status, host, AddonRecord, CVar, Host};
use crate::module::ApiModule;
use crate::runtime::LuaRuntime;

/// The Options screen's strata, in the order FUN_140042520 creates them.
pub const OPTIONS_STRATA: &[&str] = &["OptionsDialogs", "DefaultStratum"];

/// The Options addon's folder.
pub const OPTIONS_ADDON: &str = "UI/ProtectedAddons/Options";

/// The in-game addon manager as the Options screen sees it: the in-game environment's records, its load context and
/// the unit store (for `IsInCombat`).
#[derive(Clone)]
pub struct AddonManager {
    host: Rc<Host>,
    units: Option<Rc<crate::unit::Units>>,
}

impl AddonManager {
    pub(crate) fn new(host: Rc<Host>, units: Option<Rc<crate::unit::Units>>) -> AddonManager {
        AddonManager { host, units }
    }

    /// The context the in-game addons were loaded for, or one of the in-game API version with no account.
    fn context(&self) -> LoadContext {
        self.host.load_context.borrow().clone().unwrap_or(LoadContext {
            api_version: crate::addon::INGAME_API_VERSION,
            ..LoadContext::default()
        })
    }

    /// The index of the addon named `name` (FUN_14013a630: its toc.xml `Name`, compared exactly).
    fn find(&self, name: &str) -> Option<usize> {
        self.host.addons.borrow().iter().position(|a| a.name == name)
    }

    /// The addons `GetAddons` and `DoAddonsHaveErrors` list: every record but the options-screen, front-end and
    /// external-tool ones (FUN_140137390 on their toc.xml attributes).
    fn listed(a: &AddonRecord) -> bool {
        !(a.toc.options_screen || a.toc.front_end_screen || a.toc.external_tool)
    }

    /// The addons the running user addons replace (FUN_1400437c0): for each user addon whose load condition is Yes,
    /// or not No and whose own rule ([`default_load`]) loads it at the manager's API version, the names in its
    /// toc.xml `ReplaceAddon`s. The client caches the set and rebuilds it after each change the screen makes; it is
    /// rebuilt on each use here, which answers the same.
    pub fn replaced(&self) -> HashSet<String> {
        let ctx = self.context();
        let mut out = HashSet::new();
        for a in self.host.addons.borrow().iter().filter(|a| !a.carbine) {
            let facts = facts(a);
            let cond = load_condition(&facts, &ctx);
            if cond == load_type::YES || (cond != load_type::NO && default_load(&facts, &ctx)) {
                out.extend(a.toc.replaces.iter().cloned());
            }
        }
        out
    }

    /// `WillAddonLoad(name)` (FUN_140043a20): whether the addon would load as the settings stand: its load condition
    /// when Yes, else for one not No its own rule at the manager's API version (16); then false for a Carbine addon
    /// a user addon replaces ([`replaced`](Self::replaced)). False for an unknown name.
    pub fn will_load(&self, name: &str) -> bool {
        let Some(i) = self.find(name) else { return false };
        let ctx = self.context();
        let addons = self.host.addons.borrow();
        let a = &addons[i];
        let facts = facts(a);
        let load = match load_condition(&facts, &ctx) {
            load_type::YES => true,
            load_type::NO => false,
            _ => default_load(&facts, &ctx),
        };
        let carbine = a.carbine;
        drop(addons);
        load && !(carbine && self.replaced().contains(name))
    }

    /// The load type at `level` (`OptionsScreen.CodeEnumLoadLevel`) as `arLoadConditions` gives it (FUN_1400430b0):
    /// at Machine whether the addon's own rule loads it with no version check (0 or 1), at the others the condition
    /// under that level's key, Default (2) when there is none.
    fn load_conditions(&self, a: &AddonRecord) -> [i32; 4] {
        let ctx = self.context();
        let machine = i32::from(default_load(&facts(a), &LoadContext::default()));
        let at = |level| {
            let key = crate::addon::condition_key(&ctx, level);
            a.conditions.iter().find(|(k, _)| *k == key).map_or(load_type::DEFAULT, |&(_, v)| v)
        };
        [machine, at(load_level::ACCOUNT), at(load_level::REALM), at(load_level::CHARACTER)]
    }

    /// `SetAddonLoadCondition(name, level, value)` (FUN_1400435d0): the record's `LoadOnStart` at Machine, else
    /// its condition under the level's key, replaced or added. Levels outside 1..4 do nothing.
    pub fn set_load_condition(&self, name: &str, level: i32, value: i32) {
        if !(load_level::MACHINE..=load_level::CHARACTER).contains(&level) {
            return;
        }
        let Some(i) = self.find(name) else { return };
        let ctx = self.context();
        let mut addons = self.host.addons.borrow_mut();
        let a = &mut addons[i];
        if level == load_level::MACHINE {
            a.load_on_start = value;
            return;
        }
        let key = crate::addon::condition_key(&ctx, level);
        match a.conditions.iter_mut().find(|(k, _)| *k == key) {
            Some(c) => c.1 = value,
            None => a.conditions.push((key, value)),
        }
    }

    /// `SetAddonIgnoreVersion(name, b)` (FUN_140043ec0): the record's `+0x110`.
    pub fn set_ignore_version(&self, name: &str, ignore: bool) {
        if let Some(i) = self.find(name) {
            self.host.addons.borrow_mut()[i].ignore_version = ignore;
        }
    }

    /// `ResetToDefaultAddons`'s settings (FUN_1400440c0): every user addon set to No at the Character level and to
    /// heed its API version, every Carbine addon to Default at the Character level.
    pub fn reset_to_defaults(&self) {
        let names: Vec<(String, bool)> = self.host.addons.borrow().iter().map(|a| (a.name.clone(), a.carbine)).collect();
        for (name, carbine) in names {
            if carbine {
                self.set_load_condition(&name, load_level::CHARACTER, load_type::DEFAULT);
            } else {
                self.set_load_condition(&name, load_level::CHARACTER, load_type::NO);
                self.set_ignore_version(&name, false);
            }
        }
    }

    /// `DoAddonsHaveErrors` (0x140044a70): whether a listed addon is ParsingError (3), Suspended (5),
    /// RunningWithError (6) or RunningWithDeprecation (7).
    pub fn have_errors(&self) -> bool {
        self.host.addons.borrow().iter().filter(|a| Self::listed(a)).any(|a| {
            let s = a.status_code();
            s == addon_status::PARSING_ERROR
                || (addon_status::SUSPENDED..=addon_status::RUNNING_WITH_DEPRECATION).contains(&s)
        })
    }

    /// The local player is in combat (`IsInCombat`, 0x140044840: the player unit's `+0x2ac`).
    fn in_combat(&self) -> bool {
        let Some(units) = &self.units else { return false };
        units.player().and_then(|p| units.get(p)).is_some_and(|u| u.in_combat)
    }

    /// The info table of `a` for `lua` (FUN_1400430b0): `Apollo.GetAddonInfo`'s plus `arLoadConditions`.
    fn info(&self, lua: &Lua, a: &AddonRecord) -> mlua::Result<Table> {
        let t = crate::apollo::addon_info_table(lua, &self.host, a)?;
        t.set("arLoadConditions", self.load_conditions(a).to_vec())?;
        Ok(t)
    }

    /// The API version the in-game manager loads at, and the [`crate::addon::IGNORE_API_VERSION_CVAR`] threshold.
    fn version_and_threshold(&self) -> (i64, i64) {
        let threshold = match self.host.cvars.borrow().get(crate::addon::IGNORE_API_VERSION_CVAR) {
            Some(CVar::Number(n)) => *n as i64,
            _ => 0,
        };
        (self.context().api_version, threshold)
    }

    fn set_threshold(&self, value: i64) {
        self.host.cvars.borrow_mut().insert(crate::addon::IGNORE_API_VERSION_CVAR.to_owned(), CVar::Number(value as f64));
    }
}

fn facts(a: &AddonRecord) -> LoadFacts<'_> {
    LoadFacts {
        toc: &a.toc,
        carbine: a.carbine,
        load_on_start: a.load_on_start,
        ignore_version: a.ignore_version,
        conditions: &a.conditions,
    }
}

/// What the Options screen asks of the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OptionsRequest {
    /// `ReloadUI` (FUN_1400446d0), and `ResetToDefaultAddons` after its changes: write `Addons.xml` and reload the
    /// in-game UI.
    ReloadUi,
    /// `Camp` (0x14050c3d0, FUN_1404da940) and `RequestCamp` in a world (the exit manager's `+0x18`).
    Camp,
    /// `ExitGame` in a world (the exit manager's `+0x20`).
    ExitGame,
    /// `RequestCamp` / `ExitGame` with no world: `PostQuitMessage(0)`.
    Quit,
    /// `OpenStore` (FUN_1403fa490(world, 0)).
    OpenStore,
    /// `OpenFortunes` (FUN_1403fa280).
    OpenFortunes,
    /// `ShowStuckUI` (0x140044890): fire `ToggleStuckWindow` in the in-game environment.
    ShowStuckUi,
    /// `CallConfigure(name)` (0x140043c90): the addon to configure, stored at the manager's `+0xe60` for the
    /// in-game side. **PROVISIONAL**: that consumer is not traced; the host calls the addon's `OnConfigure`.
    Configure(String),
}

/// A display mode `EnumerateDisplayModes` lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplayMode {
    pub width: u32,
    pub height: u32,
    pub refresh: u32,
    pub current: bool,
}

/// The state the host and the Options environment share: whether the screen is linked (shown), the world it acts
/// on, the queued requests, and what the host provides (display modes, the user addon folder's reset).
#[derive(Default)]
pub struct OptionsLink {
    world: RefCell<Option<AddonManager>>,
    visible: Cell<bool>,
    requests: RefCell<Vec<OptionsRequest>>,
    display_modes: RefCell<Vec<DisplayMode>>,
    /// `InvokeOptionsScreen` was called in game.
    open_requested: Cell<bool>,
    /// Renames the user `Addons` folder aside (`ResetToDefaultAddons`), returning whether it did.
    reset_user_addons: RefCell<Option<Box<dyn Fn() -> bool>>>,
}

impl OptionsLink {
    pub fn new() -> Rc<OptionsLink> {
        Rc::new(OptionsLink::default())
    }

    /// The world the screen acts on (the in-game environment's manager), or `None` outside the world.
    pub fn set_world(&self, manager: Option<AddonManager>) {
        *self.world.borrow_mut() = manager;
    }

    pub fn in_world(&self) -> bool {
        self.world.borrow().is_some()
    }

    fn world(&self) -> Option<AddonManager> {
        self.world.borrow().clone()
    }

    /// Whether the screen is linked, i.e. shown and taking input (`DAT_140c63620 + 0x18`).
    pub fn visible(&self) -> bool {
        self.visible.get()
    }

    pub(crate) fn set_visible(&self, v: bool) {
        self.visible.set(v);
    }

    pub fn take_requests(&self) -> Vec<OptionsRequest> {
        std::mem::take(&mut *self.requests.borrow_mut())
    }

    fn request(&self, r: OptionsRequest) {
        self.requests.borrow_mut().push(r);
    }

    pub fn set_display_modes(&self, modes: Vec<DisplayMode>) {
        *self.display_modes.borrow_mut() = modes;
    }

    /// Whether `InvokeOptionsScreen` was called since the last call, clearing it.
    pub fn take_open(&self) -> bool {
        self.open_requested.replace(false)
    }

    pub fn set_reset_user_addons(&self, f: impl Fn() -> bool + 'static) {
        *self.reset_user_addons.borrow_mut() = Some(Box::new(f));
    }
}

fn link(lua: &Lua) -> Rc<OptionsLink> {
    lua.app_data_ref::<Rc<OptionsLink>>().map(|l| Rc::clone(&l)).expect("Options link installed")
}

/// Open the screen (FUN_140016560 / FUN_1400166a0): link it and fire `event` (`OpenOptions` or `OpenAddons`) in
/// the Options environment.
pub fn open(rt: &LuaRuntime, event: &str) {
    let lua = rt.lua();
    let Some(l) = lua.app_data_ref::<Rc<OptionsLink>>().map(|l| Rc::clone(&l)) else { return };
    l.set_visible(true);
    host(lua).fire(lua, event, &MultiValue::new());
}

/// `OptionsScreen.CodeEnumLoadType`, `CodeEnumLoadLevel`, `CodeEnumAddonStatus` and `CodeEnumConfirmButtonType`
/// (FUN_140042520).
fn options_screen_table(lua: &Lua) -> mlua::Result<Table> {
    let enum_table = |pairs: &[(&str, i32)]| -> mlua::Result<Table> {
        let t = lua.create_table()?;
        for &(k, v) in pairs {
            t.set(k, v)?;
        }
        Ok(t)
    };
    let t = lua.create_table()?;
    t.set("CodeEnumLoadType", enum_table(&[("No", 0), ("Yes", 1), ("Default", 2)])?)?;
    t.set(
        "CodeEnumLoadLevel",
        enum_table(&[("Machine", 1), ("Account", 2), ("Realm", 3), ("Character", 4)])?,
    )?;
    t.set(
        "CodeEnumAddonStatus",
        enum_table(&[
            ("Invalid", addon_status::INVALID),
            ("NotLoaded", addon_status::NOT_LOADED),
            ("ParsingError", addon_status::PARSING_ERROR),
            ("Loaded", addon_status::LOADED),
            ("Suspended", addon_status::SUSPENDED),
            ("RunningWithError", addon_status::RUNNING_WITH_ERROR),
            ("RunningWithDeprecation", addon_status::RUNNING_WITH_DEPRECATION),
            ("RunningOk", addon_status::RUNNING_OK),
        ])?,
    )?;
    t.set("CodeEnumConfirmButtonType", enum_table(&[("CopyToClipboard", 20)])?)?;
    Ok(t)
}

/// The Options environment's `AlienFxLib`: `HasDevice`, false with no AlienFX runtime ([`crate::alienfx`]).
struct OptionsAlienFxLib;

impl ApiModule for OptionsAlienFxLib {
    fn name(&self) -> &'static str {
        "AlienFxLib"
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        t.set("HasDevice", lua.create_function(|_, ()| Ok(false))?)?;
        Ok(t)
    }
}

/// Build the Options environment's libraries and globals on `rt`, sharing `link` with the host. Call before adding
/// the Options addon.
pub fn install(rt: &mut LuaRuntime, link: Rc<OptionsLink>) -> crate::Result<()> {
    rt.register(OptionsAlienFxLib)?;
    rt.register(crate::account_item::AccountItemLib { info: None })?;
    // `require "GenericDialog"` (Options.lua): a preloaded library of every environment.
    rt.register(crate::catalog::catalog_lib("GenericDialog"))?;
    let lua = rt.lua();
    lua.set_app_data(link);
    let g = lua.globals();
    g.set("OptionsScreen", options_screen_table(lua)?)?;
    for (name, f) in globals(lua)? {
        g.set(name, f)?;
    }
    Ok(())
}

/// The in-game global `InvokeOptionsScreen` (0x140511f40: FUN_140016560(mgr, demo)), which opens the screen through
/// `link`'s host: it only queues the open, which the host carries out ([`OptionsLink::take_open`]).
pub fn install_invoke(lua: &Lua, link: Rc<OptionsLink>) -> mlua::Result<()> {
    let f = lua.create_function(move |_, _: MultiValue| {
        link.open_requested.set(true);
        Ok(())
    })?;
    lua.globals().set("InvokeOptionsScreen", f)
}

/// The name argument of the addon natives, as a string (numbers converted), else none.
fn name_arg(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.to_string_lossy()),
        Value::Integer(i) => Some(i.to_string()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// A boolean argument as `lua_toboolean` reads it.
fn truthy(v: &Value) -> bool {
    !matches!(v, Value::Nil | Value::Boolean(false))
}

fn int_arg(v: &Value) -> i32 {
    match v {
        Value::Integer(i) => *i as i32,
        Value::Number(n) => *n as i32,
        _ => 0,
    }
}

/// Close the screen (FUN_140016480).
fn close(lua: &Lua) {
    link(lua).set_visible(false);
}

/// The 35 globals of `PTR_s_CallConfigure_140c567e0`.
fn globals(lua: &Lua) -> mlua::Result<Vec<(&'static str, Function)>> {
    let world = |lua: &Lua| link(lua).world();
    let mut out: Vec<(&'static str, Function)> = Vec::new();

    // 0x140043c90: for a known addon, store its name for the in-game side and close the screen.
    out.push((
        "CallConfigure",
        lua.create_function(move |lua, v: Value| {
            if let (Some(name), Some(mgr)) = (name_arg(&v), world(lua)) {
                if mgr.find(&name).is_some() {
                    link(lua).request(OptionsRequest::Configure(name));
                    close(lua);
                }
            }
            Ok(())
        })?,
    ));
    // 0x140042c70: `{strDisplay = "%dx%d@%d", vec = Vector3(w, h, refresh), bCurrent}` per mode.
    out.push((
        "EnumerateDisplayModes",
        lua.create_function(|lua, ()| {
            let new: Function = lua.globals().get::<Table>("Vector3")?.get("New")?;
            let out = lua.create_table()?;
            for (i, m) in link(lua).display_modes.borrow().iter().enumerate() {
                let t = lua.create_table()?;
                t.set("strDisplay", format!("{}x{}@{}", m.width, m.height, m.refresh))?;
                t.set("vec", new.call::<Value>((m.width, m.height, m.refresh))?)?;
                t.set("bCurrent", m.current)?;
                out.set(i + 1, t)?;
            }
            Ok(out)
        })?,
    ));
    out.push(("IsInCombat", lua.create_function(move |lua, ()| Ok(world(lua).is_some_and(|m| m.in_combat())))?));
    out.push(("IsScreenVisible", lua.create_function(|lua, ()| Ok(link(lua).visible()))?));
    // 0x1400448e0: a plain `return true`.
    out.push(("Is64BitClient", lua.create_function(|_, ()| Ok(true))?));
    out.push((
        "ReloadUI",
        lua.create_function(|lua, ()| {
            if link(lua).in_world() {
                link(lua).request(OptionsRequest::ReloadUi);
            }
            Ok(())
        })?,
    ));
    // 0x140043370: the listed addons' info tables.
    out.push((
        "GetAddons",
        lua.create_function(move |lua, ()| {
            let out = lua.create_table()?;
            if let Some(mgr) = world(lua) {
                let addons = mgr.host.addons.borrow();
                for a in addons.iter().filter(|a| AddonManager::listed(a)) {
                    out.push(mgr.info(lua, a)?)?;
                }
            }
            Ok(out)
        })?,
    ));
    // 0x140043da0: `LoadOnStart` Yes or No.
    out.push((
        "SetAddonLoadOnStart",
        lua.create_function(move |lua, (v, on): (Value, Value)| {
            if let (Some(name), Some(mgr)) = (name_arg(&v), world(lua)) {
                let value = if truthy(&on) { load_type::YES } else { load_type::NO };
                mgr.set_load_condition(&name, load_level::MACHINE, value);
            }
            Ok(())
        })?,
    ));
    out.push((
        "GetAddonInfo",
        lua.create_function(move |lua, v: Value| {
            let (Some(name), Some(mgr)) = (name_arg(&v), world(lua)) else { return Ok(Value::Nil) };
            let Some(i) = mgr.find(&name) else { return Ok(Value::Nil) };
            let addons = mgr.host.addons.borrow();
            Ok(Value::Table(mgr.info(lua, &addons[i])?))
        })?,
    ));
    // 0x1400440c0: rename the user addons aside, reset the settings, reload; returns whether the rename worked.
    out.push((
        "ResetToDefaultAddons",
        lua.create_function(move |lua, ()| {
            let l = link(lua);
            let renamed = l.reset_user_addons.borrow().as_ref().is_some_and(|f| f());
            if let Some(mgr) = world(lua) {
                mgr.reset_to_defaults();
                l.request(OptionsRequest::ReloadUi);
            }
            Ok(renamed)
        })?,
    ));
    // 0x1400434f0: who the load conditions are keyed on.
    out.push((
        "GetAccountRealmCharacter",
        lua.create_function(move |lua, ()| {
            let ctx = world(lua).map(|m| m.context()).unwrap_or_default();
            let t = lua.create_table()?;
            t.set("strCharacter", ctx.character)?;
            t.set("strRealm", ctx.realm)?;
            t.set("strAccount", ctx.account)?;
            Ok(t)
        })?,
    ));
    // 0x1400435d0: level 4 needs a world, as every level does here.
    out.push((
        "SetAddonLoadCondition",
        lua.create_function(move |lua, (v, level, value): (Value, Value, Value)| {
            if let (Some(name), Some(mgr)) = (name_arg(&v), world(lua)) {
                mgr.set_load_condition(&name, int_arg(&level), int_arg(&value));
            }
            Ok(())
        })?,
    ));
    out.push((
        "SetAddonIgnoreVersion",
        lua.create_function(move |lua, (v, on): (Value, Value)| {
            if let (Some(name), Some(mgr)) = (name_arg(&v), world(lua)) {
                mgr.set_ignore_version(&name, truthy(&on));
            }
            Ok(())
        })?,
    ));
    // FUN_140043fd0: the threshold cvar set to the current API version, or 0.
    out.push((
        "SetGlobalAddonIgnoreVersion",
        lua.create_function(move |lua, on: Value| {
            if let Some(mgr) = world(lua) {
                let (version, _) = mgr.version_and_threshold();
                mgr.set_threshold(if truthy(&on) { version } else { 0 });
            }
            Ok(())
        })?,
    ));
    // 0x140044060: whether the threshold reaches the current API version.
    out.push((
        "GetGlobalAddonIgnoreVersion",
        lua.create_function(move |lua, ()| {
            Ok(world(lua).is_some_and(|m| {
                let (version, threshold) = m.version_and_threshold();
                version <= threshold
            }))
        })?,
    ));
    out.push((
        "WillAddonLoad",
        lua.create_function(move |lua, v: Value| {
            Ok(name_arg(&v).zip(world(lua)).is_some_and(|(name, m)| m.will_load(&name)))
        })?,
    ));
    out.push((
        "ShowStuckUI",
        lua.create_function(|lua, ()| {
            if link(lua).in_world() {
                link(lua).request(OptionsRequest::ShowStuckUi);
            }
            Ok(())
        })?,
    ));
    out.push((
        "Camp",
        lua.create_function(|lua, ()| {
            if link(lua).in_world() {
                link(lua).request(OptionsRequest::Camp);
            }
            Ok(())
        })?,
    ));
    // 0x14050da00, the in-game formatter.
    let tostring: Function = lua.globals().get("tostring")?;
    out.push((
        "String_GetWeaselString",
        lua.create_function(move |_, (format, args): (Option<String>, mlua::Variadic<Value>)| {
            let args = args.into_iter().map(|v| tostring.call::<String>(v)).collect::<mlua::Result<Vec<_>>>()?;
            Ok(crate::pregame::weasel(&format.unwrap_or_default(), &args))
        })?,
    ));
    // 0x140019200 .. 0x1400192b0: never the demo build.
    out.push(("IsDemo", lua.create_function(|_, ()| Ok(false))?));
    out.push(("GetDemoType", lua.create_function(|_, ()| Ok(0))?));
    out.push(("GetDemoTimeRemaining", lua.create_function(|_, ()| Ok(0))?));
    out.push(("AddDemoTime", lua.create_function(|_, _: MultiValue| Ok(()))?));
    // 0x1400448d0 → FUN_140549270, the telegraph colours, which are not drawn yet.
    out.push(("RefreshCustomTelegraphColors", lua.create_function(|_, ()| Ok(()))?));
    out.push((
        "OpenOptions",
        lua.create_function(|lua, ()| {
            link(lua).set_visible(true);
            host(lua).fire(lua, "OpenOptions", &MultiValue::new());
            Ok(())
        })?,
    ));
    out.push((
        "OpenAddons",
        lua.create_function(|lua, ()| {
            link(lua).set_visible(true);
            host(lua).fire(lua, "OpenAddons", &MultiValue::new());
            Ok(())
        })?,
    ));
    out.push((
        "OpenStore",
        lua.create_function(|lua, ()| {
            close(lua);
            link(lua).request(OptionsRequest::OpenStore);
            Ok(())
        })?,
    ));
    out.push((
        "OpenFortunes",
        lua.create_function(|lua, ()| {
            close(lua);
            link(lua).request(OptionsRequest::OpenFortunes);
            Ok(())
        })?,
    ));
    // 0x140001ba0: does nothing.
    out.push(("OpenSupport", lua.create_function(|_, _: MultiValue| Ok(()))?));
    out.push((
        "RequestCamp",
        lua.create_function(|lua, ()| {
            let l = link(lua);
            if l.in_world() {
                close(lua);
                l.request(OptionsRequest::Camp);
            } else {
                l.request(OptionsRequest::Quit);
            }
            Ok(())
        })?,
    ));
    out.push((
        "ExitGame",
        lua.create_function(|lua, ()| {
            let l = link(lua);
            if l.in_world() {
                close(lua);
                l.request(OptionsRequest::ExitGame);
            } else {
                l.request(OptionsRequest::Quit);
            }
            Ok(())
        })?,
    ));
    out.push(("Close", lua.create_function(|lua, ()| {
        close(lua);
        Ok(())
    })?));
    out.push(("CloseOptions", lua.create_function(|lua, ()| {
        close(lua);
        Ok(())
    })?));
    // 0x140044a40: whether there is a world.
    out.push(("IsInGame", lua.create_function(|lua, ()| Ok(link(lua).in_world()))?));
    out.push((
        "DoAddonsHaveErrors",
        lua.create_function(move |lua, ()| Ok(world(lua).is_some_and(|m| m.have_errors())))?,
    ));
    Ok(out)
}
