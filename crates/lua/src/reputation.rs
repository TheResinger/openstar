//! `GameLib.GetReputationLevels`: the named reputation levels from Neutral up, with their thresholds.
//!
//! `FUN_1406fe760` returns nil when there is no world (`DAT_140c65898`). Otherwise it returns a list of
//! `{strName, nMin, nMax}` for the levels 5 (Neutral) to 10 (Beloved): `strName` is the level's name
//! (`FUN_140616130`, texts `0x3039 + level`, 12345 Reviled .. 12355 Beloved), `nMin` the level's threshold and
//! `nMax` the next level's (the last level's own for Beloved), both from `FUN_1407a2950`, truncated to integers.
//! The thresholds are fixed in the client: ±2000, ±4000, ±8000, ±16000 and ±32000 around Neutral's 0.

use mlua::{Lua, Table};

use crate::unit::units;

/// `FUN_140616130`: the name text of each level, 0 (Reviled) to 10 (Beloved).
pub const REPUTATION_LEVEL_TEXTS: [u32; 11] = [
    0x3039, 0x303a, 0x303b, 0x303c, 0x303d, 0x303e, 0x303f, 0x3040, 0x3041, 0x3042, 0x3043,
];

/// The levels `GetReputationLevels` lists: Neutral to Beloved.
const LISTED_LEVELS: std::ops::RangeInclusive<u32> = 5..=10;

/// `FUN_1407a2950`: the reputation a level starts at; 0 for Neutral and for a level past 10.
pub fn level_threshold(level: u32) -> f32 {
    match level {
        0 => -32000.0,
        1 => -16000.0,
        2 => -8000.0,
        3 => -4000.0,
        4 => -2000.0,
        6 => 2000.0,
        7 => 4000.0,
        8 => 8000.0,
        9 => 16000.0,
        10 => 32000.0,
        _ => 0.0,
    }
}

/// Adds `GetReputationLevels` to `GameLib`.
pub(crate) fn add_reputation_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "GetReputationLevels",
        lua.create_function(|lua, ()| {
            let Some(u) = units(lua) else { return Ok(None) };
            let list = lua.create_table()?;
            for level in LISTED_LEVELS {
                let entry = lua.create_table()?;
                let name = u.ui_texts.get(&REPUTATION_LEVEL_TEXTS[level as usize]).cloned().unwrap_or_default();
                entry.set("strName", name)?;
                entry.set("nMin", level_threshold(level) as i32)?;
                entry.set("nMax", level_threshold((level + 1).min(10)) as i32)?;
                list.push(entry)?;
            }
            Ok(Some(list))
        })?,
    )?;
    Ok(())
}
