//! `GameLib.GetTextTypeMaxLength`: the longest text of each `CodeEnumUserText` type.
//!
//! `FUN_1403e0b60` (the word filter's set-up) fills a 29-entry table at `0x140c89730` (24 bytes each; the
//! length bound at `+0x10`). Entry 27's bound is `GameFormula` row 1213 (`0x4bd`) `dataint0`, 500 000 without the
//! row. `GetTextTypeMaxLength(eType)` (`FUN_1407014c0`, `luaL_checkinteger`) returns nothing for a type outside
//! `0..=28`, otherwise the bound less one (0 for a bound of 0). PreGame's twin (`FUN_140041d40`) subtracts 2 for
//! type 0; PreGame still answers from its stand-in (`pregame.rs`).

use mlua::{Lua, Table};

use crate::unit::units;

/// The length bounds (`+0x10`) `FUN_1403e0b60` sets, by type; entry 27 is [`FORMULA_BOUND`].
const BOUNDS: [i64; 29] = [
    31, 17, 26, 0, 17, 21, 25, 500, 50, 500, 21, 500, 33, 21, 201, 33, 401, 401, 33, 65, 129, 251, 129, 31, 492, 29,
    91, 0, 1024,
];
/// The type whose bound is a `GameFormula` row.
const FORMULA_TYPE: usize = 27;
/// That row, and its value when missing.
const FORMULA_BOUND: (u32, i64) = (1213, 500_000);

/// The bound of `kind`, `None` outside the table.
fn bound(kind: i64, formula: impl FnOnce(u32, i64) -> i64) -> Option<i64> {
    let i = usize::try_from(kind).ok().filter(|&i| i < BOUNDS.len())?;
    Some(if i == FORMULA_TYPE { formula(FORMULA_BOUND.0, FORMULA_BOUND.1) } else { BOUNDS[i] })
}

/// Adds `GetTextTypeMaxLength` to `GameLib`.
pub(crate) fn add_user_text_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "GetTextTypeMaxLength",
        lua.create_function(|lua, kind: f64| {
            let formula = |row, fallback: i64| {
                units(lua).map_or(fallback, |u| i64::from(u.formulas().int(row, 0, fallback as u32) as i32))
            };
            // The client compares the index as unsigned, so a negative type is past the table too.
            let max = bound(kind as i64 as i32 as i64, formula).map(|b| if b == 0 { 0 } else { b - 1 });
            Ok(mlua::Variadic::from_iter(max))
        })?,
    )?;
    Ok(())
}
