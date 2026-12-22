//! `ContentFinderLib.GetSuggestedContent` (`FUN_140765b00`), the `Game.MatchMakingEntry` object it returns
//! (`FUN_14073a540`) and the `MatchMakingEntry` library (`FUN_14073a250`).
//!
//! `GetSuggestedContent` builds a table with up to three keys:
//! - `matchPvE` / `matchPvP`: `FUN_140765410(list, bPvE)` walks every `MatchingGameMap.tbl` row and keeps those whose
//!   `prerequisiteId` is 0 or passes for the player (the prerequisite checker `DAT_140c659a0`, vtable `+0x18`), whose
//!   map the match manager does not hold back (`FUN_1405c3960`: `MatchingMapPrerequisite.tbl` rows against the
//!   eligibility flags `mgr + 0xa0`; that table has no rows in build 16042, so every map passes), with
//!   `matchingGameMapEnumFlags` bit 0, and whose `MatchingGameType.tbl` row exists with `matchingGameTypeEnumFlags`
//!   bit 0, a `matchTypeEnum` of the kind asked for (PvE: Dungeon 1, Adventure 2, Shiphand 8; PvP: Battleground 0
//!   and 3..7) and `minLevel <= level <= maxLevel` (the player's level, `unit + 0x38`, 0 without a player). The
//!   candidates are shuffled with the C runtime's `rand()` (`FUN_140766220`), then stably sorted (`FUN_1404b3f40`:
//!   a heap sort of indices that breaks ties by index) by `FUN_140764420` (PvE) or `FUN_140764550` (PvP), and the
//!   first is pushed as a `Game.MatchMakingEntry` (`FUN_14073a540(L, row, 0)`).
//! - `tQuestInfo`: the suggested quest of an episode nearest the player ([`Units::suggested_quest`]).
//!
//! The PvE order (`FUN_140764420`) is `level - minLevel` ascending (the highest minimum the player meets first),
//! then `|(int)itemLevel - recommendedItemLevel|` ascending, where `itemLevel` is the player's average item level
//! (`unit + 0xd4c`, a float, `Unit:GetEffectiveItemLevel` `FUN_14065c700`). The PvP order (`FUN_140764550`) treats
//! rows of the same `MatchingGameType` as equal, else orders by `level - minLevel`, then by a per-`MatchType`
//! priority (`DAT_140b76280`).
//!
//! **PROVISIONAL**:
//! - The player's average item level is not kept (`FUN_1403a7c50` recomputes it from the equipped items), so the
//!   PvE tie-break reads 0: among rows with the same minimum level the lowest `recommendedItemLevel` comes first.
//! - The shuffle runs on an MSVC-style `rand()` state seeded with 1 (the CRT's default); the client shares that
//!   state with every other `rand()` call and may seed it, so which of several equal rows comes first differs.
//! - A prerequisite whose condition the checker here cannot evaluate ([`Units::check_prerequisite`] `None`) fails.
//! - `tQuestInfo` (`FUN_140764a20`): the candidates' order (`FUN_140766060`) is taken as the distance to the hub,
//!   which gives the real client's "Northern Wilds: Crash Site" for a level 3 Exile there. The accept checks are the
//!   ones [`Units::quest_accept_check`] has. Of its keys `hubSuggested`, `epiSuggested`, `queSuggested`,
//!   `bInProgress` (the quest is Accepted) and `nRecommendedGroupSize` (`Quest2.groupSize`) are set; `bCanCall`,
//!   `tLocation` and `tFactionInfo` are not, and no stock addon reads them. Whether the player is at the
//!   `GameFormula` 0x91 level cap (default 50) picks one of two branches in `FUN_140765b00`, but both do the same.

use std::collections::HashMap;

use mlua::{Lua, MetaMethod, MultiValue, Table, UserData, UserDataMethods, Value};

use crate::module::ApiModule;
use crate::unit::{units, Units};

/// The seed of the MSVC C runtime's `rand()` before any `srand`.
pub const RAND_SEED: u32 = 1;

/// A `MatchingGameMap.tbl` row (the columns the content finder reads), with its texts resolved.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchingGameMapRow {
    /// `ID` (`+0x00`).
    pub id: u32,
    /// `matchingGameMapEnumFlags` (`+0x04`): bit 0 offered.
    pub flags: u32,
    /// `localizedTextIdName` (`+0x08`) as text.
    pub name: String,
    /// `localizedTextIdDescription` (`+0x0c`) as text.
    pub description: String,
    /// `matchingGameTypeId` (`+0x10`).
    pub game_type_id: u32,
    /// `worldId` (`+0x14`).
    pub world_id: u32,
    /// `recommendedItemLevel` (`+0x18`).
    pub recommended_item_level: u32,
    /// `achievementCategoryId` (`+0x1c`), read by `AchievementsLib.GetCategoryForMatchingGame`.
    pub achievement_category: u32,
    /// `prerequisiteId` (`+0x20`).
    pub prerequisite_id: u32,
}

/// A `MatchingGameType.tbl` row (the columns the content finder reads), with its texts resolved.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchingGameTypeRow {
    /// `ID` (`+0x00`).
    pub id: u32,
    /// `localizedTextIdName` (`+0x04`) as text.
    pub name: String,
    /// `localizedTextIdDescription` (`+0x08`) as text.
    pub description: String,
    /// `matchTypeEnum` (`+0x0c`): `MatchMakingLib.MatchType`.
    pub match_type: u32,
    /// `matchingGameTypeEnumFlags` (`+0x10`): bit 0 offered, 0x20 veteran.
    pub flags: u32,
    /// `teamSize` (`+0x14`).
    pub team_size: u32,
    /// `minLevel` (`+0x18`).
    pub min_level: u32,
    /// `maxLevel` (`+0x1c`).
    pub max_level: u32,
}

/// The `World.tbl` columns `Game.MatchMakingEntry:GetInfo` and the prime-level natives read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MatchWorldRow {
    /// `veteranTierScalingType` (`+0x50`).
    pub veteran_tier_scaling_type: u32,
    /// `rewardRotationContentId` (`+0x58`).
    pub reward_rotation_content_id: u32,
    /// `primeLevelOffset` (`+0x48`).
    pub prime_level_offset: u32,
    /// `primeLevelMax` (`+0x4c`).
    pub prime_level_max: u32,
    /// `flags` (`+0x10`): 0x40 lists the world in `GameLib.GetPrimeLevelsAchieved`.
    pub flags: u32,
    /// `localizedTextIdName` (`+0x3c`), its text in [`ContentFinderData::texts`].
    pub name_text: u32,
    /// `heroismMenaceLevel` (`+0x54`).
    pub heroism_menace_level: u32,
}

/// A `VeteranTier.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VeteranTierRow {
    /// `primeLevel` (`+0x04`).
    pub prime_level: u32,
    /// `veteranTierScalingType` (`+0x08`).
    pub scaling_type: u32,
    /// `unitPropertyOverrideMenace` (`+0x0c`).
    pub menace: u32,
}

/// The tables the content finder and `Game.MatchMakingEntry` read.
#[derive(Debug, Clone, Default)]
pub struct ContentFinderData {
    /// `MatchingGameMap.tbl` in table order.
    pub maps: Vec<MatchingGameMapRow>,
    /// `MatchingGameType.tbl` by `ID`.
    pub types: HashMap<u32, MatchingGameTypeRow>,
    /// `World.tbl` rows by `ID` (every world: `GameLib.GetPrimeLevelAchieved` reads any).
    pub worlds: HashMap<u32, MatchWorldRow>,
    /// `VeteranTier.tbl` in table order.
    pub veteran_tiers: Vec<VeteranTierRow>,
    /// The texts of the random entries' fixed text ids ([`RANDOM_ENTRY_TEXTS`]) and of the flag-0x40 worlds' names,
    /// by id.
    pub texts: HashMap<u32, String>,
}

/// `MatchType` Battleground, Dungeon, Adventure, RatedBattleground, Shiphand: the `MatchType`s whose random entry
/// `GetInfo` names with fixed text ids (`FUN_14073aa80`'s switch, `(description, name)`; for Dungeon and Shiphand
/// the second pair is the veteran one); 13..15 the scaled prime-level ones.
pub const RANDOM_ENTRY_TEXTS: &[(u32, u32, u32)] = &[
    (0, 0x6c1d8, 0x36ce0),
    (1, 0xbb396, 0xbb397),
    (2, 0x6c1da, 0xbb8ee),
    (5, 0x36d99, 0x36ce0),
    (8, 0x9c164, 0x9c160),
    (13, 0xbb38f, 0xbb38b),
    (14, 0xbb38e, 0xbb38c),
    (15, 0xbb38d, 0xbb38a),
];
/// The veteran random Dungeon's and Shiphand's `(description, name)` text ids.
pub const RANDOM_VETERAN_TEXTS: &[(u32, u32, u32)] = &[(1, 0x6c1d9, 0x6c1db), (8, 0x9c165, 0x9c161)];

/// `GameFormula` row of the suggested quests' level margin (`dataint0`), and the client's fallback.
const QUEST_LEVEL_MARGIN: (u32, u32) = (0x4cc, 2);
/// The accept checks a suggested quest must pass (`FUN_140764640`): all but already active (bit 0), the level (1), the
/// entitlement (9) and the quest cap (13).
const SUGGESTED_QUEST_CHECKS: u32 = 0xffff_ddfc;

/// `matchingGameMapEnumFlags` / `matchingGameTypeEnumFlags` bit 0: offered.
const OFFERED: u32 = 1;
/// `matchingGameTypeEnumFlags` 0x20: a veteran game.
const VETERAN: u32 = 0x20;

/// `DAT_140b76280`: the PvP order's priority per `MatchType` (lower first).
const PVP_PRIORITY: [i32; 16] = [0, i32::MAX, i32::MAX, 3, 2, 1, 4, i32::MAX, i32::MAX, 0, 0, 0, 0, 0, 0, 0];

/// A PvE `MatchType` (`FUN_140765410` with `bPvE`, `Game.MatchMakingEntry:IsPveGame`): Dungeon, Adventure, Shiphand.
pub fn is_pve_type(t: u32) -> bool {
    t.wrapping_sub(1) < 2 || t == 8
}

/// A PvP `MatchType` (`FUN_140765410` without `bPvE`, `IsPvpGame`): Battleground and 3..7.
pub fn is_pvp_type(t: u32) -> bool {
    t == 0 || t.wrapping_sub(3) < 5
}

impl Units {
    /// Sets the content finder's tables.
    pub fn with_content_finder(mut self, data: ContentFinderData) -> Units {
        self.content_finder = data;
        self
    }

    /// The MSVC C runtime's `rand()`: 15 bits.
    fn crt_rand(&self) -> u32 {
        let s = self.rand_state.get().wrapping_mul(214_013).wrapping_add(2_531_011);
        self.rand_state.set(s);
        (s >> 16) & 0x7fff
    }

    pub(crate) fn player_level(&self) -> u32 {
        self.player().and_then(|p| self.get(p).map(|u| u.level)).unwrap_or(0)
    }

    /// `FUN_140765410`: the `MatchingGameMap` rows the player could be offered, PvE or PvP, in table order.
    pub fn suggestable_maps(&self, pve: bool) -> Vec<&MatchingGameMapRow> {
        let level = self.player_level();
        let player = self.player();
        let data = &self.content_finder;
        data.maps
            .iter()
            .filter(|m| {
                let prereq_ok = m.prerequisite_id == 0
                    || player.is_some_and(|p| self.check_prerequisite(p, m.prerequisite_id) == Some(true));
                // `FUN_1405c3960`: no `MatchingMapPrerequisite.tbl` rows, so nothing is held back.
                if !prereq_ok || m.flags & OFFERED == 0 {
                    return false;
                }
                let Some(t) = data.types.get(&m.game_type_id) else { return false };
                if t.flags & OFFERED == 0 {
                    return false;
                }
                let kind = if pve { is_pve_type(t.match_type) } else { is_pvp_type(t.match_type) };
                kind && level <= t.max_level && t.min_level <= level
            })
            .collect()
    }

    /// `FUN_1405c27f0`'s per-`MatchType` lists (`mgr + 0x220`): the offered `MatchingGameMap` rows, in table order,
    /// whose game type row is offered and has `MatchType` Battleground, Dungeon, RatedBattleground, Shiphand or
    /// 13..15, or Adventure with the veteran flag.
    fn random_pool(&self, match_type: u32) -> impl Iterator<Item = (&MatchingGameMapRow, &MatchingGameTypeRow)> {
        let data = &self.content_finder;
        data.maps.iter().filter_map(move |m| {
            if m.flags & OFFERED == 0 {
                return None;
            }
            let t = data.types.get(&m.game_type_id)?;
            let listed = match t.match_type {
                0 | 1 | 5 | 8 | 13..=15 => true,
                2 => t.flags & VETERAN != 0,
                _ => false,
            };
            (t.flags & OFFERED != 0 && listed && t.match_type == match_type).then_some((m, t))
        })
    }

    pub(crate) fn map_prerequisite_ok(&self, m: &MatchingGameMapRow) -> bool {
        m.prerequisite_id == 0
            || self.player().is_some_and(|p| self.check_prerequisite(p, m.prerequisite_id) == Some(true))
    }

    /// `FUN_1405c3790(mgr, type, veteran)`: whether `GetMatchMakingEntries` offers a random entry. Battleground and
    /// RatedBattleground only without the veteran flag, Adventure and 13/14 only with it, Dungeon, Shiphand and 15
    /// either way; then at least two of the type's [`random_pool`](Self::random_pool) rows must have the veteran
    /// flag asked for, the player's level in the game type's range and their prerequisite met (`FUN_1405beda0`).
    pub fn offers_random_entry(&self, match_type: u32, veteran: bool) -> bool {
        let allowed = match match_type {
            0 | 5 => !veteran,
            2 | 13 | 14 => veteran,
            1 | 8 | 15 => true,
            _ => false,
        };
        if !allowed {
            return false;
        }
        let level = self.player_level();
        self.random_pool(match_type)
            .filter(|(m, t)| {
                t.min_level <= level
                    && level <= t.max_level
                    && (t.flags & VETERAN != 0) == veteran
                    && self.map_prerequisite_ok(m)
            })
            .nth(1)
            .is_some()
    }

    /// `FUN_140645690(worldId)`: the highest prime level of a world: the highest `VeteranTier.primeLevel` of its
    /// `veteranTierScalingType` (`FUN_1406454b0`, types 1..6) less its `primeLevelOffset` (unsigned), capped at
    /// its `primeLevelMax`; 0 without the world row.
    pub fn max_prime_level(&self, world_id: u32) -> u32 {
        let data = &self.content_finder;
        let Some(w) = data.worlds.get(&world_id) else { return 0 };
        let top = match w.veteran_tier_scaling_type {
            st @ 1..=6 => data.veteran_tiers.iter().filter(|v| v.scaling_type == st).map(|v| v.prime_level).max(),
            _ => None,
        };
        top.unwrap_or(0).wrapping_sub(w.prime_level_offset).min(w.prime_level_max)
    }

    /// `MatchMakingLib.GetMatchMakingEntries(eMatchType, bVeteran, bAll)` (`FUN_14076b940`), for a `MatchType`
    /// below 16:
    /// - first a random entry (`FUN_14073a3e0`) when [`offers_random_entry`](Self::offers_random_entry);
    /// - Arena, Warplot and OpenArena (3, 4, 6): an entry per offered `MatchingGameType` row of the type
    ///   (`FUN_14073a490`, no map), in table order, with the player's level in its range unless `bAll`;
    /// - any other type: an entry per `MatchingGameMap` row, in table order, whose prerequisite passes, that the
    ///   manager does not hold back (`FUN_1405c3960`, skipped with `bAll`; no rows hold any back in 16042), that is
    ///   offered, and whose game type is offered, of the type, with the veteran flag asked for, without flag 0x100
    ///   and with the player's level in its range unless `bAll`. MatchTypes 10..12 carry the map's world's highest
    ///   prime level ([`max_prime_level`](Self::max_prime_level), `FUN_1405c3320`).
    pub fn match_making_entries(&self, match_type: u32, veteran: bool, all: bool) -> Vec<MatchEntry> {
        let mut out = Vec::new();
        if self.offers_random_entry(match_type, veteran) {
            out.push(MatchEntry {
                match_type,
                veteran: veteran as u32,
                max_prime_level: 0,
                map: None,
                game_type: None,
            });
        }
        let level = self.player_level();
        let in_range = |t: &MatchingGameTypeRow| all || (t.min_level <= level && level <= t.max_level);
        let data = &self.content_finder;
        if matches!(match_type, 3 | 4 | 6) {
            // The table is kept by `ID`; its rows are in `ID` order, as the client walks them.
            let mut types: Vec<&MatchingGameTypeRow> = data.types.values().collect();
            types.sort_by_key(|t| t.id);
            let listed =
                types.into_iter().filter(|t| t.flags & OFFERED != 0 && t.match_type == match_type && in_range(t));
            out.extend(listed.map(|t| MatchEntry {
                match_type: t.match_type,
                veteran: 0,
                max_prime_level: 0,
                map: None,
                game_type: Some(t.clone()),
            }));
            return out;
        }
        for m in &data.maps {
            if !self.map_prerequisite_ok(m) || m.flags & OFFERED == 0 {
                continue;
            }
            let Some(t) = data.types.get(&m.game_type_id) else { continue };
            if t.flags & OFFERED == 0
                || t.match_type != match_type
                || (t.flags & VETERAN != 0) != veteran
                || t.flags & 0x100 != 0
                || !in_range(t)
            {
                continue;
            }
            let prime = if (10..=12).contains(&match_type) { self.max_prime_level(m.world_id) } else { 0 };
            out.extend(MatchEntry::from_map(m, &data.types, prime));
        }
        out
    }

    /// `FUN_140766220`: Fisher-Yates with `rand() % (i + 1)` from the second element on.
    fn shuffle<T>(&self, v: &mut [T]) {
        for i in 1..v.len() {
            let j = self.crt_rand() as usize % (i + 1);
            v.swap(i, j);
        }
    }

    /// `FUN_140764420`: the PvE order of two rows.
    fn pve_order(&self, a: &MatchingGameMapRow, b: &MatchingGameMapRow) -> i32 {
        let types = &self.content_finder.types;
        let (Some(ta), Some(tb)) = (types.get(&a.game_type_id), types.get(&b.game_type_id)) else {
            return match (types.contains_key(&a.game_type_id), types.contains_key(&b.game_type_id)) {
                (false, _) => 1,
                _ => -1,
            };
        };
        let level = self.player_level() as i32;
        let da = level.wrapping_sub(ta.min_level as i32);
        let db = level.wrapping_sub(tb.min_level as i32);
        if da == db && self.player().is_some() {
            // **PROVISIONAL**: the average item level (`unit + 0xd4c`) is not kept.
            let item_level = 0i32;
            let ia = item_level.wrapping_sub(a.recommended_item_level as i32).wrapping_abs();
            let ib = item_level.wrapping_sub(b.recommended_item_level as i32).wrapping_abs();
            return ia.wrapping_sub(ib);
        }
        da.wrapping_sub(db)
    }

    /// `FUN_140764550`: the PvP order of two rows.
    fn pvp_order(&self, a: &MatchingGameMapRow, b: &MatchingGameMapRow) -> i32 {
        if a.game_type_id == b.game_type_id {
            return 0;
        }
        let types = &self.content_finder.types;
        let (Some(ta), Some(tb)) = (types.get(&a.game_type_id), types.get(&b.game_type_id)) else {
            return if types.contains_key(&a.game_type_id) { -1 } else { 1 };
        };
        let level = self.player_level() as i32;
        let da = level.wrapping_sub(ta.min_level as i32);
        let db = level.wrapping_sub(tb.min_level as i32);
        if da != db {
            return da.wrapping_sub(db);
        }
        if ta.match_type == tb.match_type {
            return 0;
        }
        let p = |t: u32| PVP_PRIORITY.get(t as usize).copied().unwrap_or(0);
        p(ta.match_type).wrapping_sub(p(tb.match_type))
    }

    /// `FUN_140765b00`'s `tQuestInfo` (`FUN_140764a20`): an episode, its hub for the player's faction and its quest.
    ///
    /// `FUN_140764640` walks the episodes on the state lists `mgr + 0x38`, `+0x58` and `+0x68` (the last starts with
    /// every `Episode.tbl` row, `FUN_140723ce0`). It keeps one whose con level (vtable `+0x18`) is within the margin of
    /// the player's level, whose hub (vtable `+0x80`) has a location, and which has a quest with
    /// `questContentFinderTypeEnum` 0, in state 0, 1 or 5, whose `preq_level` is at most the player's plus the margin and
    /// which passes the accept checks. The one with the nearest hub wins (**PROVISIONAL**, see the module docs, as is
    /// taking the first such quest of the episode).
    pub fn suggested_quest(&self) -> Option<SuggestedQuest> {
        self.player()?;
        let level = self.player_level();
        let margin = self.formulas().int(QUEST_LEVEL_MARGIN.0, 0, QUEST_LEVEL_MARGIN.1);
        let from = self.player_position.get();
        let mut best: Option<(f32, SuggestedQuest)> = None;
        for episode in self.suggestable_episodes() {
            if self.episode_con_level(episode).abs_diff(level) > margin {
                continue;
            }
            let hub = self.episode_hub(episode);
            let location = self.quest_data.hubs.get(&hub).map_or(0, |h| h.location);
            let Some(place) = self.path_data.world_locations.get(&location) else { continue };
            let [dx, dy, dz] = std::array::from_fn(|i| place.position[i] - from[i]);
            let distance = (dx * dx + dy * dy + dz * dz).sqrt();
            if best.as_ref().is_some_and(|(d, _)| *d <= distance) {
                continue;
            }
            let quest = self.quests_of_episode(episode).into_iter().find(|&q| {
                self.quest_data.quests.get(&q).is_some_and(|r| {
                    r.content_finder_type == 0
                        && matches!(self.quest_state(q), 0 | 1 | 5)
                        && r.min_level <= level + margin
                }) && self.quest_accept_check(q, SUGGESTED_QUEST_CHECKS) == 0
            });
            if let Some(quest) = quest {
                best = Some((distance, SuggestedQuest { hub, episode, quest }));
            }
        }
        best.map(|(_, s)| s)
    }

    /// `FUN_140765b00`'s `matchPvE` / `matchPvP`: the first row after the shuffle and sort, as an entry.
    pub fn suggested_match(&self, pve: bool) -> Option<MatchEntry> {
        let mut rows = self.suggestable_maps(pve);
        if rows.is_empty() {
            return None;
        }
        self.shuffle(&mut rows);
        if rows.len() > 1 {
            rows.sort_by(|a, b| {
                let o = if pve { self.pve_order(a, b) } else { self.pvp_order(a, b) };
                o.cmp(&0)
            });
        }
        MatchEntry::from_map(rows[0], &self.content_finder.types, 0)
    }
}

/// What `tQuestInfo` names: a `QuestHub.tbl`, an `Episode.tbl` and a `Quest2.tbl` id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SuggestedQuest {
    pub hub: u32,
    pub episode: u32,
    pub quest: u32,
}

/// A `Game.MatchMakingEntry` (`FUN_14073a540`'s 0x20-byte userdata).
#[derive(Debug, Clone, PartialEq)]
pub struct MatchEntry {
    /// `+0x00`: the `MatchType`.
    pub match_type: u32,
    /// `+0x04`: the game type's veteran flag (`flags & 0x20`).
    pub veteran: u32,
    /// `+0x08`: the highest prime level (`GetInfo`'s `nMaxPrimeLevel`).
    pub max_prime_level: u32,
    /// `+0x10`: the `MatchingGameMap` row, none for a random entry.
    pub map: Option<MatchingGameMapRow>,
    /// `+0x18`: the `MatchingGameType` row, none for a random entry.
    pub game_type: Option<MatchingGameTypeRow>,
}

impl MatchEntry {
    /// `FUN_14073a540(L, row, max_prime_level)`: none (the client pushes nil) without the map's game type row.
    pub fn from_map(
        map: &MatchingGameMapRow,
        types: &HashMap<u32, MatchingGameTypeRow>,
        max_prime_level: u32,
    ) -> Option<MatchEntry> {
        let t = types.get(&map.game_type_id)?;
        Some(MatchEntry {
            match_type: t.match_type,
            veteran: t.flags & VETERAN,
            max_prime_level,
            map: Some(map.clone()),
            game_type: Some(t.clone()),
        })
    }

    /// `FUN_14073aa80`'s `(description, name)` text: a random entry's fixed ids, the game type's for Arena,
    /// Warplot and OpenArena (3, 4, 6), else the map's.
    fn texts(&self, data: Option<&ContentFinderData>) -> (String, String) {
        if self.map.is_none() && self.game_type.is_none() {
            let table = if self.veteran != 0 && matches!(self.match_type, 1 | 8) {
                RANDOM_VETERAN_TEXTS
            } else {
                RANDOM_ENTRY_TEXTS
            };
            let text = |id: u32| data.and_then(|d| d.texts.get(&id).cloned()).unwrap_or_default();
            return match table.iter().find(|(t, _, _)| *t == self.match_type) {
                Some(&(_, desc, name)) => (text(desc), text(name)),
                None => (String::new(), String::new()),
            };
        }
        if self.match_type.wrapping_sub(3) & !3 == 0 && self.match_type != 5 {
            return self.game_type.as_ref().map(|t| (t.description.clone(), t.name.clone())).unwrap_or_default();
        }
        self.map.as_ref().map(|m| (m.description.clone(), m.name.clone())).unwrap_or_default()
    }

    /// `GetInfo` (`FUN_14073aa80`).
    fn info(&self, lua: &Lua) -> mlua::Result<Table> {
        let u = units(lua);
        let data = u.as_deref().map(|u| &u.content_finder);
        let (description, name) = self.texts(data);
        let world = self
            .map
            .as_ref()
            .and_then(|m| data.and_then(|d| d.worlds.get(&m.world_id)).copied());
        let t = lua.create_table()?;
        t.set("strDescription", description)?;
        t.set("strName", name)?;
        t.set("nGameId", self.map.as_ref().map_or(0, |m| m.world_id))?;
        t.set("nRewardRotationContentId", world.map_or(0, |w| w.reward_rotation_content_id))?;
        t.set("eMatchType", self.match_type)?;
        let gt = self.game_type.as_ref();
        t.set("nTeamSize", gt.map_or(0, |g| g.team_size))?;
        t.set("nMaxLevel", gt.map_or(0, |g| g.max_level))?;
        t.set("nMinLevel", gt.map_or(0, |g| g.min_level))?;
        // A veteran entry with a map lists the `VeteranTier` rows of its world's scaling type.
        let prime = lua.create_table()?;
        if let (true, Some(w), Some(d)) = (self.veteran != 0, world, data) {
            for v in d.veteran_tiers.iter().filter(|v| v.scaling_type == w.veteran_tier_scaling_type) {
                let r = lua.create_table()?;
                r.set("nPrimeLevel", v.prime_level)?;
                r.set("nRecommendedHeroism", v.menace)?;
                prime.raw_push(r)?;
            }
        }
        t.set("tPrimeLevels", prime)?;
        t.set("nRecommendedItemLevel", self.map.as_ref().map_or(0, |m| m.recommended_item_level))?;
        t.set("nMaxPrimeLevel", self.max_prime_level)?;
        Ok(t)
    }
}

pub(crate) fn entry_of(v: &Value) -> Option<MatchEntry> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<MatchEntry>().ok().map(|e| e.clone())
}

/// The `Game.MatchMakingEntry` methods (`0x140c5eec0`) that are not built here.
const ENTRY_NOT_BUILT: &[(&str, u64)] = &[
    ("DoesGroupMeetRequirements", 0x14073a930),
    ("GetAverageWaitTime", 0x14073a9c0),
    ("GetPvpRating", 0x14073b2b0),
    ("GetReward", 0x14073b390),
    ("GetTimeInQueue", 0x14073b8f0),
    ("IsCurrentGame", 0x14073b9c0),
    ("IsMatchTeamQueued", 0x14073ba40),
    ("IsQueued", 0x14073bc90),
    ("IsQueuedAsGroup", 0x14073be50),
    ("LeaveQueue", 0x14073bf80),
    ("LeaveQueueAsGroup", 0x14073c040),
    ("GetMatchHash", 0x14073c0b0),
    ("GetQueuedRoles", 0x14073c150),
    ("GetRotationRewards", 0x14073c340),
    ("CanQueue", 0x14073c570),
    ("CanQueueAsGroup", 0x14073c670),
];

impl UserData for MatchEntry {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_14073a060: both entries with the same rows, `MatchType` and veteran flag.
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            Ok(match (entry_of(&a), entry_of(&b)) {
                (Some(a), Some(b)) => {
                    a.map.as_ref().map(|m| m.id) == b.map.as_ref().map(|m| m.id)
                        && a.game_type.as_ref().map(|t| t.id) == b.game_type.as_ref().map(|t| t.id)
                        && a.match_type == b.match_type
                        && a.veteran == b.veteran
                }
                _ => false,
            })
        });
        // FUN_14073aa80: the entry's info table; nil for anything else.
        m.add_function("GetInfo", |lua, this: Value| match entry_of(&this) {
            Some(e) => Ok(Value::Table(e.info(lua)?)),
            None => Ok(Value::Nil),
        });
        // FUN_14073bbb0 / FUN_14073bc20: the game type's `MatchType` is PvE / PvP; false without one.
        m.add_function("IsPveGame", |_, this: Value| {
            Ok(entry_of(&this).and_then(|e| e.game_type).is_some_and(|t| is_pve_type(t.match_type)))
        });
        m.add_function("IsPvpGame", |_, this: Value| {
            Ok(entry_of(&this).and_then(|e| e.game_type).is_some_and(|t| is_pvp_type(t.match_type)))
        });
        // FUN_14073beb0: neither a map nor a game type.
        m.add_function("IsRandom", |_, this: Value| {
            Ok(entry_of(&this).is_some_and(|e| e.map.is_none() && e.game_type.is_none()))
        });
        // FUN_14073bf20: the game type's flag 0x20, else the entry's own veteran flag.
        m.add_function("IsVeteran", |_, this: Value| {
            Ok(entry_of(&this).is_some_and(|e| match &e.game_type {
                Some(t) => t.flags & VETERAN != 0,
                None => e.veteran != 0,
            }))
        });
        for &(name, addr) in ENTRY_NOT_BUILT {
            m.add_function(name, move |_, _: MultiValue| -> mlua::Result<()> {
                Err(mlua::Error::runtime(format!("MatchMakingEntry:{name} is not implemented (client FUN_{addr:x})")))
            });
        }
    }
}

/// `MatchMakingEntry` (preloaded, `FUN_14073a250`): `is` alone.
#[derive(Default)]
pub struct MatchMakingEntryLib;

impl ApiModule for MatchMakingEntryLib {
    fn name(&self) -> &'static str {
        "MatchMakingEntry"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // FUN_14073a110: whether the value is a `Game.MatchMakingEntry`.
        t.set("is", lua.create_function(|_, v: Value| Ok(entry_of(&v).is_some()))?)?;
        crate::catalog::set_library_constants(lua, &t, "MatchMakingEntry")?;
        Ok(t)
    }
}

/// `ContentFinderLib` (preloaded, `FUN_140765f00`): `GetSuggestedContent`. `FindQuests` raises the catalogue's
/// error.
#[derive(Default)]
pub struct ContentFinderLib;

impl ApiModule for ContentFinderLib {
    fn name(&self) -> &'static str {
        "ContentFinderLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // FUN_140765b00: `{matchPvE, matchPvP, tQuestInfo}` (module docs), each only when there is one.
        t.set(
            "GetSuggestedContent",
            lua.create_function(|lua, ()| {
                let t = lua.create_table()?;
                if let Some(u) = units(lua) {
                    if let Some(e) = u.suggested_match(true) {
                        t.set("matchPvE", e)?;
                    }
                    if let Some(e) = u.suggested_match(false) {
                        t.set("matchPvP", e)?;
                    }
                    if let Some(s) = u.suggested_quest() {
                        let info = lua.create_table()?;
                        info.set("hubSuggested", crate::quest_log::LuaQuestHub(s.hub))?;
                        info.set("epiSuggested", crate::quest_log::LuaEpisode(s.episode))?;
                        info.set("queSuggested", crate::quest::LuaQuest(s.quest))?;
                        info.set("bInProgress", u.quest_state(s.quest) == 1)?;
                        let group = u.quest_data.quests.get(&s.quest).map_or(0, |r| r.group_size);
                        info.set("nRecommendedGroupSize", group)?;
                        t.set("tQuestInfo", info)?;
                    }
                }
                Ok(t)
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "ContentFinderLib")?;
        Ok(t)
    }
}
