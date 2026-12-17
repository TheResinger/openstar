//! The local player's personal PvP ratings (the match manager `DAT_140c65b98`'s map at `+0x20`), from 0x0140
//! PvpRatingSnapshot and 0x05ED PvpRatingUpdate, the `PvpRatingUpdated` event, and
//! `MatchMakingLib.GetPvpRatingByType` with its `PvPRatingFloor.tbl` floor.
//!
//! The store maps a season (u32) to a map from `MatchMakingLib.RatingType` (0 `Arena2v2` .. 4 `Warplot`) to a
//! record `{ rating, wins, losses, draws }` (node `+0x28..+0x34`). A rating type's current season is
//! `FUN_1403e00e0(type)`: `GameFormula.tbl` row 815 (0x32f), `dataint0` for types 0..3 and `dataint01` for type 4,
//! 1 without the row, 0 for a type past 4.

use mlua::{Lua, Table, Value};
use openstar_wire::{PvpRatingSnapshot, PvpRatingUpdate};

use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// `GameFormula.tbl` row whose `dataint0` (types 0..3) and `dataint01` (type 4) are the current season
/// (`FUN_1403e00e0`, `FUN_140200220(0x32f)`).
pub const PVP_RATING_SEASON_FORMULA: u32 = 0x32f;

/// `GameFormula.tbl` row whose `dataint0` is the rating of a type with no record (`FUN_14076b1c0`,
/// `FUN_140200220(0x330)`, 0 without the row).
pub const PVP_DEFAULT_RATING_FORMULA: u32 = 0x330;

/// The rating types the season table covers (`FUN_1403e00e0` and `FUN_1405bfe80` take `type < 5`).
pub const PVP_RATING_TYPES: u32 = 5;

/// One rating record (node `+0x28..+0x34`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PvpRating {
    /// `+0x28`: `nRating`.
    pub rating: u32,
    /// `+0x2c`: `nWins`.
    pub wins: u32,
    /// `+0x30`: `nLosses`.
    pub losses: u32,
    /// `+0x34`: `nDraws`.
    pub draws: u32,
}

/// One `PvPRatingFloor.tbl` row, with its label's text resolved.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpRatingFloorRow {
    /// `ID` (`+0x00`).
    pub id: u32,
    /// `flags` (`+0x04`): bit 0 is `bRatingGainOnLoss`.
    pub flags: u32,
    /// `pvpRatingTypeEnum` (`+0x08`).
    pub rating_type: u32,
    /// `floorValue` (`+0x0c`).
    pub floor_value: u32,
    /// `localizedTextIdLabel` (`+0x10`)'s text.
    pub label: String,
}

/// What `MatchMakingLib.GetPvpRatingByType` reports.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpRatingInfo {
    pub rating: u32,
    pub wins: u32,
    pub losses: u32,
    pub draws: u32,
    /// `nRatingFloor`.
    pub floor: u32,
    /// `bRatingGainOnLoss`.
    pub gain_on_loss: bool,
    /// `strFloorLabel`.
    pub floor_label: String,
}

impl Units {
    /// Attaches `PvPRatingFloor.tbl`, in table order.
    pub fn with_pvp_rating_floors(mut self, rows: Vec<PvpRatingFloorRow>) -> Units {
        self.pvp_rating_floors = rows;
        self
    }

    /// `FUN_1403e00e0`: the rating type's current season, 0 past type 4.
    pub fn pvp_rating_season(&self, rating_type: u32) -> u32 {
        match rating_type {
            0..=3 => self.formulas().int(PVP_RATING_SEASON_FORMULA, 0, 1),
            4 => self.formulas().int(PVP_RATING_SEASON_FORMULA, 1, 1),
            _ => 0,
        }
    }

    /// The stored record of a season and rating type.
    pub fn pvp_rating(&self, season: u32, rating_type: u32) -> Option<PvpRating> {
        self.matching.borrow().pvp_ratings.get(&season).and_then(|m| m.get(&rating_type)).copied()
    }

    /// The rating of a type with no record: `GameFormula` 0x330's `dataint0`, 0 without the row.
    fn default_pvp_rating(&self) -> u32 {
        self.formulas().int(PVP_DEFAULT_RATING_FORMULA, 0, 0)
    }

    /// `FUN_1405bfe80(mgr, type, -1)`: the current season's record of `rating_type`. None for a type past 4 or a
    /// season with no records; a season that has records but not this type's gets one inserted with the default
    /// rating and no wins, losses or draws, which is returned.
    pub fn lookup_pvp_rating(&self, rating_type: u32) -> Option<PvpRating> {
        if rating_type >= PVP_RATING_TYPES {
            return None;
        }
        let season = self.pvp_rating_season(rating_type);
        let default = PvpRating { rating: self.default_pvp_rating(), ..PvpRating::default() };
        let mut s = self.matching.borrow_mut();
        let records = s.pvp_ratings.get_mut(&season)?;
        Some(*records.entry(rating_type).or_insert(default))
    }

    /// `FUN_1405c2e70(mgr + 0x1b8, rec)`: the type's `PvPRatingFloor.tbl` rows in table order, the last whose
    /// `floorValue` is at most the rating, stopping at the first above it. **PROVISIONAL**: when there is none (no
    /// rows for the type, or the first is above the rating) the client returns a built-in entry at
    /// `mgr + 0x1b8 + 0x28` whose contents are not read; it is taken as all zero (no flags, floor 0, no label).
    pub fn pvp_rating_floor(&self, rating_type: u32, rating: u32) -> PvpRatingFloorRow {
        let mut found = None;
        for row in self.pvp_rating_floors.iter().filter(|r| r.rating_type == rating_type) {
            if row.floor_value > rating {
                break;
            }
            found = Some(row);
        }
        found.cloned().unwrap_or_default()
    }

    /// `MatchMakingLib.GetPvpRatingByType` (`FUN_14076b1c0`): the record ([`Units::lookup_pvp_rating`]) and its
    /// floor; without a record the default rating (`GameFormula` 0x330), no wins, losses or draws and no floor.
    pub fn pvp_rating_info(&self, rating_type: i64) -> PvpRatingInfo {
        let rec = u32::try_from(rating_type).ok().and_then(|t| self.lookup_pvp_rating(t).map(|r| (t, r)));
        let Some((t, rec)) = rec else {
            return PvpRatingInfo { rating: self.default_pvp_rating(), ..PvpRatingInfo::default() };
        };
        let floor = self.pvp_rating_floor(t, rec.rating);
        PvpRatingInfo {
            rating: rec.rating,
            wins: rec.wins,
            losses: rec.losses,
            draws: rec.draws,
            floor: floor.floor_value,
            gain_on_loss: floor.flags & 1 != 0,
            floor_label: floor.label,
        }
    }

    /// 0x0140 (`FUN_1405c0420`). With no season stored yet (`mgr + 0x30 == 0`) every entry is inserted under its
    /// season and type, silently, an existing one kept (`std::map` insert). Else each entry's season is created when
    /// missing; a missing record is inserted and a stored one whose rating differs is overwritten (rating, wins,
    /// losses, draws), and either fires `PvpRatingUpdated`; a stored one with the same rating is left as it is, its
    /// wins, losses and draws too.
    ///
    /// **PROVISIONAL**: for an inserted record the client passes the event `*(node + 0x24)` of the type map's head
    /// node (the find's end iterator), not of the new record, so its argument is not the entry's type in the binary;
    /// the entry's type is passed here.
    pub(crate) fn pvp_rating_snapshot(&self, m: &PvpRatingSnapshot) {
        let mut fired = Vec::new();
        {
            let mut s = self.matching.borrow_mut();
            let first = s.pvp_ratings.is_empty();
            for e in &m.entries {
                let rec = PvpRating { rating: e.rating, wins: e.wins, losses: e.losses, draws: e.draws };
                let records = s.pvp_ratings.entry(u32::from(e.season)).or_default();
                let t = u32::from(e.rating_type);
                match records.get_mut(&t) {
                    None => {
                        records.insert(t, rec);
                        if !first {
                            fired.push(t);
                        }
                    }
                    Some(old) if !first && old.rating != rec.rating => {
                        *old = rec;
                        fired.push(t);
                    }
                    Some(_) => {}
                }
            }
        }
        for t in fired {
            self.fire("PvpRatingUpdated", vec![EventArg::Int(t.into())]);
        }
    }

    /// 0x05ED (`FUN_1405c11c0`): the rating type's current season (created when missing) gets the record, inserted
    /// or overwritten, and `PvpRatingUpdated(rating_type)` fires.
    pub(crate) fn pvp_rating_update(&self, m: &PvpRatingUpdate) {
        let t = u32::from(m.rating_type);
        let season = self.pvp_rating_season(t);
        let rec = PvpRating { rating: m.rating, wins: m.wins, losses: m.losses, draws: m.draws };
        self.matching.borrow_mut().pvp_ratings.entry(season).or_default().insert(t, rec);
        self.fire("PvpRatingUpdated", vec![EventArg::Int(t.into())]);
    }
}

/// `MatchMakingLib.GetPvpRatingByType(eRatingType)` (`FUN_14076b1c0`): `{ nRating, nWins, nLosses, nDraws,
/// nRatingFloor, bRatingGainOnLoss, strFloorLabel }`, set in that order. **PROVISIONAL**: the argument is read as
/// an integer (the native receives it already converted by its binding; a non-number raises the conversion error).
pub(crate) fn add_pvp_rating_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "GetPvpRatingByType",
        lua.create_function(|lua, rating_type: i64| {
            let info = units(lua).map(|u| u.pvp_rating_info(rating_type)).unwrap_or_default();
            let out = lua.create_table()?;
            out.set("nRating", info.rating)?;
            out.set("nWins", info.wins)?;
            out.set("nLosses", info.losses)?;
            out.set("nDraws", info.draws)?;
            out.set("nRatingFloor", info.floor)?;
            out.set("bRatingGainOnLoss", info.gain_on_loss)?;
            out.set("strFloorLabel", info.floor_label)?;
            Ok(Value::Table(out))
        })?,
    )?;
    Ok(())
}
