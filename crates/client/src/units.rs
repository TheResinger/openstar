//! The client's unit store ([`Units`]) built from the game data: the `GameFormula.tbl` rows the combat formulas read
//! and the `UnitProperty2.tbl` defaults new units start from. The world session feeds it the server's unit messages
//! (`Units::apply`) and the Lua `Unit` class reads it.

use openstar_lua::openstar_rules::{Formulas, UnitProperties};
use openstar_lua::Units;
use openstar_tables::format::Tbl;
use openstar_vfs::FileSystem;

const GAME_FORMULA: &str = "ClientData://DB/GameFormula.tbl";
const UNIT_PROPERTY: &str = "ClientData://DB/UnitProperty2.tbl";

fn table(fs: &FileSystem, path: &str) -> Option<Tbl> {
    let bytes = fs.read(path).map_err(|e| log::warn!("{path}: {e}")).ok()?;
    Tbl::parse(bytes).map_err(|e| log::warn!("{path}: {e}")).ok()
}

/// The unit store for this game data. Without data (or with a table that does not load) the formulas fall back to
/// their built-in defaults and units start with every property zero.
pub fn load(fs: Option<&FileSystem>) -> Units {
    let formulas = fs
        .and_then(|fs| table(fs, GAME_FORMULA))
        .and_then(|t| Formulas::from_tbl(&t).map_err(|e| log::warn!("{GAME_FORMULA}: {e}")).ok())
        .unwrap_or_else(|| Formulas::from_rows([]));
    let defaults = fs
        .and_then(|fs| table(fs, UNIT_PROPERTY))
        .and_then(|t| UnitProperties::defaults(&t).map_err(|e| log::warn!("{UNIT_PROPERTY}: {e}")).ok())
        .unwrap_or_else(UnitProperties::zeroed);
    Units::with_defaults(formulas, defaults)
}
