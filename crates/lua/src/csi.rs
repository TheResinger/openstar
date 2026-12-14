//! `CSIsLib` (preloaded, `FUN_140755330`): client-side interactions (keypads, rapid tapping, press and hold), so
//! far only whether one is running.
//!
//! The world keeps the running interaction at `+0x7188`. Openstar handles none of the messages that start one, so
//! none is ever running: `IsCSIRunning` answers as the client does with that pointer unset.
//!
//! Not yet: the interaction messages and the other natives.

use mlua::{Lua, Table};

use crate::module::ApiModule;

/// `CSIsLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct CsisLib;

impl ApiModule for CsisLib {
    fn name(&self) -> &'static str {
        "CSIsLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // `FUN_140755130`: false with no world or no interaction at world `+0x7188`, else its vtable `+0x48`.
        t.set("IsCSIRunning", lua.create_function(|_, ()| Ok(false))?)?;
        crate::catalog::set_library_constants(lua, &t, "CSIsLib")?;
        Ok(t)
    }
}
