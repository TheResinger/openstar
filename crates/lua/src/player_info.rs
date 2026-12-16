//! Small `GameLib` getters about the player and the game's fixed limits.
//!
//! - `GetLevelCap` (`FUN_1407057e0`): `GameFormula` row 145 (`0x91`) `dataint0`, 50 without the row.
//! - `GetUnlockedLevelCap` (`FUN_140705830`): nil outside the world; else row 145 when the player holds entitlement
//!   10 (`FUN_1403d2140(world, 10)`, [`Units::entitlement_count`]), row 1098 (`0x44a`) otherwise; `dataint0`, 1
//!   without the row.
//! - `GetTeleportIlliumSpell` (`FUN_1406fbf40`) and `GetTeleportThaydSpell` (`FUN_1406fbf90`): a `Game.Spell` of
//!   `GameFormula` row 1112 (`0x458`) / 1111 (`0x457`) `dataint0`, 0 without the row (`FUN_1403d3470` pushes it
//!   whatever the id). The client reads each row once and keeps it.
//! - `GetPlayerBaseFaction` (`FUN_1406f6690`): nil without a player (`world + 0x78`); else the id of the faction at
//!   `world + 0x1bf0` (vtable `+0x18`), which 0x019B copies from the player's `unit + 0x110`, the initial faction
//!   (`spec/protocol/0x019B-AssignLocalPlayer.md`); 0 when that is unset.
//! - `GetClassName(eClass, nForm)` (`FUN_1406f68a0`): the `Class.tbl` row's `localizedTextId` (`+0x10`), or
//!   `localizedTextIdNameFemale` (`+0x14`) when the optional second argument is 1; text 249089 (`0x3cd01`) for a
//!   class without a row; nil when the text is missing.

use std::collections::HashMap;

use mlua::{Lua, Table, Value};

use crate::buff::LuaSpell;
use crate::unit::{units, Units};

/// `GameFormula.tbl` row whose `dataint0` is the level cap (`0x91`).
pub const LEVEL_CAP_FORMULA: u32 = 145;
/// `GameFormula` row of the level dyeing unlocks at (`FUN_1406f4660`).
pub const DYE_UNLOCK_FORMULA: u32 = 1002;
/// The row `GetUnlockedLevelCap` reads without entitlement 10 (`0x44a`).
pub const LOCKED_LEVEL_CAP_FORMULA: u32 = 1098;
/// The entitlement that unlocks the full level cap.
pub const LEVEL_CAP_ENTITLEMENT: u32 = 10;
/// `GameFormula.tbl` rows of the Illium and Thayd teleport spells (`0x458`, `0x457`).
pub const TELEPORT_ILLIUM_FORMULA: u32 = 1112;
pub const TELEPORT_THAYD_FORMULA: u32 = 1111;
/// `GetClassName`'s text for a class without a `Class.tbl` row (`0x3cd01`).
pub const UNKNOWN_CLASS_TEXT: u32 = 249_089;

/// A `Class.tbl` row's name text ids: `localizedTextId` and `localizedTextIdNameFemale`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ClassNames {
    pub name: u32,
    pub female: u32,
}

impl Units {
    /// Sets the `Class.tbl` name text ids by `ID`; their texts belong in `ui_texts`.
    pub fn with_class_names(mut self, names: HashMap<u32, ClassNames>) -> Units {
        self.class_names = names;
        self
    }

    /// `FUN_1406f68a0`'s text: nil when the text is missing.
    pub fn class_name(&self, class: u32, form: i64) -> Option<String> {
        let id = match self.class_names.get(&class) {
            None => UNKNOWN_CLASS_TEXT,
            Some(c) if form == 1 => c.female,
            Some(c) => c.name,
        };
        self.ui_texts.get(&id).cloned()
    }
}

/// Adds the natives to `GameLib`.
pub(crate) fn add_player_info_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    let formula =
        |lua: &Lua, id: u32, fallback: u32| units(lua).map_or(fallback, |u| u.formulas().int(id, 0, fallback));
    // FUN_1406f9b60 -> FUN_1406f4660: `GameFormula` row 1002's `dataint0`, 0 without the row. FUN_1406f9ba0: the
    // player's level (`unit + 0x38`, 0 without a player) is at least that.
    t.set("GetDyeUnlockLevel", lua.create_function(move |lua, ()| Ok(formula(lua, DYE_UNLOCK_FORMULA, 0)))?)?;
    t.set(
        "CanDye",
        lua.create_function(move |lua, ()| {
            let level = units(lua).and_then(|u| u.player().and_then(|id| u.get(id)).map(|p| p.level)).unwrap_or(0);
            Ok(formula(lua, DYE_UNLOCK_FORMULA, 0) <= level)
        })?,
    )?;
    t.set("GetLevelCap", lua.create_function(move |lua, ()| Ok(formula(lua, LEVEL_CAP_FORMULA, 50) as i32))?)?;
    t.set(
        "GetUnlockedLevelCap",
        lua.create_function(move |lua, ()| {
            Ok(units(lua).map(|u| {
                let row = match u.entitlement_count(LEVEL_CAP_ENTITLEMENT) {
                    0 => LOCKED_LEVEL_CAP_FORMULA,
                    _ => LEVEL_CAP_FORMULA,
                };
                u.formulas().int(row, 0, 1) as i32
            }))
        })?,
    )?;
    t.set(
        "GetTeleportIlliumSpell",
        lua.create_function(move |lua, ()| Ok(LuaSpell(formula(lua, TELEPORT_ILLIUM_FORMULA, 0))))?,
    )?;
    t.set(
        "GetTeleportThaydSpell",
        lua.create_function(move |lua, ()| Ok(LuaSpell(formula(lua, TELEPORT_THAYD_FORMULA, 0))))?,
    )?;
    t.set(
        "GetPlayerBaseFaction",
        lua.create_function(|lua, ()| {
            Ok(units(lua).and_then(|u| u.player().map(|p| u.get(p).map_or(0, |s| s.initial_faction))))
        })?,
    )?;
    t.set(
        "GetClassName",
        lua.create_function(|lua, (class, form): (f64, Option<f64>)| {
            let Some(u) = units(lua) else { return Ok(Value::Nil) };
            match u.class_name(class as i64 as u32, form.map_or(0, |f| f as i64)) {
                Some(name) => Ok(Value::String(lua.create_string(name)?)),
                None => Ok(Value::Nil),
            }
        })?,
    )?;
    Ok(())
}
