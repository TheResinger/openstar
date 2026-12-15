//! `GameLib.GetTutorialLayouts` (`FUN_1406fd3b0`): the tutorial prompt layouts the `Tutorial` addon loads its
//! forms from, and `GameLib.GetPendingTutorials` (`FUN_1406fd0b0`): the tutorials shown to this character and not
//! yet dismissed.
//!
//! The client walks `TutorialLayout.tbl` in row order and gives `{ [i] = { nId, strForm, bIsRelative } }`: the
//! row's `ID`, its `form` string and bit 0 of its `flags`. With no rows (or the table not loaded) it returns
//! nothing. The `strForm` key is set through `FUN_1400f0090`, whose key argument (`0x140b41778`, "strForm") the
//! decompiler does not show; it was read from the assembly at `0x1406fd5ae`.
//!
//! The tutorial manager (`DAT_140c658d8`) keeps, per character (`+0x48`, keyed by the player unit's `+0x1a8`), the
//! set of tutorial IDs `FUN_140437a10` has shown as a popup and queued; `FUN_140437990` finds the local
//! character's set and `GetPendingTutorials` lists it in ascending ID order as `{ [i] = { nTutorialId } }`, or
//! returns nothing while the character has no set (before its first popup). Openstar does not apply 0x0179
//! TutorialPopup yet, so no set exists and the answer is nothing, which the stock `TutorialPrompts` allows for.
//!
//! The manager's viewed set (`+0x20`) answers `GameLib.IsTutorialViewed` (`FUN_1406fd2b0`: a non-zero id in the
//! set). `GameLib.MarkTutorialViewed(id, bViewed)` (`FUN_1406fd350` -> `FUN_140437dd0`, nothing without a player)
//! adds the id for a truthy `bViewed`, also dropping it from the character's pending set, and removes it otherwise.
//! **PROVISIONAL:** the client then saves the manager (`FUN_140438f60`); here the set starts empty each session and
//! is not saved.
//!
//! Not yet: 0x0179 and its checks (`TutorialPage.tbl` flags, category visibility, minimum level, prerequisite),
//! the `ShowTutorial` event and the other tutorial natives.

use std::collections::BTreeSet;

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

    /// Replaces the local character's pending tutorial set (`None`: the character has none yet).
    pub fn set_pending_tutorials(&self, pending: Option<BTreeSet<u32>>) {
        *self.pending_tutorials.borrow_mut() = pending;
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
    t.set(
        "GetPendingTutorials",
        lua.create_function(|lua, ()| {
            let Some(u) = units(lua) else { return Ok(Value::Nil) };
            let pending = u.pending_tutorials.borrow();
            let Some(set) = pending.as_ref() else { return Ok(Value::Nil) };
            let out = lua.create_table()?;
            for (i, id) in set.iter().enumerate() {
                let row = lua.create_table()?;
                row.set("nTutorialId", *id)?;
                out.set(i + 1, row)?;
            }
            Ok(Value::Table(out))
        })?,
    )?;
    t.set(
        "IsTutorialViewed",
        lua.create_function(|lua, id: Option<u32>| {
            let id = id.unwrap_or(0);
            Ok(id != 0 && units(lua).is_some_and(|u| u.viewed_tutorials.borrow().contains(&id)))
        })?,
    )?;
    t.set(
        "MarkTutorialViewed",
        lua.create_function(|lua, (id, viewed): (Option<u32>, Value)| {
            let Some(u) = units(lua).filter(|u| u.player().is_some()) else { return Ok(()) };
            let id = id.unwrap_or(0);
            if !matches!(viewed, Value::Nil | Value::Boolean(false)) {
                u.viewed_tutorials.borrow_mut().insert(id);
                if let Some(set) = u.pending_tutorials.borrow_mut().as_mut() {
                    set.remove(&id);
                }
            } else {
                u.viewed_tutorials.borrow_mut().remove(&id);
            }
            Ok(())
        })?,
    )?;
    Ok(())
}
