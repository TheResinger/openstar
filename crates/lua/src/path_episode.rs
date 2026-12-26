//! The local player's path episodes and missions, `PlayerPathLib.GetCurrentEpisode`, and the `Game.PathEpisode` and
//! `Game.PathMission` objects (`spec/rules/paths.md` §1.1, §8).
//!
//! The client keeps two layers. The static path data (`DAT_140c65968`) holds, per path, every `PathEpisode.tbl`
//! row with its `PathMission.tbl` rows by ID (`FUN_140491bd0` finds an episode: its row, with a `pathTypeEnum`
//! below 4; `FUN_140491c60` a mission, through its `pathEpisodeId`). The path manager (`DAT_140c65970`) holds the
//! player's episodes (`mgr + 0x38`, by ID), each with the mission records 0x06B5 PathEpisodeSnapshot sent
//! (`FUN_14056da50`), and the current one (`mgr + 0x58`), which 0x06BF PathSetCurrentEpisode picks
//! (`FUN_14056ea80`).
//!
//! A `Game.PathEpisode` is a static episode and a `Game.PathMission` a static mission (`FUN_140432ba0` /
//! `FUN_140432ac0` push the data object). What the player has done comes from the manager's records: a
//! mission's state (`FUN_14056b410`) and every method that needs one.
//!
//! **PROVISIONAL**: which missions the static data lists under an episode is taken to be every `PathMission.tbl`
//! row whose `pathEpisodeId` names it (what `FUN_140491c60`'s lookup implies; the builder was not read). 0x06BA's
//! missions unlocked in the middle of an episode are not done, nor what the explorer node engine does with a mission
//! of an episode that becomes current (`FUN_140570340`). A snapshot's duplicate check keys missions by type and `objectId`, without
//! the client's remapping of types 0x15 and 0x1b through their own tables. Missions with a prerequisite raise
//! errors where the client would evaluate it, as prerequisites are not evaluated.
//!
//! 0x06BB PathMissionUpdate (`FUN_14056f150`) changes a held mission, in any held episode, and tells the addons
//! ([`Units::path_mission_update`]). The missions of the current episode are active until they are complete
//! (`+0x18`), which `PlayerPathMissionActivate` and `PlayerPathMissionDeactivate` tell of.
//!
//! Not yet: many mission methods ([`MISSION_NOT_BUILT`]). They raise errors naming the client function.

use std::collections::{BTreeMap, HashMap};

use mlua::{Lua, MetaMethod, MultiValue, UserData, UserDataMethods, Value};
use openstar_wire::{ExperimentationOpen, PathEpisodeSnapshot, PathMissionUpdate, PathSetCurrentEpisode};

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// A `PathEpisode.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PathEpisodeRow {
    /// `localizedTextIdName` as text.
    pub name: String,
    /// `localizedTextIdSummary` (`+0x08`) as text.
    pub summary: String,
    /// `worldId` (`+0x0c`).
    pub world: u32,
    /// `worldZoneId` (`+0x10`).
    pub world_zone: u32,
    /// `pathTypeEnum` (`+0x14`).
    pub path_type: u32,
}

/// A `PathMission.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PathMissionRow {
    /// `pathTypeEnum` (`+0x08`), which a mission reward's unlock check compares with the unit's path
    /// (`FUN_1406f1b00`).
    pub path_type: u32,
    /// `pathMissionTypeEnum` (`+0x0c`).
    pub mission_type: u32,
    /// `pathMissionDisplayTypeEnum` (`+0x10`).
    pub display_type: u32,
    /// `objectId` (`+0x14`).
    pub object_id: u32,
    /// `localizedTextIdName` (`+0x18`) as text.
    pub name: String,
    /// `localizedTextIdSummary` (`+0x1c`) as text.
    pub summary: String,
    /// `localizedTextIdUnlock` (`+0x44`) as text.
    pub unlock: String,
    /// `localizedTextIdCommunicator` (`+0x40`) as text: what the path's contact says once it is complete.
    pub completed: String,
    /// The voices of `unlock` and `completed` (`LocalizedText.soundEventId`).
    pub voices: [u32; 2],
    /// `creature2IdContactOverride` (`+0x4c`): who says it, 0 for the path's contact.
    pub contact: u32,
    /// `pathEpisodeId` (`+0x20`).
    pub episode: u32,
    /// `pathMissionFlags` (`+0x34`).
    pub flags: u32,
    /// `pathMissionFactionEnum` (`+0x38`): 0 any, 1 Exile only, 2 Dominion only.
    pub faction: u32,
    /// `prerequisiteId` (`+0x3c`).
    pub prerequisite: u32,
    /// `worldLocation2Id00..03` (`+0x24..+0x30`).
    pub world_locations: [u32; 4],
    /// `questDirectionId` (`+0x50`).
    pub quest_direction: u32,
}

/// What `GetSettlerMayorInfo` and `GetSettlerSheriffInfo` read from a `PathSettlerMayor.tbl` or
/// `PathSettlerSheriff.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlerBoardRow {
    /// The eight slots' texts: `localizedTextId00..07` (`+0x04`) or `localizedTextIdDescription00..07` (`+0x24`).
    pub texts: [String; 8],
    /// `quest2IdSheriff00..07` (`+0x04`), 0 for a mayor's.
    pub quests: [u32; 8],
    /// `characterTitleIdReward` (`+0x64` / `+0x44`).
    pub title: u32,
}

/// A `WorldLocation2.tbl` row (`FUN_14024b980`): the columns the path missions' locations read.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct WorldLocation {
    /// `radius` (`+0x04`).
    pub radius: f32,
    /// `maxVerticalDistance` (`+0x08`): how far above or below still counts as there, 0 for any height.
    pub max_vertical: f32,
    /// `position0..2` (`+0x0c..+0x14`).
    pub position: [f32; 3],
    /// `worldId` (`+0x28`).
    pub world: u32,
    /// `worldZoneId` (`+0x2c`).
    pub zone: u32,
    /// `phases` (`+0x30`), against the world's phase mask (`world + 0x674c`).
    pub phases: u32,
}

impl WorldLocation {
    /// `|position - from| - radius`, in `f32` as the client computes it (`FUN_14067c090`, `FUN_14056c1e0`).
    pub fn distance_from(&self, from: [f32; 3]) -> f32 {
        let d = [self.position[0] - from[0], self.position[1] - from[1], self.position[2] - from[2]];
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() - self.radius
    }

    /// Whether `at` is there (`FUN_140485fa0`): within its height, when it has one, and its radius over the ground.
    pub fn holds(&self, at: [f32; 3]) -> bool {
        let [dx, dy, dz] = std::array::from_fn(|i| self.position[i] - at[i]);
        !(self.max_vertical > 0.0 && dy.abs() > self.max_vertical) && dx * dx + dz * dz <= self.radius * self.radius
    }
}

/// The static path data (`DAT_140c65968`): the episodes and missions by ID.
#[derive(Debug, Clone, Default)]
pub struct PathData {
    pub episodes: HashMap<u32, PathEpisodeRow>,
    pub missions: BTreeMap<u32, PathMissionRow>,
    /// `PathSoldierActivate.tbl`: `soldierActivateModeEnum` (`+0x10`) by `ID`.
    pub soldier_activate: HashMap<u32, u32>,
    /// `PathScientistCreatureInfo.tbl`: `checklistCount` (`+0x30`) by `ID`.
    pub scientist_creature_checklist: HashMap<u32, u32>,
    /// `PathScientistDatacubeDiscovery.tbl` (`FUN_140220080`): `worldZoneId` (`+0x04`) by `ID`.
    pub datacube_discovery_zone: HashMap<u32, u32>,
    /// `PathExplorerActivate.tbl`: the row IDs.
    pub explorer_activate: std::collections::HashSet<u32>,
    /// What `FUN_14056d330` reads from each objective table, by mission type and `objectId`: the row's `count`
    /// (types 4-7, 0x11), `collectQuantity` (0x12), `missionCount` (0x13, 0x15), the checklist, objective or
    /// slot texts that are not empty (0x14, 0x17, 0x19) or the nonzero sheriff quests (0x1a).
    pub needed: HashMap<(u32, u32), u32>,
    /// `PathSoldierEvent.tbl` rows with their `PathSoldierEventWave.tbl` waves by `ID`, through the soldier event
    /// manager (`DAT_140c65958 + 0x28`, an object per row with the row at `+0x98`, `FUN_140616f80` /
    /// `FUN_1406161f0`).
    pub soldier_events: HashMap<u32, crate::soldier_event::SoldierEventRow>,
    /// `PathScientistCreatureInfo.tbl`: `scientistCreatureTypeEnum` (`+0x34`) by `ID`.
    pub scientist_creature_type: HashMap<u32, u32>,
    /// `WorldLocation2.tbl` by `ID`.
    pub world_locations: HashMap<u32, WorldLocation>,
    /// The per-slot locations `FUN_14056c320` reads from an objective table, by mission type and `objectId`: each
    /// slot's `WorldLocation2` ID with its quest direction (0 where the table has none).
    /// `PathScientistFieldStudy.tbl` `worldLocation2IdIndicator00..07` (`+0x30`) for type 0x14;
    /// `PathScientistSpecimenSurvey.tbl` `worldLocation2Id00..09` (`+0x2c`) / `questDirectionId00..09` (`+0x7c`)
    /// for 0x17; `PathSettlerMayor.tbl` `worldLocation2Id00..07` (`+0x24`) / `questDirectionId00..07` (`+0x44`)
    /// for 0x19.
    pub slot_locations: HashMap<(u32, u32), Vec<(u32, u32)>>,
    /// The explorer node manager's areas (`DAT_140c65978 + 0x10`): each `PathExplorerArea.tbl` ID with the
    /// `PathExplorerNode.tbl` rows whose `pathExplorerAreaId` names it, in node `ID` order. A node's index (its
    /// progress bit, 0x00F3's `node_index`) is its place in that list. **PROVISIONAL**: the manager's builder was
    /// not read; the grouping by `pathExplorerAreaId` and the order by `ID` are what the columns imply.
    pub explorer_areas: HashMap<u32, Vec<ExplorerNodeRow>>,
    /// The settler hub manager's hubs (`DAT_140c65960`, `PathSettlerHub.tbl` by `ID`, [`crate::settler_hub`]).
    pub settler_hubs: BTreeMap<u32, crate::settler_hub::SettlerHubRow>,
    /// The manager's infrastructures (`PathSettlerInfrastructure.tbl` rows with `count` and `creature2IdDepot`
    /// nonzero), in table order.
    pub settler_infrastructures: Vec<crate::settler_hub::SettlerInfrastructureRow>,
    /// The manager's depots (`+0x88`): `PathSettlerImprovementGroup.tbl` `creature2IdDepot` to its
    /// `pathSettlerHubId`, for the rows with a depot and without flag 1.
    pub settler_depots: HashMap<u32, u32>,
    /// `PathSettlerImprovementGroup.tbl` by ID.
    pub settler_groups: HashMap<u32, crate::settler_hub::SettlerImprovementGroupRow>,
    /// `PathSettlerMayor.tbl` (mission type 0x19) and `PathSettlerSheriff.tbl` (0x1a) by mission type and ID.
    pub settler_boards: HashMap<(u32, u32), SettlerBoardRow>,
}

/// A `PathExplorerNode.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExplorerNodeRow {
    /// `ID` (`+0x00`).
    pub id: u32,
    /// `worldLocation2Id` (`+0x08`).
    pub world_location: u32,
    /// `spline2Id` (`+0x0c`), the spline an explorer hint plays along (`FUN_14077d110`, `FUN_14077cfc0`).
    pub spline: u32,
    /// `questDirectionId`.
    pub quest_direction: u32,
    /// `localizedTextIdSettlerButton` as text, `None` when it is 0.
    pub settler_button: Option<String>,
}

impl PathData {
    /// `FUN_140491bd0`: the episode, if its row exists with a path below 4.
    pub fn episode(&self, id: u32) -> Option<&PathEpisodeRow> {
        self.episodes.get(&id).filter(|e| e.path_type < 4)
    }

    /// `FUN_140491c60`: the mission, if its row exists and its episode does.
    pub fn mission(&self, id: u32) -> Option<&PathMissionRow> {
        self.missions.get(&id).filter(|m| self.episode(m.episode).is_some())
    }

    /// The episode's missions in ID order (the static episode's map at `+0x10`).
    pub fn episode_missions(&self, episode: u32) -> impl Iterator<Item = (u32, &PathMissionRow)> {
        self.missions.iter().filter(move |(_, m)| m.episode == episode).map(|(&id, m)| (id, m))
    }
}

/// `FUN_140491ef0`: the path a mission type belongs to, 4 for none.
pub fn mission_path(mission_type: u32) -> u32 {
    match mission_type {
        0 | 4..=8 => 0,
        9 | 0x13 | 0x15 | 0x19..=0x1b => 1,
        2 | 10 | 0xe | 0x14 | 0x16..=0x18 => 2,
        3 | 0xb..=0xd | 0xf..=0x12 => 3,
        _ => 4,
    }
}

/// A mission record of 0x06B5 (`FUN_14056b0f0`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MissionRecord {
    /// `+0x24`, which the mission's vtable `+0x38` returns.
    pub complete: bool,
    /// `+0x1c`.
    pub progress: u32,
    /// `+0x20`, which the mission's vtable `+0x58` returns.
    pub state: u32,
}

/// The manager's episodes (`mgr + 0x38`) and the current one (`mgr + 0x58`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Episodes {
    /// The player's episodes by ID, each with its mission records by mission ID.
    pub episodes: BTreeMap<u32, BTreeMap<u32, MissionRecord>>,
    /// The current episode's ID.
    pub current: Option<u32>,
    /// The missions that are active (`mission + 0x18`).
    pub active: std::collections::BTreeSet<u32>,
}

/// `Faction2.tbl` ids `FUN_1403d7c30` compares a mission's faction with.
const FACTION_DOMINION: u32 = 166;
const FACTION_EXILE: u32 = 167;

/// `PathMission.PathMissionState` values `FUN_14056b410` returns.
const STATE_HIDDEN: u32 = 1;
const STATE_COMPLETE: u32 = 4;

/// The world's phase mask (`world + 0x674c`) as `FUN_1403e1400` constructs it.
const INITIAL_PHASE_MASK: u32 = 1;

/// The mission types of the explorer node engine (`1 << 3 | 1 << 15 | 1 << 27`: Explorer Area, Explorer Vista,
/// Settler Scout; `spec/rules/paths.md` §3.1).
const NODE_MISSION_TYPES: u32 = 0x0800_8008;

/// `_DAT_140c4b1e8`: the ratio at which a node can be placed (`FUN_140720b10`), and `_DAT_140c4ac48`, the same
/// 0.75 the Lua ratio is divided by (`FUN_14067e870`, `FUN_1406805b0`).
const PLACE_RATIO: f32 = 0.75;

/// Text 0x20e19 "Place", `GetSettlerScoutInfo`'s `strButton` for a node without its own.
pub const SCOUT_PLACE_TEXT: u32 = 0x20e19;

/// Whether the mission type is one of the explorer node engine's (`0x8008008 >> type & 1`).
pub fn is_node_mission(mission_type: u32) -> bool {
    mission_type < 32 && (NODE_MISSION_TYPES >> mission_type) & 1 != 0
}

/// `FUN_140720b10(node, position, &raw)`: how close `from` is to the node's location, and whether the node can be
/// placed from there. `raw` starts at 0; with the location's row and `d² < R⁴` it is 1 for `d² < 1e-5` (placeable),
/// else `1 - d / R`, placeable at 0.75 or more. Computed in `f32` as the client does.
pub fn node_ratio(location: Option<&WorldLocation>, from: [f32; 3]) -> (bool, f32) {
    let Some(l) = location else { return (false, 0.0) };
    let d = [l.position[0] - from[0], l.position[1] - from[1], l.position[2] - from[2]];
    let d2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
    let r2 = l.radius * l.radius;
    if d2 >= r2 * r2 {
        return (false, 0.0);
    }
    if d2 < 1e-5 {
        return (true, 1.0);
    }
    let raw = 1.0 - d2.sqrt() / l.radius;
    (raw >= PLACE_RATIO, raw)
}

impl Units {
    /// The same store with this path data.
    pub fn with_path_data(mut self, data: PathData) -> Units {
        self.path_data = data;
        self
    }

    /// The static path data.
    pub fn path_data(&self) -> &PathData {
        &self.path_data
    }

    /// The player's episodes and the current one.
    pub fn path_episodes(&self) -> Episodes {
        self.path_episodes.borrow().clone()
    }

    /// 0x06B5 (`FUN_14056e520` -> `FUN_14056da50`): an episode the static data has is rebuilt from the records.
    /// Records whose mission does not resolve are skipped; a repeated mission, or a second one of the same type
    /// and `objectId`, ends the build there, with no `PlayerPathRefresh`.
    pub(crate) fn path_episode_snapshot(&self, m: &PathEpisodeSnapshot) {
        let id = u32::from(m.episode_id);
        if self.path_data.episode(id).is_none() {
            return;
        }
        let mut records = BTreeMap::new();
        let mut keys = std::collections::HashSet::new();
        let mut whole = true;
        for r in &m.missions {
            let mission = u32::from(r.mission_id);
            let Some(row) = self.path_data.mission(mission) else { continue };
            if records.contains_key(&mission) || !keys.insert((row.mission_type, row.object_id)) {
                whole = false;
                break;
            }
            records.insert(mission, MissionRecord { complete: r.complete, progress: r.progress, state: r.state });
        }
        {
            // The new records' missions are new objects, not active before the episode becomes current (again).
            let mut e = self.path_episodes.borrow_mut();
            for mission in e.episodes.insert(id, records).into_iter().flat_map(BTreeMap::into_keys) {
                e.active.remove(&mission);
            }
        }
        if whole {
            self.fire("PlayerPathRefresh", Vec::new());
        }
    }

    /// 0x0667 (`FUN_140618ed0`): with the experiment's interaction (`ScientistActivate`) open and the unit's
    /// experimentation a mission of the player's that is not complete, `InvokeScientistExperimentation(mission)`.
    /// **PROVISIONAL**: the solution is not kept, as the mission's experimentation methods are not built.
    pub(crate) fn experimentation_open(&self, m: &ExperimentationOpen) {
        if self.player().is_none() || self.interaction().1 != crate::activation::rows::SCIENTIST_ACTIVATE {
            return;
        }
        let object = self.creature_activation(m.unit_id).experimentation;
        if let Some(mission) = self.open_experiment(object) {
            self.fire("InvokeScientistExperimentation", vec![crate::ui_event::EventArg::PathMission(mission)]);
        }
    }

    /// 0x06BF (`FUN_14056ea80`): clears the current episode, then with an ID the static data has makes that one
    /// current, creating it empty (and firing `PlayerPathRefresh`) when 0x06B5 sent none; `PlayerPathRefresh`.
    /// An ID of 0 only fires `PlayerPathRefresh`; an unknown one fires nothing. The missions of the episode that was
    /// current go inactive first (`FUN_140572fc0`), and those of the new one become active before the last refresh
    /// (`FUN_140572f10`), in ID order.
    pub(crate) fn path_set_current_episode(&self, m: &PathSetCurrentEpisode) {
        let id = u32::from(m.episode_id);
        for mission in self.current_missions() {
            self.deactivate_mission(mission);
        }
        self.path_episodes.borrow_mut().current = None;
        if id == 0 {
            self.fire("PlayerPathRefresh", Vec::new());
            return;
        }
        if self.path_data.episode(id).is_none() {
            return;
        }
        let created = {
            let mut e = self.path_episodes.borrow_mut();
            let created = !e.episodes.contains_key(&id);
            e.episodes.entry(id).or_default();
            e.current = Some(id);
            created
        };
        if created {
            self.fire("PlayerPathRefresh", Vec::new());
        }
        for mission in self.current_missions() {
            self.activate_mission(mission);
        }
        self.fire("PlayerPathRefresh", Vec::new());
    }

    /// The missions the player has of the current episode, in ID order.
    fn current_missions(&self) -> Vec<u32> {
        let e = self.path_episodes.borrow();
        e.current.and_then(|c| e.episodes.get(&c)).map_or_else(Vec::new, |r| r.keys().copied().collect())
    }

    /// The mission's vtable `+0x18` (`FUN_14056b380`): one that is neither active nor complete becomes active,
    /// `PlayerPathMissionActivate(mission)`, and its type's tutorial (`FUN_14056d740`).
    fn activate_mission(&self, mission: u32) {
        if self.mission_record(mission).is_none_or(|r| r.complete) || !self.path_episodes.borrow_mut().active.insert(mission) {
            return;
        }
        self.fire("PlayerPathMissionActivate", vec![EventArg::PathMission(mission)]);
        let Some(row) = self.path_data.mission(mission) else { return };
        let tutorial = match row.mission_type {
            0 => match self.path_data.soldier_events.get(&row.object_id).map(|e| e.kind) {
                Some(4) => 0x52,
                Some(5 | 6) => 0x73,
                Some(7 | 8) => 0x72,
                _ => return,
            },
            3 => 0x59,
            12 => 0x5a,
            13 => 0x5b,
            15 => 0x58,
            18 => 0x5c,
            20 => 0x5e,
            21 => 0x61,
            _ => return,
        };
        self.show_tutorial(tutorial);
    }

    /// The mission's vtable `+0x20` (`FUN_14056b3d0`): an active one goes inactive, `PlayerPathMissionDeactivate`.
    fn deactivate_mission(&self, mission: u32) {
        if self.path_episodes.borrow_mut().active.remove(&mission) {
            self.fire("PlayerPathMissionDeactivate", vec![EventArg::PathMission(mission)]);
        }
    }

    /// 0x06BB (`FUN_14056f150` -> `FUN_14056ded0` -> `FUN_14079d700`): new values for a mission the player has, in
    /// whichever episode. Nothing for one the player does not have, or without a change.
    ///
    /// - A mission that becomes complete: `PlayerPathMissionComplete`, its communicator call and tutorial 0x4b
    ///   (`FUN_14056d690`), and it goes inactive.
    /// - Otherwise `PlayerPathMissionUpdate` (`0x14056d710`), and in the current episode it becomes active.
    /// - New progress: `PlayerPathMissionAdvanced`, but not as it completes (`FUN_14056d8c0`).
    /// - State bit 0 set: a scan is revealed (tutorial 0x5d, after `PlayerPathMissionUnlocked` and its unlock call
    ///   unless bit 1 is set too), and a Soldier's mission of types 4 to 7 starts (tutorials 0x53 to 0x56,
    ///   `FUN_14056d920`).
    /// - Once complete, `PlayerPathRewardAvailable(episode)` and tutorial 0x4c when that completes the episode
    ///   (`FUN_140573130`), else `PlayerPathMissionCompleteSound(mission)`.
    /// - Last `PlayerPathMissionUpdate` (`FUN_14056b530`), but not for a mission that was complete before.
    pub(crate) fn path_mission_update(&self, m: &PathMissionUpdate) {
        let mission = u32::from(m.mission_id);
        let Some(row) = self.path_data.mission(mission) else { return };
        let Some(old) = self.mission_record(mission) else { return };
        let new = MissionRecord { complete: m.complete, progress: m.progress, state: m.state };
        if old == new {
            return;
        }
        if let Some(r) = self.path_episodes.borrow_mut().episodes.get_mut(&row.episode).and_then(|e| e.get_mut(&mission)) {
            *r = new;
        }
        let fire = |event| self.fire(event, vec![EventArg::PathMission(mission)]);
        let completes = new.complete && !old.complete;
        if completes {
            fire("PlayerPathMissionComplete");
            self.path_call(mission, row, &row.completed, row.voices[1]);
            self.show_tutorial(0x4b);
            self.deactivate_mission(mission);
        } else {
            fire("PlayerPathMissionUpdate");
            if self.path_episodes.borrow().current == Some(row.episode) {
                self.activate_mission(mission);
            }
        }
        if old.progress != new.progress && !completes {
            fire("PlayerPathMissionAdvanced");
        }
        if (old.state ^ new.state) & new.state & 1 != 0 {
            match row.mission_type {
                2 | 0xe if new.state & 2 == 0 => {
                    self.path_call(mission, row, &row.unlock, row.voices[0]);
                    fire("PlayerPathMissionUnlocked");
                    self.show_tutorial(0x5d);
                }
                t @ 4..=7 => self.show_tutorial(0x53 + [0, 2, 3, 1][t as usize - 4]),
                _ => {}
            }
        }
        if completes {
            let path = self.player().and_then(|p| self.get(p)).map_or(crate::path::NO_PATH, |p| p.path);
            if self.episode_reward_earned(row.episode, path) {
                self.show_tutorial(0x4c);
                self.fire("PlayerPathRewardAvailable", vec![EventArg::PathEpisode(row.episode)]);
            } else {
                fire("PlayerPathMissionCompleteSound");
            }
        }
        if !old.complete {
            fire("PlayerPathMissionUpdate");
        }
    }

    /// `FUN_14056f210`: the path's contact, or the mission's own, calls with this text, if there is one.
    fn path_call(&self, mission: u32, row: &PathMissionRow, text: &str, voice: u32) {
        if text.is_empty() {
            return;
        }
        let path = self.paths().map_or(u32::MAX, |p| p.active);
        let faction = self.player().and_then(|p| self.get(p)).map_or(0, |p| p.initial_faction);
        let creature = if path < 4 { self.path_contact_creature(path, faction, row.contact) } else { row.contact };
        if creature != 0 {
            self.communicator_path_call(creature, self.quest_text(text, creature), voice, mission);
        }
    }

    /// `text` with the player as the only argument, called `target` too when `named`.
    fn path_text(&self, text: &str, named: bool) -> String {
        let player = self.player_arg().map(|mut p| {
            if named {
                p.keys.push("target".into());
            }
            p
        });
        self.format_args(text, player.as_slice())
    }

    /// 0x06B4's clearing (`FUN_14056e380`): every episode goes. PROVISIONAL: the current one is taken to go with
    /// them (`FUN_14056e480`, not read).
    pub(crate) fn clear_path_episodes(&self) {
        *self.path_episodes.borrow_mut() = Episodes::default();
    }

    /// The mission's record in the player's episode (`FUN_1403d7bc0`).
    pub(crate) fn mission_record(&self, mission: u32) -> Option<MissionRecord> {
        let row = self.path_data.mission(mission)?;
        self.path_episodes.borrow().episodes.get(&row.episode)?.get(&mission).copied()
    }

    /// `FUN_14056b410` (the mission's vtable `+0xd0`): `None` without a record. A holdout (type 0, vtable `+0xd8` at
    /// `0x14056c100`) is 3 while the path manager's active set holds its `objectId`, else 2. Errors for type 0x12,
    /// whose state needs the mission's `PEMP` component (vtable `+0xe0`, `FUN_14056c170`), not kept.
    pub(crate) fn mission_state(&self, mission: u32) -> mlua::Result<Option<u32>> {
        let (Some(row), Some(r)) = (self.path_data.mission(mission), self.mission_record(mission)) else {
            return Ok(None);
        };
        if r.complete {
            return Ok(Some(STATE_COMPLETE));
        }
        Ok(Some(match row.mission_type {
            0 => {
                if self.is_holdout_active(row.object_id) {
                    3
                } else {
                    2
                }
            }
            0x12 => {
                return Err(mlua::Error::runtime(format!(
                    "the state of path mission {mission} (type {}) is not implemented (client FUN_14056b410)",
                    row.mission_type
                )))
            }
            2 | 0xe => ((r.state & 1) * 2) | 1,
            4..=7 => (r.state & 1) | 2,
            0xd => (r.state | 0xbfff_ffff) >> 30,
            _ => 3,
        }))
    }

    /// `FUN_14056d0d0`: how much of the mission is done, by its type. The mission's vtable `+0x40` (`0x140575a80`)
    /// is the record's progress (`+0x1c`) and `+0x48` (`0x140575a90`) the number of its set bits.
    fn mission_num_completed(&self, mission: u32) -> mlua::Result<u32> {
        let (Some(row), Some(r)) = (self.path_data.mission(mission), self.mission_record(mission)) else {
            return Ok(0);
        };
        let bits = r.progress.count_ones();
        let data = &self.path_data;
        Ok(match row.mission_type {
            2 | 4 | 7 | 0x13 | 0x15 | 0x18 => r.progress,
            3 | 0xd | 0xf | 0x14 | 0x17 | 0x19..=0x1b => bits,
            // `PathSoldierActivate.tbl` (`FUN_140223380`): bits with a nonzero `soldierActivateModeEnum`.
            5 | 6 => match data.soldier_activate.get(&row.object_id) {
                Some(0) => r.progress,
                Some(_) => bits,
                None => 0,
            },
            // `PathScientistCreatureInfo.tbl` (`FUN_14021fc40`): a percentage of `checklistCount`.
            0xe => match data.scientist_creature_checklist.get(&row.object_id) {
                Some(_) if r.complete => 100,
                Some(&n) if n != 0 => bits * 100 / n,
                _ => 0,
            },
            // `PathExplorerActivate.tbl` (`FUN_14021cd80`).
            0x11 if data.explorer_activate.contains(&row.object_id) => bits,
            // Cartography: the map zone `objectId`'s explored share in percent (`FUN_140448420`, the record's slot
            // `0xa8`: explored and total hexes), 100 once complete. PROVISIONAL: a zone without 0x01B4 counts as
            // (0, 0), where the client's record would hold the counts of an empty bitmap.
            0x10 if r.complete => 100,
            0x10 => match self.zone_explored(row.object_id) {
                (explored, total) if total != 0 => explored * 100 / total,
                _ => 0,
            },
            0x12 => {
                return Err(mlua::Error::runtime(format!(
                    "the completed count of path mission {mission} (type {}) is not implemented (client FUN_14056d0d0)",
                    row.mission_type
                )))
            }
            _ => 0,
        })
    }

    /// `FUN_14056d330`: how much the mission needs, by its type, from its `PathMission.tbl` row and objective
    /// table ([`PathData::needed`]); 0 for a type without one.
    fn mission_num_needed(&self, mission: u32) -> mlua::Result<u32> {
        let Some(row) = self.path_data.mission(mission) else { return Ok(0) };
        Ok(match row.mission_type {
            2 | 0xe | 0x10 => 100,
            // The area's node count (`spec/rules/paths.md` §1.4, `popcount / nodeCount`). PROVISIONAL: 0 for a
            // mission whose area the node manager does not have.
            3 | 0xf | 0x1b => self.explorer_area(row).map_or(0, |nodes| nodes.len() as u32),
            // The size of the faction's datacube map for the zone of `PathScientistDatacubeDiscovery` row
            // `objectId` (`FUN_140220080`, `FUN_1404a85e0`, the map's count at `+0x10`).
            0x18 => match self.path_data.datacube_discovery_zone.get(&row.object_id) {
                Some(&zone) => self.zone_datacubes(zone).count() as u32,
                None => 0,
            },
            0xd => {
                return Err(mlua::Error::runtime(format!(
                    "the needed count of path mission {mission} (type {}) is not implemented (client FUN_14056d330)",
                    row.mission_type
                )))
            }
            t => self.path_data.needed.get(&(t, row.object_id)).copied().unwrap_or(0),
        })
    }

    /// `FUN_14067bd30`'s subtype: a holdout's soldier event type, a scan's creature type, a demolition or
    /// rescue's activate mode, else -1.
    fn mission_sub_type(&self, mission: u32) -> i64 {
        let Some(row) = self.path_data.mission(mission) else { return -1 };
        let d = &self.path_data;
        let found = match row.mission_type {
            0 => d.soldier_events.get(&row.object_id).map(|e| &e.kind),
            2 | 0xe => d.scientist_creature_type.get(&row.object_id),
            5 | 6 => d.soldier_activate.get(&row.object_id),
            _ => None,
        };
        found.map_or(-1, |&v| i64::from(v))
    }

    /// `FUN_1403d7c30(mission, player, 1)`: whether the local player sees the mission. Its path must be unlocked
    /// (`mgr + 0x0c`), its faction the player's (`unit + 0x110`), and its prerequisite met, which raises an error
    /// as prerequisites are not evaluated.
    fn mission_listed(&self, mission: u32, row: &PathMissionRow) -> mlua::Result<bool> {
        let Some(paths) = self.paths() else { return Ok(false) };
        if (paths.unlocked >> (mission_path(row.mission_type) & 0x1f)) & 1 == 0 {
            return Ok(false);
        }
        let faction = self.player().and_then(|id| self.get(id)).map_or(0, |u| u.initial_faction);
        match row.faction {
            2 if faction != FACTION_DOMINION => return Ok(false),
            1 if faction != FACTION_EXILE => return Ok(false),
            _ => {}
        }
        if row.prerequisite != 0 {
            return Err(mlua::Error::runtime(format!(
                "PathEpisode:GetMissions is not implemented for a mission with a prerequisite ({mission} needs {})",
                row.prerequisite
            )));
        }
        Ok(true)
    }

    /// `FUN_140721ef0(row, row + 0x14)`: the mission's area, its `objectId` looked up in the explorer node manager's
    /// areas (`DAT_140c65978 + 0x10`), for a mission of the node engine's types.
    pub(crate) fn explorer_area(&self, row: &PathMissionRow) -> Option<&[ExplorerNodeRow]> {
        if !is_node_mission(row.mission_type) {
            return None;
        }
        self.path_data.explorer_areas.get(&row.object_id).map(Vec::as_slice)
    }

    /// `FUN_14077cce0(mission, &index)`: the area's next node for a mission of the node engine's types (with a
    /// record): of its nodes in order, those whose progress bit is clear (the mission's vtable `+0x50`) and whose
    /// `WorldLocation2` row exists (`FUN_14024b980`), the one with the smallest `|player - position| - radius` from
    /// the player (`unit + 0x11e0`), strictly below `FLT_MAX`; with its index.
    pub(crate) fn next_explorer_node(&self, mission: u32) -> Option<(usize, &ExplorerNodeRow)> {
        let row = self.path_data.mission(mission)?;
        let nodes = self.explorer_area(row)?;
        let r = self.mission_record(mission)?;
        let from = self.player_position.get();
        let mut best: Option<(f32, usize)> = None;
        for (i, node) in nodes.iter().enumerate() {
            if r.progress & (1 << (i & 0x1f)) != 0 {
                continue;
            }
            let Some(loc) = self.path_data.world_locations.get(&node.world_location) else { continue };
            let d = loc.distance_from(from);
            if d < best.map_or(f32::MAX, |b| b.0) {
                best = Some((d, i));
            }
        }
        best.map(|(_, i)| (i, &nodes[i]))
    }

    /// `FUN_1403f8270(world, id, 0)`: the `WorldLocation2` row exists, is in the current world and shares a phase
    /// with the player's phase mask (`world + 0x674c`). A row of another world goes through `FUN_14043e6d0(world, 0,
    /// id, NULL)`, which needs `WorldSocket.tbl` row 0 (`FUN_14024c200(0)`) or an entry 0 in the world's map at
    /// `+0x7278`. PROVISIONAL: neither is taken to exist, so another world's rows are not in the world; and the
    /// phase mask is the world's initial 1 (`FUN_1403e1400`), as 0x0171 PlayerPhaseMasks is not applied.
    pub(crate) fn location_in_world(&self, world: u32, id: u32) -> bool {
        self.path_data
            .world_locations
            .get(&id)
            .is_some_and(|l| l.world == world && l.phases & INITIAL_PHASE_MASK != 0)
    }

    /// `FUN_14056cff0(mission, quest_direction, candidates)`: the quest direction manager's answer
    /// ([`Units::resolve_quest_direction`]) for the mission, with its record's progress (vtable `+0x40`) and inactive
    /// unless its state is 3 (vtable `+0xd0`).
    fn mission_direction(
        &self,
        mission: u32,
        world: u32,
        quest_direction: u32,
        candidates: &[u32],
    ) -> mlua::Result<crate::quest_direction::Direction> {
        let progress = self.mission_record(mission).map_or(0, |r| r.progress);
        let inactive = self.mission_state(mission)? != Some(3);
        Ok(self.resolve_quest_direction(quest_direction, world, progress, inactive, candidates, true))
    }

    /// The client's pattern around `FUN_14056cff0` in `FUN_14056c320`: the location counts when it is in the world
    /// (`FUN_1403f8270`); the quest direction's answer with that as its candidate is added as is (`FUN_140003460`,
    /// no world check), else the location when it counts.
    fn push_directed(&self, out: &mut Vec<u32>, mission: u32, world: u32, quest_direction: u32, location: u32) -> mlua::Result<()> {
        let location = if self.location_in_world(world, location) { location } else { 0 };
        let directed = self.mission_direction(mission, world, quest_direction, &[location])?.location;
        if directed != 0 {
            out.push(directed);
        } else if location != 0 {
            out.push(location);
        }
        Ok(())
    }

    /// `FUN_14056c320(mission, list, nearest)`: the mission's `WorldLocation2` IDs the map points at, by its type,
    /// for a mission with a record. `FUN_14056c1a0` adds an ID that is nonzero and [`Units::location_in_world`].
    /// With `nearest` the client then sorts them nearest first (`FUN_1401c3280` with `FUN_14056c1e0`), which the
    /// callers here do, and a mayor mission gives only its nearest open slot; without it, every open slot.
    /// Nothing without the player's unit. A mission whose own `questDirectionId` (`+0x50`) gives a location
    /// (`FUN_14056cff0` with no candidates) points there alone. Errors for the types that need what is not kept
    /// (see the match).
    pub(crate) fn mission_locations(&self, mission: u32, world: u32, nearest: bool) -> mlua::Result<Vec<u32>> {
        let (Some(row), Some(r)) = (self.path_data.mission(mission), self.mission_record(mission)) else {
            return Ok(Vec::new());
        };
        if self.player().is_none() {
            return Ok(Vec::new());
        }
        if row.quest_direction != 0 {
            let directed = self.mission_direction(mission, world, row.quest_direction, &[])?.location;
            if directed != 0 {
                return Ok(vec![directed]);
            }
        }
        let mut out = Vec::new();
        let push = |out: &mut Vec<u32>, id: u32| {
            if id != 0 && self.location_in_world(world, id) {
                out.push(id);
            }
        };
        let [first, rest @ ..] = row.world_locations;
        let slots = self.path_data.slot_locations.get(&(row.mission_type, row.object_id));
        // The mission's vtable `+0x50` (`0x140575ae0`): the record's progress bit.
        let open = |i: usize| r.progress & (1 << (i & 0x1f)) == 0;
        let not_built = |what: &str| {
            Err(mlua::Error::runtime(format!(
                "the locations of path mission {mission} (type {}) are not implemented: {what} (client FUN_14056c320)",
                row.mission_type
            )))
        };
        match row.mission_type {
            // State 3 (the event is active) points at the last three, else the first.
            0 => {
                if self.mission_state(mission)? == Some(3) {
                    rest.iter().for_each(|&l| push(&mut out, l));
                } else {
                    push(&mut out, first);
                }
            }
            // Revealed scans (record state bit 0) point at all four.
            2 | 0xe => {
                if r.state & 1 != 0 {
                    row.world_locations.iter().for_each(|&l| push(&mut out, l));
                }
            }
            4..=7 => {
                if r.state & 1 == 0 {
                    push(&mut out, first);
                } else {
                    rest.iter().for_each(|&l| push(&mut out, l));
                }
            }
            // A scavenger hunt before its start (record state bit 30) points at all four.
            0xd if (r.state >> 30) & 1 == 0 => row.world_locations.iter().for_each(|&l| push(&mut out, l)),
            0xd => return not_built("the started hunt's clues (FUN_140721f50)"),
            // Field study: the open slots' indicators.
            0x14 => {
                for (i, &(l, _)) in slots.into_iter().flatten().enumerate() {
                    if l != 0 && open(i) {
                        push(&mut out, l);
                    }
                }
            }
            // Specimen survey: each open slot's location, unless its quest direction gives one.
            0x17 => {
                for (i, &(l, qd)) in slots.into_iter().flatten().enumerate() {
                    if open(i) {
                        self.push_directed(&mut out, mission, world, qd, l)?;
                    }
                }
            }
            // Mayor, for the map regions: each open slot with a row, then as above.
            0x19 if !nearest => {
                for (i, &(l, qd)) in slots.into_iter().flatten().enumerate() {
                    if open(i) && l != 0 && self.path_data.world_locations.contains_key(&l) {
                        self.push_directed(&mut out, mission, world, qd, l)?;
                    }
                }
            }
            // Mayor: the nearest open slot (by any world's row), then as above.
            0x19 => {
                let from = self.player_position.get();
                let mut best: Option<(f32, u32, u32)> = None;
                for (i, &(l, qd)) in slots.into_iter().flatten().enumerate() {
                    let Some(loc) = self.path_data.world_locations.get(&l).filter(|_| open(i) && l != 0) else {
                        continue;
                    };
                    let d = loc.distance_from(from);
                    if d < best.map_or(f32::MAX, |b| b.0) {
                        best = Some((d, l, qd));
                    }
                }
                if let Some((_, l, qd)) = best {
                    self.push_directed(&mut out, mission, world, qd, l)?;
                }
            }
            // Explorer area and vista, settler scout: the area's next node (`FUN_14077cce0`) unless the mission is
            // complete, then as a specimen survey's slot: its quest direction, else its location. Without `nearest`,
            // every node not yet visited the same way (`FUN_14056c320`'s second loop over the area's nodes).
            3 | 0xf | 0x1b if nearest => {
                if let Some((_, node)) = self.next_explorer_node(mission).filter(|_| !r.complete) {
                    self.push_directed(&mut out, mission, world, node.quest_direction, node.world_location)?;
                }
            }
            3 | 0xf | 0x1b => {
                for (i, node) in self.explorer_area(row).into_iter().flatten().enumerate() {
                    if open(i) {
                        self.push_directed(&mut out, mission, world, node.quest_direction, node.world_location)?;
                    }
                }
            }
            0xc => return not_built("the door's entrances or goals (FUN_14021d600, DAT_140c65978)"),
            // The zone of `PathScientistDatacubeDiscovery` row `objectId` (`FUN_140220080`): with a player, each of
            // the faction's datacubes there (`FUN_1404a85e0`) not yet complete (`FUN_1404a7f50`), by its quest
            // direction, else its location. With `nearest` and the scene (`world + 0x7248`, the `CScene`) giving
            // an object at the player's position (vtable `+0x1c8`) whose `+0x18` is 0, the client adds the quest
            // directions that are not zone exits at once and holds the rest back, adding those only when nothing
            // else was. PROVISIONAL: that test is not traced and taken to fail, so every datacube is added in turn;
            // the client returns nothing at all without a scene.
            0x10 | 0x18 => {
                let zone = self.path_data.datacube_discovery_zone.get(&row.object_id).copied();
                if let Some(zone) = zone.filter(|_| self.player().is_some()) {
                    let open: Vec<(u32, u32)> = self
                        .zone_datacubes(zone)
                        .filter(|&(id, _)| !self.is_datacube_complete(id))
                        .map(|(_, c)| (c.world_location, c.quest_direction))
                        .collect();
                    for (l, qd) in open {
                        self.push_directed(&mut out, mission, world, qd, l)?;
                    }
                }
            }
            0x12 => return not_built("the power map's PEMP component"),
            // Settler infrastructure: the infrastructure `objectId` (`FUN_1403d2d60`, none without it) points at
            // the first location while inactive (`infra + 0x10` 0), else at the last three.
            0x15 => {
                if self.settler_infrastructure(row.object_id).is_some() {
                    if self.settler_infrastructure_state(row.object_id).0 == 0 {
                        push(&mut out, first);
                    } else {
                        rest.iter().for_each(|&l| push(&mut out, l));
                    }
                }
            }
            1 => {}
            0x1c.. => {}
            // 8..=0xb, 0x11, 0x13, 0x16, 0x1a: all four.
            _ => row.world_locations.iter().for_each(|&l| push(&mut out, l)),
        }
        Ok(out)
    }

    /// `FUN_14067c090` once the mission shows: from the player (`unit + 0x11e0`) to the nearest of its locations
    /// (`FUN_14056c2b0`: none for a complete mission), less that location's radius; `FLT_MAX` without one.
    fn mission_distance(&self, mission: u32, world: u32) -> mlua::Result<f32> {
        if self.mission_record(mission).is_none_or(|r| r.complete) {
            return Ok(f32::MAX);
        }
        let from = self.player_position.get();
        let nearest = self
            .mission_locations(mission, world, true)?
            .iter()
            .filter_map(|l| self.path_data.world_locations.get(l))
            .map(|l| l.distance_from(from))
            .reduce(f32::min);
        Ok(nearest.unwrap_or(f32::MAX))
    }

    /// Whether the methods have what they read: a path manager and a local player.
    fn path_ready(&self) -> bool {
        self.paths().is_some() && self.player().is_some()
    }
}

/// `GameFormula.tbl` 474 (`0x1da`): `datafloat0` is how near the player must be to an explorer node for its hint
/// (`FUN_14077d110`; 200 in the shipped table).
const EXPLORER_HINT_RANGE_FORMULA: u32 = 0x1da;

/// The Settler and Explorer paths (`DAT_140c65970 + 0x08`).
const SETTLER: u32 = 1;
const EXPLORER: u32 = 3;

/// `PathMission.tbl` `pathMissionFlags` 0x40: an optional mission, which an episode's completion skips.
const OPTIONAL_MISSION: u32 = 0x40;

impl Units {
    /// `FUN_14077d110(?, node)`: with the Explorer path active and a local player, whether the node can show its
    /// hint: its `WorldLocation2` row exists, its spline is loaded (`FUN_140633cb0(spline2Id)`, the world's spline
    /// store at `world + 0x7aa8` / `+0x7ac0`) and the player (`unit + 0x11e0`) is strictly nearer to the location's
    /// position than GameFormula 474 `datafloat0` (0 without the row), squared distances compared. The location's
    /// radius and world are not read. **PROVISIONAL**: the world's splines are not kept, so a nonzero `spline2Id`
    /// counts as loaded.
    fn explorer_hint_in_range(&self, node: &ExplorerNodeRow) -> bool {
        if self.paths().is_none_or(|p| p.active != EXPLORER) || self.player().is_none() {
            return false;
        }
        let Some(loc) = self.path_data.world_locations.get(&node.world_location) else { return false };
        if node.spline == 0 {
            return false;
        }
        let range = self.formulas().float(EXPLORER_HINT_RANGE_FORMULA, 0, 0.0);
        let from = self.player_position.get();
        let d = [loc.position[0] - from[0], loc.position[1] - from[1], loc.position[2] - from[2]];
        d[0] * d[0] + d[1] * d[1] + d[2] * d[2] < range * range
    }

    /// The hint check `CanExplorerShowHint` (`FUN_1406ef590`) and `ExplorerShowHint` (`FUN_14077cfc0`) share: the
    /// mission's record (`FUN_1403d7bc0`), not complete (vtable `+0x38`), its next node (`FUN_14077cce0`,
    /// [`Units::next_explorer_node`]) and [`Units::explorer_hint_in_range`]. `None` when a record, an incomplete
    /// mission or a next node is missing.
    fn explorer_hint(&self, mission: u32) -> Option<bool> {
        let record = self.mission_record(mission)?;
        if record.complete {
            return None;
        }
        let (_, node) = self.next_explorer_node(mission)?;
        Some(self.explorer_hint_in_range(node))
    }

    /// `FUN_1406f1b00` for a mission reward (type 1): with a local player and a path manager, the mission's record
    /// (`FUN_1403d7bc0`) is complete (vtable `+0x38`) and the mission's `pathTypeEnum` is the unit's path
    /// (`unit + 0x3700`).
    pub(crate) fn mission_reward_earned(&self, mission: u32, unit_path: u32) -> bool {
        let Some(row) = self.path_data.mission(mission) else { return false };
        self.mission_record(mission).is_some_and(|r| r.complete) && row.path_type == unit_path
    }

    /// `FUN_1406f1b00` for an episode reward (type 2): the player's episode (`FUN_1406849e0`, `mgr + 0x40`) whose
    /// static episode's `pathTypeEnum` is the unit's path, and then `FUN_140573130`: every mission of the static
    /// episode that the player sees (`FUN_1403d7c30(mission, unit, 1)`) and that is not optional (`pathMissionFlags`
    /// 0x40) has a record in the episode that is complete (vtable `+0x38`). **PROVISIONAL**: a mission with a
    /// prerequisite counts as seen, as prerequisites are not evaluated here.
    pub(crate) fn episode_reward_earned(&self, episode: u32, unit_path: u32) -> bool {
        let Some(row) = self.path_data.episode(episode) else { return false };
        if row.path_type != unit_path {
            return false;
        }
        let held = self.path_episodes.borrow();
        let Some(records) = held.episodes.get(&episode) else { return false };
        for (mission, m) in self.path_data.episode_missions(episode) {
            if !self.mission_listed(mission, m).unwrap_or(true) || m.flags & OPTIONAL_MISSION != 0 {
                continue;
            }
            if !records.get(&mission).is_some_and(|r| r.complete) {
                return false;
            }
        }
        true
    }

    /// `FUN_140491a20(path, zone, 0)` then `FUN_140491bd0`: the static episode of `path` for `zone` (`world + 0x74ec`)
    /// or, failing that, for each zone up its `parentZoneId` chain in turn: the first `PathEpisode.tbl` row (in `ID`
    /// order) whose `worldZoneId` is the zone, whose `worldId` is the current world (the static data's vtable `+0x10`,
    /// `0x140492960`) and whose `pathTypeEnum` is `path`. None for a path above 3. **PROVISIONAL**: the builder's
    /// zone map (`DAT_140c65968 + 0x30`) is taken to list a zone's episodes in table order, which is `ID` order, and
    /// its rows to have a `WorldZone.tbl` row as the builder requires.
    pub(crate) fn path_episode_for_zone(&self, path: i64, zone: u32, world: u32) -> Option<u32> {
        if path > 3 {
            return None;
        }
        let mut z = zone;
        for _ in 0..64 {
            let row = self.world_zones.get(&z)?;
            let mut found: Vec<u32> = self
                .path_data
                .episodes
                .iter()
                .filter(|(_, e)| e.world_zone == z && e.world == world && i64::from(e.path_type) == path)
                .map(|(&id, _)| id)
                .collect();
            found.sort_unstable();
            if let Some(&id) = found.first() {
                return Some(id);
            }
            z = row.parent;
        }
        None
    }
}

/// A `Game.PathEpisode`: the `PathEpisode.tbl` ID of a static episode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaPathEpisode(pub u32);

/// A `Game.PathMission`: the `PathMission.tbl` ID of a static mission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaPathMission(pub u32);

fn episode_of(v: &Value) -> Option<u32> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaPathEpisode>().ok().map(|e| e.0)
}

pub(crate) fn mission_of(v: &Value) -> Option<u32> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaPathMission>().ok().map(|m| m.0)
}

/// The method's episode with the store, when the store has a path manager and a local player.
fn ready_episode(lua: &Lua, this: &Value) -> Option<(std::rc::Rc<Units>, u32)> {
    let u = units(lua).filter(|u| u.path_ready())?;
    episode_of(this).map(|id| (u, id))
}

/// `FUN_14067b760`: the mission's record exists (a path manager, a local player and the record), with its state.
fn mission_state(lua: &Lua, this: &Value) -> mlua::Result<Option<(std::rc::Rc<Units>, u32, u32)>> {
    let Some(u) = units(lua).filter(|u| u.path_ready()) else { return Ok(None) };
    let Some(id) = mission_of(this) else { return Ok(None) };
    let state = u.mission_state(id)?;
    Ok(state.map(|s| (u, id, s)))
}

/// `PathMission:GetExplorerNodeInfo()` (`FUN_14067e870`) and, with `scout`, `GetSettlerScoutInfo()`
/// (`FUN_1406805b0`; `spec/rules/paths.md` §2 point 4, §3.1).
///
/// The mission comes from `FUN_14067b760` (a path manager, a local player and the mission's record). It needs the
/// mission's state (vtable `+0xd0`) at 2 or more, the player's active path (`DAT_140c65970 + 0x08`) Explorer (3), or
/// Settler (1) for the scout, which also takes only type 27; its type one of the node engine's (3, 15, 27) and its
/// area ([`Units::explorer_area`]). nil when the mission is complete (vtable `+0x38`) or has no next node
/// ([`Units::next_explorer_node`]). Otherwise a table with every key:
/// - `bCanPlace`: `FUN_140720b10` ([`node_ratio`]), false for a node whose progress bit (vtable `+0x50`) is set;
/// - `nMaxStates` (`eState` for the scout): 4 for such a node, else `trunc(raw * 4) + 1` when the raw ratio is above
///   1e-5 (`_DAT_140c4abe8`, `DAT_140b79fe8` = 4.0), else 0;
/// - `bIsCompleted`: the node's progress bit;
/// - `fRatio`: the raw ratio over 0.75 (`_DAT_140c4ac48`), so 1 at the placing threshold; 0 for a set node.
///
/// `GetSettlerScoutInfo` adds `strButton`, the node's `localizedTextIdSettlerButton` or text 0x20e19 "Place". The
/// type is checked before the state here: for any other type the client answers nil whatever the state, and the
/// state of type 0x12 is not kept.
fn node_info(lua: &Lua, this: &Value, scout: bool) -> mlua::Result<Value> {
    let Some(u) = units(lua).filter(|u| u.path_ready()) else { return Ok(Value::Nil) };
    let Some(id) = mission_of(this) else { return Ok(Value::Nil) };
    let Some(row) = u.path_data().mission(id) else { return Ok(Value::Nil) };
    let path = if scout { 1 } else { 3 };
    if u.paths().is_none_or(|p| p.active != path) || (scout && row.mission_type != 0x1b) {
        return Ok(Value::Nil);
    }
    if !is_node_mission(row.mission_type) || u.mission_state(id)?.is_none_or(|s| s < 2) {
        return Ok(Value::Nil);
    }
    let Some(record) = u.mission_record(id).filter(|_| u.explorer_area(row).is_some()) else { return Ok(Value::Nil) };
    if record.complete {
        return Ok(Value::Nil);
    }
    let Some((index, node)) = u.next_explorer_node(id) else { return Ok(Value::Nil) };
    let completed = record.progress & (1 << (index & 0x1f)) != 0;
    let (can_place, raw, states) = if completed {
        (false, 0.0, 4)
    } else {
        let location = u.path_data().world_locations.get(&node.world_location);
        let (can_place, raw) = node_ratio(location, u.player_position.get());
        (can_place, raw, if raw > 1e-5 { (raw * 4.0) as i64 + 1 } else { 0 })
    };
    let t = lua.create_table()?;
    t.set("bCanPlace", can_place)?;
    t.set(if scout { "eState" } else { "nMaxStates" }, states)?;
    t.set("bIsCompleted", completed)?;
    t.set("fRatio", f64::from(raw / PLACE_RATIO))?;
    if scout {
        let button = match &node.settler_button {
            Some(text) => text.clone(),
            None => u.ui_texts.get(&SCOUT_PLACE_TEXT).cloned().unwrap_or_default(),
        };
        t.set("strButton", button)?;
    }
    Ok(Value::Table(t))
}

/// A method the client registers that is not built here.
pub(crate) fn not_built(class: &'static str, name: &'static str, addr: u64) -> impl Fn(&Lua, MultiValue) -> mlua::Result<()> {
    move |_, _| Err(mlua::Error::runtime(format!("{class}:{name} is not implemented (client FUN_{addr:x})")))
}

impl UserData for LuaPathEpisode {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_140678310: both episodes with the same ID.
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            Ok(matches!((episode_of(&a), episode_of(&b)), (Some(a), Some(b)) if a == b))
        });
        // FUN_1406793a0: the name, "" without a manager, player or episode.
        m.add_function("GetName", |lua, this: Value| {
            Ok(ready_episode(lua, &this)
                .and_then(|(u, id)| u.path_data().episode(id).map(|e| e.name.clone()))
                .unwrap_or_default())
        });
        // FUN_140679790: the name of the episode's `worldZoneId` (`FUN_14024db80`), "" without one.
        m.add_function("GetWorldZone", |lua, this: Value| {
            Ok(ready_episode(lua, &this)
                .and_then(|(u, id)| {
                    let zone = u.path_data().episode(id)?.world_zone;
                    u.world_zones.get(&zone).map(|z| z.name.clone())
                })
                .unwrap_or_default())
        });
        // FUN_140679dc0: `pathTypeEnum`, nil without a manager, player or episode.
        m.add_function("GetPathType", |lua, this: Value| {
            Ok(ready_episode(lua, &this).and_then(|(u, id)| u.path_data().episode(id).map(|e| e.path_type)))
        });
        // FUN_140679a10: the static episode's missions the player sees (`FUN_1403d7c30`), in ID order; an empty
        // table without a manager, player or episode.
        m.add_function("GetMissions", |lua, this: Value| {
            let t = lua.create_table()?;
            let Some((u, id)) = ready_episode(lua, &this) else { return Ok(t) };
            for (mission, row) in u.path_data().episode_missions(id) {
                if u.mission_listed(mission, row)? {
                    t.raw_push(LuaPathMission(mission))?;
                }
            }
            Ok(t)
        });
        // FUN_140679480: `localizedTextIdSummary` with the player as `target`, "" without a manager, player or episode.
        m.add_function("GetSummary", |lua, this: Value| {
            Ok(ready_episode(lua, &this)
                .and_then(|(u, id)| u.path_data().episode(id).map(|e| u.path_text(&e.summary, true)))
                .unwrap_or_default())
        });
        // FUN_1406798b0 -> FUN_140573130: whether the player has the episode, on their own path, with every mission that
        // counts complete ([`Units::episode_reward_earned`]).
        m.add_function("IsComplete", |lua, this: Value| {
            let Some((u, id)) = ready_episode(lua, &this) else { return Ok(false) };
            let path = u.player().and_then(|p| u.get(p)).map_or(crate::path::NO_PATH, |p| p.path);
            Ok(u.episode_reward_earned(id, path))
        });
        // FUN_140679960 -> FUN_1404a1aa0(row, ID, 1): the player's episode's missions whose record is complete
        // (vtable `+0x38`), optional ones (`PathMission.tbl` flag 0x40) included; 0 without a manager, player,
        // static episode or the episode held (`mgr + 0x40`).
        m.add_function("GetNumCompleted", |lua, this: Value| {
            let Some((u, id)) = ready_episode(lua, &this) else { return Ok(0) };
            if u.path_data().episode(id).is_none() {
                return Ok(0);
            }
            let held = u.path_episodes.borrow();
            Ok(held.episodes.get(&id).map_or(0, |records| records.values().filter(|r| r.complete).count()))
        });
        // FUN_140679c10 -> FUN_1406ee640 on the static episode's rewards (`+0x28`): as a path level's, an empty table
        // without a manager, player or episode.
        m.add_function("GetRewards", |lua, this: Value| match ready_episode(lua, &this) {
            Some((u, id)) => crate::path::episode_rewards(lua, &u, id),
            None => lua.create_table(),
        });
    }
}

/// The `Game.PathMission` methods the client registers (`0x140c5c490`) that are not built here.
const MISSION_NOT_BUILT: &[(&str, u64)] = &[
    ("GetRewardData", 0x14067be90),
    ("GetRewardXp", 0x14067c010),
    ("IsInArea", 0x14067c190),
    ("IsOptional", 0x14067c290),
    ("GetMapLocations", 0x14067cb20),
    ("GetScientistIcon", 0x14067d4e0),
    ("GetScientistFieldStudy", 0x14067d660),
    ("GetScientistSpecimenSurvey", 0x14067d9a0),
    ("GetScientistDatacubeDiscoveryZone", 0x14067dd40),
    ("GetScientistExperimentationInfo", 0x14067de30),
    ("GetScientistExperimentationCurrentPatterns", 0x14067e2d0),
    ("AttemptScientistExperimentation", 0x14067e670),
    ("RefreshScientistExperimentation", 0x14067e830),
    ("GetExplorerNodeCount", 0x14067ed30),
    ("GetExplorerHuntStartCreature", 0x14067edd0),
    ("GetExplorerHuntStartText", 0x14067ee70),
    ("GetExplorerHuntSprite", 0x14067ef90),
    ("GetExplorerClueStatus", 0x14067f0e0),
    ("GetExplorerClueRatio", 0x14067f1e0),
    ("GetExplorerClueString", 0x14067f2f0),
    ("GetExplorerClueType", 0x14067f4b0),
    ("GetExplorerPowerMapReadyText", 0x14067f670),
    ("GetExplorerPowerMapInfo", 0x14067f780),
    ("IsExplorerPowerMapActive", 0x14067fbf0),
    ("IsExplorerPowerMapReady", 0x14067fcb0),
    ("ShowExplorerClueHintArrow", 0x14067fd70),
    ("GetSettlerResourceRegions", 0x140680ad0),
    ("ShowHintArrow", 0x140680f60),
    ("ShowPathChecklistHintArrow", 0x14067dca0),
];

/// Appends to `t` the [`map_region`] of each `WorldLocation2` ID with a row, in order, its hexes as `tHexes`. The
/// map-region loop `FUN_14067cfd0` and `FUN_14068a500` share; the callers have already kept only the locations
/// [`Units::location_in_world`].
pub(crate) fn push_map_regions(lua: &Lua, u: &Units, t: &mlua::Table, locations: Vec<u32>) -> mlua::Result<()> {
    for l in locations {
        let Some(loc) = u.path_data().world_locations.get(&l) else { continue };
        if let Some(region) = map_region(lua, loc, "tHexes")? {
            t.raw_push(region)?;
        }
    }
    Ok(())
}

/// A location on the map, `{ [hexes] = { Vector2, ... }, tIndicator = Vector3 }`: the hexes within its `radius` of its
/// position (`FUN_140449b10`) and the position; `None` with no hexes. PROVISIONAL: the client's `Vector2`
/// (`FUN_1400fa180`) is userdata; here it is a table `{ x, y }`, as no `Vector2` library is built.
pub(crate) fn map_region(lua: &Lua, loc: &WorldLocation, hexes: &str) -> mlua::Result<Option<mlua::Table>> {
    let within = crate::map_zone::hexes_within(loc.position, loc.radius);
    if within.is_empty() {
        return Ok(None);
    }
    let list = lua.create_table()?;
    for (x, y) in within {
        let v = lua.create_table()?;
        v.set("x", x as f32)?;
        v.set("y", y as f32)?;
        list.raw_push(v)?;
    }
    let region = lua.create_table()?;
    region.set(hexes, list)?;
    let new_vector3: mlua::Function = lua.globals().get::<mlua::Table>("Vector3")?.get("New")?;
    let [px, py, pz] = loc.position;
    region.set("tIndicator", new_vector3.call::<Value>((px, py, pz))?)?;
    Ok(Some(region))
}

impl UserData for LuaPathMission {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_140678590: both missions with the same ID.
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            Ok(matches!((mission_of(&a), mission_of(&b)), (Some(a), Some(b)) if a == b))
        });
        // FUN_14067cfd0: `{ { tHexes = { Vector2, ... }, tIndicator = Vector3 }, ... }`, one per world location of
        // the mission (`FUN_14056c320(mission, list, 0)`) that is in this world and has a row, in list order: the
        // hexes within the location's `radius` of its position (`FUN_140449b10`) and the position. An empty table
        // with no record, before the mission shows (state below 2), for `pathMissionTypeEnum` 3 or once it is
        // complete (its vtable `+0x38`). PROVISIONAL: the client's `Vector2` (`FUN_1400fa180`) is userdata; here
        // it is a table `{ x, y }`, as no `Vector2` library is built.
        m.add_function("GetMapRegions", |lua, this: Value| {
            let t = lua.create_table()?;
            let Some((u, id, s)) = mission_state(lua, &this)? else { return Ok(t) };
            let Some(row) = u.path_data().mission(id) else { return Ok(t) };
            if s < 2 || row.mission_type == 3 || u.mission_record(id).is_some_and(|r| r.complete) {
                return Ok(t);
            }
            let world = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
            push_map_regions(lua, &u, &t, u.mission_locations(id, world, false)?)?;
            Ok(t)
        });
        // FUN_14067b7c0: the ID, 0 for anything else.
        m.add_function("GetId", |_, this: Value| Ok(mission_of(&this).unwrap_or(0)));
        // FUN_14067b840: the name once the mission shows (state 2 or more), else "".
        m.add_function("GetName", |lua, this: Value| {
            Ok(mission_state(lua, &this)?
                .filter(|(_, _, s)| *s >= 2)
                .and_then(|(u, id, _)| u.path_data().mission(id).map(|r| r.name.clone()))
                .unwrap_or_default())
        });
        // FUN_14067b9c0: once the mission shows (state 2 or more), `localizedTextIdSummary` through the text builder
        // with the player (`FUN_1404db7e0`) as `target`; else "".
        m.add_function("GetSummary", |lua, this: Value| {
            let Some((u, id, s)) = mission_state(lua, &this)? else { return Ok(String::new()) };
            if s < 2 {
                return Ok(String::new());
            }
            let Some(row) = u.path_data().mission(id) else { return Ok(String::new()) };
            Ok(u.path_text(&row.summary, true))
        });
        // FUN_14067c550: as `GetSummary`, with `localizedTextIdUnlock` and no variable bound by name (the builder
        // has the player unit only as its argument). FUN_14067c750: `localizedTextIdCommunicator` the same way.
        for (name, text) in [
            ("GetUnlockString", (|r| &r.unlock) as fn(&PathMissionRow) -> &String),
            ("GetCompletedString", |r| &r.completed),
        ] {
            m.add_function(name, move |lua, this: Value| {
                let Some((u, id, s)) = mission_state(lua, &this)? else { return Ok(String::new()) };
                if s < 2 {
                    return Ok(String::new());
                }
                Ok(u.path_data().mission(id).map(|r| u.path_text(text(r), false)).unwrap_or_default())
            });
        }
        // FUN_14067bcb0 / FUN_14067be10: `pathMissionTypeEnum` / `pathMissionDisplayTypeEnum` once the mission
        // shows, else 28 / -1.
        m.add_function("GetType", |lua, this: Value| {
            Ok(mission_state(lua, &this)?
                .filter(|(_, _, s)| *s >= 2)
                .and_then(|(u, id, _)| u.path_data().mission(id).map(|r| f64::from(r.mission_type)))
                .unwrap_or(28.0))
        });
        m.add_function("GetDisplayType", |lua, this: Value| {
            Ok(mission_state(lua, &this)?
                .filter(|(_, _, s)| *s >= 2)
                .and_then(|(u, id, _)| u.path_data().mission(id).map(|r| f64::from(r.display_type)))
                .unwrap_or(-1.0))
        });
        // FUN_14067c300: the mission's episode, nil when it has none.
        m.add_function("GetEpisode", |lua, this: Value| {
            let Some(id) = mission_of(&this) else { return Ok(None) };
            let Some(u) = units(lua) else { return Ok(None) };
            let episode = u.path_data().missions.get(&id).map(|r| r.episode);
            Ok(episode.filter(|&e| u.path_data().episode(e).is_some()).map(LuaPathEpisode))
        });
        // FUN_14067c470: the state, hidden (1) read as 0, and 0 without a record.
        m.add_function("GetMissionState", |lua, this: Value| {
            Ok(mission_state(lua, &this)?.map_or(0, |(_, _, s)| if s == STATE_HIDDEN { 0 } else { s }))
        });
        // FUN_14067c370: 0 until the mission shows (state 2 or more), then FUN_14056d0d0's count.
        m.add_function("GetNumCompleted", |lua, this: Value| {
            let Some((u, id, s)) = mission_state(lua, &this)? else { return Ok(0) };
            if s < 2 {
                return Ok(0);
            }
            u.mission_num_completed(id)
        });
        // FUN_14067bd30: -1 until the mission shows (state 2 or more), then its subtype.
        m.add_function("GetSubType", |lua, this: Value| {
            let Some((u, id, s)) = mission_state(lua, &this)? else { return Ok(-1) };
            Ok(if s < 2 { -1 } else { u.mission_sub_type(id) })
        });
        // FUN_14067c3f0: 0 until the mission shows (state 2 or more), then FUN_14056d330's count.
        m.add_function("GetNumNeeded", |lua, this: Value| {
            let Some((u, id, s)) = mission_state(lua, &this)? else { return Ok(0) };
            if s < 2 {
                return Ok(0);
            }
            u.mission_num_needed(id)
        });
        // FUN_14067c090: FLT_MAX until the mission shows (state 2 or more), then its distance from the player.
        m.add_function("GetDistance", |lua, this: Value| {
            let Some((u, id, s)) = mission_state(lua, &this)? else { return Ok(f64::from(f32::MAX)) };
            if s < 2 {
                return Ok(f64::from(f32::MAX));
            }
            let world = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
            Ok(f64::from(u.mission_distance(id, world)?))
        });
        // FUN_140680e30: the holdout's `Game.SoldierEvent` (the soldier event manager's object, `FUN_140617410`, its
        // row `+0x98`) for a held type-0 mission in state 2 or more; nil otherwise.
        m.add_function("GetSoldierHoldout", |lua, this: Value| {
            let Some(u) = units(lua).filter(|u| u.path_ready()) else { return Ok(Value::Nil) };
            let Some(id) = mission_of(&this) else { return Ok(Value::Nil) };
            let Some(row) = u.path_data().mission(id).filter(|r| r.mission_type == 0) else { return Ok(Value::Nil) };
            let event = row.object_id;
            if u.mission_state(id)?.is_none_or(|s| s < 2) || u.soldier_event(event).is_none() {
                return Ok(Value::Nil);
            }
            Ok(Value::UserData(lua.create_userdata(crate::soldier_event::LuaSoldierEvent(event))?))
        });
        // FUN_140680ec0: once the mission shows (state 2 or more), the spell of its 0x0176 shortcut (owner type 0,
        // `FUN_1403ba420`) as a `Game.Spell`; nil without one.
        m.add_function("GetSpell", |lua, this: Value| {
            let Some((u, id, s)) = mission_state(lua, &this)? else { return Ok(None) };
            let spell = if s < 2 { 0 } else { u.context_spell(0, id) };
            Ok((spell != 0).then_some(crate::buff::LuaSpell(spell)))
        });
        // FUN_14067c220: the record's complete flag (vtable `+0x38`), false without a record.
        m.add_function("IsComplete", |lua, this: Value| {
            let Some(u) = units(lua).filter(|u| u.path_ready()) else { return Ok(false) };
            Ok(mission_of(&this).and_then(|id| u.mission_record(id)).is_some_and(|r| r.complete))
        });
        // FUN_14067c4e0: whether the state is 3, false without a record.
        m.add_function("IsStarted", |lua, this: Value| Ok(mission_state(lua, &this)?.is_some_and(|(_, _, s)| s == 3)));
        // FUN_14067c950: the active path's minimap icon once the mission shows, else "".
        m.add_function("GetMapIcon", |lua, this: Value| {
            let Some((u, _, s)) = mission_state(lua, &this)? else { return Ok("") };
            if s < 2 {
                return Ok("");
            }
            Ok(match u.paths().map_or(u32::MAX, |p| p.active) {
                0 => "sprMM_SmallIconSoldier",
                1 => "sprMM_SmallIconSettler",
                2 => "sprMM_SmallIconScientist",
                3 => "sprMM_SmallIconExplorer",
                _ => "WhiteCircle",
            })
        });
        // FUN_14067e870 / FUN_1406805b0: the area's next node and how close the player is to it ([`node_info`]).
        m.add_function("GetExplorerNodeInfo", |lua, this: Value| node_info(lua, &this, false));
        m.add_function("GetSettlerScoutInfo", |lua, this: Value| node_info(lua, &this, true));
        m.add_function("GetSettlerMayorInfo", |lua, this: Value| settler_board(lua, &this, 0x19));
        m.add_function("GetSettlerSheriffInfo", |lua, this: Value| settler_board(lua, &this, 0x1a));
        for &(name, addr) in MISSION_NOT_BUILT {
            m.add_function(name, not_built("PathMission", name, addr));
        }
    }
}

/// `PathMission:GetSettlerMayorInfo()` (`FUN_14067fe10`, mission type 0x19) and `GetSettlerSheriffInfo()`
/// (`FUN_140680180`, 0x1a): for a Settler (`DAT_140c65970 + 0x08`), a mission of that type that shows (state 2 or
/// more) and is active (vtable `+0x28`), one table a slot of its `PathSettlerMayor.tbl` or `PathSettlerSheriff.tbl`
/// row, `{ strDescription, bIsComplete }` with the slot's progress bit (vtable `+0x50`), and the row's
/// `characterTitleIdReward` as `titleReward` or, for a sheriff, `arTitles`. A mayor's slots without a text are left out;
/// a sheriff's all come, with `queObjective` for a quest the client knows (`FUN_1405a8a40`). nil otherwise.
fn settler_board(lua: &Lua, this: &Value, mission_type: u32) -> mlua::Result<Value> {
    let Some(u) = units(lua).filter(|u| u.path_ready()) else { return Ok(Value::Nil) };
    let Some(id) = mission_of(this) else { return Ok(Value::Nil) };
    let Some(row) = u.path_data().mission(id).filter(|r| r.mission_type == mission_type) else { return Ok(Value::Nil) };
    if u.paths().is_none_or(|p| p.active != SETTLER) || !u.path_episodes.borrow().active.contains(&id) {
        return Ok(Value::Nil);
    }
    let (Some(record), Some(board)) =
        (u.mission_record(id), u.path_data().settler_boards.get(&(mission_type, row.object_id)))
    else {
        return Ok(Value::Nil);
    };
    let sheriff = mission_type == 0x1a;
    let t = lua.create_table()?;
    for (i, text) in board.texts.iter().enumerate() {
        if text.is_empty() && !sheriff {
            continue;
        }
        let slot = lua.create_table()?;
        // The sheriff's texts go through the formatter, without arguments.
        slot.set("strDescription", if sheriff { u.format_args(text, &[]) } else { text.clone() })?;
        slot.set("bIsComplete", record.progress & (1 << i) != 0)?;
        if sheriff && u.quest_known(board.quests[i]) {
            slot.set("queObjective", crate::quest::LuaQuest(board.quests[i]))?;
        }
        t.raw_push(slot)?;
    }
    let title = crate::character_title::CharacterTitle(board.title);
    t.set(if sheriff { "arTitles" } else { "titleReward" }, title)?;
    Ok(Value::Table(t))
}

/// `PlayerPathLib.GetCurrentEpisode` (`FUN_1406eda40`): the current episode, nil without a local player, a path
/// manager or a current episode.
pub(crate) fn current_episode(lua: &Lua) -> Option<LuaPathEpisode> {
    let u = units(lua).filter(|u| u.path_ready())?;
    let current = u.path_episodes.borrow().current?;
    Some(LuaPathEpisode(current))
}

/// `PlayerPathLib.CanExplorerShowHint(pmMission)` (`FUN_1406ef590`): false without a path manager, a living local
/// player (`unit + 0x250`) or the Explorer path active; nil unless argument 1 is a `Game.PathMission` of the node
/// engine's types (3, 15, 27) with an area (`FUN_140721ef0`, [`Units::explorer_area`]), a record, not complete, and a
/// next node; else whether that node can show its hint ([`Units::explorer_hint`]).
pub(crate) fn can_explorer_show_hint(lua: &Lua, args: MultiValue) -> mlua::Result<Value> {
    let Some(u) = units(lua) else { return Ok(Value::Boolean(false)) };
    let alive = u.player().and_then(|id| u.get(id)).is_some_and(|p| !p.dead);
    if u.paths().is_none_or(|p| p.active != EXPLORER) || !alive {
        return Ok(Value::Boolean(false));
    }
    let Some(id) = args.front().and_then(mission_of) else { return Ok(Value::Nil) };
    let Some(row) = u.path_data().mission(id) else { return Ok(Value::Nil) };
    if u.explorer_area(row).is_none() {
        return Ok(Value::Nil);
    }
    Ok(u.explorer_hint(id).map_or(Value::Nil, Value::Boolean))
}

/// `PlayerPathLib.ExplorerShowHint(pmMission)` (`FUN_1406ef710`): with a path manager, a living local player and the
/// Explorer path active, a `Game.PathMission` with a record (`FUN_14067b760`) of the node engine's types: the
/// mission's vtable `+8` is called, then `FUN_14077cfc0` plays the next node's spline effect
/// (`FUN_140487030(DAT_140c65920, spline2Id, ...)`, after stopping the one it played before) when
/// [`Units::explorer_hint`] allows it, and the answer is whether it did (`result >= 0`). false otherwise.
/// **PROVISIONAL**: there is no effect system here, so nothing is drawn and the effect counts as played whenever the
/// hint check passes; what the mission's vtable `+8` does is not traced.
pub(crate) fn explorer_show_hint(lua: &Lua, args: MultiValue) -> mlua::Result<bool> {
    let Some(u) = units(lua) else { return Ok(false) };
    let alive = u.player().and_then(|id| u.get(id)).is_some_and(|p| !p.dead);
    if u.paths().is_none_or(|p| p.active != EXPLORER) || !alive {
        return Ok(false);
    }
    let Some(id) = args.front().and_then(mission_of) else { return Ok(false) };
    let Some(row) = u.path_data().mission(id) else { return Ok(false) };
    if !is_node_mission(row.mission_type) || u.mission_record(id).is_none() {
        return Ok(false);
    }
    Ok(u.explorer_hint(id) == Some(true))
}

/// `PlayerPathLib.GetPathEpisodeForZone([ePath])` (`FUN_1406ee560`): the static episode of the path (argument 1
/// through `lua_tointeger`, else the active path) for the current zone (`world + 0x74ec`) or its parents
/// ([`Units::path_episode_for_zone`]) in the current world; nil without a world, a local player or a path manager,
/// or when there is none. The argument is the path, not a zone, whatever the name says.
pub(crate) fn path_episode_for_zone(lua: &Lua, args: MultiValue) -> mlua::Result<Option<LuaPathEpisode>> {
    let Some(u) = units(lua).filter(|u| u.path_ready()) else { return Ok(None) };
    let active = u.paths().map_or(0, |p| i64::from(p.active));
    let path = match args.front() {
        Some(Value::Integer(i)) => *i,
        Some(Value::Number(n)) => *n as i64,
        Some(Value::String(s)) => s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok()).map_or(0, |n| n as i64),
        Some(Value::Nil) | None => active,
        Some(_) => 0,
    };
    let path = i64::from(path as i32);
    let world = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
    Ok(u.path_episode_for_zone(path, u.zone_state().current, world).map(LuaPathEpisode))
}

/// `PlayerPathLib.GetEpisodes([ePath])` (`FUN_1406edaa0`): for the path (the active one when argument 1 is not
/// given or nil), the static episodes in ID order that the player has (`mgr + 0x38`) and that are either the
/// current one or have a mission in state 2 or more (`FUN_14056b410`, checked in mission ID order until one is).
/// An empty table without a world player or a manager, or for a path of 4 or more. PROVISIONAL: a negative path
/// (which the client indexes the static data with unchecked) gives an empty table.
pub(crate) fn episodes(lua: &Lua, args: MultiValue) -> mlua::Result<mlua::Table> {
    let t = lua.create_table()?;
    let Some(u) = units(lua).filter(|u| u.path_ready()) else { return Ok(t) };
    let active = u.paths().map_or(0, |p| i64::from(p.active));
    let path = match args.front() {
        None | Some(Value::Nil) => active,
        Some(v) => lua.unpack::<Option<i64>>(v.clone())?.unwrap_or(0),
    };
    let Ok(path) = u32::try_from(path) else { return Ok(t) };
    if path >= 4 {
        return Ok(t);
    }
    let mut ids: Vec<u32> =
        u.path_data().episodes.iter().filter(|(_, e)| e.path_type == path).map(|(&id, _)| id).collect();
    ids.sort_unstable();
    let (held, current) = {
        let e = u.path_episodes.borrow();
        (e.episodes.clone(), e.current)
    };
    for id in ids {
        let Some(records) = held.get(&id) else { continue };
        let mut listed = current == Some(id);
        if !listed {
            for &mission in records.keys() {
                if u.mission_state(mission)?.is_some_and(|s| s > 1) {
                    listed = true;
                    break;
                }
            }
        }
        if listed {
            t.raw_push(LuaPathEpisode(id))?;
        }
    }
    Ok(t)
}

/// `PathEpisode.is` (`FUN_1406783d0`) / `PathMission.is` (`FUN_140678650`): whether the value is that object.
pub(crate) fn is_episode(v: &Value) -> bool {
    episode_of(v).is_some()
}

pub(crate) fn is_mission(v: &Value) -> bool {
    mission_of(v).is_some()
}

/// `PathEpisode` (preloaded, `FUN_140679210`): `is` alone.
#[derive(Default)]
pub struct PathEpisodeLib;

impl ApiModule for PathEpisodeLib {
    fn name(&self) -> &'static str {
        "PathEpisode"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<mlua::Table> {
        let t = lua.create_table()?;
        t.set("is", lua.create_function(|_, v: Value| Ok(is_episode(&v)))?)?;
        crate::catalog::set_library_constants(lua, &t, "PathEpisode")?;
        Ok(t)
    }
}
