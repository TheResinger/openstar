//! `AlienFxLib` (preloaded, `FUN_1404ea090`): the Alienware lighting the Integrations addon drives.
//!
//! `CanUse` (`0x1404e9290`) and `IsReady` (`0x1404e9300`) are true only once the AlienFX manager (`DAT_140c63658`)
//! has started (`+0x2c`) and found a device (`+0x28`, `IsReady` also its device list at `+0x20`), with the option
//! flag `DAT_140c3cb90[...]` set. Openstar has no AlienFX runtime, so the manager never starts and both answer as the
//! client does on a machine without one: false. The other natives are the catalogue's errors; the UI calls them only
//! after `CanUse` and `IsReady`.

use mlua::{Lua, Table};

use crate::module::ApiModule;

/// `AlienFxLib`.
#[derive(Default)]
pub struct AlienFxLib;

impl ApiModule for AlienFxLib {
    fn name(&self) -> &'static str {
        "AlienFxLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        t.set("CanUse", lua.create_function(|_, ()| Ok(false))?)?;
        t.set("IsReady", lua.create_function(|_, ()| Ok(false))?)?;
        crate::catalog::set_library_constants(lua, &t, "AlienFxLib")?;
        Ok(t)
    }
}
