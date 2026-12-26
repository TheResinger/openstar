use std::cell::{Ref, RefCell, RefMut};
use std::collections::HashSet;
use std::rc::Rc;
use std::time::Instant;

use mlua::{
    Function, HookTriggers, IntoLuaMulti, Lua, MultiValue, Table, Value, Variadic, VmState,
};

use crate::addon::{self, normalize, parse_toc, AddonSource, AddonsXml, LoadContext, LoadFacts, Toc};
use crate::apollo::{Apollo, ApolloTimerLib};
use crate::color::ApolloColorLib;
use crate::host::{AddonId, AddonRecord, AddonStatus, CVar, ConsoleVariables, Host, KeyMods};
use crate::profiler::{FrameSample, Profiler, ProfilerConfig, Runaway};
use crate::saved_data::{self, SaveLevel};
use crate::window::{UiHost, WindowLib, WindowLocationLib, XmlDocLib};
use crate::{stdlib, ApiModule, Error, Result};
use openstar_ui::{UiFiles, UiResources, WindowId, WindowTree};

/// One Lua state with the addon API installed: one per UI environment, as in
/// the client, where each CUIMgr (PreGame, in-game, Options, ...) owns its own
/// `lua_State` and all of that environment's addons share it (`docs/LUA_API.md`
/// sections 2 and 3).
///
/// Every entry from native code into Lua should go through
/// [`call_as`](Self::call_as) (or [`exec`](Self::exec)) so the profiler can
/// attribute time and memory to the addon, and the client should call
/// [`end_frame`](Self::end_frame) once per rendered frame.
pub struct LuaRuntime {
    // `host` holds Lua references; it is declared first so it drops first.
    host: Rc<Host>,
    lua: Lua,
    modules: HashSet<&'static str>,
    profiler: Rc<RefCell<Profiler>>,
    /// The UI's frame count (`ui + 0x30`, which FUN_1400e74a0 increments each frame).
    frames: std::cell::Cell<u32>,
}

/// One addon file [`LuaRuntime::save_addon_data`] produced: write `xml` to the stem's file at `level`.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedFile {
    /// The addon's toc name.
    pub addon: String,
    pub stem: String,
    pub level: SaveLevel,
    pub xml: String,
}

/// `FrameCount` fires every this many frames: FUN_1400e74a0 divides by `DAT_140c3c480[min(*DAT_140c63750,
/// DAT_140c3c470)]`, whose two reachable entries (`DAT_140c3c470` is 1) are both 4.
const FRAME_COUNT_PERIOD: u32 = 4;

impl LuaRuntime {
    /// A runtime with the profiler configured from the environment
    /// ([`ProfilerConfig::from_env`]).
    pub fn new() -> Result<Self> {
        Self::with_profiler(ProfilerConfig::from_env())
    }

    pub fn with_profiler(config: ProfilerConfig) -> Result<Self> {
        Self::with_parts(config, crate::host::new_console_variables())
    }

    /// A runtime that reads and writes the console variables of `cvars`, a store other runtimes of the session
    /// share ([`console_variables_store`](Self::console_variables_store)), as the client's environments share its
    /// one set.
    pub fn with_console_variables(cvars: ConsoleVariables) -> Result<Self> {
        Self::with_parts(ProfilerConfig::from_env(), cvars)
    }

    fn with_parts(config: ProfilerConfig, cvars: ConsoleVariables) -> Result<Self> {
        let lua = stdlib::new_state()?;
        install_print(&lua)?;

        let watchdog_interval = config.watchdog_interval;
        let profiler = Rc::new(RefCell::new(Profiler::new(config)));
        if watchdog_interval > 0 {
            install_watchdog(&lua, watchdog_interval, Rc::clone(&profiler))?;
        }

        let host = Rc::new(Host::new(Rc::clone(&profiler), cvars));
        lua.set_app_data(Rc::clone(&host));

        let mut rt = Self {
            host,
            lua,
            modules: HashSet::new(),
            profiler,
            frames: std::cell::Cell::new(0),
        };
        // The base environment's libraries (FUN_140119860), in every environment.
        rt.register(Apollo)?;
        rt.register(ApolloTimerLib)?;
        rt.register(ApolloColorLib)?;
        rt.register(WindowLocationLib)?;
        rt.register(XmlDocLib)?;
        rt.register(WindowLib)?;
        rt.register(crate::window_class::ZoneMapWindowLib)?;
        rt.register(crate::window_class::MatrixWindowLib)?;
        rt.register(crate::vector::Vector3Lib)?;
        rt.register(crate::ccolor::CColorLib)?;
        Ok(rt)
    }

    pub fn lua(&self) -> &Lua {
        &self.lua
    }

    pub fn profiler(&self) -> Ref<'_, Profiler> {
        self.profiler.borrow()
    }

    pub fn profiler_mut(&self) -> RefMut<'_, Profiler> {
        self.profiler.borrow_mut()
    }

    /// Install a native library the way the client does (see [`ApiModule`]):
    /// eagerly like `luaL_register` (global + `package.loaded`), or lazily
    /// through `package.preload` so the first `require` builds it.
    pub fn register(&mut self, module: impl ApiModule + 'static) -> Result<()> {
        let name = module.name();
        if !self.modules.insert(name) {
            return Err(Error::DuplicateModule(name.to_owned()));
        }
        module.attach(&self.lua)?;
        let package: Table = self.lua.globals().get("package")?;
        if module.preload() {
            let opener = self.lua.create_function(move |lua, _: Value| {
                let table = module.build(lua)?;
                fill_unbuilt_natives(lua, name, &table)?;
                // PROVISIONAL: the client's openers are assumed to call
                // luaL_register, which also sets the global.
                lua.globals().set(module.name(), &table)?;
                Ok(table)
            })?;
            package.get::<Table>("preload")?.set(name, opener)?;
        } else {
            let table = module.build(&self.lua)?;
            fill_unbuilt_natives(&self.lua, name, &table)?;
            package.get::<Table>("loaded")?.set(name, &table)?;
            self.lua.globals().set(name, table)?;
        }
        Ok(())
    }

    /// Register every library in the client's catalogue ([`crate::catalog`]) that is not registered yet, from its
    /// catalogue entry: its constants, and its natives as errors naming them until they are implemented. Returns
    /// the names registered. For the in-game environment, which has all of them (`FUN_14050b520`).
    pub fn register_catalog(&mut self) -> Result<Vec<&'static str>> {
        let mut added = Vec::new();
        for def in crate::catalog::libs() {
            if self.modules.contains(def.name) {
                continue;
            }
            self.register(crate::catalog::catalog_lib(def.name))?;
            added.push(def.name);
        }
        Ok(added)
    }

    /// Run `f` as a call into `addon`, recording its time, heap change and
    /// errors. `label` names the entry point (e.g. the event or method) in
    /// slow-call warnings. Calls may nest.
    pub fn call_as<R>(
        &self,
        addon: &str,
        label: &str,
        f: impl FnOnce(&Lua) -> mlua::Result<R>,
    ) -> Result<R> {
        Ok(self
            .host
            .profiled(&self.lua, addon, label, || f(&self.lua))?)
    }

    /// Run a chunk of `addon`'s source. `chunk_name` shows up in error
    /// tracebacks, so pass the file path.
    pub fn exec(&self, addon: &str, chunk_name: &str, source: &[u8]) -> Result<()> {
        self.call_as(addon, chunk_name, |lua| {
            lua.load(source).set_name(chunk_name).exec()
        })
    }

    /// The `Lib.Name` of each native registered as not implemented (`catalog::unimplemented`), sorted, for the
    /// headless `unbuilt` report. Methods of the object classes are not included.
    pub fn unbuilt_natives(&self) -> Vec<String> {
        let mut out = self
            .lua
            .app_data_ref::<crate::catalog::UnbuiltNatives>()
            .map(|u| u.0.borrow().clone())
            .unwrap_or_default();
        out.sort();
        out.dedup();
        out
    }

    /// Evaluate a chunk and return its values (tests and a future debug
    /// console). Not attributed to any addon.
    pub fn eval(&self, chunk_name: &str, source: &str) -> Result<MultiValue> {
        Ok(self.lua.load(source).set_name(chunk_name).eval()?)
    }

    /// Close the profiler's frame. Call once per rendered frame.
    pub fn end_frame(&self) -> FrameSample {
        let mem = self.lua.used_memory();
        self.profiler.borrow_mut().end_frame(mem)
    }

    /// Current size of the Lua heap in bytes.
    pub fn memory_bytes(&self) -> usize {
        self.lua.used_memory()
    }

    // --- addons ---

    /// Read `folder/toc.xml` and run the addon's scripts in order, as that
    /// addon (so `Apollo.RegisterAddon` binds to it). A script error stops the
    /// addon's remaining scripts and is recorded in its `arErrors`; it is not
    /// returned. Only a missing or malformed toc.xml is an `Err`. The addon loads whatever its settings say: the
    /// PreGame screens load theirs this way; the in-game set goes through [`add_addons`](Self::add_addons).
    pub fn add_addon(&self, source: &dyn AddonSource, folder: &str) -> Result<AddonId> {
        let (folder, toc) = read_toc(source, folder)?;
        let id = self.push_record(AddonRecord::new(&toc, &folder));
        self.run_scripts(source, id, &toc);
        Ok(id)
    }

    /// Add the environment's addons as the client's addon manager does (FUN_140139ae0): a record for every addon
    /// in `entries` (in that order), with its `Addons.xml` settings from `settings`; then the ones that load
    /// ([`addon::will_load`] for `ctx`) collect the names their `<ReplaceAddon>`s name, and each of them not so
    /// named runs its scripts in list order. The rest stay [`AddonStatus::NotLoaded`]. A folder whose toc.xml is
    /// missing or malformed is logged and left out. Returns the records added. Call
    /// [`load_addons`](Self::load_addons) next.
    pub fn add_addons(
        &self,
        source: &dyn AddonSource,
        entries: &[AddonEntry],
        settings: &AddonsXml,
        ctx: &LoadContext,
    ) -> Vec<AddonId> {
        *self.host.load_context.borrow_mut() = Some(ctx.clone());
        let mut added: Vec<(AddonId, Toc, bool)> = Vec::new();
        for entry in entries {
            let (folder, toc) = match read_toc(source, &entry.folder) {
                Ok(t) => t,
                Err(e) => {
                    log::warn!(target: "lua", "addon {}: {e}", entry.folder);
                    continue;
                }
            };
            let mut record = AddonRecord::new(&toc, &folder);
            record.carbine = entry.carbine;
            if let Some(x) = settings.entry(&folder) {
                record.load_on_start = x.load_on_start;
                record.ignore_version = x.ignore_version;
                record.conditions = x.conditions.clone();
            }
            let loads = addon::will_load(
                &LoadFacts {
                    toc: &toc,
                    carbine: record.carbine,
                    load_on_start: record.load_on_start,
                    ignore_version: record.ignore_version,
                    conditions: &record.conditions,
                },
                ctx,
            );
            if !loads {
                record.status = AddonStatus::NotLoaded;
                log::info!(target: "lua", "addon {} ({folder}): not loaded by its settings", toc.name);
            }
            added.push((self.push_record(record), toc, loads));
        }
        let replaced: HashSet<&str> = added
            .iter()
            .filter(|(_, _, loads)| *loads)
            .flat_map(|(_, toc, _)| toc.replaces.iter().map(String::as_str))
            .collect();
        for (id, toc, loads) in &added {
            if !loads {
                continue;
            }
            if replaced.contains(toc.name.as_str()) {
                self.host.addons.borrow_mut()[*id].status = AddonStatus::NotLoaded;
                log::info!(target: "lua", "addon {}: replaced by another addon", toc.name);
                continue;
            }
            self.run_scripts(source, *id, toc);
        }
        added.into_iter().map(|(id, _, _)| id).collect()
    }

    fn push_record(&self, record: AddonRecord) -> AddonId {
        let mut addons = self.host.addons.borrow_mut();
        addons.push(record);
        addons.len() - 1
    }

    /// Run the addon's scripts in toc order as that addon; the first error stops the rest.
    fn run_scripts(&self, source: &dyn AddonSource, id: AddonId, toc: &Toc) {
        let folder = self.host.addons.borrow()[id].folder.clone();
        let mut status = AddonStatus::Registered;
        for script in &toc.scripts {
            let path = format!("{folder}/{script}");
            let Some(src) = source.read(&path) else {
                self.host.push_error(Some(id), format!("script not found: {path}"));
                status = AddonStatus::ScriptError;
                break;
            };
            let result =
                self.host.run_as(&self.lua, Some(id), script, || self.lua.load(&src[..]).set_name(&path).exec());
            if let Err(e) = result {
                self.host.report_error(&self.lua, Some(id), e.to_string());
                status = AddonStatus::ScriptError;
                break;
            }
        }
        self.host.addons.borrow_mut()[id].status = status;
        log::info!(target: "lua", "addon {} ({folder}): {} script(s), {status:?}", toc.name, toc.scripts.len());
    }

    /// Fire the built-in `ModuleLoaded` (index 60, no arguments), as FUN_140139ae0 does once every addon's scripts
    /// have run, then call `OnLoad` on every registered addon whose dependencies are loaded. The addons are walked
    /// in name order (the addon-node map FUN_140139ae0 walks, keyed by name and compared as UTF-16,
    /// FUN_1400454d0); one that loads loads in turn, depth first, each dependent it was the last dependency of, in
    /// name order (FUN_140185550 -> FUN_140185040 -> FUN_140185160). A dependency that names no addon becomes a
    /// placeholder that fails with "Package not found" (FUN_14013b140 makes it, FUN_140139ae0 fails it); a
    /// dependency that fails calls the dependent's `OnDependencyError(strDependency, strError)` (FUN_1401852b0
    /// through FUN_140137770). If that returns true the dependency is dropped and the addon loads once its other
    /// dependencies have; otherwise the addon fails with "Error in <dependency>: <error>". Names match case
    /// sensitively (FUN_1400454d0). **PROVISIONAL**: the client fails a placeholder when the walk reaches it by
    /// name; here the failures are reported after the walk, so `OnDependencyError` may come later relative to
    /// unrelated addons' `OnLoad`. A dependency whose scripts failed is reported to its dependents as failed too
    /// (the client leaves them waiting); circular dependencies are not traced.
    pub fn load_addons(&self) {
        let none = MultiValue::new();
        self.host.fire(&self.lua, "ModuleLoaded", &none);
        loop {
            self.load_ready_addons();
            if !self.fail_dependencies() {
                break;
            }
        }

        // Left over: dependencies that never load (circular).
        let stuck: Vec<(AddonId, String)> = {
            let addons = self.host.addons.borrow();
            addons
                .iter()
                .enumerate()
                .filter(|(_, a)| a.status == AddonStatus::Registered)
                .filter_map(|(i, a)| {
                    let dep = a
                        .registrations
                        .iter()
                        .flat_map(|r| &r.dependencies)
                        .find(|d| **d != a.name)?;
                    Some((i, dep.clone()))
                })
                .collect()
        };
        for (id, dep) in stuck {
            self.host.addons.borrow_mut()[id].status = AddonStatus::DependencyError;
            self.host
                .push_error(Some(id), format!("missing dependency: {dep}"));
        }
    }

    /// The registered addons in name order (UTF-16 code units, as FUN_1400454d0 compares them).
    fn by_name(&self, filter: impl Fn(&AddonRecord) -> bool) -> Vec<AddonId> {
        let addons = self.host.addons.borrow();
        let mut ids: Vec<AddonId> = (0..addons.len()).filter(|&i| filter(&addons[i])).collect();
        ids.sort_by(|&a, &b| addons[a].name.encode_utf16().cmp(addons[b].name.encode_utf16()));
        ids
    }

    /// Whether `id` is registered and every dependency but itself is running.
    fn ready(&self, id: AddonId) -> bool {
        let addons = self.host.addons.borrow();
        let a = &addons[id];
        a.status == AddonStatus::Registered
            && a.registrations.iter().flat_map(|r| &r.dependencies).all(|dep| {
                *dep == a.name || addons.iter().any(|o| &o.name == dep && o.running())
            })
    }

    /// Walk the registered addons in name order, starting each one that is ready and then its dependents.
    fn load_ready_addons(&self) {
        for id in self.by_name(|a| a.status == AddonStatus::Registered) {
            self.start_with_dependents(id);
        }
    }

    /// Start `id` if it is ready, then (depth first, in name order) every dependent that became ready.
    fn start_with_dependents(&self, id: AddonId) {
        if !self.ready(id) {
            return;
        }
        self.start_addon(id);
        if !self.host.addons.borrow()[id].running() {
            return;
        }
        let name = self.host.addons.borrow()[id].name.clone();
        let dependents = self.by_name(|a| {
            a.status == AddonStatus::Registered
                && a.registrations.iter().flat_map(|r| &r.dependencies).any(|d| *d == name)
        });
        for d in dependents {
            self.start_with_dependents(d);
        }
    }

    /// Report each registered addon's failed dependencies (missing, or failed
    /// to load) to its `OnDependencyError` (FUN_1401852b0). Returns whether
    /// any were reported.
    fn fail_dependencies(&self) -> bool {
        let failed: Vec<(AddonId, usize, String, String)> = {
            let addons = self.host.addons.borrow();
            let mut failed = Vec::new();
            for (i, a) in addons.iter().enumerate() {
                if a.status != AddonStatus::Registered {
                    continue;
                }
                for (r, reg) in a.registrations.iter().enumerate() {
                    for d in reg.dependencies.iter().filter(|d| **d != a.name) {
                        let error = match addons.iter().find(|o| &o.name == d) {
                            None => "Package not found".to_string(),
                            Some(o)
                                if matches!(
                                    o.status,
                                    AddonStatus::ScriptError | AddonStatus::DependencyError
                                ) =>
                            {
                                o.errors.last().cloned().unwrap_or_default()
                            }
                            Some(_) => continue,
                        };
                        failed.push((i, r, d.clone(), error));
                    }
                }
            }
            failed
        };
        let reported = !failed.is_empty();
        for (id, reg, dep, error) in failed {
            let table = {
                let addons = self.host.addons.borrow();
                if addons[id].status != AddonStatus::Registered {
                    continue;
                }
                addons[id].registrations[reg].table.clone()
            };
            let mut ignored = false;
            if has_function(&table, "OnDependencyError") {
                if let Ok(args) = (dep.as_str(), error.as_str()).into_lua_multi(&self.lua) {
                    let label = "OnDependencyError";
                    ignored = self
                        .host
                        .invoke(&self.lua, Some(id), label, Some(&table), label, &args)
                        .and_then(|r| r.into_iter().next())
                        .is_some_and(|v| !matches!(v, Value::Nil | Value::Boolean(false)));
                }
            }
            if ignored {
                let mut addons = self.host.addons.borrow_mut();
                addons[id].registrations[reg].dependencies.retain(|d| *d != dep);
            } else {
                self.host.addons.borrow_mut()[id].status = AddonStatus::DependencyError;
                self.host
                    .push_error(Some(id), format!("Error in {dep}: {error}"));
            }
        }
        reported
    }

    fn start_addon(&self, id: AddonId) {
        let tables: Vec<Table> = {
            let mut addons = self.host.addons.borrow_mut();
            let a = &mut addons[id];
            a.status = AddonStatus::Running;
            a.registrations.iter_mut().for_each(|r| r.loaded = true);
            a.registrations.iter().map(|r| r.table.clone()).collect()
        };
        let none = MultiValue::new();
        for (i, table) in tables.iter().enumerate() {
            if has_function(table, "OnLoad") {
                self.host
                    .invoke(&self.lua, Some(id), "OnLoad", Some(table), "OnLoad", &none);
            }
            if has_function(table, "GetAsyncLoadStatus") {
                self.host.addons.borrow_mut()[id].registrations[i].async_pending = true;
            }
        }
    }

    // --- saved data ---

    /// Call every running addon's `OnRestore(self, eLevel, tSavedData)` with the data `read` returns for its file
    /// (`FUN_140185b10` per addon, run by FUN_140139ae0 right after the `OnLoad` pass, so call this after
    /// [`load_addons`](Self::load_addons)). `read(stem, level)` answers the saved XML of [`saved_data::file_stem`]
    /// at that level, or `None` when there is no file (or no path for the level yet); a file that does not parse
    /// is logged and skipped. Levels go General, Account, Realm, Character per registration.
    pub fn restore_addon_data(&self, read: &dyn Fn(&str, SaveLevel) -> Option<String>) {
        for (id, stem, table) in self.saved_data_registrations("OnRestore") {
            for level in SaveLevel::ALL {
                let Some(xml) = read(&stem, level) else { continue };
                let data = match saved_data::xml_to_table(&self.lua, &xml) {
                    Ok(t) => t,
                    Err(e) => {
                        log::warn!(target: "lua", "{}: {e}", saved_data::file_name(&stem, level));
                        continue;
                    }
                };
                let args = MultiValue::from_vec(vec![Value::Number(level as i32 as f64), Value::Table(data)]);
                self.host.invoke(&self.lua, Some(id), "OnRestore", Some(&table), "OnRestore", &args);
            }
        }
    }

    /// Call every running addon's `OnSave(self, eLevel)` for each level in `levels` (those with a path, as
    /// `FUN_140135120` skips a level whose path is empty) and return the tables they gave as saved-data XML. A
    /// result that is not a table writes nothing (`FUN_14012e780` checks for type 5).
    pub fn save_addon_data(&self, levels: &[SaveLevel]) -> Vec<SavedFile> {
        let mut out = Vec::new();
        for (id, stem, table) in self.saved_data_registrations("OnSave") {
            for &level in levels {
                let args = MultiValue::from_vec(vec![Value::Number(level as i32 as f64)]);
                let Some(result) = self.host.invoke(&self.lua, Some(id), "OnSave", Some(&table), "OnSave", &args)
                else {
                    continue;
                };
                if let Some(Value::Table(t)) = result.into_iter().next() {
                    let addon = self.host.addons.borrow()[id].name.clone();
                    out.push(SavedFile { addon, stem: stem.clone(), level, xml: saved_data::table_to_xml(&t) });
                }
            }
        }
        out
    }

    /// Each running addon's registrations that define `callback`, with their file stems.
    fn saved_data_registrations(&self, callback: &str) -> Vec<(AddonId, String, Table)> {
        let addons = self.host.addons.borrow();
        let mut out = Vec::new();
        for (id, a) in addons.iter().enumerate().filter(|(_, a)| a.running()) {
            for (i, r) in a.registrations.iter().enumerate() {
                if has_function(&r.table, callback) {
                    out.push((id, saved_data::file_stem(&a.name, i), r.table.clone()));
                }
            }
        }
        out
    }

    /// Snapshot of the addon records (for diagnostics and `GetAddonInfo`).
    pub fn addons(&self) -> Vec<AddonRecord> {
        self.host.addons.borrow().clone()
    }

    // --- events, timers, input ---

    /// Fire an event from native code to every running handler. Handler
    /// errors are caught and recorded on their addon. Returns each handler's
    /// results (for events with a return format, e.g. `LoginError` `"S>b"`).
    pub fn fire_event(&self, event: &str, args: impl IntoLuaMulti) -> Result<Vec<MultiValue>> {
        let args = args.into_lua_multi(&self.lua)?;
        Ok(self.host.fire(&self.lua, event, &args))
    }

    /// Fire the frame's events, advance timers by `dt` seconds and poll
    /// addons still loading asynchronously. Call once per frame, before
    /// [`end_frame`](Self::end_frame).
    ///
    /// The UI's frame (FUN_1400e74a0) counts the frame, fires `NextFrame` (no
    /// arguments) and, every [`FRAME_COUNT_PERIOD`] frames, `FrameCount` with
    /// the count, before the rest of its work. Both fire only while
    /// `DAT_140c3c440[min(*DAT_140c63750, DAT_140c3c430)]` is 0, which both of
    /// its reachable entries are.
    ///
    /// While a world loads there are no frames ([`Units::is_world_loading`](crate::unit::Units::is_world_loading)), but
    /// for the first: `FUN_140538fd0` runs one of no length as it has loaded the addons (`0x140539541`).
    pub fn update(&self, dt: f64) {
        let loading = crate::unit::units(&self.lua).is_some_and(|u| u.is_world_loading());
        if loading && self.frames.get() != 0 {
            return;
        }
        let dt = if loading { 0.0 } else { dt };
        let frame = self.frames.get().wrapping_add(1);
        self.frames.set(frame);
        let none = MultiValue::new();
        self.host.fire(&self.lua, "NextFrame", &none);
        if frame.is_multiple_of(FRAME_COUNT_PERIOD) {
            match (frame as i64).into_lua_multi(&self.lua) {
                Ok(args) => drop(self.host.fire(&self.lua, "FrameCount", &args)),
                Err(e) => log::warn!(target: "lua", "FrameCount: {e}"),
            }
        }
        self.host.advance_timers(&self.lua, dt);
        self.poll_async_loads();
        crate::window::update_action_buttons(&self.lua);
        crate::bag_window::update(&self.lua);
        crate::item_slot_window::update(&self.lua);
        crate::buff_window::update(&self.lua);
        crate::zone_map::update(&self.lua);
        crate::mini_map::update(&self.lua);
        crate::primal_matrix::update(&self.lua);
    }

    /// Poll `GetAsyncLoadStatus` (`Apollo.AddonLoadStatus`: LoadingError -1,
    /// Loading 0, Loaded 1) until it reports done.
    fn poll_async_loads(&self) {
        let pending: Vec<(AddonId, usize, Table)> = {
            let addons = self.host.addons.borrow();
            addons
                .iter()
                .enumerate()
                .flat_map(|(i, a)| {
                    a.registrations
                        .iter()
                        .enumerate()
                        .filter(|(_, r)| r.async_pending)
                        .map(move |(j, r)| (i, j, r.table.clone()))
                })
                .collect()
        };
        let none = MultiValue::new();
        for (id, reg, table) in pending {
            let status = self
                .host
                .invoke(
                    &self.lua,
                    Some(id),
                    "GetAsyncLoadStatus",
                    Some(&table),
                    "GetAsyncLoadStatus",
                    &none,
                )
                .and_then(|v| v.into_iter().next())
                .and_then(|v| v.as_i64());
            // PROVISIONAL: anything but Loading ends polling.
            if status == Some(0) {
                continue;
            }
            self.host.addons.borrow_mut()[id].registrations[reg].async_pending = false;
            if status == Some(-1) {
                self.host
                    .push_error(Some(id), "asynchronous load failed".into());
            }
        }
    }

    /// Modifier key state for `Apollo.Is*KeyDown`.
    pub fn set_key_mods(&self, keys: KeyMods) {
        self.host.keys.set(keys);
    }

    /// Set a console variable visible to `Apollo.GetConsoleVariable`.
    /// A console variable's value, `None` while unknown.
    pub fn console_variable(&self, name: &str) -> Option<CVar> {
        self.host.cvars.borrow().get(name).cloned()
    }

    pub fn set_console_variable(&self, name: &str, value: CVar) {
        self.host.cvars.borrow_mut().set(name, value);
    }

    /// The console variable store this runtime uses, to share with the session's other runtimes
    /// ([`with_console_variables`](Self::with_console_variables)).
    pub fn console_variables_store(&self) -> ConsoleVariables {
        Rc::clone(&self.host.cvars)
    }

    /// This environment's addon manager, for the Options screen's natives to act on
    /// ([`crate::options::OptionsLink`]).
    pub fn addon_manager(&self) -> crate::options::AddonManager {
        crate::options::AddonManager::new(Rc::clone(&self.host), self.units())
    }

    /// Whether `RequestReloadUI` was called since the last call, clearing the request. The client checks its flag
    /// (world `+0x7328`) first in its per-frame UI update (FUN_14053a990): when set it reloads the UI
    /// (FUN_14053b4a0: the teardown FUN_140539640 saves the addons' data and writes `Addons.xml`, then
    /// FUN_140538fd0 builds the in-game UI and loads the addons again), clears the flag and skips the rest of
    /// that frame's UI work. The host does the reload; this runtime is the one it replaces.
    pub fn take_reload_request(&self) -> bool {
        self.host.reload_ui.replace(false)
    }

    /// The Options screen's `CallConfigure(name)` carried out: the addon's first registration's `OnConfigure(self)`,
    /// the callback `Apollo.RegisterAddon` names for a configurable addon (FUN_140134800). Returns whether there
    /// was one to call. **PROVISIONAL**: the client stores the name at the manager's `+0xe60` and its consumer is
    /// not traced; this calls the callback directly.
    pub fn configure_addon(&self, name: &str) -> bool {
        let found = {
            let addons = self.host.addons.borrow();
            addons.iter().position(|a| a.name == name).and_then(|id| {
                addons[id].registrations.first().map(|r| (id, r.table.clone()))
            })
        };
        let Some((id, table)) = found else { return false };
        if !has_function(&table, "OnConfigure") {
            return false;
        }
        self.host.invoke(&self.lua, Some(id), "OnConfigure", Some(&table), "OnConfigure", &MultiValue::new());
        true
    }

    /// The addon manager's `Addons.xml` (FUN_140138940): `APIVersion` the manager's (`+0x48`, the current
    /// version, [`addon::INGAME_API_VERSION`] in game), then an `<Addon>` for every addon record with its
    /// settings. `previous` is the file the addons were loaded with: its entries' `SubLoc` is kept, and the
    /// records it lists come first in its order, as the client creates the records of `Addons.xml`'s entries
    /// (FUN_1401380c0) before the ones its folder scan adds (FUN_1401396e0); the others follow in record order.
    /// FUN_140138940 writes the load conditions in its map's (key) order and leaves out those set to Default.
    pub fn addons_xml(&self, api_version: i64, previous: &AddonsXml) -> AddonsXml {
        let addons = self.host.addons.borrow();
        let mut entries: Vec<(usize, addon::AddonsXmlEntry)> = addons
            .iter()
            .filter(|a| !a.folder.is_empty())
            .enumerate()
            .map(|(i, a)| {
                let name = a.folder.rsplit('/').next().unwrap_or(&a.folder).to_owned();
                let old = previous.entries.iter().position(|e| e.folder.eq_ignore_ascii_case(&name));
                let mut conditions: Vec<(String, i32)> =
                    a.conditions.iter().filter(|(_, t)| *t != addon::load_type::DEFAULT).cloned().collect();
                conditions.sort();
                let entry = addon::AddonsXmlEntry {
                    sub_loc: old.map(|o| previous.entries[o].sub_loc.clone()).unwrap_or_default(),
                    folder: name,
                    carbine: a.carbine,
                    load_on_start: a.load_on_start,
                    ignore_version: a.ignore_version,
                    conditions,
                };
                (old.unwrap_or(previous.entries.len() + i), entry)
            })
            .collect();
        entries.sort_by_key(|(order, _)| *order);
        AddonsXml { api_version, entries: entries.into_iter().map(|(_, e)| e).collect() }
    }

    /// A global anchor `Apollo.SetGlobalAnchor` set: (x, y).
    pub fn global_anchor(&self, name: &str) -> Option<(f32, i32)> {
        self.host.global_anchors.borrow().get(name).copied()
    }

    /// The nav text anchor `Apollo.SetNavTextAnchor` set last, if any.
    pub fn nav_text_anchor(&self) -> Option<crate::NavTextAnchor> {
        self.host.nav_text_anchor.get()
    }

    // --- units ---

    /// Attach the units addons can reach. `Unit` handles resolve against them from now on.
    pub fn attach_units(&mut self, units: Rc<crate::unit::Units>) {
        units.sync_console_variables(&self.host.cvars.borrow());
        self.lua.set_app_data(units);
    }

    /// Attach the currency tables and strings the `Game.Money` methods read (denominations, names).
    pub fn attach_currencies(&mut self, data: Rc<crate::money::CurrencyData>) {
        self.lua.set_app_data(data);
    }

    /// Attach the table rows some libraries name constants after ([`crate::catalog::ROW_CONSTANTS`]).
    pub fn attach_lib_rows(&mut self, rows: Rc<crate::catalog::LibRows>) {
        self.lua.set_app_data(rows);
    }

    /// Attach the item tables and strings the `Game.ItemData` methods read.
    pub fn attach_items(&mut self, data: Rc<crate::item::ItemData>) {
        self.lua.set_app_data(data);
    }

    /// The attached units, if any.
    pub fn units(&self) -> Option<Rc<crate::unit::Units>> {
        crate::unit::units(&self.lua)
    }

    /// Runs the documents' pending ready callbacks ([`run_doc_callbacks`](crate::window::run_doc_callbacks)) and
    /// fires the events the attached units queued as they applied the server's messages
    /// ([`Units::drain_ui_events`](crate::Units::drain_ui_events)), oldest first; returns how many fired. The callbacks come
    /// first, but after what a login brings with the UI ([`crate::ui_event::DocumentsAt`]). A buff
    /// event of a unit outside the player's group fires only while a `BuffContainerWindow` shows that unit.
    pub fn fire_unit_events(&self) -> usize {
        let Some(units) = self.units() else { return 0 };
        let fired = self.fire_queued(units.drain_ui_events());
        units.dialog_after_events();
        fired
    }

    /// [`Self::fire_unit_events`] for the store's environment, with the events the client fires on its UI manager
    /// ([`Units::drain_store_events`](crate::Units::drain_store_events)).
    pub fn fire_store_events(&self) -> usize {
        let Some(units) = self.units() else { return 0 };
        self.fire_queued(units.drain_store_events())
    }

    fn fire_queued(&self, events: Vec<crate::ui_event::UiEvent>) -> usize {
        let run_documents = || {
            if let Err(e) = crate::window::run_doc_callbacks(&self.lua) {
                log::warn!("document callbacks: {e}");
            }
        };
        let Some(units) = self.units() else { return 0 };
        let windows = crate::window::ui(&self.lua).ok();
        let (before, events_len) = (units.events_before_documents(events.len()), events.len());
        // At a login the character is not loaded yet when the documents are ready, although 0x0061 may be among the
        // messages already taken here.
        let run_documents = || {
            let info = crate::gamelib::game_info(&self.lua).filter(|_| before > 0);
            let loaded = info.as_ref().map(|i| i.loaded.replace(false));
            run_documents();
            if let (Some(i), Some(loaded)) = (info, loaded) {
                i.loaded.set(loaded);
            }
        };
        let mut fired = 0;
        for (i, e) in events.into_iter().enumerate() {
            if i == before {
                run_documents();
            }
            if let Some(unit) = e.buff_window_unit {
                if !windows.as_ref().is_some_and(|w| w.shows_buffs_of(unit)) {
                    continue;
                }
            }
            // What its handlers have the natives fire comes before the next event, as the client fires it within the native
            // (the "Quest Accepted" line an addon posts, before the NPC's answer that came after the quest's state).
            let handled = crate::ui_event::fire_now(&self.lua, &units, || crate::ui_event::fire(&self.lua, &units, e));
            fired += usize::from(handled);
        }
        if before == events_len {
            run_documents();
        }
        fired
    }

    /// A Lua `Unit` handle on unit `id` (for `GameLib.GetPlayerUnit` and the unit events).
    pub fn unit(&self, id: u32) -> Result<mlua::AnyUserData> {
        Ok(self.lua.create_userdata(crate::unit::LuaUnit(id))?)
    }

    // --- windows ---

    /// Attach the window system: `Apollo.LoadForm`, `XmlDoc` and the window
    /// methods work on `tree` from now on, drawing with `res` and reading
    /// form files through `files`. The resources' localised strings also
    /// back `Apollo.GetString`.
    pub fn attach_ui(
        &mut self,
        tree: Rc<RefCell<WindowTree>>,
        res: Rc<RefCell<UiResources>>,
        files: Rc<dyn UiFiles>,
    ) {
        self.set_strings(
            res.borrow()
                .strings
                .iter()
                .map(|(k, v)| (k.clone(), v.clone())),
        );
        self.host.texts.replace(res.borrow().texts.clone());
        self.lua
            .set_app_data(Rc::new(UiHost::new(tree, res, files)));
    }

    /// The attached window system, if any.
    pub fn ui(&self) -> Option<Rc<UiHost>> {
        crate::window::ui(&self.lua).ok()
    }

    /// Deliver queued window events (clicks, edit-box returns, ...) and
    /// `XmlDoc` load callbacks to their Lua handlers. Call once per frame
    /// after feeding input to the tree. Handler errors are caught and
    /// recorded on their addon. Does nothing until [`Self::attach_ui`].
    pub fn dispatch_ui_events(&self) {
        if self.ui().is_none() {
            return;
        }
        if let Err(e) = crate::window::dispatch(&self.lua) {
            log::warn!(target: "lua", "window event dispatch: {e}");
        }
    }

    /// Load a form with a handler table built by native code (the client's
    /// own forms, e.g. `LoginWindow` in `UI/ClientLoginForms.xml`).
    /// `parent` is a stratum name or `None` for the default stratum.
    pub fn load_form(
        &self,
        path: &str,
        form: &str,
        parent: Option<&str>,
        handler: Table,
    ) -> Result<Option<WindowId>> {
        let source = Value::String(self.lua.create_string(path)?);
        let parent = match parent {
            Some(p) => Value::String(self.lua.create_string(p)?),
            None => Value::Nil,
        };
        Ok(crate::window::load_form(
            &self.lua,
            source,
            form,
            parent,
            Some(handler),
        )?)
    }

    /// Localised strings for `Apollo.GetString`.
    pub fn set_strings(&self, strings: impl IntoIterator<Item = (String, String)>) {
        self.host.strings.borrow_mut().extend(strings);
    }
}

/// An addon folder offered to [`LuaRuntime::add_addons`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddonEntry {
    /// The folder's data path, e.g. `UI/Abilities`.
    pub folder: String,
    /// Found among the game's own addons (`UI\Addons`, `UI`), not the user's `Addons` folder: FUN_140538fd0 lists
    /// those with FUN_1401396e0's flag 1, which marks the record Carbine (`+0x108`).
    pub carbine: bool,
}

/// `folder` normalized, and its parsed toc.xml.
fn read_toc(source: &dyn AddonSource, folder: &str) -> Result<(String, Toc)> {
    let folder = normalize(folder).trim_end_matches('/').to_owned();
    let toc_path = format!("{folder}/toc.xml");
    let toc = parse_toc(&source.read(&toc_path).ok_or(Error::MissingFile(toc_path))?)?;
    Ok((folder, toc))
}

fn has_function(t: &Table, name: &str) -> bool {
    t.get::<Value>(name).is_ok_and(|v| v.is_function())
}

/// Check every `interval` VM instructions whether the running call has gone on
/// too long; warn, and abort it if the profiler is configured to.
/// Give a library the client's natives its module does not build yet ([`crate::catalog`]), as errors naming them,
/// so an addon calling one stops with that message instead of calling nil. A table with a metatable answers unknown
/// names itself (the PreGame stand-ins) and is left alone.
fn fill_unbuilt_natives(lua: &Lua, name: &'static str, table: &Table) -> mlua::Result<()> {
    let Some(def) = crate::catalog::lib(name) else { return Ok(()) };
    if table.metatable().is_some() {
        return Ok(());
    }
    for &(f, addr) in def.functions {
        if table.raw_get::<Value>(f)?.is_nil() {
            table.raw_set(f, crate::catalog::unimplemented(lua, def.name, f, addr)?)?;
        }
    }
    Ok(())
}

fn install_watchdog(lua: &Lua, interval: u32, profiler: Rc<RefCell<Profiler>>) -> mlua::Result<()> {
    let triggers = HookTriggers::new().every_nth_instruction(interval);
    lua.set_global_hook(triggers, move |_, debug| {
        let verdict = profiler.borrow_mut().check_runaway(Instant::now());
        match verdict {
            None => Ok(VmState::Continue),
            Some(Runaway::Warn {
                addon,
                label,
                elapsed,
            }) => {
                let src = debug.source();
                log::warn!(
                    target: "lua::perf",
                    "{addon}:{label} still running after {:.0} ms (at {}:{})",
                    elapsed.as_secs_f64() * 1000.0,
                    src.short_src.as_deref().unwrap_or("?"),
                    debug.current_line().map_or(-1, |l| l as i64),
                );
                Ok(VmState::Continue)
            }
            Some(Runaway::Abort {
                addon,
                label,
                elapsed,
                limit,
            }) => {
                log::error!(
                    target: "lua::perf",
                    "{addon}:{label} stopped by the watchdog after {:.0} ms",
                    elapsed.as_secs_f64() * 1000.0
                );
                // The client's message (hook FUN_1400f45f0).
                Err(mlua::Error::runtime(format!(
                    "Lua event handler has exceeded {} ms.",
                    limit.as_millis()
                )))
            }
        }
    })
}

/// Route `print` to the log rather than stdout.
fn install_print(lua: &Lua) -> mlua::Result<()> {
    let tostring: Function = lua.globals().get("tostring")?;
    let print = lua.create_function(move |_, args: Variadic<Value>| {
        let mut line = String::new();
        for (i, v) in args.into_iter().enumerate() {
            if i > 0 {
                line.push('\t');
            }
            let s: mlua::LuaString = tostring.call(v)?;
            line.push_str(&s.to_string_lossy());
        }
        log::info!(target: "lua", "{line}");
        Ok(())
    })?;
    lua.globals().set("print", print)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    struct Answer;

    impl ApiModule for Answer {
        fn name(&self) -> &'static str {
            "AnswerLib"
        }
        fn build(&self, lua: &Lua) -> mlua::Result<Table> {
            let t = lua.create_table()?;
            t.set("Get", lua.create_function(|_, ()| Ok(42))?)?;
            Ok(t)
        }
    }

    fn runtime() -> LuaRuntime {
        LuaRuntime::with_profiler(ProfilerConfig::default()).unwrap()
    }

    #[test]
    fn require_returns_registered_module() {
        let mut rt = runtime();
        rt.register(Answer).unwrap();
        let v = rt
            .eval(
                "test",
                r#"local A = require "AnswerLib"; return A.Get() + AnswerLib.Get()"#,
            )
            .unwrap();
        assert_eq!(v.into_iter().next().unwrap().as_i64(), Some(84));
    }

    #[test]
    fn require_unknown_module_fails() {
        let rt = runtime();
        assert!(rt.exec("Test", "test", br#"require "Nope""#).is_err());
    }

    #[test]
    fn duplicate_module_rejected() {
        let mut rt = runtime();
        rt.register(Answer).unwrap();
        assert!(matches!(
            rt.register(Answer),
            Err(Error::DuplicateModule(_))
        ));
    }

    struct Lazy(Rc<RefCell<u32>>);

    impl ApiModule for Lazy {
        fn name(&self) -> &'static str {
            "LazyLib"
        }
        fn preload(&self) -> bool {
            true
        }
        fn build(&self, lua: &Lua) -> mlua::Result<Table> {
            *self.0.borrow_mut() += 1;
            lua.create_table()
        }
    }

    #[test]
    fn preload_module_built_on_first_require() {
        let mut rt = runtime();
        let builds = Rc::new(RefCell::new(0));
        rt.register(Lazy(Rc::clone(&builds))).unwrap();
        let v = rt.eval("test", "return LazyLib == nil").unwrap();
        assert_eq!(v.into_iter().next().unwrap().as_boolean(), Some(true));
        assert_eq!(*builds.borrow(), 0);

        let v = rt
            .eval(
                "test",
                r#"local a = require "LazyLib"; local b = require "LazyLib"; return a == b and a == LazyLib"#,
            )
            .unwrap();
        assert_eq!(v.into_iter().next().unwrap().as_boolean(), Some(true));
        assert_eq!(*builds.borrow(), 1);
    }

    #[test]
    fn client_library_set() {
        let rt = runtime();
        let v = rt
            .eval(
                "test",
                "return io == nil and coroutine == nil and os.time ~= nil and bit32 ~= nil",
            )
            .unwrap();
        assert_eq!(v.into_iter().next().unwrap().as_boolean(), Some(true));
    }

    #[test]
    fn print_does_not_error() {
        let rt = runtime();
        rt.exec("Test", "test", br#"print("hi", 1, nil, {})"#)
            .unwrap();
    }

    #[test]
    fn exec_is_profiled_per_addon() {
        let rt = runtime();
        rt.exec(
            "Alpha",
            "a.lua",
            b"Big = {} for i = 1, 10000 do Big[i] = i end",
        )
        .unwrap();
        rt.exec("Beta", "b.lua", b"local x = 1").unwrap();
        rt.exec("Beta", "b.lua", b"error('boom')").unwrap_err();
        let frame = rt.end_frame();
        assert_eq!(frame.calls, 3);

        let p = rt.profiler();
        let alpha = p.addon("Alpha").unwrap();
        let beta = p.addon("Beta").unwrap();
        assert_eq!((alpha.total_calls, beta.total_calls), (1, 2));
        assert_eq!(beta.errors, 1);
        // The 10k-entry table is kept alive by a global, so it stays on Alpha's tab.
        assert!(alpha.memory_bytes > 10_000 * 8, "{}", alpha.memory_bytes);
        assert!(p.report().contains("Alpha"));
    }

    #[test]
    fn watchdog_aborts_runaway_script() {
        let rt = LuaRuntime::with_profiler(ProfilerConfig {
            runaway_warn: Duration::from_millis(10),
            runaway_abort: Some(Duration::from_millis(50)),
            watchdog_interval: 1000,
            ..ProfilerConfig::default()
        })
        .unwrap();
        let err = rt
            .exec("Spinner", "spin.lua", b"while true do end")
            .unwrap_err();
        assert!(
            err.to_string()
                .contains("Lua event handler has exceeded 50 ms."),
            "{err}"
        );

        let p = rt.profiler();
        assert_eq!(p.depth(), 0);
        assert_eq!(p.addon("Spinner").unwrap().errors, 1);
    }
}
