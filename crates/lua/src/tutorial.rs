//! `GameLib.GetTutorialLayouts` (`FUN_1406fd3b0`): the tutorial prompt layouts the `Tutorial` addon loads its
//! forms from.
//!
//! The client walks `TutorialLayout.tbl` in row order and gives `{ [i] = { nId, strForm, bIsRelative } }`: the
//! row's `ID`, its `form` string and bit 0 of its `flags`. With no rows (or the table not loaded) it returns
//! nothing. The `strForm` key is set through `FUN_1400f0090`, whose key argument (`0x140b41778`, "strForm") the
//! decompiler does not show; it was read from the assembly at `0x1406fd5ae`.

use mlua::{Lua, Table, Value};

use crate::unit::{units, Units};

/// A `TutorialLayout.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TutorialLayout {
    /// `ID`.
    pub id: u32,
    /// `form`.
    pub form: String,
    /// `flags`.
    pub flags: u32,
}

impl Units {
    /// `TutorialLayout.tbl` in row order.
    pub fn with_tutorial_layouts(mut self, layouts: Vec<TutorialLayout>) -> Units {
        self.tutorial_layouts = layouts;
        self
    }
}

/// Adds `GetTutorialLayouts` to `GameLib`.
pub(crate) fn add_tutorial_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "GetTutorialLayouts",
        lua.create_function(|lua, ()| {
            let Some(u) = units(lua).filter(|u| !u.tutorial_layouts.is_empty()) else {
                return Ok(Value::Nil);
            };
            let out = lua.create_table()?;
            for (i, l) in u.tutorial_layouts.iter().enumerate() {
                let row = lua.create_table()?;
                row.set("nId", l.id)?;
                row.set("strForm", l.form.as_str())?;
                row.set("bIsRelative", l.flags & 1 != 0)?;
                out.set(i + 1, row)?;
            }
            Ok(Value::Table(out))
        })?,
    )?;
    Ok(())
}
