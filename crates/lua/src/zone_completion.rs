//! The zone completion manager (`CZoneCompletionManager`, `DAT_140c65a20`) and
//! `GameLib.GetWorldCompletionPercent` (`FUN_140704bc0`) / `GameLib.GetZoneCompletion` (`FUN_140704190`). The
//! write-up is `spec/rules/lore.md` §3.3.
//!
//! **Static data** (`FUN_1404ce7d0`). Every `ZoneCompletion.tbl` row ([`crate::map_zone::ZoneCompletionRow`]), in
//! table order, goes on the Exile list (`+0x10`) when its `zoneCompletionFactionEnum` is 0 or 1 and on the
//! Dominion list (`+0x18`) when it is 0 or 2. The sum of a row's goals is added to that list's total (`+0x24`
//! Exile, `+0x28` Dominion).
//!
//! **Per zone** (`FUN_1404cedc0`, from 0x019B AssignLocalPlayer, `FUN_1403b5ad0`). For the player's faction (166
//! Dominion, 167 Exile; any other builds nothing), each row of its list gets a counter per category, keyed by the
//! `MapZone` row's `worldZoneId` (0 when the row is missing). A key already present keeps its first row. The build
//! happens once: it is skipped while the map holds anything (`+0x40`).
//!
//! **Counting** (`FUN_1404cf010(category, zone, fire)`). The entry keyed by `zone`, else the first entry (in key
//! order) whose key `zone` lies in (`FUN_1403c9450`). Below the category's goal its counter rises by one, the total
//! completed (`+0x88`) too, and with `fire` the `ZoneCompletionUpdated(mapZoneId)` event goes out. At the goal
//! nothing changes. The callers built here: 0x00C7 ChallengeStateList (category 2, `FUN_14048ded0`) and the
//! datacube messages 0x00E0..0x00E2 (categories 4, 5 and 6, `crate::datacube`).
//!
//! **The percentage** (`FUN_1404cf1a0`). 0 without the path manager (`DAT_140c65970`) or with a faction other
//! than 166 / 167 or a total of 0. Starting from the faction's total and the completed count, each per-zone entry
//! whose `MapZone` record exists (`FUN_140448420`) adds:
//! - when the zone's `flags` bit 0 is clear, `W` to the total and `W * explored` (truncated, at least 0) to the
//!   done count, where `W` is `GameFormula` 1015's `dataint0` (5 without the row, 0 when not positive) and
//!   `explored` the zone's explored fraction (record `+0x30`, slot `0xa8`) clamped to `[0, 1]`;
//! - the path episode `FUN_140491a20(path, worldZoneId, displayed world)` finds: from the zone up its `WorldZone`
//!   parents, the first `PathEpisode.tbl` row (in `ID` order) with that `worldZoneId`, `worldId` and
//!   `pathTypeEnum`, the player's active path (`mgr + 0x08`; above 3 finds none). Its missions the player has
//!   completed (`FUN_1404a1aa0`) add to the done count and the missions the player can do (`FUN_1404cf4f0`:
//!   `FUN_1403d7c30(mission, player, 0)`) to the total, both without `pathMissionFlags` bit 0x40.
//!
//! Then 100 when done equals the total, 0 when nothing is done, else `done / total * 100` truncated to a byte,
//! raised to 1 and capped at 99.
//!
//! The explored fraction is the map zone record's from 0x01B4 MapZoneExploreBitmap (`map_zone`); a zone with no
//! bitmap yet counts as unexplored (**PROVISIONAL**: `a / b` with `b = 0` is taken as 0).
//!
//! **PROVISIONAL / not built:** the other counting caller (quest completion in `FUN_1405fbdc0`);
//! `FUN_140491a20`'s world check when the zone shows no world (the static data's vtable `+0x10`), taken as no match; the manager's reset on logout (`FUN_1404ced10`).

use std::collections::BTreeMap;

use mlua::{Lua, Table, Value};

use crate::ui_event::EventArg;
use crate::path_episode::mission_path;
use crate::unit::{units, Units};

/// `Faction2.tbl` ids the manager picks a list with.
const DOMINION: u32 = 166;
const EXILE: u32 = 167;
/// The `GameFormula.tbl` row whose `dataint0` weighs a zone's exploration (`FUN_140200220(0x3f7)`).
const EXPLORE_WEIGHT_FORMULA: u32 = 0x3f7;
/// `pathMissionFlags` bit the completion counts leave out.
const MISSION_NOT_COUNTED: u32 = 0x40;
/// The category 0x00C7 counts.
pub const CATEGORY_CHALLENGE: usize = 2;

/// One per-zone entry (`+0x38`, a 0x28-byte node value): the map zone and its counters.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ZoneProgress {
    /// The `ZoneCompletion.tbl` row's `mapZoneId`.
    pub map_zone: u32,
    /// The row's goals.
    pub goals: [u32; 7],
    /// The counters (`+0x08 + category * 4`).
    pub counts: [u32; 7],
}

/// The manager's live state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ZoneCompletion {
    /// The per-zone entries by `worldZoneId` (`+0x38`).
    pub zones: BTreeMap<u32, ZoneProgress>,
    /// Everything counted so far (`+0x88`).
    pub completed: u32,
}

impl Units {
    /// The manager's live state.
    pub fn zone_completion(&self) -> ZoneCompletion {
        self.zone_completion.borrow().clone()
    }

    /// The total of the goals on `faction`'s list (`+0x24` / `+0x28`), 0 for another faction.
    fn zone_completion_total(&self, faction: u32) -> u32 {
        let keep = match faction {
            DOMINION => |f: u32| f & !2 == 0,
            EXILE => |f: u32| f < 2,
            _ => return 0,
        };
        let rows = self.map_zones.completion.iter().filter(|r| keep(r.faction));
        rows.fold(0u32, |t, r| r.goals.iter().fold(t, |t, &g| t.wrapping_add(g)))
    }

    /// `FUN_1404cedc0`: builds the per-zone entries for `faction` unless there are some.
    pub(crate) fn build_zone_completion(&self, faction: u32) {
        let keep = match faction {
            DOMINION => |f: u32| f & !2 == 0,
            EXILE => |f: u32| f < 2,
            _ => return,
        };
        let mut zc = self.zone_completion.borrow_mut();
        if !zc.zones.is_empty() {
            return;
        }
        for row in self.map_zones.completion.iter().filter(|r| keep(r.faction)) {
            let key = self.map_zones.get(row.map_zone).map_or(0, |z| z.world_zone);
            zc.zones.entry(key).or_insert_with(|| ZoneProgress { map_zone: row.map_zone, goals: row.goals, ..Default::default() });
        }
    }

    /// `FUN_1404cf010(category, zone, fire)`.
    pub(crate) fn count_zone_completion(&self, category: usize, zone: u32, fire: bool) {
        if category > 6 {
            return;
        }
        let map_zone = {
            let mut zc = self.zone_completion.borrow_mut();
            let key = if zc.zones.contains_key(&zone) {
                Some(zone)
            } else {
                zc.zones.keys().copied().find(|&k| self.is_zone_in_zone(zone, k))
            };
            let Some(key) = key else { return };
            let entry = zc.zones.get_mut(&key).expect("key found above");
            if entry.goals[category] <= entry.counts[category] {
                return;
            }
            entry.counts[category] += 1;
            let map_zone = entry.map_zone;
            zc.completed = zc.completed.wrapping_add(1);
            map_zone
        };
        if fire {
            self.fire("ZoneCompletionUpdated", vec![EventArg::Int(i64::from(map_zone))]);
        }
    }

    /// `FUN_140491a20(path, zone, world)`: the static episode for the zone or the nearest parent that has one.
    fn completion_episode(&self, path: u32, zone: u32, world: u32) -> Option<u32> {
        if path > 3 || world == 0 {
            return None;
        }
        let mut id = zone;
        for _ in 0..=self.world_zones.len() {
            let row = self.world_zones.get(&id)?;
            let mut eps: Vec<_> = self.path_data.episodes.iter().filter(|(_, e)| e.world_zone == id).collect();
            eps.sort_by_key(|(&k, _)| k);
            if let Some((&ep, _)) = eps.into_iter().find(|(_, e)| e.world == world && e.path_type == path) {
                return Some(ep);
            }
            id = row.parent;
        }
        None
    }

    /// `FUN_1403d7c30(mission, player, 0)` for the local player: the mission's path is the unit's
    /// (`unit + 0x3700`), its faction the player's, and its prerequisite met. `None` when the prerequisite needs
    /// a condition not built here.
    pub(crate) fn mission_open_to_player(&self, row: &crate::path_episode::PathMissionRow) -> Option<bool> {
        let Some(player) = self.player() else { return Some(false) };
        let Some(unit) = self.get(player) else { return Some(false) };
        if unit.path != mission_path(row.mission_type) {
            return Some(false);
        }
        match row.faction {
            2 if unit.initial_faction != DOMINION => return Some(false),
            1 if unit.initial_faction != EXILE => return Some(false),
            _ => {}
        }
        if row.prerequisite == 0 {
            return Some(true);
        }
        self.check_prerequisite(player, row.prerequisite)
    }

    /// `W`: `GameFormula` 1015's `dataint0`, 5 without the row, 0 when it is not positive.
    fn explore_weight(&self) -> u32 {
        match self.formulas().row(EXPLORE_WEIGHT_FORMULA) {
            None => 5,
            Some(r) if (r.ints[0] as i32) <= 0 => 0,
            Some(r) => r.ints[0],
        }
    }

    /// `FUN_1404a1aa0(episode, 0)` and `FUN_1404cf4f0`: of episode `ep`'s missions without `pathMissionFlags`
    /// 0x40, how many the player has completed and how many are open to the player. Errs naming a prerequisite it
    /// cannot evaluate, for the native `native`.
    fn episode_counts(&self, episodes: &crate::path_episode::Episodes, ep: u32, native: &str) -> Result<(u32, u32), String> {
        let counted = |id: &u32| self.path_data.missions.get(id).is_some_and(|m| m.flags & MISSION_NOT_COUNTED == 0);
        let complete = episodes.episodes.get(&ep).map_or(0, |records| records.iter().filter(|(id, r)| r.complete && counted(id)).count());
        let mut open = 0u32;
        for (id, row) in self.path_data.episode_missions(ep) {
            if row.flags & MISSION_NOT_COUNTED != 0 {
                continue;
            }
            match self.mission_open_to_player(row) {
                Some(true) => open += 1,
                Some(false) => {}
                None => {
                    return Err(format!(
                        "GameLib.{native} is not implemented for path mission {id}'s prerequisite {}",
                        row.prerequisite
                    ))
                }
            }
        }
        Ok((complete as u32, open))
    }

    /// `FUN_1404ceea0(mapZoneId)`: the per-zone entry of the map zone's `WorldZone`, or of the nearest parent
    /// `WorldZone` that has one; none when the map zone or a `WorldZone` row on the way is missing.
    fn zone_entry_of_map_zone(&self, map_zone: u32) -> Option<(u32, ZoneProgress)> {
        let zc = self.zone_completion.borrow();
        let mut id = self.map_zones.get(map_zone)?.world_zone;
        for _ in 0..=self.world_zones.len() {
            let row = self.world_zones.get(&id)?;
            if let Some(e) = zc.zones.get(&id) {
                return Some((id, e.clone()));
            }
            id = row.parent;
        }
        None
    }

    /// `FUN_1404cf1a0`: the world completion percentage. Errs naming a prerequisite it cannot evaluate.
    pub fn world_completion_percent(&self) -> Result<u8, String> {
        let Some(paths) = self.paths() else { return Ok(0) };
        let faction = self.player().and_then(|p| self.get(p)).map_or(0, |u| u.initial_faction);
        let mut total = self.zone_completion_total(faction);
        if total == 0 {
            return Ok(0);
        }
        let zc = self.zone_completion.borrow().clone();
        let mut done = zc.completed;
        let weight = self.explore_weight();
        let episodes = self.path_episodes();
        for (&key, entry) in &zc.zones {
            let Some(zone) = self.map_zones.get(entry.map_zone) else { continue };
            if zone.flags & 1 == 0 {
                // The record's `(a, b)` (`map_zone`, 0x01B4): `a / b` within `[0, 1]`, 0 before any bitmap.
                let (a, b) = self.zone_explored(entry.map_zone);
                let explored = if b == 0 { 0.0 } else { (a as f32 / b as f32).clamp(0.0, 1.0) };
                let part = weight as f32 * explored;
                done = done.wrapping_add(if part > 0.0 { part as u32 } else { 0 });
                total = total.wrapping_add(weight);
            }
            let Some(ep) = self.completion_episode(paths.active, key, self.map_zones.display_world(zone)) else { continue };
            let (complete, open) = self.episode_counts(&episodes, ep, "GetWorldCompletionPercent")?;
            done = done.wrapping_add(complete);
            total = total.wrapping_add(open);
        }
        if done == total {
            return Ok(100);
        }
        if done == 0 {
            return Ok(0);
        }
        let p = (done as f32 / total as f32 * 100.0) as i64 as u8;
        Ok(if p == 0 { 1 } else { p.min(99) })
    }
}

/// A part's `nPercent`: 0 when either side is 0, 100 when they are equal, else the truncated percentage
/// between 1 and 99.
fn part_percent(done: u32, goal: u32) -> u32 {
    if done == 0 || goal == 0 {
        0
    } else if done == goal {
        100
    } else {
        ((done as f32 / goal as f32 * 100.0) as i64 as u32).clamp(1, 99)
    }
}

/// `GameLib.GetZoneCompletion(idMapZone)` (`FUN_140704190`): nil without the path manager or a map zone record.
/// The entry is the map zone's (`FUN_1404ceea0`), else its parent map zone's, and so on; nil when none has one.
/// `strZoneName` is the entry's `WorldZone` name (`""` without the row). `tZoneValues` lists each category's
/// `{nComplete, nGoal}`. `tPathValues` is the path episode's completed and open missions (as for the
/// percentage, with the displayed world of the map zone the walk ended on), 0 / 0 without one.
/// `tExplorationValues` is for the entry's own map zone: with `flags` bit 0 `bHideExploration` and zeros;
/// otherwise `nPercent` from the explored fraction (0 when either side is 0, 100 when whole, else truncated and
/// kept within 1..99), `nGoal` the weight `W` and `nComplete` `W * nPercent / 100`. `tOverallValues` sums the
/// three, with its `nPercent` worked out the same way.
fn zone_completion(lua: &Lua, arg: Value) -> mlua::Result<Value> {
    let Some(u) = units(lua) else { return Ok(Value::Nil) };
    let Some(paths) = u.paths() else { return Ok(Value::Nil) };
    let mut map_zone = crate::quest_log::number_arg(&arg);
    let mut record = match u.map_zones.get(map_zone) {
        Some(z) => z.clone(),
        None => return Ok(Value::Nil),
    };
    let (key, entry) = loop {
        if let Some(found) = u.zone_entry_of_map_zone(map_zone) {
            break found;
        }
        map_zone = record.parent;
        record = match u.map_zones.get(map_zone) {
            Some(z) => z.clone(),
            None => return Ok(Value::Nil),
        };
    };
    let (mut done, mut goal) = (0u32, 0u32);
    let out = lua.create_table()?;
    out.set("strZoneName", u.world_zones.get(&key).map_or(String::new(), |r| r.name.clone()))?;
    let values = lua.create_table()?;
    for (&complete, &g) in entry.counts.iter().zip(&entry.goals) {
        let t = lua.create_table()?;
        t.set("nComplete", complete)?;
        t.set("nGoal", g)?;
        values.raw_push(t)?;
        done = done.wrapping_add(complete);
        goal = goal.wrapping_add(g);
    }
    out.set("tZoneValues", values)?;
    let episodes = u.path_episodes();
    let (path_done, path_goal) = match u.completion_episode(paths.active, key, u.map_zones.display_world(&record)) {
        Some(ep) => u.episode_counts(&episodes, ep, "GetZoneCompletion").map_err(mlua::Error::runtime)?,
        None => (0, 0),
    };
    let path = lua.create_table()?;
    path.set("nComplete", path_done)?;
    path.set("nGoal", path_goal)?;
    out.set("tPathValues", path)?;
    done = done.wrapping_add(path_done);
    goal = goal.wrapping_add(path_goal);
    let (mut hide, mut explore_done, mut weight, mut percent) = (false, 0u32, 0u32, 0u32);
    if let Some(z) = u.map_zones.get(entry.map_zone) {
        if z.flags & 1 != 0 {
            hide = true;
        } else {
            // The record's explored and total hexes (`map_zone`, 0x01B4).
            let (a, b) = u.zone_explored(entry.map_zone);
            percent = part_percent(a, b);
            weight = u.explore_weight();
            explore_done = weight.wrapping_mul(percent) / 100;
            done = done.wrapping_add(explore_done);
            goal = goal.wrapping_add(weight);
        }
    }
    let explore = lua.create_table()?;
    explore.set("bHideExploration", hide)?;
    explore.set("nComplete", explore_done)?;
    explore.set("nGoal", weight)?;
    explore.set("nPercent", percent)?;
    out.set("tExplorationValues", explore)?;
    let overall = lua.create_table()?;
    overall.set("nComplete", done)?;
    overall.set("nGoal", goal)?;
    overall.set("nPercent", part_percent(done, goal))?;
    out.set("tOverallValues", overall)?;
    Ok(Value::Table(out))
}

/// `GameLib.GetWorldCompletionPercent` (`FUN_140704bc0`) and `GameLib.GetZoneCompletion` (`FUN_140704190`).
pub(crate) fn add_zone_completion_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set("GetZoneCompletion", lua.create_function(zone_completion)?)?;
    t.set(
        "GetWorldCompletionPercent",
        lua.create_function(|lua, ()| match units(lua) {
            Some(u) => u.world_completion_percent().map_err(mlua::Error::runtime),
            None => Ok(0),
        })?,
    )
}
