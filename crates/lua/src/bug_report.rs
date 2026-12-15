//! The bug report categories `GameLib.GetErrorCategories` (`FUN_1406ffbf0`) lists for the `ErrorDialog` addon.
//!
//! The client walks `BugSubcategory.tbl` in row order and groups the rows by `bugCategoryId` in a map (so the
//! categories come out in ascending ID order, each with its subcategories in row order), then gives
//! `{ [i] = { nId, strName, tSubCategories = { [j] = { nId, strName } } } }`, the names being the rows'
//! `localizedTextId` strings (`BugCategory.tbl` for a category). A category no subcategory names is left out.
//! The `strName` key is the one the stock `ErrorDialog` reads; the native passes it through `FUN_1400f0090`'s key
//! argument, which the decompiler does not show.

use mlua::{Lua, Table};

use crate::unit::{units, Units};

/// A `BugCategory.tbl` row that `BugSubcategory.tbl` names, with its subcategories.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BugCategory {
    pub id: u32,
    pub name: String,
    /// `(ID, name)` of its `BugSubcategory.tbl` rows in row order.
    pub subcategories: Vec<(u32, String)>,
}

impl Units {
    /// The categories, in ascending ID order.
    pub fn with_bug_categories(mut self, categories: Vec<BugCategory>) -> Units {
        self.bug_categories = categories;
        self
    }
}

/// Adds `GetErrorCategories` to `GameLib`.
pub(crate) fn add_bug_report_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "GetErrorCategories",
        lua.create_function(|lua, ()| {
            let out = lua.create_table()?;
            let Some(u) = units(lua) else { return Ok(out) };
            for (i, c) in u.bug_categories.iter().enumerate() {
                let cat = lua.create_table()?;
                cat.set("nId", c.id)?;
                cat.set("strName", c.name.as_str())?;
                let subs = lua.create_table()?;
                for (j, (id, name)) in c.subcategories.iter().enumerate() {
                    let sub = lua.create_table()?;
                    sub.set("nId", *id)?;
                    sub.set("strName", name.as_str())?;
                    subs.set(j + 1, sub)?;
                }
                cat.set("tSubCategories", subs)?;
                out.set(i + 1, cat)?;
            }
            Ok(out)
        })?,
    )?;
    Ok(())
}
