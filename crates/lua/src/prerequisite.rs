//! `Prerequisite.tbl` and the part of the client's prerequisite checker (`FUN_1404a1ca0`, one entry
//! `FUN_1404a2100`) built so far: type 1 (the unit's level), type 11 (another prerequisite), type 177 (the unit's own level) and type 250 (its base faction). Any other type is
//! unknown, and so is a prerequisite that needs one.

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
        self.check(unit, id, 0)
    }

    fn check(&self, unit: u32, id: u32, depth: u32) -> Option<bool> {
        let Some(row) = self.prerequisites.get(&id) else { return Some(false) };
        let all = row.flags & 1 == 0;
        // The entries stop at the first empty one; AND stops at a failure, OR at a pass.
        for e in row.entries.iter().take_while(|e| e.kind != 0) {
            let pass = self.check_entry(unit, e, depth)?;
            if pass != all {
                return Some(pass);
            }
        }
        Some(all)
    }

    /// `FUN_1404a2100`.
    fn check_entry(&self, unit: u32, e: &PrerequisiteEntry, depth: u32) -> Option<bool> {
        match e.kind {
            // The unit's level (`unit + 0x3c`, else `+ 0x38`); no unit fails.
            1 => Some(self.get(unit).is_some_and(|u| compare(e.comparison, u.level, e.value))),
            // Another prerequisite (`objectId`), negated by comparison 2.
            11 if depth < 16 => {
                let pass = self.check(unit, e.object, depth + 1)?;
                Some(if e.comparison == 2 { !pass } else { pass })
            }
            // The unit's own level (`unit + 0x38`, not the mentored one); no unit fails. **PROVISIONAL**: no
            // mentoring is modelled, so this is the same level as type 1.
            177 => Some(self.get(unit).is_some_and(|u| compare(e.comparison, u.level, e.value))),
            // FUN_14049c6a0 (checker vtable 0x140b67740 `+0x60`): the unit's base faction (`unit + 0x110`, 0x0262
            // `initial_faction_id`; 0 without one), only by comparison 1 `==` or 2 `!=`; anything else, or no
            // unit, fails. **PROVISIONAL**: the faction object's `vtable + 0x18` is taken as its `Faction2` id.
            250 => Some(self.get(unit).is_some_and(|u| match e.comparison {
                1 => u.initial_faction == e.value,
                2 => u.initial_faction != e.value,
                _ => false,
            })),
            _ => None,
        }
    }
}
