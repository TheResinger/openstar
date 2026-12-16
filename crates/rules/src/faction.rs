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
//! **PROVISIONAL**: a faction object can hold a reputation callback (vtable `+0x10`) that the level asks first;
//! no reputations are kept, so it is never set.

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

    /// `FUN_140787760`: faction `own`'s level toward faction `other`.
    pub fn level(&self, own: u32, other: u32) -> u32 {
        if !self.has(other) {
            return 5;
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
        match self.level(own, other) {
            0..=2 => HOSTILE,
            8..=10 => FRIENDLY,
            _ => NEUTRAL,
        }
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
}
