//! The quest direction manager (`DAT_140c65928`): where a quest direction points the map and the hint arrow. The
//! write-up is `spec/rules/quests.md` §11.
//!
//! **Static data** (`FUN_1404873e0` -> `FUN_140487570`, at startup). One object per `QuestDirection.tbl` row, keyed
//! by `ID` (`FUN_140487c50`): the row and its entries, `questDirectionEntryId00..15` in column order up to the first
//! id `QuestDirectionEntry.tbl` lacks. Each entry (`FUN_140487800`) keeps its row and the set of its `worldZoneId`
//! with every zone below it in the world's zone tree (`world + 0x7158`, built by `FUN_1403fc4a0` from every
//! `WorldZone.tbl` row, each linked under its `parentZoneId`); the set is empty when the zone has no row.
//!
//! **Resolving** (`FUN_140487e40(direction, progress, candidates, inactive, no_fallback, &used_exit)`), for the
//! player's zone (`world + 0x74ec` / `+0x7150` / `unit + 0x17e8`, the same zone here) and position:
//! 1. A nonzero `worldZoneIdExcludedZone` (`+0x48`) that is the player's zone or one above it (`FUN_1403c9450`):
//!    the nearest candidate (`FUN_1403f7e50`), with no further steps.
//! 2. `questDirectionFlags` bit 0 clear, a route (`FUN_140487f50`); set, a set of goals (`FUN_1404880f0`). Both
//!    need the player's unit and walk the entries whose `questDirectionFactionEnum` (`+0x14`) the player's faction
//!    passes (`FUN_140487bc0`: 0 any, 1 Exile 167, 2 Dominion 166). An entry gives `worldLocation2Id` (`+0x04`), or
//!    `worldLocation2IdInactive` (`+0x08`) for an inactive caller. "The next entry holds the player" is: there is a
//!    next entry, its `questDirectionEntryFlags` (`+0x10`) bit 0 is clear and the player is strictly inside its
//!    `worldLocation2Id`'s radius (`FUN_140487b40`).
//!    - Route: the first entry that has no zone set, holds the player's zone, or whose next entry holds the player.
//!      The last entry with no zone set gives the exit (`WorldZone.worldLocation2IdExit`, `+0x18`) of the player's
//!      zone instead when that location has a row, and flags it as an exit.
//!    - Goals: each entry whose bit in `progress` is clear: one whose next entry holds the player wins at once;
//!      else it is a zoned goal (its set holds the player's zone) or an unzoned one (no zone set). The nearest of
//!      the zoned goals, else of the unzoned ones.
//! 3. Nothing yet and the caller allows it, the fallback (`FUN_1404883b0`): up the zone tree from the player's zone,
//!    the first exit with a row (flagged as an exit) that has zone flag bit 0 or that the player is not inside; else
//!    the nearest candidate; else the last exit the player was inside.
//!
//! Nearest (`FUN_1403f7e50`): of the ids whose `WorldLocation2.tbl` row is in the current world and phase, the
//! smallest `|position - player|² - radius²`, the first on a tie.

use std::collections::HashMap;

use crate::unit::Units;

/// `questDirectionFlags` bit 0: the entries are goals, not a route.
const FLAG_GOALS: u32 = 1;
/// `questDirectionEntryFlags` bit 0: the entry's location does not count as the player being there.
const ENTRY_FLAG_NO_PRESENCE: u32 = 1;
/// `WorldZone.flags` bit 0: the zone's exit always counts.
const ZONE_FLAG_EXIT_ALWAYS: u32 = 1;
/// The Dominion's and the Exile's faction ids.
const FACTION_DOMINION: u32 = 166;
const FACTION_EXILE: u32 = 167;

/// A `QuestDirection.tbl` row with its entries.
#[derive(Debug, Clone, Default)]
pub struct QuestDirectionRow {
    /// `questDirectionFlags` (`+0x04`).
    pub flags: u32,
    /// `questDirectionEntryId00..15`, up to the first id `QuestDirectionEntry.tbl` lacks.
    pub entries: Vec<u32>,
    /// `worldZoneIdExcludedZone` (`+0x48`).
    pub excluded_zone: u32,
}

/// A `QuestDirectionEntry.tbl` row.
#[derive(Debug, Clone, Copy, Default)]
pub struct QuestDirectionEntryRow {
    /// `worldLocation2Id` (`+0x04`).
    pub location: u32,
    /// `worldLocation2IdInactive` (`+0x08`).
    pub inactive_location: u32,
    /// `worldZoneId` (`+0x0c`).
    pub zone: u32,
    /// `questDirectionEntryFlags` (`+0x10`).
    pub flags: u32,
    /// `questDirectionFactionEnum` (`+0x14`).
    pub faction: u32,
}

/// The manager's tables.
#[derive(Debug, Clone, Default)]
pub struct QuestDirectionTables {
    pub directions: HashMap<u32, QuestDirectionRow>,
    pub entries: HashMap<u32, QuestDirectionEntryRow>,
}

impl QuestDirectionTables {
    /// `FUN_140487c50`'s entry list from the 16 columns: up to the first id the entry table lacks.
    pub fn entry_list(&self, ids: impl IntoIterator<Item = u32>) -> Vec<u32> {
        ids.into_iter().take_while(|id| self.entries.contains_key(id)).collect()
    }
}

/// What resolving gave: the `WorldLocation2` id (0 for none), and whether it is a zone's exit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Direction {
    pub location: u32,
    pub exit: bool,
}

impl Units {
    /// Sets the quest direction tables.
    pub fn with_quest_directions(mut self, tables: QuestDirectionTables) -> Units {
        self.quest_directions = tables;
        self
    }

    /// `FUN_14056cff0`'s lookup then `FUN_140487e40`: where direction `id` points, for a caller in `world` with
    /// `progress` bits, `inactive` or not, and `candidates` for the nearest-candidate steps; none for an id the
    /// table lacks. Id 0 is the manager's empty object, which goes straight to the fallback.
    pub fn resolve_quest_direction(
        &self,
        id: u32,
        world: u32,
        progress: u32,
        inactive: bool,
        candidates: &[u32],
        fallback: bool,
    ) -> Direction {
        let zone = self.zone_state().current;
        // Id 0 is the manager's empty object (`FUN_140487570` inserts it first): only the fallback.
        if id != 0 {
            let Some(dir) = self.quest_directions.directions.get(&id) else { return Direction::default() };
            if dir.excluded_zone != 0 && self.zone_at_or_below(zone, dir.excluded_zone) {
                let location = if self.player().is_some() { self.nearest_location(world, candidates) } else { 0 };
                return Direction { location, exit: false };
            }
            let found = if dir.flags & FLAG_GOALS == 0 {
                self.direction_route(dir, zone, inactive)
            } else {
                Direction { location: self.direction_goals(dir, world, zone, progress, inactive), exit: false }
            };
            if found.location != 0 {
                return found;
            }
        }
        if !fallback {
            return Direction::default();
        }
        self.direction_fallback(world, zone, candidates)
    }

    /// `FUN_1403c9450`: whether `target` is `zone` or a zone above it.
    fn zone_at_or_below(&self, zone: u32, target: u32) -> bool {
        if zone == target {
            return true;
        }
        let mut row = self.world_zones.get(&zone);
        for _ in 0..=self.world_zones.len() {
            let Some(r) = row else { return false };
            if r.parent == target {
                return true;
            }
            row = self.world_zones.get(&r.parent);
        }
        false
    }

    /// An entry's zone set (`entry + 0x08`): whether it is empty, and whether it holds `zone`.
    fn entry_zone_set(&self, e: &QuestDirectionEntryRow, zone: u32) -> (bool, bool) {
        if !self.world_zones.contains_key(&e.zone) {
            return (false, false);
        }
        (true, self.world_zones.contains_key(&zone) && self.zone_at_or_below(zone, e.zone))
    }

    /// `FUN_140487bc0`.
    fn entry_faction_passes(&self, e: &QuestDirectionEntryRow) -> bool {
        let faction = self.player().and_then(|p| self.get(p)).map_or(0, |u| u.initial_faction);
        match e.faction {
            0 => true,
            1 => faction == FACTION_EXILE,
            2 => faction == FACTION_DOMINION,
            _ => false,
        }
    }

    /// `FUN_140487b40` on the entry after `i`, when its flag bit 0 is clear.
    fn next_entry_holds_player(&self, entries: &[QuestDirectionEntryRow], i: usize) -> bool {
        let Some(next) = entries.get(i + 1).filter(|n| n.flags & ENTRY_FLAG_NO_PRESENCE == 0) else { return false };
        let Some(l) = self.path_data.world_locations.get(&next.location) else { return false };
        distance_sq(l.position, self.player_position.get()) < l.radius * l.radius
    }

    fn entry_rows(&self, dir: &QuestDirectionRow) -> Vec<QuestDirectionEntryRow> {
        dir.entries.iter().filter_map(|id| self.quest_directions.entries.get(id).copied()).collect()
    }

    /// `FUN_140487f50`.
    fn direction_route(&self, dir: &QuestDirectionRow, zone: u32, inactive: bool) -> Direction {
        let player = self.player().and_then(|p| self.get(p));
        let entries = self.entry_rows(dir);
        if player.is_none() || entries.is_empty() {
            return Direction::default();
        }
        for (i, e) in entries.iter().enumerate() {
            if !self.entry_faction_passes(e) {
                continue;
            }
            let location = if inactive { e.inactive_location } else { e.location };
            let (zoned, holds) = self.entry_zone_set(e, zone);
            if !zoned {
                if i + 1 == entries.len() {
                    let exit = self.world_zones.get(&zone).map_or(0, |z| z.exit);
                    if exit != 0 && self.path_data.world_locations.contains_key(&exit) {
                        return Direction { location: exit, exit: true };
                    }
                }
                return Direction { location, exit: false };
            }
            if holds || self.next_entry_holds_player(&entries, i) {
                return Direction { location, exit: false };
            }
        }
        Direction::default()
    }

    /// `FUN_1404880f0`.
    fn direction_goals(&self, dir: &QuestDirectionRow, world: u32, zone: u32, progress: u32, inactive: bool) -> u32 {
        let entries = self.entry_rows(dir);
        if self.player().and_then(|p| self.get(p)).is_none() || entries.is_empty() {
            return 0;
        }
        let (mut zoned_goals, mut unzoned_goals) = (Vec::new(), Vec::new());
        for (i, e) in entries.iter().enumerate() {
            if !self.entry_faction_passes(e) || progress >> (i & 0x1f) & 1 != 0 {
                continue;
            }
            let location = if inactive { e.inactive_location } else { e.location };
            match self.entry_zone_set(e, zone) {
                (false, _) => unzoned_goals.push(location),
                (true, true) => zoned_goals.push(location),
                (true, false) if self.next_entry_holds_player(&entries, i) => return location,
                (true, false) => {}
            }
        }
        let goals = if zoned_goals.is_empty() { unzoned_goals } else { zoned_goals };
        self.nearest_location(world, &goals)
    }

    /// `FUN_1404883b0`.
    fn direction_fallback(&self, world: u32, zone: u32, candidates: &[u32]) -> Direction {
        if self.player().and_then(|p| self.get(p)).is_none() {
            return Direction::default();
        }
        let mut row = self.world_zones.get(&zone);
        if row.is_none() {
            return Direction::default();
        }
        let from = self.player_position.get();
        let (mut last_inside, mut exit_seen) = (0, false);
        for _ in 0..=self.world_zones.len() {
            let Some(r) = row else { break };
            if let Some(l) = self.path_data.world_locations.get(&r.exit).filter(|_| r.exit != 0) {
                exit_seen = true;
                if r.flags & ZONE_FLAG_EXIT_ALWAYS != 0 || l.radius * l.radius <= distance_sq(l.position, from) {
                    return Direction { location: r.exit, exit: true };
                }
                last_inside = r.exit;
            }
            row = self.world_zones.get(&r.parent);
        }
        let nearest = self.nearest_location(world, candidates);
        Direction { location: if nearest != 0 { nearest } else { last_inside }, exit: exit_seen }
    }

    /// `FUN_1403f7e50`: the nearest of `ids` in `world` and the current phase, 0 for none.
    pub(crate) fn nearest_location(&self, world: u32, ids: &[u32]) -> u32 {
        let from = self.player_position.get();
        let mut best = (f32::MAX, 0);
        for &id in ids {
            if !self.location_in_world(world, id) {
                continue;
            }
            let Some(l) = self.path_data.world_locations.get(&id) else { continue };
            let d = distance_sq(l.position, from) - l.radius * l.radius;
            if d < best.0 {
                best = (d, id);
            }
        }
        best.1
    }
}

fn distance_sq(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
}
