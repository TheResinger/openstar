//! The level-up unlocks (`LevelUpUnlock.tbl`, kept by the manager at `DAT_140c659d8`) and
//! `GameLib.GetLevelUpUnlock`.
//!
//! `GetLevelUpUnlock(nId)` (`FUN_1407032b0`) looks the id up in the manager's map (`+0x48`, `FUN_1404b0e10`),
//! checks that the unlock applies to the player (`FUN_1404af7d0`: its prerequisite through the prerequisite checker
//! `FUN_1404a1ca0`, then its path against `unit + 0x3700` unless it is 4, then its class against `unit + 0xdc`
//! unless it is 0x17) and returns its table (`FUN_1404b39c0`); an unknown or inapplicable id gives no values.
//!
//! **PROVISIONAL**: the map entries carry a path and class (`+0x24`, `+0x28`) that `LevelUpUnlock.tbl` has no
//! columns for; the code that builds them (in the startup function `FUN_14000b690`) is not traced, so every unlock
//! is taken to apply to any path and class. `strDescription` is the description text as it stands (the client runs
//! it through its markup builder, and for type 0x26 passes the player's sex); `bViewed` is false (the viewed set at
//! `+0x68` is not kept). An unlock with a prerequisite raises, as prerequisites are not evaluated.
//!
//! Not yet: `GetPendingLevelUpUnlocks`, `GetLevelUpUnlockTypes`, `IsLevelUpUnlockViewed`, `MarkLevelUpUnlockViewed`.

use std::collections::HashMap;

use mlua::{IntoLuaMulti, Lua, MultiValue, Table};

use crate::unit::{units, Units};

/// One `LevelUpUnlock.tbl` row, with its texts.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LevelUpUnlockRow {
    /// `ID`.
    pub id: u32,
    /// `levelUpUnlockSystemEnum`.
    pub system: u32,
    /// `level`.
    pub level: u32,
    /// `levelUpUnlockTypeId`.
    pub type_id: u32,
    /// `LevelUpUnlockType.localizedTextId` of the type (`FUN_14020f900`), as text.
    pub header: String,
    /// `localizedTextIdDescription`, as text.
    pub description: String,
    /// `displayIcon`.
    pub icon: String,
    /// `prerequisiteId`.
    pub prerequisite: u32,
    /// `levelUpUnlockValue`.
    pub value: u32,
}

impl Units {
    /// The level-up unlocks, by `LevelUpUnlock.tbl` id.
    pub fn with_level_up_unlocks(mut self, rows: HashMap<u32, LevelUpUnlockRow>) -> Units {
        self.level_up_unlocks = rows;
        self
    }
}

/// `FUN_1404b39c0`: the unlock's table.
fn unlock_table(lua: &Lua, r: &LevelUpUnlockRow) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.set("nId", r.id)?;
    t.set("nSystem", r.system)?;
    t.set("nLevel", r.level)?;
    t.set("nType", r.type_id)?;
    t.set("strHeader", r.header.as_str())?;
    t.set("strDescription", r.description.as_str())?;
    t.set("strIcon", r.icon.as_str())?;
    t.set("nExtraData", r.value)?;
    t.set("bViewed", false)?;
    Ok(t)
}

/// Adds the level-up natives to `GameLib`.
pub(crate) fn add_level_up_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "GetLevelUpUnlock",
        lua.create_function(|lua, id: u32| {
            let Some(row) = units(lua).and_then(|u| u.level_up_unlocks.get(&id).cloned()) else {
                return Ok(MultiValue::new());
            };
            if row.prerequisite != 0 {
                return Err(mlua::Error::runtime(format!(
                    "GameLib.GetLevelUpUnlock is not implemented for an unlock with a prerequisite ({id} needs {})",
                    row.prerequisite
                )));
            }
            unlock_table(lua, &row)?.into_lua_multi(lua)
        })?,
    )?;
    Ok(())
}
