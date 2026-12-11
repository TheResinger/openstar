use std::cell::{Ref, RefCell, RefMut};
use std::collections::HashSet;
use std::rc::Rc;
use std::time::Instant;

use mlua::{Function, HookTriggers, Lua, MultiValue, Table, Value, Variadic, VmState};

use crate::profiler::{FrameSample, Profiler, ProfilerConfig, Runaway};
use crate::{stdlib, ApiModule, Error, Result};

/// One Lua state with the addon API installed: one per UI environment, as in
/// the client, where each CUIMgr (PreGame, in-game, Options, ...) owns its own
/// `lua_State` and all of that environment's addons share it (`LUA_API.md`
/// sections 2 and 3).
///
/// Every entry from native code into Lua should go through
/// [`call_as`](Self::call_as) (or [`exec`](Self::exec)) so the profiler can
/// attribute time and memory to the addon, and the client should call
/// [`end_frame`](Self::end_frame) once per rendered frame.
pub struct LuaRuntime {
    lua: Lua,
    modules: HashSet<&'static str>,
    profiler: Rc<RefCell<Profiler>>,
}

impl LuaRuntime {
    /// A runtime with the profiler configured from the environment
    /// ([`ProfilerConfig::from_env`]).
    pub fn new() -> Result<Self> {
        Self::with_profiler(ProfilerConfig::from_env())
    }

    pub fn with_profiler(config: ProfilerConfig) -> Result<Self> {
        let lua = stdlib::new_state()?;
        install_print(&lua)?;

        let watchdog_interval = config.watchdog_interval;
        let profiler = Rc::new(RefCell::new(Profiler::new(config)));
        if watchdog_interval > 0 {
            install_watchdog(&lua, watchdog_interval, Rc::clone(&profiler))?;
        }

        Ok(Self {
            lua,
            modules: HashSet::new(),
            profiler,
        })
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
        let package: Table = self.lua.globals().get("package")?;
        if module.preload() {
            let opener = self.lua.create_function(move |lua, _: Value| {
                let table = module.build(lua)?;
                // PROVISIONAL: the client's openers are assumed to call
                // luaL_register, which also sets the global.
                lua.globals().set(module.name(), &table)?;
                Ok(table)
            })?;
            package.get::<Table>("preload")?.set(name, opener)?;
        } else {
            let table = module.build(&self.lua)?;
            package.get::<Table>("loaded")?.set(name, &table)?;
            self.lua.globals().set(name, table)?;
        }
        Ok(())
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
        self.profiler
            .borrow_mut()
            .enter(addon, label, Instant::now(), self.lua.used_memory());
        let result = f(&self.lua);
        self.profiler
            .borrow_mut()
            .exit(Instant::now(), self.lua.used_memory(), result.is_ok());
        Ok(result?)
    }

    /// Run a chunk of `addon`'s source. `chunk_name` shows up in error
    /// tracebacks, so pass the file path.
    pub fn exec(&self, addon: &str, chunk_name: &str, source: &[u8]) -> Result<()> {
        self.call_as(addon, chunk_name, |lua| {
            lua.load(source).set_name(chunk_name).exec()
        })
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
}

/// Check every `interval` VM instructions whether the running call has gone on
/// too long; warn, and abort it if the profiler is configured to.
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
