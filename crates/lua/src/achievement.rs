//! The achievement manager (`DAT_140c65c28`) as far as the achievement points, and
//! `AchievementsLib.GetAchievementPoints`.
//!
//! 0x00AE AchievementList (the snapshot, `0x1403ecc20`) and 0x00AF AchievementUpdate (`FUN_140611f20`) apply each
//! `AchievementRecord` through `FUN_140643f00` (`spec/protocol/0x00AE-AchievementSnapshot.md`,
//! `0x00AF-AchievementUpdate.md`):
//! - the progress map (`mgr + 0x68`, by id) gains a new entry only for an id the client has an `Achievement.tbl`
//!   row for (`FUN_140643e20`); an existing one is overwritten, and a revoke (0x00AF's flag) erases it;
//! - then, when an entry is left and its completion time is non-zero, the row's points are added: 0 when its
//!   `flags` has bit 2, else 10, 25 or 50 for `achievementPointEnum` 1, 2 or 3 (0 otherwise). A row with `flags`
//!   bit 4 adds to the guild's points (`world + 0x7f78`), the rest to the character's (`world + 0x7f74`).
//!
//! The points are added again every time a completed record is applied, as the client does: they are never
//! recomputed or reset. `GetAchievementPoints` (`0x14074fe60`) reads the character's, 0 with no world.
//!
//! Not yet: the `Game.Achievement` objects and the rest of `AchievementsLib`, and the events `FUN_140643f00` fires
//! (`AlertAchievement`, `AchievementGranted`, `TradeskillAchievementUpdate`, `TradeskillAchievementComplete`).

use std::cell::RefCell;
use std::collections::HashMap;

use mlua::{Lua, Table};
use openstar_wire::{AchievementRecord, AnyMessage};

use crate::module::ApiModule;
use crate::unit::{units, Units};

/// What `FUN_140643f00` reads of an `Achievement.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AchievementRow {
    /// `flags`: bit 2 gives no points, bit 4 makes it a guild achievement.
    pub flags: u32,
    /// `achievementPointEnum`.
    pub point_enum: u32,
}

impl AchievementRow {
    /// The points a completion adds, and whether they go to the guild.
    pub fn points(&self) -> (u32, bool) {
        let by_enum = match self.point_enum {
            1 => 10,
            2 => 25,
            3 => 50,
            _ => 0,
        };
        let guild = self.flags & 4 != 0;
        let points = if self.flags & 2 != 0 { 0 } else { by_enum };
        (points, guild)
    }
}

/// The achievement manager's state.
#[derive(Debug, Clone, Default)]
pub struct AchievementState {
    /// `Achievement.tbl`, by id.
    pub rows: HashMap<u32, AchievementRow>,
    /// `mgr + 0x68`: the progress records, by id.
    pub progress: HashMap<u32, AchievementRecord>,
    /// `world + 0x7f74`.
    pub points: u32,
    /// `world + 0x7f78`.
    pub guild_points: u32,
}

impl AchievementState {
    /// `FUN_140643f00`, as far as the progress map and the points.
    pub fn apply(&mut self, r: &AchievementRecord, revoke: bool) {
        let id = u32::from(r.achievement_id);
        let Some(row) = self.rows.get(&id).copied() else {
            // A new entry needs the row; an existing one cannot lack it, since only rows make entries.
            return;
        };
        if revoke {
            self.progress.remove(&id);
            return;
        }
        self.progress.insert(id, r.clone());
        if r.value_c != 0 {
            let (points, guild) = row.points();
            let total = if guild { &mut self.guild_points } else { &mut self.points };
            *total = total.wrapping_add(points);
        }
    }
}

/// The achievement manager, kept in [`Units`].
pub type AchievementCell = RefCell<AchievementState>;

impl Units {
    /// The `Achievement.tbl` rows.
    pub fn with_achievements(self, rows: HashMap<u32, AchievementRow>) -> Units {
        self.achievements.borrow_mut().rows = rows;
        self
    }

    /// The character's and the guild's achievement points.
    pub fn achievement_points(&self) -> (u32, u32) {
        let a = self.achievements.borrow();
        (a.points, a.guild_points)
    }

    /// Applies `msg` if it is 0x00AE or 0x00AF; returns whether it was.
    pub(crate) fn apply_achievement(&self, msg: &AnyMessage) -> bool {
        let (records, revoke) = match msg {
            AnyMessage::AchievementList(m) => (&m.achievements, false),
            AnyMessage::AchievementUpdate(m) => (&m.achievements, m.flag),
            other => return self.apply_character_title(other),
        };
        let mut a = self.achievements.borrow_mut();
        for r in records {
            a.apply(r, revoke);
        }
        true
    }
}

/// `AchievementsLib` (preloaded). Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct AchievementsLib;

impl ApiModule for AchievementsLib {
    fn name(&self) -> &'static str {
        "AchievementsLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // `0x14074fe60`: world `+0x7f74`, 0 with no world.
        t.set(
            "GetAchievementPoints",
            lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.achievement_points().0)))?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "AchievementsLib")?;
        Ok(t)
    }
}
