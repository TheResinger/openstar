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

/// `MatrixWindow` (`FUN_1406e7f70`, the Primal Matrix): `CodeEnumPrimalMatrixRewardType` (the name and value pairs
/// at `0x140c33d50`, set by `FUN_1400f06f0`), `CodeEnumPrimalMatrixNodeVisualType` and
/// `CodeEnumPrimalMatrixNodeState`.
pub struct MatrixWindowLib;

impl ApiModule for MatrixWindowLib {
    fn name(&self) -> &'static str {
        "MatrixWindow"
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::apollo::set_enum(
            lua,
            &t,
            "CodeEnumPrimalMatrixRewardType",
            &[
                ("None", 0),
                ("RewardProperty", 1),
                ("AbilityPoint", 2),
                ("AMPPoint", 3),
                ("AbilityUnlock", 4),
                ("UnitProperty", 5),
            ],
        )?;
        crate::apollo::set_enum(
            lua,
            &t,
            "CodeEnumPrimalMatrixNodeVisualType",
            &[("Red", 0), ("Green", 1), ("Blue", 2), ("Purple", 3), ("Mixed", 4)],
        )?;
        crate::apollo::set_enum(
            lua,
            &t,
            "CodeEnumPrimalMatrixNodeState",
            &[("Locked", 0), ("Unlocked", 1), ("Started", 2), ("Completed", 3)],
        )?;
        Ok(t)
    }
}
