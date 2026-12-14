//! `GameFormula.tbl`: tuning constants the client's formulas read by row id.
//!
//! The client looks a row up with `FUN_140200220(id)` and reads it by offset: `dataint0..04` at `+0x04..+0x14`,
//! `datafloat0..04` at `+0x18..+0x28` (`spec/rules/combat-formulas.md` §1.1). When the row is missing the lookup
//! returns null and each caller falls back to its own constant, so every read here takes that fallback.

use std::collections::HashMap;

use openstar_tables::format::Tbl;

use crate::{column, Error};

/// One `GameFormula.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FormulaRow {
    /// `dataint0`, `dataint01`, `dataint02`, `dataint03`, `dataint04` (`+0x04..+0x14`).
    pub ints: [u32; 5],
    /// `datafloat0`, `datafloat01`, `datafloat02`, `datafloat03`, `datafloat04` (`+0x18..+0x28`).
    pub floats: [f32; 5],
}

/// The `GameFormula.tbl` rows, by id.
#[derive(Debug, Clone, Default)]
pub struct Formulas {
    rows: HashMap<u32, FormulaRow>,
}

const INT_COLUMNS: [&str; 5] = ["dataint0", "dataint01", "dataint02", "dataint03", "dataint04"];
const FLOAT_COLUMNS: [&str; 5] = ["datafloat0", "datafloat01", "datafloat02", "datafloat03", "datafloat04"];

impl Formulas {
    /// Every row of a parsed `GameFormula.tbl`.
    pub fn from_tbl(tbl: &Tbl) -> Result<Formulas, Error> {
        let id = column(tbl, "ID")?;
        let ints = INT_COLUMNS.map(|c| column(tbl, c));
        let floats = FLOAT_COLUMNS.map(|c| column(tbl, c));
        let ints: Vec<usize> = ints.into_iter().collect::<Result<_, _>>()?;
        let floats: Vec<usize> = floats.into_iter().collect::<Result<_, _>>()?;
        let mut rows = HashMap::with_capacity(tbl.row_count);
        for r in 0..tbl.row_count {
            let mut row = FormulaRow::default();
            for (i, &c) in ints.iter().enumerate() {
                row.ints[i] = tbl.u32(r, c);
            }
            for (i, &c) in floats.iter().enumerate() {
                row.floats[i] = tbl.f32(r, c);
            }
            rows.insert(tbl.u32(r, id), row);
        }
        Ok(Formulas { rows })
    }

    /// Formulas built from explicit rows (tests, tools).
    pub fn from_rows(rows: impl IntoIterator<Item = (u32, FormulaRow)>) -> Formulas {
        Formulas { rows: rows.into_iter().collect() }
    }

    pub fn row(&self, id: u32) -> Option<&FormulaRow> {
        self.rows.get(&id)
    }

    /// `datafloat<col>` of row `id`, or the caller's `fallback` when the row is missing.
    pub fn float(&self, id: u32, col: usize, fallback: f32) -> f32 {
        self.rows.get(&id).map_or(fallback, |r| r.floats[col])
    }

    /// `dataint<col>` of row `id`, or the caller's `fallback` when the row is missing.
    pub fn int(&self, id: u32, col: usize, fallback: u32) -> u32 {
        self.rows.get(&id).map_or(fallback, |r| r.ints[col])
    }
}
