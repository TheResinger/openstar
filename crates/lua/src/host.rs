//! State shared between the runtime and the native API: addon records, event
//! handlers, timers and console variables. One [`Host`] per Lua state, stored
//! as mlua app data so native functions can reach it.
//!
//! Mirrors the client's CUIMgr (`docs/LUA_API.md` sections 2-4): the addon manager
//! (+0x9c0), the event multimap (+0xce0), and the "addon currently running"
//! slot (DAT_140c63650+0x310) used for per-addon accounting and relative paths.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::rc::{Rc, Weak};
use std::time::Instant;

use mlua::{Function, Lua, MultiValue, Table, Value};

use crate::profiler::Profiler;

/// A window subclass registered with `Apollo.RegisterWindowSubclass(strName,
/// tRegistrar, tEventHandlers)` (FUN_140119de0): the registrar whose
/// `SubclassWindow(wnd, strName, strParam)` makes a window's subclass object,
/// and the `{strEvent, strFunction}` pairs routed to that object.
#[derive(Clone)]
pub struct WindowSubclass {
    pub registrar: Table,
    pub addon: Option<AddonId>,
    pub handlers: Vec<(String, String)>,
}

/// Index of an addon in [`Host::addons`].
pub type AddonId = usize;

/// Addon load state. [`AddonRecord::status_code`] maps it to the client's `+0x218` values
/// (`OptionsScreen.CodeEnumAddonStatus`); the client skips the event handlers of addons at 5 or below.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddonStatus {
    /// toc.xml read; scripts not run yet.
    Added,
    /// Not loaded this session: its load settings say no (`addon::will_load`), or a loading addon replaces it
    /// (`<ReplaceAddon>`, FUN_140139ae0).
    NotLoaded,
    /// A script failed to load or run.
    ScriptError,
    /// A dependency is missing; OnLoad was not called.
    DependencyError,
    /// Scripts ran; waiting for OnLoad.
    Registered,
    /// OnLoad ran (and GetAsyncLoadStatus, if any, is still being polled).
    Running,
    /// `Apollo.SuspendAddon` (the record's `+0x218` set to 5, FUN_14013ba70), or more than
    /// [`MAX_ADDON_ERRORS`] errors (FUN_140137120): its handlers no longer run.
    Suspended,
}

/// `OptionsScreen.CodeEnumAddonStatus` (FUN_140042520): the record's `+0x218`.
pub mod addon_status {
    pub const INVALID: i32 = 1;
    pub const NOT_LOADED: i32 = 2;
    pub const PARSING_ERROR: i32 = 3;
    pub const LOADED: i32 = 4;
    pub const SUSPENDED: i32 = 5;
    pub const RUNNING_WITH_ERROR: i32 = 6;
    pub const RUNNING_WITH_DEPRECATION: i32 = 7;
    pub const RUNNING_OK: i32 = 8;
}

/// An addon is suspended once it has recorded more errors than this (FUN_140137120 counts each error at `+0x1f4`
/// and, past 10, sets the status to 5 and destroys its windows through FUN_1400ed370).
pub const MAX_ADDON_ERRORS: u32 = 10;

/// One `Apollo.RegisterAddon` call. A folder may register several (Util does).
#[derive(Debug, Clone)]
pub struct Registration {
    pub table: Table,
    pub has_configure: bool,
    pub configure_text: String,
    pub dependencies: Vec<String>,
    pub loaded: bool,
    /// Still polling `GetAsyncLoadStatus`.
    pub async_pending: bool,
}

/// A table `Apollo.LinkAddon` tied to an addon (`FUN_14013b810` -> `FUN_140137c20`): an entry of the addon's
/// instance list (`addon + 0x1c8`) after its registrations, holding a reference to the table and no callbacks, so
/// `OnLoad`, `OnSave` and the rest are never called on it.
#[derive(Debug, Clone)]
pub struct LinkedTable {
    /// `"<addon name>_<n>"`, `n` the addon's instance count (registrations and links) when it was linked.
    pub name: String,
    pub table: Table,
}

#[derive(Debug, Clone)]
pub struct AddonRecord {
    /// toc.xml `Name`.
    pub name: String,
    /// Folder in the data, `/`-separated (e.g. `UI/Util`).
    pub folder: String,
    pub status: AddonStatus,
    pub registrations: Vec<Registration>,
    /// `Apollo.LinkAddon` tables, in link order. The client keeps these in the same instance list as the
    /// registrations; we keep them apart since only registrations get callbacks.
    pub links: Vec<LinkedTable>,
    /// `arErrors` in `GetAddonInfo`.
    pub errors: Vec<String>,
    pub author: String,
    pub api_version: Option<i64>,
    pub replaces: Vec<String>,
    /// `+0x10c`, a [`crate::addon::load_type`] (`Addons.xml` `LoadOnStart`, Default for an addon it does not list).
    /// `Apollo.DisableAddon` sets it to No (FUN_14013bbb0); `Addons.xml` keeps it ([`crate::LuaRuntime::addons_xml`]).
    pub load_on_start: i32,
    /// `+0x108`: a stock (Carbine) addon, one the client finds under `UI` rather than the user's `Addons` folder.
    pub carbine: bool,
    /// `+0x110`: `Addons.xml` `IgnoreVersionForceLoad`.
    pub ignore_version: bool,
    /// `+0x118`: the `Addons.xml` load conditions, `(key, load type)` ([`crate::addon::condition_key`]).
    pub conditions: Vec<(String, i32)>,
    /// `+0x1f4`: errors recorded (FUN_140137120); past [`MAX_ADDON_ERRORS`] the addon is suspended.
    pub error_count: u32,
    /// The parsed toc.xml, whose attributes the load rules read (FUN_140137390 looks them up on the record).
    pub toc: Rc<crate::addon::Toc>,
}

/// The console variables of a session: one store the runtimes share (`Apollo.GetConsoleVariable` /
/// `SetConsoleVariable`, [`crate::LuaRuntime::with_console_variables`]).
pub type ConsoleVariables = Rc<RefCell<crate::cvars::ConsoleVars>>;

/// A new store with the client's built-in console variables ([`crate::cvars::ConsoleVars::builtin`]).
pub fn new_console_variables() -> ConsoleVariables {
    Rc::new(RefCell::new(crate::cvars::ConsoleVars::builtin()))
}

impl AddonRecord {
    /// A record for the addon of `toc` in `folder`, not loaded yet.
    pub fn new(toc: &crate::addon::Toc, folder: &str) -> AddonRecord {
        AddonRecord {
            name: toc.name.clone(),
            folder: folder.to_owned(),
            status: AddonStatus::Added,
            registrations: Vec::new(),
            links: Vec::new(),
            errors: Vec::new(),
            author: toc.author.clone(),
            api_version: toc.api_version,
            replaces: toc.replaces.clone(),
            toc: Rc::new(toc.clone()),
            load_on_start: crate::addon::load_type::DEFAULT,
            carbine: false,
            ignore_version: false,
            conditions: Vec::new(),
            error_count: 0,
        }
    }

    pub fn running(&self) -> bool {
        self.status == AddonStatus::Running
    }

    /// The client's status value ([`addon_status`]). A script or handler error sets 6 (FUN_1400f2730 through
    /// FUN_140137120), so a running addon with errors is RunningWithError; a failed dependency only records its
    /// error on the addon's node (FUN_1401340d0), leaving it Loaded. **PROVISIONAL**: RunningOk for a running addon
    /// without errors (where the client sets 8 is not traced) and never RunningWithDeprecation.
    pub fn status_code(&self) -> i32 {
        match self.status {
            AddonStatus::Added | AddonStatus::NotLoaded => addon_status::NOT_LOADED,
            AddonStatus::Registered | AddonStatus::DependencyError => addon_status::LOADED,
            AddonStatus::ScriptError => addon_status::RUNNING_WITH_ERROR,
            AddonStatus::Running if self.errors.is_empty() => addon_status::RUNNING_OK,
            AddonStatus::Running => addon_status::RUNNING_WITH_ERROR,
            AddonStatus::Suspended => addon_status::SUSPENDED,
        }
    }
}

/// One `Apollo.RegisterEventHandler` (or `RegisterTimerHandler`) entry.
#[derive(Debug, Clone)]
pub struct Handler {
    pub function: String,
    /// The handler table; `None` calls the global function instead (the
    /// client's registry ref -2 case, FUN_1400f3040).
    pub target: Option<Table>,
    pub addon: Option<AddonId>,
}

/// A named timer (`Apollo.CreateTimer`): it fires the event of the same name.
#[derive(Debug, Clone)]
pub struct NamedTimer {
    pub period: f64,
    pub repeat: bool,
    pub running: bool,
    pub elapsed: f64,
}

/// An `ApolloTimer` object: it calls `target[function](target)` directly.
#[derive(Debug)]
pub struct ObjectTimer {
    /// `+0x40`, whole milliseconds (`(float)seconds * 1000`, truncated), here in seconds.
    pub period: f64,
    /// `+0x4c`.
    pub repeat: bool,
    /// `+0x50`: a late repeating timer fires again for each whole period it fell behind (`FUN_1401330e0`); without
    /// it the lateness is dropped. On by default (`FUN_140132d40`); `Set`'s third argument changes it.
    pub catch_up: bool,
    pub running: bool,
    pub elapsed: f64,
    pub function: String,
    pub target: Option<Table>,
    pub addon: Option<AddonId>,
}

/// A console variable value (`Apollo.Get/SetConsoleVariable`).
#[derive(Debug, Clone, PartialEq)]
pub enum CVar {
    Bool(bool),
    Number(f64),
    String(String),
    /// A vector variable's `(x, y, z)` (`video.exclusiveDisplayMode`).
    Vector([f64; 3]),
}

/// Modifier keys reported by `Apollo.Is*KeyDown`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KeyMods {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
}

pub struct Host {
    pub profiler: Rc<RefCell<Profiler>>,
    pub addons: RefCell<Vec<AddonRecord>>,
    /// Addons whose code is on the stack, innermost last.
    pub current: RefCell<Vec<AddonId>>,
    pub events: RefCell<HashMap<String, Vec<Handler>>>,
    pub named_timers: RefCell<BTreeMap<String, NamedTimer>>,
    pub object_timers: RefCell<Vec<Weak<RefCell<ObjectTimer>>>>,
    /// The console variables. The client keeps them outside every UI environment, so the runtimes of one session
    /// share this store ([`ConsoleVariables`]): what the Options screen sets, the game reads.
    pub cvars: ConsoleVariables,
    /// The context the addons were loaded for ([`crate::LuaRuntime::add_addons`]), which the Options screen's
    /// `WillAddonLoad` and `GetAddonInfo` judge them by; `None` for an environment that loaded none that way.
    pub load_context: RefCell<Option<crate::addon::LoadContext>>,
    /// `Apollo.RegisterWindowSubclass` registrations by name (the addon
    /// manager's subclass map, CUIMgr +0xa18).
    pub window_subclasses: RefCell<HashMap<String, WindowSubclass>>,
    pub strings: RefCell<HashMap<String, String>>,
    /// The localised texts by id, for `Apollo.GetString` with a number.
    pub texts: RefCell<Option<openstar_ui::resources::TextById>>,
    /// Named colours for `ApolloColor.new("Name")`, RGBA in 0..1.
    pub colors: RefCell<HashMap<String, [f32; 4]>>,
    pub keys: Cell<KeyMods>,
    /// The environment's global anchors (`+0xa58`, `FUN_14014e400`): name -> (x, y).
    pub global_anchors: RefCell<BTreeMap<String, (f32, i32)>>,
    /// The environment's nav text anchor (`+0xb80..+0xbd0`), set by `Apollo.SetNavTextAnchor`
    /// ([`crate::NavTextAnchor`]).
    pub nav_text_anchor: Cell<Option<crate::NavTextAnchor>>,
    pub start: Instant,
    /// How many [`Host::fire`] calls are on the stack.
    fire_depth: Cell<u32>,
    /// `+0x68`: set while `LuaError` is being fired, so an error in its handlers does not fire it again
    /// (FUN_1400ea7b0).
    in_lua_error: Cell<bool>,
    /// World `+0x7328`: `RequestReloadUI` (0x14050bd50) sets it; the host reloads the UI at the start of its next
    /// UI update (FUN_14053a990) and clears it ([`crate::LuaRuntime::take_reload_request`]).
    pub reload_ui: Cell<bool>,
}

/// The deepest [`Host::fire`] nesting dispatched. A handler that fires its own event (the stock `AccountInventory`
/// addon through `GameLib.OpenAccountInventory`) recurses; the client goes on until its Lua stack check
/// (`FUN_1400f3040`: 8000 slots) fails and logs an error, deeper than our native stack allows. **PROVISIONAL**
/// limit: deeper fires are dropped with a warning.
const MAX_FIRE_DEPTH: u32 = 24;

impl Host {
    pub fn new(profiler: Rc<RefCell<Profiler>>, cvars: ConsoleVariables) -> Self {
        Self {
            profiler,
            addons: RefCell::default(),
            current: RefCell::default(),
            events: RefCell::default(),
            named_timers: RefCell::default(),
            object_timers: RefCell::default(),
            cvars,
            load_context: RefCell::new(None),
            window_subclasses: RefCell::default(),
            strings: RefCell::default(),
            texts: RefCell::default(),
            colors: RefCell::default(),
            keys: Cell::default(),
            global_anchors: RefCell::default(),
            nav_text_anchor: Cell::new(None),
            start: Instant::now(),
            fire_depth: Cell::new(0),
            in_lua_error: Cell::new(false),
            reload_ui: Cell::new(false),
        }
    }

    pub fn current_addon(&self) -> Option<AddonId> {
        self.current.borrow().last().copied()
    }

    pub fn addon_name(&self, id: Option<AddonId>) -> String {
        id.and_then(|i| self.addons.borrow().get(i).map(|a| a.name.clone()))
            .unwrap_or_else(|| "<global>".to_owned())
    }

    /// The addon one of whose instances is `table` (`FUN_14013a580`, raw equality through `FUN_140134c00`): a
    /// table it registered with `Apollo.RegisterAddon` or one linked to it with `Apollo.LinkAddon`.
    pub fn addon_of_table(&self, table: &Table) -> Option<AddonId> {
        self.addons.borrow().iter().position(|a| {
            a.registrations.iter().any(|r| &r.table == table) || a.links.iter().any(|l| &l.table == table)
        })
    }

    /// `Apollo.LinkAddon` (`FUN_14013b810`): append `linked` to `owner`'s addon as a callback-less instance
    /// (`FUN_140137c20`). Nothing happens when `owner` belongs to no addon. Linking a table twice adds it twice.
    pub fn link_addon(&self, owner: &Table, linked: Table) {
        let Some(id) = self.addon_of_table(owner) else {
            return;
        };
        let mut addons = self.addons.borrow_mut();
        let a = &mut addons[id];
        let name = format!("{}_{}", a.name, a.registrations.len() + a.links.len());
        a.links.push(LinkedTable { name, table: linked });
    }

    /// `Apollo.UnlinkAddon` (`FUN_14013b940` -> `FUN_140137d70`): remove the first instance of `owner`'s addon equal
    /// to `linked`, never the first instance (the addon's first registration). The client does not check that
    /// `owner` belongs to an addon; here that is a no-op. **PROVISIONAL**: the client's walk could also remove a
    /// second `RegisterAddon` registration of the same table; ours only removes links.
    pub fn unlink_addon(&self, owner: &Table, linked: &Table) {
        let Some(id) = self.addon_of_table(owner) else {
            return;
        };
        let mut addons = self.addons.borrow_mut();
        let links = &mut addons[id].links;
        if let Some(i) = links.iter().position(|l| &l.table == linked) {
            links.remove(i);
        }
    }

    pub fn push_error(&self, addon: Option<AddonId>, message: String) {
        log::warn!(target: "lua", "{}: {message}", self.addon_name(addon));
        if let Some(id) = addon {
            if let Some(a) = self.addons.borrow_mut().get_mut(id) {
                a.errors.push(message);
            }
        }
    }

    /// An error raised by an addon's Lua code, as the client's `pcall` wrapper reports it (FUN_1400f2730): recorded on
    /// the addon and counted (FUN_140137120); past [`MAX_ADDON_ERRORS`] the addon is suspended and its windows
    /// destroyed. Then the built-in event `LuaError` (index 63, format `"TSb"`) goes to the handlers
    /// (FUN_1400ea7b0): `tAddon` `{ eStatus, strName, bCarbine, strAuthor, arErrors }`, the error text, and
    /// `bCanIgnore`, false once the addon has been suspended for its errors. Errors outside an addon are only logged.
    pub fn report_error(&self, lua: &Lua, addon: Option<AddonId>, message: String) {
        self.push_error(addon, message.clone());
        let Some(id) = addon else { return };
        let (suspend, tables) = {
            let mut addons = self.addons.borrow_mut();
            let Some(a) = addons.get_mut(id) else { return };
            a.error_count += 1;
            let suspend = a.error_count > MAX_ADDON_ERRORS && a.status != AddonStatus::Suspended;
            if suspend {
                a.status = AddonStatus::Suspended;
            }
            let tables: Vec<Table> = a
                .registrations
                .iter()
                .map(|r| r.table.clone())
                .chain(a.links.iter().map(|l| l.table.clone()))
                .collect();
            (suspend, tables)
        };
        if suspend {
            log::warn!(target: "lua", "{}: more than {MAX_ADDON_ERRORS} errors, suspended", self.addon_name(addon));
            crate::window::destroy_windows_of(lua, &tables);
        }
        if self.in_lua_error.get() {
            return;
        }
        let args = {
            let addons = self.addons.borrow();
            let a = &addons[id];
            let can_ignore = a.error_count <= MAX_ADDON_ERRORS && a.status != AddonStatus::Suspended;
            let build = || -> mlua::Result<MultiValue> {
                let t = lua.create_table()?;
                t.set("eStatus", a.status_code())?;
                t.set("strName", a.name.as_str())?;
                t.set("bCarbine", a.carbine)?;
                t.set("strAuthor", a.author.as_str())?;
                t.set("arErrors", a.errors.clone())?;
                Ok(MultiValue::from_vec(vec![
                    Value::Table(t),
                    Value::String(lua.create_string(&message)?),
                    Value::Boolean(can_ignore),
                ]))
            };
            match build() {
                Ok(args) => args,
                Err(e) => {
                    log::warn!(target: "lua", "LuaError: {e}");
                    return;
                }
            }
        };
        self.in_lua_error.set(true);
        self.fire(lua, "LuaError", &args);
        self.in_lua_error.set(false);
    }

    /// Run `f` as `addon`'s code: it becomes the current addon (for
    /// registration and relative paths) and its time and heap use are
    /// profiled under the addon's name.
    pub fn run_as<R>(
        &self,
        lua: &Lua,
        addon: Option<AddonId>,
        label: &str,
        f: impl FnOnce() -> mlua::Result<R>,
    ) -> mlua::Result<R> {
        let name = self.addon_name(addon);
        if let Some(id) = addon {
            self.current.borrow_mut().push(id);
        }
        let result = self.profiled(lua, &name, label, f);
        if addon.is_some() {
            self.current.borrow_mut().pop();
        }
        result
    }

    pub fn profiled<R>(
        &self,
        lua: &Lua,
        name: &str,
        label: &str,
        f: impl FnOnce() -> mlua::Result<R>,
    ) -> mlua::Result<R> {
        self.profiler
            .borrow_mut()
            .enter(name, label, Instant::now(), lua.used_memory());
        let result = f();
        self.profiler
            .borrow_mut()
            .exit(Instant::now(), lua.used_memory(), result.is_ok());
        result
    }

    /// Call `target[function](target, args...)`, or the global `function`
    /// when there is no target. Errors are caught, logged and recorded on the
    /// addon, as the client's `pcall` wrapper does (FUN_1400f2730).
    pub fn invoke(
        &self,
        lua: &Lua,
        addon: Option<AddonId>,
        label: &str,
        target: Option<&Table>,
        function: &str,
        args: &MultiValue,
    ) -> Option<MultiValue> {
        let result = self.run_as(lua, addon, label, || {
            let f: Value = match target {
                Some(t) => t.get(function)?,
                None => lua.globals().get(function)?,
            };
            let Value::Function(f) = f else {
                return Err(mlua::Error::runtime(format!(
                    "handler `{function}` for `{label}` is not a function"
                )));
            };
            call_method(&f, target, args)
        });
        match result {
            Ok(v) => Some(v),
            Err(e) => {
                self.report_error(lua, addon, format!("{label}: {e}"));
                None
            }
        }
    }

    /// Dispatch `event` to every registered handler of a running addon (or a
    /// global handler). Returns each handler's results, in registration order.
    pub fn fire(&self, lua: &Lua, event: &str, args: &MultiValue) -> Vec<MultiValue> {
        self.fire_ran(lua, event, args).0
    }

    /// [`Host::fire`], also reporting whether any handler was called, as `FUN_1400ea3e0` does (the slash-command
    /// path of `FUN_14011b780` reads it). **PROVISIONAL:** a handler that raised an error counts as called.
    pub fn fire_ran(&self, lua: &Lua, event: &str, args: &MultiValue) -> (Vec<MultiValue>, bool) {
        if self.fire_depth.get() >= MAX_FIRE_DEPTH {
            log::warn!(target: "lua", "event {event}: fired {MAX_FIRE_DEPTH} deep from its own handlers; dropped");
            return (Vec::new(), false);
        }
        self.fire_depth.set(self.fire_depth.get() + 1);
        let out = self.fire_handlers(lua, event, args);
        self.fire_depth.set(self.fire_depth.get() - 1);
        out
    }

    fn fire_handlers(&self, lua: &Lua, event: &str, args: &MultiValue) -> (Vec<MultiValue>, bool) {
        // Snapshot: handlers may (un)register handlers while running.
        let handlers = self.events.borrow().get(event).cloned().unwrap_or_default();
        let mut out = Vec::with_capacity(handlers.len());
        let mut ran = false;
        for h in handlers {
            if let Some(id) = h.addon {
                let running = self
                    .addons
                    .borrow()
                    .get(id)
                    .is_some_and(AddonRecord::running);
                if !running {
                    continue;
                }
            }
            if handler_missing(lua, h.target.as_ref(), &h.function) {
                continue;
            }
            ran = true;
            if let Some(v) = self.invoke(lua, h.addon, event, h.target.as_ref(), &h.function, args)
            {
                out.push(v);
            }
        }
        (out, ran)
    }

    /// Whether `event` has a handler registered.
    pub fn has_handlers(&self, event: &str) -> bool {
        self.events.borrow().get(event).is_some_and(|l| !l.is_empty())
    }

    /// The events with a handler registered whose name starts with `prefix`, in name order.
    pub fn events_with_prefix(&self, prefix: &str) -> Vec<String> {
        let mut out: Vec<String> = self
            .events
            .borrow()
            .iter()
            .filter(|(name, l)| name.starts_with(prefix) && !l.is_empty())
            .map(|(name, _)| name.clone())
            .collect();
        out.sort();
        out
    }

    pub fn register_handler(&self, event: &str, handler: Handler) {
        let mut events = self.events.borrow_mut();
        let list = events.entry(event.to_owned()).or_default();
        // PROVISIONAL: re-registering the same (handler, target) replaces it.
        list.retain(|h| !(h.function == handler.function && h.target == handler.target));
        list.push(handler);
    }

    pub fn remove_handlers(&self, event: &str, target: Option<&Table>) {
        if let Some(list) = self.events.borrow_mut().get_mut(event) {
            list.retain(|h| h.target.as_ref() != target);
        }
    }

    /// Advance timers by `dt` seconds and fire those that are due.
    pub fn advance_timers(&self, lua: &Lua, dt: f64) {
        let mut due = Vec::new();
        for (name, t) in self.named_timers.borrow_mut().iter_mut() {
            if tick(&mut t.running, &mut t.elapsed, t.period, t.repeat, dt) {
                due.push(name.clone());
            }
        }
        let none = MultiValue::new();
        for name in due {
            self.fire(lua, &name, &none);
        }

        let timers: Vec<_> = {
            let mut list = self.object_timers.borrow_mut();
            list.retain(|w| w.strong_count() > 0);
            list.iter().filter_map(Weak::upgrade).collect()
        };
        for timer in timers {
            let call = {
                let mut t = timer.borrow_mut();
                let fires = tick_object(&mut t, dt);
                (fires > 0).then(|| (fires, t.addon, t.target.clone(), t.function.clone()))
            };
            if let Some((fires, addon, target, function)) = call {
                for _ in 0..fires {
                    self.invoke(lua, addon, &function, target.as_ref(), &function, &none);
                    // A callback may stop or reset its timer (FUN_1401330e0 checks after each call).
                    if !timer.borrow().running {
                        break;
                    }
                }
            }
        }
    }
}

/// Advance one timer; true when it fires. Repeating timers keep the
/// remainder; one-shot timers stop.
fn tick(running: &mut bool, elapsed: &mut f64, period: f64, repeat: bool, dt: f64) -> bool {
    if !*running {
        return false;
    }
    *elapsed += dt;
    if *elapsed < period {
        return false;
    }
    if repeat && period > 0.0 {
        *elapsed %= period;
    } else {
        *elapsed = 0.0;
        *running = repeat;
    }
    true
}

/// Advance an `ApolloTimer` (`FUN_1401330e0`); how many times it fires. A one-shot timer fires once and stops; a
/// repeating one fires once, then with catch-up once more for each further whole period it is late, keeping the
/// remainder, and without catch-up starts its next period afresh.
fn tick_object(t: &mut ObjectTimer, dt: f64) -> u32 {
    if !t.running {
        return 0;
    }
    t.elapsed += dt;
    if t.elapsed < t.period {
        return 0;
    }
    if !t.repeat || t.period <= 0.0 {
        t.elapsed = 0.0;
        t.running = t.repeat;
        return 1;
    }
    if !t.catch_up {
        t.elapsed = 0.0;
        return 1;
    }
    let fires = (t.elapsed / t.period).floor();
    t.elapsed -= fires * t.period;
    fires.min(f64::from(u32::MAX)) as u32
}

/// Call `f` as a method on `target` (self first) or as a plain function.
/// Whether FUN_1400f3040 finds no handler and returns "not handled" without an error: the target's field (or, with
/// no target, the global) is nil and the global of that name is not a function. A field holding any other
/// non-function value is still called, which raises the error. **PROVISIONAL**: when the field is nil but a global
/// function of that name exists the client calls that instead; Openstar still reports the missing field then.
pub(crate) fn handler_missing(lua: &Lua, target: Option<&Table>, function: &str) -> bool {
    if let Some(t) = target {
        if !matches!(t.get::<Value>(function), Ok(Value::Nil)) {
            return false;
        }
    }
    !matches!(lua.globals().get::<Value>(function), Ok(Value::Function(_)))
}

pub fn call_method(
    f: &Function,
    target: Option<&Table>,
    args: &MultiValue,
) -> mlua::Result<MultiValue> {
    let all: MultiValue = target
        .map(|t| Value::Table(t.clone()))
        .into_iter()
        .chain(args.iter().cloned())
        .collect();
    f.call(all)
}

/// Fire `event` to the running addons from a native outside this crate, as [`crate::LuaRuntime::fire_event`] does.
pub fn fire_event(lua: &Lua, event: &str, args: impl mlua::IntoLuaMulti) -> mlua::Result<Vec<MultiValue>> {
    let args = args.into_lua_multi(lua)?;
    Ok(host(lua).fire(lua, event, &args))
}

/// The [`Host`] of a Lua state.
pub fn host(lua: &Lua) -> Rc<Host> {
    Rc::clone(
        &lua.app_data_ref::<Rc<Host>>()
            .expect("openstar-lua: Host not installed"),
    )
}
