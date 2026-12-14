//! `GameLib.GetDefaultRecallCommand` / `SetDefaultRecallCommand`: the recall the Recall button uses.
//!
//! The game object keeps it at `+0x7548`, 18 (`CodeEnumRecallCommand.BindPoint`) from its set-up
//! (`FUN_1403e1400`, `0x1403e3248`). `SetDefaultRecallCommand(e)` (`FUN_1406fbed0`) stores a value only if it is
//! one of the recall commands (mask `0x302c0000`: 18 BindPoint, 19 House, 21 Warplot, 28 Illium, 29 Thayd) and
//! returns nothing; `GetDefaultRecallCommand()` (`FUN_1406fbf10`) returns it. The key binding that recalls
//! (`FUN_1404d7a10` case `0x98`) runs the command stored here.
//!
//! The bind point (`world + 0x1694`, `spec/protocol/0x016D-BindPointSet.md`) comes from 0x025E
//! CharacterInitialize `+0xd4` (`FUN_1403b5f80`) and 0x016D BindPointSet (`FUN_1403cbb10`).
//! `HasBindPoint()` (`FUN_1406fbe80`) is whether `BindPoint.tbl` has that row (`FUN_1401ed460`).
//! `GetBindPoint()` (`FUN_1406fbcf0`) renders text 173882 (`0x2a73a`, `$?b/$bindpoint/Unbound/;`) with the
//! world's text variables. **PROVISIONAL**: that conditional is read as "the bind point's name
//! (`BindPoint.localizedTextId`) when there is one, else `Unbound`"; the formatter (`FUN_1400b7660` over
//! `PTR_FUN_140b69230`) is not traced.

use std::cell::Cell;
use std::rc::Rc;

use std::collections::HashMap;

use mlua::{Lua, Table};

use crate::unit::{units, Units};

/// The text `GetBindPoint` renders.
pub const BIND_POINT_TEXT: u32 = 173_882;

/// The value at start-up: `BindPoint`.
pub const DEFAULT_RECALL: u32 = 18;

/// Whether `FUN_1406fbed0` accepts `command`.
pub fn is_recall_command(command: u32) -> bool {
    command < 0x1e && (0x302c_0000u32 >> command) & 1 != 0
}

impl Units {
    /// `BindPoint.tbl`: each row's name (`localizedTextId`) by `ID`.
    pub fn with_bind_points(mut self, rows: HashMap<u32, String>) -> Units {
        self.bind_points = rows;
        self
    }

    /// The player's bind point (`world + 0x1694`), 0 when unbound.
    pub fn bind_point(&self) -> u32 {
        self.bind_point.get()
    }

    /// The bind point's row name, `None` when there is no such row.
    fn bind_point_name(&self) -> Option<&str> {
        self.bind_points.get(&self.bind_point.get()).map(String::as_str)
    }
}

/// Renders `$?<v>/<then>/<else>/;` (the shape of text 173882): `then` with `$bindpoint` replaced by `name` when
/// there is one, otherwise `else`. Text of another shape is returned as it is.
fn render_bind_point(format: &str, name: Option<&str>) -> String {
    let Some(body) = format.strip_prefix("$?").and_then(|r| r.split_once('/')).map(|(_, r)| r) else {
        return format.to_string();
    };
    let parts: Vec<&str> = body.splitn(3, '/').collect();
    match (parts.as_slice(), name) {
        ([then, _, rest], Some(n)) if rest.starts_with(';') => then.replace("$bindpoint", n),
        ([_, other, rest], None) if rest.starts_with(';') => other.to_string(),
        _ => format.to_string(),
    }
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
    t.set(
        "HasBindPoint",
        lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.bind_point_name().is_some())))?,
    )?;
    t.set(
        "GetBindPoint",
        lua.create_function(|lua, ()| {
            Ok(units(lua).and_then(|u| {
                let format = u.ui_texts.get(&BIND_POINT_TEXT)?;
                Some(render_bind_point(format, u.bind_point_name()))
            }))
        })?,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn bind_point_text() {
        let f = "$?b/$bindpoint/Unbound/;";
        assert_eq!(super::render_bind_point(f, Some("Thayd")), "Thayd");
        assert_eq!(super::render_bind_point(f, None), "Unbound");
        assert_eq!(super::render_bind_point("plain", None), "plain");
    }
}
