//! The bug report categories `GameLib.GetErrorCategories` (`FUN_1406ffbf0`) lists for the `ErrorDialog` addon.
//!
//! The client walks `BugSubcategory.tbl` in row order and groups the rows by `bugCategoryId` in a map (so the
//! categories come out in ascending ID order, each with its subcategories in row order), then gives
//! `{ [i] = { nId, strName, tSubCategories = { [j] = { nId, strName } } } }`, the names being the rows'
//! `localizedTextId` strings (`BugCategory.tbl` for a category). A category no subcategory names is left out.
//! The `strName` key is the one the stock `ErrorDialog` reads; the native passes it through `FUN_1400f0090`'s key
//! argument, which the decompiler does not show.
//!
//! The `PlayerTicket` addon's globals list the support ticket categories. `PlayerTicket_GetErrorTypeList`
//! (`FUN_14050e160`) walks `TicketCategory.tbl` and sets `[i] = { index, localizedText }` for row `i - 1`
//! (counting from 0) when its `localizedTextId` has a text (`FUN_14034bdd0`): `index` is the row's `ID`.
//! `PlayerTicket_GetSubtype(id)` (`FUN_14050e4b0`) gives nothing for a missing or 0 `id`, else the
//! `TicketSubCategory.tbl` rows whose `ticketCategoryId` is `id` and that have a text, numbered from 1, the same
//! way. **PROVISIONAL:** a row "has a text" when its text is not empty.
//!
//! `GameLib.ReportBug(nCategory, unitTarget, nContextId, strDescription)` (`FUN_140700340`) sends 0x0830 ReportBug
//! (`spec/protocol/0x0830-ReportBug.md`) on every call, with no checks and no event, and returns nothing: argument 1
//! an integer when not nil (`FUN_140056d60`), truncated to 16 bits, else 0; argument 2 the unit id of a `Game.Unit`
//! (`FUN_1406622c0`), 0 for anything else; argument 3 an integer when not nil, else 0; argument 4 a string
//! (`FUN_140056bb0`: numbers as Lua formats them, "" for anything else).

use mlua::{Lua, Table, Value};

use crate::unit::{units, ClientRequest, LuaUnit, Units};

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

/// `TicketCategory.tbl` and `TicketSubCategory.tbl` in row order, with their texts (`None` without one).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TicketTables {
    /// `(ID, localizedTextId's text)`.
    pub categories: Vec<(u32, Option<String>)>,
    /// `(ID, ticketCategoryId, localizedTextId's text)`.
    pub subcategories: Vec<(u32, u32, Option<String>)>,
}

impl Units {
    /// The support ticket categories.
    pub fn with_ticket_tables(mut self, tables: TicketTables) -> Units {
        self.ticket_tables = tables;
        self
    }
}

fn ticket_entry(lua: &Lua, id: u32, text: &str) -> mlua::Result<Table> {
    let e = lua.create_table()?;
    e.set("index", id)?;
    e.set("localizedText", text)?;
    Ok(e)
}

/// `PlayerTicket_GetErrorTypeList` (`FUN_14050e160`).
pub(crate) fn ticket_categories(lua: &Lua) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(out) };
    for (i, (id, text)) in u.ticket_tables.categories.iter().enumerate() {
        if let Some(text) = text {
            out.set(i + 1, ticket_entry(lua, *id, text)?)?;
        }
    }
    Ok(out)
}

/// `PlayerTicket_GetSubtype` (`FUN_14050e4b0`): nothing for a missing or 0 category.
pub(crate) fn ticket_subcategories(lua: &Lua, category: Option<f64>) -> mlua::Result<mlua::MultiValue> {
    let category = category.map_or(0, |c| c as i64 as u32);
    if category == 0 {
        return Ok(mlua::MultiValue::new());
    }
    let out = lua.create_table()?;
    let Some(u) = units(lua) else { return mlua::IntoLuaMulti::into_lua_multi(out, lua) };
    let rows = u.ticket_tables.subcategories.iter().filter(|(_, c, _)| *c == category);
    for (n, (id, _, text)) in rows.filter_map(|(id, c, t)| Some((id, c, t.as_ref()?))).enumerate() {
        out.set(n + 1, ticket_entry(lua, *id, text)?)?;
    }
    mlua::IntoLuaMulti::into_lua_multi(out, lua)
}

/// `FUN_140056d60` on an argument the client reads only when it is not nil: a number (or numeric string) as an
/// integer, an error for anything else; 0 for nil.
fn opt_integer(v: &Value, arg: usize) -> mlua::Result<i64> {
    match v {
        Value::Nil => Ok(0),
        v => crate::chat::check_integer(v, arg, "ReportBug"),
    }
}

/// `FUN_140700340`: `GameLib.ReportBug` (module docs).
fn report_bug(lua: &Lua, (category, unit, context, text): (Value, Value, Value, Value)) -> mlua::Result<()> {
    let category_id = opt_integer(&category, 1)? as u16;
    let target_unit_id = match &unit {
        Value::UserData(ud) => ud.borrow::<LuaUnit>().map_or(0, |u| u.0),
        _ => 0,
    };
    let context_id = opt_integer(&context, 3)? as u32;
    let description = match text {
        Value::String(s) => s.to_string_lossy(),
        v @ (Value::Integer(_) | Value::Number(_)) => {
            lua.coerce_string(v)?.map(|s| s.to_string_lossy()).unwrap_or_default()
        }
        _ => String::new(),
    };
    let Some(u) = units(lua) else { return Ok(()) };
    u.push_request(ClientRequest::ReportBug(openstar_wire::ReportBug {
        category_id,
        target_unit_id,
        context_id,
        description: openstar_wire::WString::from(description.as_str()),
    }));
    Ok(())
}

/// Adds `GetErrorCategories` and `ReportBug` to `GameLib`.
pub(crate) fn add_bug_report_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set("ReportBug", lua.create_function(report_bug)?)?;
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
