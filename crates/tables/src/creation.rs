//! The client's character-creation data: what a 0x025B `creation_id` selects.
//!
//! * `CharacterCreation.tbl`: one row per offered combination: `classId`, `raceId`, `sex`, `factionId`, the start
//!   `xp` (0 for a fresh character; boosted starts carry the xp of their level), `enabled`, `costumeOnly`,
//!   `characterCreationStartEnum`, and `entitlementIdRequired` (the account entitlement a store-sold combination
//!   needs: 61 Chua Warrior, 62 Aurin Engineer; 0 for the rest).
//! * `XpPerLevel.tbl`: `minXpForLevel` per level id, which turns the start xp into a level.
//!
//! The columns are read by name at load, so this compiles without the client's tables (`WS_TBL_DIR`); a missing
//! column is a load error, never a guess. That `creation_id` is the CharacterCreation row id is the spec's own
//! candidate (0x025B); values are the client's enum ids (Class, Race, Faction2), not ours.

use crate::format::{Error, Tbl};
use std::path::{Path, PathBuf};

/// One CharacterCreation row, resolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreationRow {
    pub id: u32,
    pub class: u32,
    pub race: u32,
    /// 0 or 1 as the table stores it.
    pub sex: u32,
    pub faction: u32,
    /// Start xp (`xp`).
    pub xp: u32,
    /// The level `xp` reaches by XpPerLevel (1 for 0 xp).
    pub level: u32,
    pub enabled: bool,
    pub costume_only: bool,
    /// `characterCreationStartEnum` (not decoded).
    pub start: u32,
    /// `entitlementIdRequired`: the account entitlement (0x0968 id) the client offers this combination only for, and
    /// the server holds a creation to; 0 when none.
    pub entitlement_required: u32,
    /// `accountCurrencyTypeIdCost` and `accountCurrencyAmountCost`: what the combination costs of an account
    /// currency (one promotion token, 13, for a level 50 start; 0 for the rest).
    pub cost_currency: u32,
    pub cost_amount: u32,
}

/// CharacterCreation rows by id, with their levels.
pub struct CreationTable {
    rows: Vec<CreationRow>,
    /// `XpPerLevel.tbl` in row order: (`ID`, `minXpForLevel`).
    levels: Vec<(u32, u32)>,
}

fn col(t: &Tbl, name: &str) -> Result<usize, Error> {
    t.column_index(name).ok_or_else(|| Error::Format(format!("{}: no column {name}", t.name)))
}

/// `WS_TBL_DIR`, when set and non-empty.
pub fn table_dir() -> Option<PathBuf> {
    match std::env::var_os("WS_TBL_DIR") {
        Some(d) if !d.is_empty() => Some(d.into()),
        _ => None,
    }
}

/// Level reached by `xp`: the highest level id whose `minXpForLevel` is at most `xp` (levels sorted by id).
fn level_of(levels: &[(u32, u32)], xp: u32) -> u32 {
    levels.iter().filter(|&&(_, min)| min <= xp).map(|&(l, _)| l).max().unwrap_or(1).max(1)
}

impl CreationTable {
    /// Read `CharacterCreation.tbl` and `XpPerLevel.tbl` from the client's table directory.
    pub fn load(dir: &Path) -> Result<CreationTable, Error> {
        Self::from_tables(&Tbl::open(dir.join("CharacterCreation.tbl"))?, &Tbl::open(dir.join("XpPerLevel.tbl"))?)
    }

    /// A table of these rows, over these (`ID`, `minXpForLevel`) levels.
    pub fn new(mut rows: Vec<CreationRow>, levels: Vec<(u32, u32)>) -> CreationTable {
        rows.sort_by_key(|r| r.id);
        CreationTable { rows, levels }
    }

    /// The table from `CharacterCreation.tbl` (`t`) and `XpPerLevel.tbl` (`xp`) already read.
    pub fn from_tables(t: &Tbl, xp: &Tbl) -> Result<CreationTable, Error> {
        let (x_id, x_min) = (col(xp, "ID")?, col(xp, "minXpForLevel")?);
        let levels: Vec<(u32, u32)> = (0..xp.row_count).map(|r| (xp.u32(r, x_id), xp.u32(r, x_min))).collect();
        let c = |n| col(t, n);
        let (id, class, race, sex, faction) = (c("ID")?, c("classId")?, c("raceId")?, c("sex")?, c("factionId")?);
        let (xp_c, enabled, costume, start) = (c("xp")?, c("enabled")?, c("costumeOnly")?, c("characterCreationStartEnum")?);
        let entitlement = c("entitlementIdRequired")?;
        let (currency, amount) = (c("accountCurrencyTypeIdCost")?, c("accountCurrencyAmountCost")?);
        let rows = (0..t.row_count)
            .map(|r| {
                let x = t.u32(r, xp_c);
                CreationRow {
                    id: t.u32(r, id),
                    class: t.u32(r, class),
                    race: t.u32(r, race),
                    sex: t.u32(r, sex),
                    faction: t.u32(r, faction),
                    xp: x,
                    level: level_of(&levels, x),
                    enabled: t.bool(r, enabled),
                    costume_only: t.bool(r, costume),
                    start: t.u32(r, start),
                    entitlement_required: t.u32(r, entitlement),
                    cost_currency: t.u32(r, currency),
                    cost_amount: t.u32(r, amount),
                }
            })
            .collect();
        Ok(CreationTable::new(rows, levels))
    }

    pub fn get(&self, creation_id: u32) -> Option<&CreationRow> {
        self.rows.binary_search_by_key(&creation_id, |r| r.id).ok().map(|i| &self.rows[i])
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The rows by ascending id, which is also the shipped table's order.
    pub fn rows(&self) -> &[CreationRow] {
        &self.rows
    }

    /// `XpPerLevel.tbl`'s (`ID`, `minXpForLevel`) in row order.
    pub fn levels(&self) -> &[(u32, u32)] {
        &self.levels
    }
}

/// The looks a character of this race, sex and faction starts from, as 0x025B carries them: for each customisation
/// label its rows of `CharacterCustomization.tbl` offer, the smallest value, by ascending label. `labels` is
/// `CharacterCustomizationLabel.tbl`, whose `faction2Id` limits some labels to one faction. The rows are chosen as
/// [`crate::appearance::Looks::body`] chooses them.
pub fn default_looks(looks: &Tbl, labels: &Tbl, race: u32, sex: u32, faction: u32) -> Result<Vec<(u32, u32)>, Error> {
    let (l_id, l_faction) = (col(labels, "ID")?, col(labels, "faction2Id")?);
    let faction_of: std::collections::BTreeMap<u32, u32> =
        (0..labels.row_count).map(|r| (labels.u32(r, l_id), labels.u32(r, l_faction))).collect();
    let c = |n| col(looks, n);
    let (race_c, sex_c, flags) = (c("raceId")?, c("gender")?, c("flags")?);
    let conditions = [
        (c("characterCustomizationLabelId00")?, c("value00")?),
        (c("characterCustomizationLabelId01")?, c("value01")?),
    ];
    let mut out = std::collections::BTreeMap::new();
    for r in (0..looks.row_count).filter(|&r| looks.u32(r, race_c) == race && looks.u32(r, sex_c) == sex) {
        let conditions = conditions.map(|(l, v)| (looks.u32(r, l), looks.u32(r, v)));
        // A row for another faction, by either label.
        let other = conditions.iter().any(|(l, _)| faction_of.get(l).is_some_and(|&f| f != 0 && f != faction));
        if looks.u32(r, flags) & 7 != 2 || other {
            continue;
        }
        for (label, value) in conditions.into_iter().filter(|&(l, v)| l != 0 && v != 0) {
            let least = out.entry(label).or_insert(value);
            *least = value.min(*least);
        }
    }
    Ok(out.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_from_xp() {
        let l = [(1, 0), (2, 655), (3, 1710), (4, 2860)];
        assert_eq!(level_of(&l, 0), 1);
        assert_eq!(level_of(&l, 1709), 2);
        assert_eq!(level_of(&l, 1710), 3);
        assert_eq!(level_of(&l, 99_999), 4);
        assert_eq!(level_of(&[], 5), 1);
    }

    /// The real client table, when `WS_TBL_DIR` names it: `entitlementIdRequired` is set on the two store-sold
    /// combinations only (61 = Chua Warrior, 62 = Aurin Engineer), and on every one of their rows.
    #[test]
    fn store_sold_rows_carry_their_entitlement() {
        let Some(dir) = table_dir() else { return };
        let t = CreationTable::load(&dir).expect("client tables");
        let sold: Vec<&CreationRow> = t.rows().iter().filter(|r| r.entitlement_required != 0).collect();
        assert_eq!(sold.iter().filter(|r| r.entitlement_required == 61).count(), 3, "Chua Warrior rows");
        assert_eq!(sold.iter().filter(|r| r.entitlement_required == 62).count(), 6, "Aurin Engineer rows");
        assert!(sold.iter().all(|r| match r.entitlement_required {
            61 => (r.class, r.race) == (1, 13),
            62 => (r.class, r.race) == (2, 4),
            _ => false,
        }));
        assert!(t.rows().iter().filter(|r| r.entitlement_required == 0).all(|r| !((r.class, r.race) == (1, 13) || (r.class, r.race) == (2, 4))));
    }
}
