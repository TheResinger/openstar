//! The globals the window classes register next to their `Apollo.<Class>` metatables: tables of enums only.
//!
//! Each class's registration (for the zone map `FUN_1405379e0`) builds the `Apollo.<Class>` method table, then
//! `luaL_register`s a global of the class's name with an empty function list (`FUN_140057020`, e.g.
//! `DAT_140b720b8`) and sets its enums on it.
//!
//! **PROVISIONAL**: registered in every environment, as `Window` is; the classes are registered with the UI
//! manager's Lua state (`param_1 + 400`), which has not been told apart per environment.

use mlua::{Lua, Table};

use crate::module::ApiModule;

/// `ZoneMapWindow` (`FUN_1405379e0`): `CodeEnumDisplayMode`.
pub struct ZoneMapWindowLib;

impl ApiModule for ZoneMapWindowLib {
    fn name(&self) -> &'static str {
        "ZoneMapWindow"
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::apollo::set_enum(
            lua,
            &t,
            "CodeEnumDisplayMode",
            &[("SuperPanning", 1), ("Panning", 2), ("Scaled", 3), ("Continent", 4), ("World", 5), ("SolarSystem", 6)],
        )?;
        Ok(t)
    }
}
