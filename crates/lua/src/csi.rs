//! `CSIsLib` (preloaded, `FUN_140755330`): client-side interactions (keypads, rapid tapping, press and hold).
//!
//! The world keeps the running interaction at `+0x7188`, and every native goes through it (its vtable). Openstar
//! handles none of the messages that start one, so none is ever running, and each native answers as the client
//! does with that pointer unset: `GetActiveCSI` gives nil, `IsCSIRunning` false, and `StartActiveCSI`,
//! `CancelActiveCSI`, `CSIProcessInteraction`, `SelectCSIOption` and `GetTimeRemainingForActiveCSI` do nothing and
//! return nothing.
//!
//! Not yet: the interaction messages and the interaction itself (`GetActiveCSI`'s table, the vtable calls).

use mlua::{Lua, MultiValue, Table};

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
        t.set("IsCSIRunning", lua.create_function(|_, _: MultiValue| Ok(false))?)?;
        // `FUN_140755000`: nil with no interaction, else a table of it (vtable `+0x68`).
        t.set("GetActiveCSI", lua.create_function(|_, _: MultiValue| Ok(mlua::Value::Nil))?)?;
        // `FUN_1407550d0` / `FUN_140755100` / `FUN_1407551c0` / `FUN_140755220` (vtable `+0x50` / `+0x58` /
        // `+0x20` or `+0x28` / `+0x30`) and `FUN_1407552c0` (the time left, vtable `+0x40`): no results without one.
        for name in [
            "StartActiveCSI",
            "CancelActiveCSI",
            "CSIProcessInteraction",
            "SelectCSIOption",
            "GetTimeRemainingForActiveCSI",
        ] {
            t.set(name, lua.create_function(|_, _: MultiValue| Ok(()))?)?;
        }
        crate::catalog::set_library_constants(lua, &t, "CSIsLib")?;
        Ok(t)
    }
}
