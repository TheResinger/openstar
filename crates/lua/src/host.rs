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

/// Addon load state, in the order the client compares it (it skips event
/// handlers of addons whose status is <= 5, "not running").
/// **PROVISIONAL**: the client's numeric values are not mapped yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddonStatus {
    /// toc.xml read; scripts not run yet.
    Added,
    /// A script failed to load or run.
    ScriptError,
    /// A dependency is missing; OnLoad was not called.
    DependencyError,
    /// Scripts ran; waiting for OnLoad.
    Registered,
    /// OnLoad ran (and GetAsyncLoadStatus, if any, is still being polled).
    Running,
    /// `Apollo.SuspendAddon` (the record's `+0x218` set to 5, FUN_14013ba70): its handlers no longer run.
    Suspended,
}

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
    /// Cleared by `Apollo.DisableAddon` (the record's `+0x10c`, FUN_14013bbb0). **PROVISIONAL:** taken to be the
    /// `Addons.xml` `LoadOnStart` choice; Openstar does not write `Addons.xml`, so it lasts the session.
    pub load_on_start: bool,
}

impl AddonRecord {
    pub fn running(&self) -> bool {
        self.status == AddonStatus::Running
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
    pub cvars: RefCell<HashMap<String, CVar>>,
    /// `Apollo.RegisterWindowSubclass` registrations by name (the addon
    /// manager's subclass map, CUIMgr +0xa18).
    pub window_subclasses: RefCell<HashMap<String, WindowSubclass>>,
    pub strings: RefCell<HashMap<String, String>>,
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
}

/// The deepest [`Host::fire`] nesting dispatched. A handler that fires its own event (the stock `AccountInventory`
/// addon through `GameLib.OpenAccountInventory`) recurses; the client goes on until its Lua stack check
/// (`FUN_1400f3040`: 8000 slots) fails and logs an error, deeper than our native stack allows. **PROVISIONAL**
/// limit: deeper fires are dropped with a warning.
const MAX_FIRE_DEPTH: u32 = 24;

impl Host {
    pub fn new(profiler: Rc<RefCell<Profiler>>) -> Self {
        Self {
            profiler,
            addons: RefCell::default(),
            current: RefCell::default(),
            events: RefCell::default(),
            named_timers: RefCell::default(),
            object_timers: RefCell::default(),
            cvars: RefCell::new(crate::cvars::builtin()),
            window_subclasses: RefCell::default(),
            strings: RefCell::default(),
            colors: RefCell::default(),
            keys: Cell::default(),
            global_anchors: RefCell::default(),
            nav_text_anchor: Cell::new(None),
            start: Instant::now(),
            fire_depth: Cell::new(0),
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
                self.push_error(addon, format!("{label}: {e}"));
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
fn handler_missing(lua: &Lua, target: Option<&Table>, function: &str) -> bool {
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

/// The [`Host`] of a Lua state.
pub fn host(lua: &Lua) -> Rc<Host> {
    Rc::clone(
        &lua.app_data_ref::<Rc<Host>>()
            .expect("openstar-lua: Host not installed"),
    )
}
