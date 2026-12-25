//! `Prerequisite.tbl` and the part of the client's prerequisite checker (`FUN_1404a1ca0`, one entry
//! `FUN_1404a2100`) built so far, by `prerequisiteTypeId`: 1 (the unit's level), 3 (its class), 11 (another
//! prerequisite), 28 (the unit is in combat), 52 (the active path), 63 (the unit is the local player), 177 (the unit's own level), 224 (the asked level grants an ability point), 225
//! (the asked level grants AMP power), 227 (an AMP in the current spec), 250 (the unit's base faction) and 292 (a
//! Primal Matrix node's rank). Any other type is unknown, and so is a prerequisite that needs one
//! (`spec/rules/prerequisites.md`).
//!
//! The checker's context also carries a level its caller asks about (`+0x2c`), which only types 224 and 225 read; of
//! the callers built here only the level-up unlocks set it ([`Units::check_prerequisite_at`]).

use std::collections::HashMap;

use crate::unit::Units;

/// A `Prerequisite.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PrerequisiteRow {
    /// `flags`: bit 0 makes the entries OR, else they AND.
    pub flags: u32,
    /// `prerequisiteTypeId0..2`, `prerequisiteComparisonId0..2`, `objectId0..2`, `value0..2`.
    pub entries: [PrerequisiteEntry; 3],
}

/// One condition of a prerequisite.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PrerequisiteEntry {
    pub kind: u32,
    pub comparison: u32,
    pub object: u32,
    pub value: u32,
}

/// `GameFormula.tbl` row 942: `dataint0` is the first level that grants AMP power (type 225, `FUN_14049f010`; 6
/// without the row).
pub const AMP_POWER_LEVEL_FORMULA: u32 = 942;

/// `Prerequisite.tbl` by `ID`.
pub type Prerequisites = HashMap<u32, PrerequisiteRow>;

/// `FUN_1404a2090`: `actual` against `value` by comparison 1 `==`, 2 `!=`, 3 `>`, 4 `>=`, 5 `<`, 6 `<=`; any
/// other comparison fails.
pub fn compare(comparison: u32, actual: u32, value: u32) -> bool {
    match comparison {
        1 => actual == value,
        2 => actual != value,
        3 => actual > value,
        4 => actual >= value,
        5 => actual < value,
        6 => actual <= value,
        _ => false,
    }
}

/// The checks that only know comparison 1 (`holds`) and 2 (not `holds`); any other fails.
fn equality(comparison: u32, holds: bool) -> bool {
    match comparison {
        1 => holds,
        2 => !holds,
        _ => false,
    }
}

/// The unit kind of a ghost.
const KIND_GHOST: u32 = 23;

impl Units {
    /// Sets `Prerequisite.tbl`.
    pub fn with_prerequisites(mut self, rows: Prerequisites) -> Units {
        self.prerequisites = rows;
        self
    }

    /// Sets the prerequisites' failure texts (`Prerequisite.localizedTextIdFailure`, row `+0x38`) by id.
    pub fn with_prerequisite_failure_texts(mut self, texts: HashMap<u32, String>) -> Units {
        self.prerequisite_failures = texts;
        self
    }

    /// The failure text of prerequisite `id` (`FUN_1402259c0`, then `FUN_14034bdd0` on the row's `+0x38` when it is
    /// non-zero); empty for an unknown row, a row without one, or with the texts not loaded. **PROVISIONAL**: the
    /// row's `+0x38` is taken to be `localizedTextIdFailure`.
    pub fn prerequisite_failure_text(&self, id: u32) -> &str {
        self.prerequisite_failures.get(&id).map_or("", String::as_str)
    }

    /// `FUN_1404a1ca0(checker, unit, id)` for the unit `unit`: `None` when it needs a condition not built here. An
    /// unknown id fails, as in the client.
    pub fn check_prerequisite(&self, unit: u32, id: u32) -> Option<bool> {
        self.check(unit, None, id, 0)
    }

    /// [`Units::check_prerequisite`] with the level the caller asks about in the checker's context (`+0x2c`), as
    /// `FUN_1404af7d0` sets it.
    pub fn check_prerequisite_at(&self, unit: u32, level: u32, id: u32) -> Option<bool> {
        self.check(unit, Some(level), id, 0)
    }

    fn check(&self, unit: u32, asked: Option<u32>, id: u32, depth: u32) -> Option<bool> {
        let Some(row) = self.prerequisites.get(&id) else { return Some(false) };
        let all = row.flags & 1 == 0;
        // The entries stop at the first empty one; AND stops at a failure, OR at a pass.
        for e in row.entries.iter().take_while(|e| e.kind != 0) {
            let pass = self.check_entry(unit, asked, e, depth)?;
            if pass != all {
                return Some(pass);
            }
        }
        Some(all)
    }

    /// `FUN_1404a2100`.
    fn check_entry(&self, unit: u32, asked: Option<u32>, e: &PrerequisiteEntry, depth: u32) -> Option<bool> {
        match e.kind {
            // The unit's level (`unit + 0x3c`, else `+ 0x38`); no unit fails.
            1 => Some(self.get(unit).is_some_and(|u| compare(e.comparison, u.level, e.value))),
            // FUN_14049c560 (`+0x40`): the class (`unit + 0xdc`) of the unit, or of the local player without one.
            3 => {
                let class = self.get(unit).or_else(|| self.get(self.player()?)).map_or(23, |u| u.class_id);
                Some(equality(e.comparison, class == e.value))
            }
            // Another prerequisite (`objectId`), negated by comparison 2.
            11 if depth < 16 => {
                let pass = self.check(unit, asked, e.object, depth + 1)?;
                Some(if e.comparison == 2 { !pass } else { pass })
            }
            // FUN_14049c800 (`+0x80`): whether the unit is dead (`+0x250`) or a ghost, as 0 or 1, is `value`.
            // **PROVISIONAL**: its `+0x254`, which counts as dead too, is not read; no unit fails (the client reads it
            // without asking).
            12 => Some(self.get(unit).is_some_and(|u| {
                equality(e.comparison, u32::from(u.dead || u.kind == KIND_GHOST) == e.value)
            })),
            // The unit is in combat (`+0x2ac`, `0x1404a3045`), `value` unread; no unit fails.
            28 => Some(self.get(unit).is_some_and(|u| equality(e.comparison, u.in_combat))),
            // FUN_14049c7b0 (`+0x78`): the unit is the local player.
            63 => Some(equality(e.comparison, self.player() == Some(unit))),
            // FUN_14049fd50 (`+0x478`): the path manager's active path (`DAT_140c65970 + 0x08`), whatever the unit;
            // without a path manager no path is active.
            52 => Some(equality(e.comparison, self.paths().is_some_and(|p| p.active == e.value))),
            // The unit's own level (`unit + 0x38`, not the mentored one); no unit fails. **PROVISIONAL**: no
            // mentoring is modelled, so this is the same level as type 1.
            177 => Some(self.get(unit).is_some_and(|u| compare(e.comparison, u.level, e.value))),
            // FUN_14049efc0 (`+0x3b8`): whether the asked level's `XpPerLevel` row has `abilityPointsPerLevel`
            // (`+0x0c`); without that row it fails whatever the comparison.
            224 => {
                let points = self.xp.borrow().ability_points.get(&asked?).copied();
                Some(points.is_some_and(|p| equality(e.comparison, p != 0)))
            }
            // FUN_14049f010 (`+0x3c0`): whether the asked level is at least `GameFormula` 942's `dataint0`.
            225 => {
                let first = self.formulas().int(AMP_POWER_LEVEL_FORMULA, 0, 6);
                Some(equality(e.comparison, asked? as i32 >= first as i32))
            }
            // FUN_14049d760 (`+0x198`): whether the local player has AMP `objectId` in the current spec, the pending
            // ones included; any other unit fails whatever the comparison.
            227 => Some(self.player() == Some(unit) && {
                let spec = self.abilities.borrow().spec;
                equality(e.comparison, self.amp_in_spec(e.object, spec, false))
            }),
            // FUN_14049c6a0 (checker vtable 0x140b67740 `+0x60`): the unit's base faction (`unit + 0x110`, 0x0262
            // `initial_faction_id`; 0 without one), only by comparison 1 `==` or 2 `!=`; anything else, or no
            // unit, fails. **PROVISIONAL**: the faction object's `vtable + 0x18` is taken as its `Faction2` id.
            250 => Some(self.get(unit).is_some_and(|u| equality(e.comparison, u.initial_faction == e.value))),
            // FUN_1404a18f0 (`+0x6c8`): the local player's saved rank of Primal Matrix node `objectId`; any other
            // unit fails.
            292 => Some(
                self.player() == Some(unit) && compare(e.comparison, self.primal_matrix_rank(e.object), e.value),
            ),
            _ => None,
        }
    }
}
