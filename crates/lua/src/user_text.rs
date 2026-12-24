//! `GameLib.GetTextTypeMaxLength` and `GameLib.IsTextValid`: the rules of each `CodeEnumUserText` type.
//!
//! `FUN_1403e0b60` (the word filter's set-up) fills a 29-entry table at `0x140c89730` (24 bytes each; the
//! length bound at `+0x10`). Entry 27's bound is `GameFormula` row 1213 (`0x4bd`) `dataint0`, 500 000 without the
//! row. `GetTextTypeMaxLength(eType)` (`FUN_1407014c0`, `luaL_checkinteger`) returns nothing for a type outside
//! `0..=28`, otherwise the bound less one (0 for a bound of 0). PreGame's twin (`FUN_140041d40`) subtracts 2 for
//! type 0, and PreGame has `GetTextTypeMinLength` (`FUN_140041dc0`), the minimum length less one
//! ([`pregame_max_length`], [`pregame_min_length`]). Startup fills the table (`0x14000cce7`, `FUN_14000b690`), so
//! it is there before the first PreGame screen.
//!
//! `IsTextValid(strText, eType[, eFilterClass])` (`FUN_1407013d0`) runs the validator `FUN_1403e1170` over the
//! UTF-16 text with the entry's flags (`+0`) and minimum length (`+8`); see [`is_valid`].

use mlua::{Lua, Table};

use crate::unit::units;

/// The length bounds (`+0x10`) `FUN_1403e0b60` sets, by type; entry 27 is [`FORMULA_BOUND`].
const BOUNDS: [i64; 29] = [
    31, 17, 26, 0, 17, 21, 25, 500, 50, 500, 21, 500, 33, 21, 201, 33, 401, 401, 33, 65, 129, 251, 129, 31, 492, 29,
    91, 0, 1024,
];
/// The flags (`+0`) and minimum lengths (`+8`) `FUN_1403e0b60` sets, by type.
const RULES: [(u32, usize); 29] = [
    (0x506, 5),
    (39, 3),
    (35, 3),
    (0, 0),
    (2, 1),
    (2, 1),
    (39, 3),
    (0, 1),
    (0, 1),
    (192, 0),
    (48, 1),
    (130, 0),
    (128, 0),
    (128, 0),
    (192, 0),
    (128, 0),
    (192, 0),
    (192, 0),
    (48, 3),
    (128, 0),
    (128, 0),
    (16, 5),
    (128, 0),
    (0x706, 5),
    (0, 1),
    (0x116, 1),
    (0, 1),
    (64, 1),
    (512, 1),
];

/// The flags' meanings, as `FUN_1403e1170` tests them.
mod flag {
    /// No space right after a space.
    pub const NO_DOUBLE_SPACE: u32 = 0x1;
    /// No leading or trailing space.
    pub const NO_EDGE_SPACE: u32 = 0x2;
    /// The first character is a letter.
    pub const LETTER_FIRST: u32 = 0x4;
    /// The first character is a capital, the rest are not.
    pub const CAPITALISED: u32 = 0x8;
    /// No spaces.
    pub const NO_SPACE: u32 = 0x10;
    /// Letters and digits only (after the first character).
    pub const NO_PUNCTUATION: u32 = 0x20;
    /// Line breaks allowed.
    pub const LINE_BREAKS: u32 = 0x40;
    /// Empty (or blank) text allowed.
    pub const EMPTY: u32 = 0x80;
    /// Letters only (after the first character).
    pub const LETTERS_ONLY: u32 = 0x100;
    /// `_` allowed.
    pub const UNDERSCORE: u32 = 0x200;
    /// Exactly one space.
    pub const ONE_SPACE: u32 = 0x400;
}

/// `FUN_1403e09d0`: ASCII letters and the accented Latin letters names may use.
fn is_letter(c: u16) -> bool {
    matches!(c,
        0x41..=0x5a | 0x61..=0x7a | 0xc0..=0xc2 | 0xc4 | 0xc6..=0xcf | 0xd1..=0xd4 | 0xd6 | 0xd9..=0xdd
        | 0xdf..=0xe2 | 0xe4 | 0xe6..=0xef | 0xf1..=0xf4 | 0xf6 | 0xf9..=0xfd | 0xff | 0x152 | 0x153 | 0x178)
}

/// `FUN_1403e0ae0`: whether a character that is neither a letter nor a digit may appear.
fn is_allowed_other(c: u16) -> bool {
    !(c < 0x1f
        || matches!(c, 0x7f | 0xa0 | 0xad | 0x2028 | 0x2029 | 0x80..=0x9f | 0xd0a | 0xfeff | 0xfffe | 0xffff)
        || (0xfdd0..=0xfdef).contains(&c))
}

/// `FUN_140056430` (lower case, ASCII directly, the rest through a sorted table at `0x140a41a80`) over the
/// letters [`is_letter`] accepts, the only ones the validator maps. **PROVISIONAL**: the table's entries for
/// these are taken to be Unicode's lower case (`Œ` → `œ`, `Ÿ` → `ÿ`, Latin-1 capitals + 0x20).
fn to_lower(c: u16) -> u16 {
    match c {
        0x41..=0x5a | 0xc0..=0xde => c + 0x20,
        0x152 => 0x153,
        0x178 => 0xff,
        _ => c,
    }
}

/// `FUN_1403e1170`: whether `text` (UTF-16, without its terminator) is a valid text of `kind`, given that
/// type's length bound.
///
/// The client ends with `IsTextUnicode(text, IS_TEXT_UNICODE_STATISTICS) == 0` for non-empty text.
/// **PROVISIONAL**: that test is taken to pass; on Windows 10 it did not report the statistics flag for any
/// name, sentence or accented or CJK text tried.
pub fn is_valid(text: &[u16], kind: i64, max: i64) -> bool {
    let Some(&(flags, min)) = usize::try_from(kind).ok().and_then(|i| RULES.get(i)) else {
        return false;
    };
    let max = usize::try_from(max).unwrap_or(0);
    let has = |f: u32| flags & f != 0;
    // `bVar4`: the last character was a space (within a character: it is a digit).
    let mut after_space = false;
    // `bVar5`: no letter, digit or other character yet.
    let mut first = true;
    // `bVar6`: a space has been seen.
    let mut spaced = false;
    // `bVar13`: true until a letter, digit or other character is taken.
    let mut blank = true;
    if max > 0 && text.len() >= max {
        // The client walks `max` characters without meeting the terminator.
        return false;
    }
    for &c in text {
        match c {
            0x20 => {
                if has(flag::NO_SPACE)
                    || (after_space && has(flag::NO_DOUBLE_SPACE))
                    || (first && has(flag::NO_EDGE_SPACE))
                    || (spaced && has(flag::ONE_SPACE))
                {
                    return false;
                }
                after_space = true;
                spaced = true;
            }
            0x0a | 0x0d => {
                if !has(flag::LINE_BREAKS) {
                    return false;
                }
            }
            0x5f if has(flag::UNDERSCORE) => {}
            _ => {
                let letter = is_letter(c);
                let digit = !letter && (0x30..=0x39).contains(&c);
                if !letter && !digit && !is_allowed_other(c) {
                    return false;
                }
                // For a letter: it is its own lower case. Otherwise true.
                let lower = !letter || c == to_lower(c);
                if first && has(flag::LETTER_FIRST) {
                    if !letter {
                        return false;
                    }
                } else if !letter && ((!digit && has(flag::NO_PUNCTUATION)) || has(flag::LETTERS_ONLY)) {
                    return false;
                }
                if has(flag::CAPITALISED) && (if first { lower } else { !lower }) {
                    return false;
                }
                after_space = false;
                first = false;
                blank = false;
            }
        }
    }
    if max == 0 && !text.is_empty() {
        // A bound of 0 skips the walk: the text counts as empty.
        return has(flag::EMPTY) && min == 0 && !has(flag::ONE_SPACE);
    }
    if after_space && has(flag::NO_EDGE_SPACE) {
        return false;
    }
    if blank && !has(flag::EMPTY) {
        return false;
    }
    text.len() >= min && (spaced || !has(flag::ONE_SPACE))
}

/// The type whose bound is a `GameFormula` row.
const FORMULA_TYPE: usize = 27;
/// That row, and its value when missing.
const FORMULA_BOUND: (u32, i64) = (1213, 500_000);

/// The bound of `kind`, `None` outside the table.
fn bound(kind: i64, formula: impl FnOnce(u32, i64) -> i64) -> Option<i64> {
    let i = usize::try_from(kind).ok().filter(|&i| i < BOUNDS.len())?;
    Some(if i == FORMULA_TYPE { formula(FORMULA_BOUND.0, FORMULA_BOUND.1) } else { BOUNDS[i] })
}

/// The bound of `kind` from `GameFormula`, as the natives read it.
fn bound_in(lua: &Lua, kind: i64) -> Option<i64> {
    let formula = |row, fallback: i64| {
        units(lua).map_or(fallback, |u| i64::from(u.formulas().int(row, 0, fallback as u32) as i32))
    };
    bound(kind, formula)
}

/// `PreGameLib.GetTextTypeMaxLength(kind)` (`FUN_140041d40`): the bound less one, less two for a character name;
/// `None` outside the table.
pub(crate) fn pregame_max_length(lua: &Lua, kind: i64) -> Option<i64> {
    let bound = bound_in(lua, kind)?;
    Some(if bound == 0 { 0 } else { bound - if kind == CHARACTER_NAME { 2 } else { 1 } })
}

/// `PreGameLib.GetTextTypeMinLength(kind)` (`FUN_140041dc0`): the minimum length less one, `None` outside the table.
pub(crate) fn pregame_min_length(kind: i64) -> Option<i64> {
    let (_, min) = RULES.get(usize::try_from(kind).ok()?)?;
    Some(min.saturating_sub(1) as i64)
}

/// `CodeEnumUserText.CharacterName`: a whole name, "First Last".
pub const CHARACTER_NAME: i64 = 0;
/// `CodeEnumUserText.CharacterNamePart`: a first or last name.
pub const CHARACTER_NAME_PART: i64 = 25;

/// `FUN_1403e1170(text, kind)` as other natives call it: whether `text` is a valid text of `kind`.
pub fn is_valid_text(lua: &Lua, text: &str, kind: i64) -> bool {
    let wide: Vec<u16> = text.encode_utf16().take_while(|&c| c != 0).collect();
    bound_in(lua, kind).is_some_and(|max| is_valid(&wide, kind, max))
}

/// Adds `GetTextTypeMaxLength` and `IsTextValid` to `GameLib`.
pub(crate) fn add_user_text_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "GetTextTypeMaxLength",
        lua.create_function(|lua, kind: f64| {
            // The client compares the index as unsigned, so a negative type is past the table too.
            let max = bound_in(lua, kind as i64 as i32 as i64).map(|b| if b == 0 { 0 } else { b - 1 });
            Ok(mlua::Variadic::from_iter(max))
        })?,
    )?;
    t.set(
        "IsTextValid",
        lua.create_function(|lua, (text, kind, _filter): (mlua::LuaString, f64, Option<f64>)| {
            let kind = kind as i64 as i32 as i64;
            // The validator stops at a terminator.
            let wide: Vec<u16> = text.to_string_lossy().encode_utf16().take_while(|&c| c != 0).collect();
            // With a filter class below 3 a valid text is also run through the word filter
            // (`DAT_140c65890`'s second method, built from `WordFilter.tbl`). **PROVISIONAL**: no filter is
            // loaded, so every word passes.
            Ok(bound_in(lua, kind).is_some_and(|max| is_valid(&wide, kind, max)))
        })?,
    )?;
    Ok(())
}
