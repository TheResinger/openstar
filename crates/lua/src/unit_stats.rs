//! The `Unit` stat methods, by Lua binding. Filled in from the bindings' decompilation.

use crate::unit::UnitState;
use openstar_rules::Formulas;

pub(crate) const NUMBERS: &[(&str, fn(&Formulas, &UnitState) -> f64)] = &[];
pub(crate) const AMOUNTS: &[(&str, fn(&Formulas, &UnitState) -> (f64, u32))] = &[];
