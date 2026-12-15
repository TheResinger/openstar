//! `Tooltip` (opened at startup, `FUN_1406f26c0`): its constants, and the four form natives the client gives it.
//!
//! `GetItemTooltipForm`, `GetSpellTooltipForm`, `GetBuffTooltipForm` and `GetHousingBuffTooltipForm` are all
//! `FUN_1406dcea0`, which returns nil: placeholders until the ToolTips addon replaces them with its own functions
//! (`ToolTips:CreateCallNames`). An addon that calls one before that gets nil.

use mlua::{Lua, Table, Value};

use crate::module::ApiModule;

/// `Tooltip`.
#[derive(Default)]
pub struct TooltipLib;

impl ApiModule for TooltipLib {
    fn name(&self) -> &'static str {
        "Tooltip"
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        for name in ["GetItemTooltipForm", "GetSpellTooltipForm", "GetBuffTooltipForm", "GetHousingBuffTooltipForm"] {
            // FUN_1406dcea0.
            t.set(name, lua.create_function(|_, _: mlua::MultiValue| Ok(Value::Nil))?)?;
        }
        crate::catalog::set_library_constants(lua, &t, "Tooltip")?;
        Ok(t)
    }
}
