use std::collections::HashSet;

use mlua::{Function, Lua, LuaOptions, MultiValue, StdLib, Table, Value, Variadic};

use crate::{ApiModule, Error, Result};

/// Registry key of the table that holds the libraries `require` can return.
const MODULES_KEY: &str = "openstar.modules";

/// Standard libraries opened for addons. **PROVISIONAL**: the real client's
/// sandbox (which of io/os/debug/package it removes) is still being RE'd; until
/// then addons get only the pure libraries.
fn addon_stdlib() -> StdLib {
    StdLib::TABLE | StdLib::STRING | StdLib::MATH
}

/// One Lua state with the addon API installed.
pub struct LuaRuntime {
    lua: Lua,
    modules: HashSet<&'static str>,
}

impl LuaRuntime {
    pub fn new() -> Result<Self> {
        let lua = Lua::new_with(addon_stdlib(), LuaOptions::default())?;
        lua.set_named_registry_value(MODULES_KEY, lua.create_table()?)?;
        install_print(&lua)?;
        install_require(&lua)?;
        Ok(Self {
            lua,
            modules: HashSet::new(),
        })
    }

    pub fn lua(&self) -> &Lua {
        &self.lua
    }

    /// Install a native library: set it as a global and make it `require`-able.
    pub fn register(&mut self, module: &dyn ApiModule) -> Result<()> {
        let name = module.name();
        if !self.modules.insert(name) {
            return Err(Error::DuplicateModule(name.to_owned()));
        }
        let table = module.build(&self.lua)?;
        let modules: Table = self.lua.named_registry_value(MODULES_KEY)?;
        modules.set(name, &table)?;
        self.lua.globals().set(name, table)?;
        Ok(())
    }

    /// Run a chunk of addon source. `chunk_name` shows up in error tracebacks,
    /// so pass the addon's file path.
    pub fn exec(&self, chunk_name: &str, source: &[u8]) -> Result<()> {
        self.lua.load(source).set_name(chunk_name).exec()?;
        Ok(())
    }

    /// Evaluate an expression or chunk and return its values (mostly for tests
    /// and a future debug console).
    pub fn eval(&self, chunk_name: &str, source: &str) -> Result<MultiValue> {
        Ok(self.lua.load(source).set_name(chunk_name).eval()?)
    }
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

/// `require "Name"` returns a registered native library. Loading Lua files
/// through `require` (addon-to-addon dependencies) is not wired up yet.
fn install_require(lua: &Lua) -> mlua::Result<()> {
    let require = lua.create_function(|lua, name: String| {
        let modules: Table = lua.named_registry_value(MODULES_KEY)?;
        match modules.get::<Value>(name.as_str())? {
            Value::Nil => Err(mlua::Error::runtime(format!(
                "require: no native library named `{name}`"
            ))),
            v => Ok(v),
        }
    })?;
    lua.globals().set("require", require)
}

#[cfg(test)]
mod tests {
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

    #[test]
    fn require_returns_registered_module() {
        let mut rt = LuaRuntime::new().unwrap();
        rt.register(&Answer).unwrap();
        let v = rt
            .eval("test", r#"local A = require "AnswerLib"; return A.Get() + AnswerLib.Get()"#)
            .unwrap();
        assert_eq!(v.into_iter().next().unwrap().as_i64(), Some(84));
    }

    #[test]
    fn require_unknown_module_fails() {
        let rt = LuaRuntime::new().unwrap();
        assert!(rt.exec("test", br#"require "Nope""#).is_err());
    }

    #[test]
    fn duplicate_module_rejected() {
        let mut rt = LuaRuntime::new().unwrap();
        rt.register(&Answer).unwrap();
        assert!(matches!(rt.register(&Answer), Err(Error::DuplicateModule(_))));
    }

    #[test]
    fn unsafe_libs_absent() {
        let rt = LuaRuntime::new().unwrap();
        let v = rt.eval("test", "return io == nil and os == nil").unwrap();
        assert_eq!(v.into_iter().next().unwrap().as_boolean(), Some(true));
    }

    #[test]
    fn print_does_not_error() {
        let rt = LuaRuntime::new().unwrap();
        rt.exec("test", br#"print("hi", 1, nil, {})"#).unwrap();
    }
}
