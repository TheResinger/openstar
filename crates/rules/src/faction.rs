//! Factions and how they regard each other: the client's faction manager (`DAT_140c665d0`, built by
//! `FUN_140716ac0` from `Faction2.tbl` and `Faction2Relationship.tbl`) and the faction object a unit holds
//! (vtable `0x140b77da0`).
//!
//! Each `Faction2` row becomes an entry linked to its parent's (`faction2IdParent`), unless the parent's chain,
//! as linked so far in row order, already holds the row. Each `Faction2Relationship` row whose two factions both
//! exist is filed under both (`FUN_1407171f0`), keyed by the other one; a pair already filed keeps its first row.
//!
//! A faction's level toward another (`FUN_140787760`, vtable `+0x28`) walks the other faction's chain, and for each
//! of its factions this faction's chain (`FUN_140717560`), taking the first relationship found; with none it is 10
//! toward itself and 5 otherwise, and 5 toward a faction that does not exist. The disposition (vtable `+0x30`,
//! `FUN_140787830`) is Hostile (0) for levels 0..=2, Friendly (2) for 8..=10 and Neutral (1) otherwise.
//!
//! A faction object can hold a reputation callback (vtable `+0x10`, `0x140787630`, stored at `+0x18` / `+0x20`).
//! The client sets one only on the local player's base faction object (`unit + 0x110`, at 0x019B in
//! `FUN_1403b5ad0`): `FUN_1403cac00`, the player's reputation with a faction. [`Factions::level_with`] asks it for
//! each faction of the other's chain before the relationships, and [`Factions::standing_with`] (vtable `+0x20`) for
//! the other faction alone.

use std::collections::HashMap;

use openstar_tables::format::Tbl;

use crate::{column, Error};

/// `Unit.CodeEnumDisposition`.
pub const HOSTILE: u32 = 0;
pub const NEUTRAL: u32 = 1;
pub const FRIENDLY: u32 = 2;

#[derive(Debug, Default, Clone)]
pub struct Factions {
    /// Linked parent of each `Faction2` row (0 for none).
    parents: HashMap<u32, u32>,
    /// `Faction2Relationship.factionLevel` by faction, then by the other faction.
    relations: HashMap<u32, HashMap<u32, u32>>,
}

impl Factions {
    pub fn from_tbls(faction: &Tbl, relationship: &Tbl) -> Result<Factions, Error> {
        let (id, parent) = (column(faction, "ID")?, column(faction, "faction2IdParent")?);
        let rows: Vec<(u32, u32)> = (0..faction.row_count).map(|r| (faction.u32(r, id), faction.u32(r, parent))).collect();
        let r = relationship;
        let (a, b, level) = (column(r, "factionId0")?, column(r, "factionId1")?, column(r, "factionLevel")?);
        let pairs = (0..r.row_count).map(|i| (r.u32(i, a), r.u32(i, b), r.u32(i, level)));
        Ok(Factions::from_rows(rows, pairs))
    }

    /// `rows` as `(ID, faction2IdParent)` and `relationships` as `(factionId0, factionId1, factionLevel)`, in
    /// table order.
    pub fn from_rows(
        rows: impl IntoIterator<Item = (u32, u32)>,
        relationships: impl IntoIterator<Item = (u32, u32, u32)>,
    ) -> Factions {
        let rows: Vec<(u32, u32)> = rows.into_iter().collect();
        let mut f = Factions { parents: rows.iter().map(|&(id, _)| (id, 0)).collect(), ..Default::default() };
        for &(id, parent) in &rows {
            if parent == 0 || !f.parents.contains_key(&parent) || f.chain(parent).any(|p| p == id) {
                continue;
            }
            f.parents.insert(id, parent);
        }
        for (a, b, level) in relationships {
            if !f.parents.contains_key(&a) || !f.parents.contains_key(&b) {
                continue;
            }
            f.relations.entry(a).or_default().entry(b).or_insert(level);
            if a != b {
                f.relations.entry(b).or_default().entry(a).or_insert(level);
            }
        }
        f
    }

    /// Whether `Faction2` has row `id` (a unit gets a faction object only then, `FUN_140716fa0`).
    pub fn has(&self, id: u32) -> bool {
        self.parents.contains_key(&id)
    }

    /// `id` and its linked parents.
    fn chain(&self, id: u32) -> impl Iterator<Item = u32> + '_ {
        std::iter::successors(Some(id).filter(|id| self.has(*id)), |id| {
            Some(self.parents[id]).filter(|&p| p != 0)
        })
    }

    /// The parent `id` is linked to (the faction manager entry's `+0x08`), `None` for a root or a missing row.
    pub fn parent(&self, id: u32) -> Option<u32> {
        self.parents.get(&id).copied().filter(|&p| p != 0)
    }

    /// `FUN_140787760`: faction `own`'s level toward faction `other`, for an object with no reputation callback.
    pub fn level(&self, own: u32, other: u32) -> u32 {
        self.level_with(own, other, &|_| None)
    }

    /// `FUN_140787760`: faction `own`'s level toward faction `other`. With a reputation callback (`reputation`,
    /// `None` where the callback fails) the first faction of `other`'s chain it knows gives the level of that
    /// reputation ([`reputation_level`]).
    pub fn level_with(&self, own: u32, other: u32, reputation: &dyn Fn(u32) -> Option<f32>) -> u32 {
        if !self.has(other) {
            return 5;
        }
        if let Some(value) = self.chain(other).find_map(reputation) {
            return reputation_level(value);
        }
        for o in self.chain(other) {
            for s in self.chain(own) {
                if let Some(&level) = self.relations.get(&s).and_then(|m| m.get(&o)) {
                    return level;
                }
            }
        }
        if other == own { 10 } else { 5 }
    }

    /// `FUN_140787830`: faction `own`'s disposition toward faction `other`.
    pub fn disposition(&self, own: u32, other: u32) -> u32 {
        self.disposition_with(own, other, &|_| None)
    }

    /// `FUN_140787830` for an object with a reputation callback (see [`Factions::level_with`]).
    pub fn disposition_with(&self, own: u32, other: u32, reputation: &dyn Fn(u32) -> Option<f32>) -> u32 {
        match self.level_with(own, other, reputation) {
            0..=2 => HOSTILE,
            8..=10 => FRIENDLY,
            _ => NEUTRAL,
        }
    }

    /// `FUN_140787690` (vtable `+0x20`): faction `own`'s standing with faction `other`, as a reputation value. 0
    /// when `other` does not exist; else the callback's reputation with `other` itself; else the threshold
    /// ([`level_threshold`]) of the first relationship found as [`Factions::level`] walks the chains; else 32000
    /// toward itself and 0 otherwise.
    pub fn standing_with(&self, own: u32, other: u32, reputation: &dyn Fn(u32) -> Option<f32>) -> f32 {
        if !self.has(other) {
            return 0.0;
        }
        if let Some(value) = reputation(other) {
            return value;
        }
        for o in self.chain(other) {
            for s in self.chain(own) {
                if let Some(&level) = self.relations.get(&s).and_then(|m| m.get(&o)) {
                    return level_threshold(level);
                }
            }
        }
        if other == own { 32000.0 } else { 0.0 }
    }
}

/// `FUN_1407a2a00`: the level (0 Reviled .. 5 Neutral .. 10 Beloved) a reputation value is at.
pub fn reputation_level(value: f32) -> u32 {
    if value > 0.0 {
        match value {
            v if v >= 32000.0 => 10,
            v if v >= 16000.0 => 9,
            v if v >= 8000.0 => 8,
            v if v >= 4000.0 => 7,
            v if v >= 2000.0 => 6,
            _ => 5,
        }
    } else {
        match value {
            v if v <= -32000.0 => 0,
            v if v <= -16000.0 => 1,
            v if v <= -8000.0 => 2,
            v if v <= -4000.0 => 3,
            v if v <= -2000.0 => 4,
            _ => 5,
        }
    }
}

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

/// `FUN_1407a2aa0`: the reputation within a level past which a gain warns of the next level
/// (`ReputationBoundryWarning`); 0 for levels 0 and 10 and past them. The values are constants in `.data`
/// (`DAT_140c4dd08` .. `DAT_140c4e588`).
pub fn boundary_warning(level: u32) -> f32 {
    match level {
        1 => -20000.0,
        2 => -10000.0,
        3 => -5000.0,
        4 => -2500.0,
        5 => 1000.0,
        6 => 3500.0,
        7 => 7000.0,
        8 => 14000.0,
        9 => 28000.0,
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Rows from Faction2.tbl / Faction2Relationship.tbl: 166 Dominion and 167 Exiles under 165.
    fn factions() -> Factions {
        Factions::from_rows(
            [(164, 0), (165, 0), (166, 165), (167, 165), (168, 164), (190, 0), (300, 166)],
            [(166, 167, 0), (190, 165, 5), (166, 168, 9), (167, 166, 10)],
        )
    }

    #[test]
    fn relationships_are_symmetric_and_the_first_row_wins() {
        let f = factions();
        assert_eq!(f.level(166, 167), 0);
        assert_eq!(f.level(167, 166), 0);
        assert_eq!(f.disposition(167, 166), HOSTILE);
        assert_eq!(f.disposition(168, 166), FRIENDLY);
    }

    #[test]
    fn chains_are_walked_for_both_sides() {
        let f = factions();
        // 300's parent 166 is hostile to 167, either way round.
        assert_eq!(f.disposition(300, 167), HOSTILE);
        assert_eq!(f.disposition(167, 300), HOSTILE);
        // 190 has a row toward 165, the parent of 166.
        assert_eq!(f.level(190, 166), 5);
        assert_eq!(f.disposition(190, 166), NEUTRAL);
    }

    #[test]
    fn without_a_relationship_a_faction_is_friendly_to_itself_and_neutral_otherwise() {
        let f = factions();
        assert_eq!(f.disposition(164, 164), FRIENDLY);
        assert_eq!(f.disposition(164, 165), NEUTRAL);
        assert_eq!(f.level(166, 9999), 5);
    }

    #[test]
    fn a_parent_cycle_is_not_linked() {
        let f = Factions::from_rows([(1, 2), (2, 1)], []);
        // Row 1 links to 2 first; row 2's parent chain (2 -> 1 -> 2) would hold itself, so 2 keeps no parent.
        assert_eq!(f.chain(1).collect::<Vec<_>>(), [1, 2]);
        assert_eq!(f.chain(2).collect::<Vec<_>>(), [2]);
    }
    #[test]
    fn a_reputation_callback_comes_before_the_relationships() {
        let f = factions();
        // 166 is level 0 toward 167 by relationship; a reputation with 167's parent 165 decides first.
        let rep = |id: u32| (id == 165).then_some(5000.0);
        assert_eq!(f.level_with(166, 167, &rep), 7);
        assert_eq!(f.disposition_with(166, 167, &rep), NEUTRAL);
        // The standing asks the callback for the faction itself only, then takes the relationship's threshold.
        assert_eq!(f.standing_with(166, 167, &rep), -32000.0);
        assert_eq!(f.standing_with(166, 165, &rep), 5000.0);
        assert_eq!(f.standing_with(164, 164, &|_| None), 32000.0);
        assert_eq!(f.standing_with(164, 165, &|_| None), 0.0);
        assert_eq!(f.standing_with(164, 9999, &rep), 0.0);
    }

    #[test]
    fn reputation_levels_and_thresholds() {
        assert_eq!(reputation_level(0.0), 5);
        assert_eq!(reputation_level(-1999.0), 5);
        assert_eq!(reputation_level(-2000.0), 4);
        assert_eq!(reputation_level(1999.9), 5);
        assert_eq!(reputation_level(2000.0), 6);
        assert_eq!(reputation_level(40000.0), 10);
        assert_eq!(reputation_level(-40000.0), 0);
        for level in 0..=10 {
            assert_eq!(reputation_level(level_threshold(level)), level);
        }
        assert_eq!(boundary_warning(5), 1000.0);
        assert_eq!(boundary_warning(10), 0.0);
    }
}
