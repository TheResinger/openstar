//! `GameLib.GetDefaultRecallCommand` / `SetDefaultRecallCommand`: the recall the Recall button uses.
//!
//! The game object keeps it at `+0x7548`, 18 (`CodeEnumRecallCommand.BindPoint`) from its set-up
//! (`FUN_1403e1400`, `0x1403e3248`). `SetDefaultRecallCommand(e)` (`FUN_1406fbed0`) stores a value only if it is
//! one of the recall commands (mask `0x302c0000`: 18 BindPoint, 19 House, 21 Warplot, 28 Illium, 29 Thayd) and
//! returns nothing; `GetDefaultRecallCommand()` (`FUN_1406fbf10`) returns it. The key binding that recalls
//! (`FUN_1404d7a10` case `0x98`) runs the command stored here.

use std::cell::Cell;
use std::rc::Rc;

use mlua::{Lua, Table};

/// The value at start-up: `BindPoint`.
pub const DEFAULT_RECALL: u32 = 18;

/// Whether `FUN_1406fbed0` accepts `command`.
pub fn is_recall_command(command: u32) -> bool {
    command < 0x1e && (0x302c_0000u32 >> command) & 1 != 0
}

/// Adds the two natives to `GameLib`, over one stored command.
pub(crate) fn add_recall_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    let command = Rc::new(Cell::new(DEFAULT_RECALL));
    let get = command.clone();
    t.set("GetDefaultRecallCommand", lua.create_function(move |_, ()| Ok(get.get()))?)?;
    t.set(
        "SetDefaultRecallCommand",
        lua.create_function(move |_, value: f64| {
            // `luaL_checkinteger`, then compared unsigned: a negative command is refused.
            let value = value as i64 as i32 as u32;
            if is_recall_command(value) {
                command.set(value);
            }
            Ok(())
        })?,
    )?;
    Ok(())
}
