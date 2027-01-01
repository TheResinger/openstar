//! The missions of one path (`spec/rules/paths.md` §3, §4.3): an Explorer's power maps and scavenger hunts, a Scientist's
//! studies, surveys, scans and experiments, the path action, and what every mission tells of its reward and place.
//! Synthetic data only.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::activation::{ActivationTables, CreatureActivation};
use openstar_lua::openstar_rules::{FormulaRow, Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::*;
use openstar_lua::path::PathRewardRow;
use openstar_lua::path_episode::{ExplorerNodeRow, PathData, PathEpisodeRow, PathMissionRow, WorldLocation};
use openstar_lua::path_explorer::{ExplorerDoorRow, PowerMapRow, ScavengerClueRow, ScavengerHuntRow};
use openstar_lua::path_scientist::{ExperimentRow, PatternRow};
use openstar_lua::settler_hub::SettlerHubRow;
use openstar_lua::ui_event::EventArg;
use openstar_lua::world_state::NavArrow;
use openstar_lua::zone::ZoneRow;
use openstar_lua::{CastResultRow, ClientRequest, GameInfo, GameLib, LuaRuntime, PathEpisodeLib, PathMissionLib, PlayerPathLib, UnitState, Units};

const PLAYER: u32 = 1;
const UNIT: u32 = 2;
const WORLD: u32 = 7;
const CREATURE: u32 = 10;
/// Spells on oneself and, by a `castMethod` that names none, on no unit.
const PLAIN: u32 = 500;
const AIMED: u32 = 501;
/// One cast at a place.
const PLACED: u32 = 1401;

struct Game {
    rt: LuaRuntime,
    units: Rc<Units>,
}

impl Game {
    /// A player on `path` in its episode 8, with the missions `(id, type, object)`.
    fn new(path: u8, missions: &[(u16, u32, u32)], mut data: PathData) -> Game {
        data.episodes.insert(8, PathEpisodeRow { path_type: path.into(), ..Default::default() });
        for &(id, mission_type, object_id) in missions {
            let row = PathMissionRow {
                mission_type,
                object_id,
                episode: 8,
                name: format!("Mission {id}"),
                world_locations: [101, 102, 103, 0],
                ..Default::default()
            };
            data.missions.entry(id.into()).or_insert(row);
        }
        for (id, x) in [(101, 10.0), (102, 20.0), (103, 30.0)] {
            data.world_locations.insert(id, place([x, 0.0, 0.0], 4.0));
        }
        let creature = CreatureActivation { experimentation: 40, ..Default::default() };
        let tables = ActivationTables { creatures: HashMap::from([(CREATURE, creature)]), ..Default::default() };
        let xp = FormulaRow { ints: [25, 0, 0, 0, 0], ..Default::default() };
        let zones = HashMap::from([(5, ZoneRow { name: "Algoroc".into(), ..Default::default() })]);
        let rewards = vec![
            PathRewardRow { id: 1, reward_type: 1, object_id: 61, item: 900, count: 3, ..Default::default() },
            PathRewardRow { id: 2, reward_type: 1, object_id: 99, item: 901, ..Default::default() },
        ];
        let units = Units::new(Formulas::from_rows([(0x17a, xp)]))
            .with_path_data(data)
            .with_activation_tables(tables)
            .with_world_zones(zones)
            .with_cast_results(HashMap::from([(14, CastResultRow { text: "No".into(), ..Default::default() })]))
            .with_spells(SpellCasts::from_spells([
                (PLAIN, SpellCast { base_id: 50, ..Default::default() }),
                (AIMED, SpellCast { base_id: 51, target_type: 1, ..Default::default() }),
                (PLACED, SpellCast { base_id: 52, target_type: 4, max_range: 20.0, ..Default::default() }),
            ]))
            .with_path_rewards(rewards);
        units.insert(PLAYER, UnitState { kind: 20, path: path.into(), name: "Me".into(), ..Default::default() });
        units.insert(UNIT, UnitState { creature_id: CREATURE, ..Default::default() });
        units.set_player(Some(PLAYER));
        units.set_player_position([0.0; 3]);
        units.set_unit_positions([(UNIT, [0.0, 0.0, -2.0])].into_iter());
        units.set_current_world(WORLD);
        let units = Rc::new(units);
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::clone(&units));
        let info = Rc::new(GameInfo::default());
        info.world_id.set(WORLD);
        rt.register(GameLib::new(info)).unwrap();
        rt.register(PlayerPathLib).unwrap();
        rt.register(PathEpisodeLib).unwrap();
        rt.register(PathMissionLib).unwrap();
        units.apply(&AnyMessage::PathInitialization(PathInitialization {
            active_path: path,
            path_xp: [0; 4],
            unlocked_paths: 0xf,
            last_change_days: 0.0,
        }));
        let record = |&(mission_id, ..): &(u16, u32, u32)| PathMissionRecord { mission_id, ..Default::default() };
        let missions = missions.iter().map(record).collect();
        units.apply(&AnyMessage::PathEpisodeSnapshot(PathEpisodeSnapshot { episode_id: 8, missions }));
        units.apply(&AnyMessage::PathSetCurrentEpisode(PathSetCurrentEpisode { episode_id: 8, ..Default::default() }));
        let game = Game { rt, units };
        game.settle();
        game
    }

    fn settle(&self) {
        self.units.activations_changed();
        self.units.drain_ui_events();
        self.units.drain_requests();
    }

    fn set(&self, mission_id: u16, progress: u32, state: u32) {
        let m = PathMissionUpdate { mission_id, complete: false, progress, state };
        self.units.apply(&AnyMessage::PathMissionUpdate(m));
    }

    fn apply(&self, m: impl Into<AnyMessage>) -> Vec<(&'static str, Vec<EventArg>)> {
        self.units.apply(&m.into());
        self.units.drain_ui_events().into_iter().map(|e| (e.name, e.args)).collect()
    }

    /// `code` with `M[n]` the mission of ID n.
    fn lua(&self, code: &str) -> String {
        let code = format!(
            "require 'PlayerPathLib' require 'PathEpisode' require 'PathMission' local M = {{}} \
             for _, m in ipairs(PlayerPathLib.GetCurrentEpisode():GetMissions()) do M[m:GetId()] = m end {code}"
        );
        let values = self.rt.eval("t", &code).unwrap();
        values.iter().map(|v| v.to_string().unwrap()).collect::<Vec<_>>().join(" ")
    }
}

fn place(position: [f32; 3], radius: f32) -> WorldLocation {
    WorldLocation { radius, position, world: WORLD, phases: 1, ..Default::default() }
}

#[test]
fn a_power_map_goes_from_its_start_to_its_end() {
    let mut data = PathData::default();
    data.power_maps.insert(30, PowerMapRow { distance: 4, needed: 2, pause_ms: 10_000, info: "Follow it".into() });
    data.needed.insert((0x12, 30), 2);
    let g = Game::new(3, &[(61, 0x12, 30)], data);
    let mission = || EventArg::PathMission(61);
    let state = "local m = M[61] return m:GetMissionState(), m:IsExplorerPowerMapReady(), m:IsExplorerPowerMapActive(), \
                 m:GetExplorerPowerMapReadyText(), m:GetExplorerPowerMapInfo()";
    assert_eq!(g.lua(state), "2 false false Follow it nil");
    // Not where it starts: the path action has nothing to do.
    g.units.path_action(0);
    assert!(g.units.drain_requests().is_empty());

    let entered = g.apply(PowerMapEntered { power_map_id: 30 });
    assert_eq!(entered, [("PlayerPathExplorerPowerMapEntered", vec![mission()])]);
    assert_eq!(g.lua(state), "2 true false Follow it nil");
    g.units.path_action(0);
    let start = ClientRequest::PowerMapStart(PowerMapStartRequest { power_map_id: 30 });
    assert_eq!(g.units.drain_requests(), [start]);

    let started = g.apply(PowerMapStarted { power_map_id: 30, unit_id: UNIT });
    assert_eq!(started, [("PlayerPathExplorerPowerMapStarted", vec![mission(), EventArg::Unit(UNIT)])]);
    let collected = g.apply(PowerMapCollected { power_map_id: 30 });
    assert_eq!(collected, [("PlayerPathMissionAdvanced", vec![mission()])]);
    let waiting = g.apply(PowerMapWaiting { power_map_id: 30 });
    assert_eq!(waiting, [("PlayerPathExplorerPowerMapWaiting", vec![mission(), EventArg::Int(10_000)])]);
    // 2 m of the 4 it may be away.
    let info = "local m = M[61] local t = m:GetExplorerPowerMapInfo() return m:GetMissionState(), m:GetNumCompleted(), \
                m:GetNumNeeded(), t.nCompleted, t.nNeeded, t.bIsWaiting, t.fRatio, t.strInfo, t.nWaitDuration";
    assert_eq!(g.lua(info), "3 1 2 1 2 true 0.5 Follow it 10000");
    // It runs, so the map shows the later places.
    assert_eq!(g.lua("local l = M[61]:GetMapLocations() return #l, l[1].x, l[2].x"), "2 20 30");

    let failed = g.apply(PowerMapFailed { power_map_id: 30 });
    assert_eq!(failed, [("PlayerPathExplorerPowerMapFailed", vec![mission()])]);
    assert_eq!(g.lua("return M[61]:GetMissionState(), M[61]:GetNumCompleted()"), "2 0");
    // Another's, or none of the player's: nothing.
    assert!(g.apply(PowerMapEntered { power_map_id: 31 }).is_empty());
}

fn hunt() -> Game {
    let mut data = PathData::default();
    let clue = |kind, radius| ScavengerClueRow { text: format!("Clue {kind}"), kind, radius, location: 102 };
    data.scavenger_clues.extend([(1, clue(0, 0.0)), (2, clue(1, 10.0)), (3, clue(2, 0.0)), (4, clue(2, 0.0))]);
    let row = ScavengerHuntRow {
        start_creature: 77,
        clues: vec![1, 2, 3, 4],
        start_text: "A map!".into(),
        sprite: "Bag".into(),
        ..Default::default()
    };
    data.scavenger_hunts.insert(20, row);
    data.world_locations.insert(200, place([0.0, 0.0, 6.0], 8.0));
    data.world_locations.insert(201, place([0.0, 0.0, 6.0], 12.0));
    Game::new(3, &[(62, 0xd, 20)], data)
}

#[test]
fn the_clues_of_a_hunt_tell_how_near_they_are() {
    let g = hunt();
    let start = "local m = M[62] return m:GetMissionState(), m:GetNumNeeded(), m:GetExplorerHuntStartCreature(), \
                 m:GetExplorerHuntStartText(), m:GetExplorerHuntSprite()";
    assert_eq!(g.lua(start), "2 4 77 A map! Bag");
    // Not started: nothing of the clues.
    let clue = |i: u32| {
        format!(
            "local m = M[62] return m:GetExplorerClueStatus({i}), m:GetExplorerClueRatio({i}), \
             m:GetExplorerClueString({i}), m:GetExplorerClueType({i})"
        )
    };
    assert_eq!(g.lua(&clue(0)), "false 0  ");
    let started = |events: Vec<(&str, _)>| events.iter().any(|(name, _)| *name == "PlayerPathExplorerScavengerHuntStarted");
    let update = |progress| PathMissionUpdate { mission_id: 62, complete: false, progress, state: 0x4000_0000 };
    assert!(started(g.apply(update(0))));
    assert!(!started(g.apply(update(0b1))));
    assert_eq!(g.lua("return M[62]:GetMissionState(), M[62]:GetNumCompleted()"), "3 1");
    assert_eq!(g.lua(&clue(0)), "true 0 Clue 0 0");
    assert_eq!(g.lua(&clue(4)), "false 0  ");
    // One on units is felt from where they are, one at a place from there.
    assert_eq!(g.lua(&clue(1)), "false 0 Clue 1 1");
    g.apply(ScavengerClueUnits { clue_id: 2, unit_ids: vec![UNIT, 999] });
    assert_eq!(g.lua(&clue(1)), "false 0.800000011920929 Clue 1 1");
    g.apply(ScavengerClueLocation { world_location_id: 200, clue_id: 3 });
    assert_eq!(g.lua(&clue(2)), "false 0.25 Clue 2 2");
    g.apply(ScavengerClueUnitRemove { clue_id: 2, unit_id: UNIT });
    g.apply(ScavengerClueRemove { clue_id: 3 });
    assert_eq!(g.lua("return M[62]:GetExplorerClueRatio(1), M[62]:GetExplorerClueRatio(2)"), "0 0");
    // The three left are on the map.
    assert_eq!(g.lua("return #M[62]:GetMapLocations()"), "3");
}

#[test]
fn the_path_action_searches_for_the_nearest_dig() {
    let g = hunt();
    let search = || match &g.units.drain_requests()[..] {
        [ClientRequest::CastTableSpell(m)] => (m.proximity, m.clue_id),
        other => panic!("{other:?}"),
    };
    // Neither is anywhere yet.
    g.units.path_action(0);
    assert!(g.units.drain_requests().is_empty());
    g.apply(ScavengerClueLocation { world_location_id: 200, clue_id: 3 });
    g.apply(ScavengerClueLocation { world_location_id: 201, clue_id: 4 });
    g.units.path_action(0);
    assert_eq!(search(), (1, 4));
    g.units.set_player_position([0.0, 0.0, 5.0]);
    g.units.path_action(0);
    assert_eq!(search(), (2, 4));
    // Far from both, the shortest search, for the one whose edge is the nearer.
    g.units.set_player_position([0.0, 0.0, 60.0]);
    g.units.path_action(0);
    assert_eq!(search(), (0, 4));
}

#[test]
fn a_power_map_and_a_node_go_by_their_mission() {
    let mut data = PathData::default();
    data.power_maps.insert(30, PowerMapRow::default());
    data.explorer_areas.insert(50, vec![ExplorerNodeRow { id: 1, world_location: 300, ..Default::default() }]);
    data.world_locations.insert(300, place([0.0, 0.0, 1.0], 8.0));
    let g = Game::new(3, &[(61, 0x12, 30), (63, 15, 50)], data);
    let now = std::cell::Cell::new(0);
    let act = || {
        // Past the debounce of the last one.
        now.set(now.get() + 1000);
        g.units.action_bar_tick(Default::default(), now.get());
        g.units.path_action(0);
        g.units.drain_requests()
    };
    // The way to the node ends as it is placed, and is the explorer's arrow even there.
    assert_eq!(g.lua("return M[63]:ShowHintArrow()"), "true");
    assert_eq!(g.units.hint_arrow_views()[0].model, NavArrow::Explorer);
    let placed = ClientRequest::PathNodeActivate(PathNodeActivate { mission_id: 63, node_index: 0 });
    assert_eq!(act(), [placed]);
    assert!(g.units.hint_arrow_views().is_empty());
    g.apply(PowerMapEntered { power_map_id: 30 });
    assert_eq!(act(), [ClientRequest::PowerMapStart(PowerMapStartRequest { power_map_id: 30 })]);
}

#[test]
fn a_soldier_casts_what_the_missions_offer() {
    let g = Game::new(0, &[(61, 4, 0)], PathData::default());
    let now = std::cell::Cell::new(0);
    let act = || {
        // Past the debounce of the last one.
        now.set(now.get() + 1000);
        g.units.action_bar_tick(Default::default(), now.get());
        g.units.path_action(0);
        let failed = g.units.drain_ui_events().into_iter().filter(|e| e.name == "SpellCastFailed").count();
        let casts = g.units.drain_requests().into_iter().map(|r| match r {
            ClientRequest::CastSpell(m) => (m.spell_id, m.target_unit_id),
            other => panic!("{other:?}"),
        });
        (casts.collect::<Vec<_>>(), failed)
    };
    let offer = |spell4_id, owner_type, add| {
        g.units.apply(&AnyMessage::ContextSpellShortcut(ContextSpellShortcut { spell4_id, owner_type, owner_id: 61, add }));
        g.settle();
    };
    assert_eq!(act(), (vec![], 1), "nothing is offered");
    // A quest's alone is not the path's, and nothing is said of it.
    offer(PLAIN, 1, true);
    assert_eq!(act(), (vec![], 0));
    offer(PLAIN, 1, false);
    offer(PLAIN, 0, true);
    assert_eq!(act(), (vec![(PLAIN, PLAYER)], 0));
    // One with a target goes first.
    offer(AIMED, 0, true);
    assert_eq!(act(), (vec![(AIMED, 0)], 0));
}

#[test]
fn the_objective_key_casts_what_quests_and_challenges_offer() {
    // Input action 48 (`T`): FUN_14039b930(world, 0x1e), the owner types 1 to 4 and not the path missions'.
    let g = Game::new(0, &[(61, 4, 0)], PathData::default());
    let now = std::cell::Cell::new(0);
    let act = || {
        now.set(now.get() + 1000);
        g.units.action_bar_tick(Default::default(), now.get());
        g.units.objective_key();
        let failed = g.units.drain_ui_events().into_iter().filter(|e| e.name == "SpellCastFailed").count();
        let casts = g.units.drain_requests().into_iter().map(|r| match r {
            ClientRequest::CastSpell(m) => (m.spell_id, m.target_unit_id),
            other => panic!("{other:?}"),
        });
        (casts.collect::<Vec<_>>(), failed)
    };
    let offer = |spell4_id, owner_type, add| {
        g.units.apply(&AnyMessage::ContextSpellShortcut(ContextSpellShortcut { spell4_id, owner_type, owner_id: 61, add }));
        g.settle();
    };
    assert_eq!(act(), (vec![], 1), "nothing is offered");
    // A path mission's alone is not this key's, and nothing is said of it.
    offer(PLAIN, 0, true);
    assert_eq!(act(), (vec![], 0));
    offer(PLAIN, 0, false);
    // A quest's is.
    offer(PLAIN, 1, true);
    assert_eq!(act(), (vec![(PLAIN, PLAYER)], 0));
    // One with a target goes first, here a challenge's.
    offer(AIMED, 4, true);
    assert_eq!(act(), (vec![(AIMED, 0)], 0));
}

#[test]
fn the_path_action_places_a_near_node() {
    let mut data = PathData::default();
    let node = |id, world_location| ExplorerNodeRow { id, world_location, ..Default::default() };
    data.explorer_areas.insert(50, vec![node(1, 300), node(2, 301)]);
    data.world_locations.insert(300, place([0.0, 0.0, 100.0], 8.0));
    data.world_locations.insert(301, place([0.0, 0.0, 1.0], 8.0));
    // An Explorer places at a vista, a Settler as a scout.
    for (path, kind) in [(3, 15), (1, 0x1b)] {
        let g = Game::new(path, &[(63, kind, 50)], data.clone());
        assert_eq!(g.lua("return M[63]:GetExplorerNodeCount()"), "2");
        g.units.path_action(0);
        let placed = ClientRequest::PathNodeActivate(PathNodeActivate { mission_id: 63, node_index: 1 });
        assert_eq!(g.units.drain_requests(), [placed]);
        g.units.set_player_position([0.0, 0.0, 50.0]);
        g.units.path_action(0);
        assert!(g.units.drain_requests().is_empty());
    }
}

#[test]
fn a_door_points_at_its_entrances() {
    let mut data = PathData::default();
    data.explorer_doors.insert(9, ExplorerDoorRow { inside_zone: 5, entrances: vec![103] });
    let g = Game::new(3, &[(64, 0xc, 9)], data);
    let places = "local l = M[64]:GetMapLocations() return #l, l[1].x";
    assert_eq!(g.lua(places), "1 30");
    g.units.set_player_zone(5);
    assert_eq!(g.lua(places), "3 10");
}

#[test]
fn studies_and_surveys_list_what_they_ask() {
    let mut data = PathData::default();
    let slots = vec![("Eating".to_string(), 1), (String::new(), 0), ("Asleep".to_string(), 2)];
    data.scientist.field_studies.insert(3, slots);
    data.scientist.surveys.insert(4, vec!["Moss".to_string(), "Fern".to_string(), String::new()]);
    data.scientist.icons.insert(5, "Icon_Herb".to_string());
    data.datacube_discovery_zone.insert(6, 5);
    data.slot_locations.insert((0x14, 3), vec![(101, 0), (0, 0), (103, 0)]);
    let g = Game::new(2, &[(65, 0x14, 3), (66, 0x17, 4), (67, 2, 5), (68, 0x18, 6)], data);
    g.set(65, 0b100, 0);
    g.set(66, 0b1, 0);
    let study = "local t = M[65]:GetScientistFieldStudy() \
                 return #t, t[1].strName, t[1].bIsCompleted, t[1].eBehavior, t[2].strName, t[2].bIsCompleted, t[2].eBehavior";
    assert_eq!(g.lua(study), "2 Eating false 1 Asleep true 2");
    let survey = "local t = M[66]:GetScientistSpecimenSurvey() return #t, t[1].bIsCompleted, t[2].strName, \
                  t[2].bIsCompleted, t[1].eBehavior, M[66]:GetScientistFieldStudy()";
    assert_eq!(g.lua(survey), "2 true Fern false nil nil");
    // A scan hides its icon until it is found.
    assert_eq!(g.lua("return M[67]:GetScientistIcon() == '', M[65]:GetScientistIcon() == ''"), "true true");
    g.set(67, 0, 1);
    assert_eq!(g.lua("return M[67]:GetScientistIcon(), M[68]:GetScientistDatacubeDiscoveryZone()"), "Icon_Herb Algoroc");
    // The way to a slot, but not to one that is done or not there.
    let way = |i: i32| g.lua(&format!("return M[65]:ShowPathChecklistHintArrow({i})"));
    assert_eq!([way(1), way(3), way(0), way(9)], ["true", "false", "false", "false"]);
    assert_eq!(g.lua("return M[67]:ShowPathChecklistHintArrow(1)"), "nil");
}

#[test]
fn a_scan_tells_what_came_in() {
    let mut data = PathData::default();
    data.scientist.icons.insert(5, "Icon_Herb".to_string());
    let summary = "Look, $n(target)!".to_string();
    data.missions.insert(67, PathMissionRow { mission_type: 2, object_id: 5, episode: 8, summary, ..Default::default() });
    let g = Game::new(2, &[(67, 2, 5)], data);
    g.set(67, 0, 1);
    g.settle();
    let events = g.apply(PathMissionUpdate { mission_id: 67, complete: false, progress: 40, state: 1 });
    let (_, args) = events.into_iter().find(|(name, _)| *name == "PlayerPathScientistScanData").unwrap();
    let [EventArg::List(list)] = &args[..] else { panic!("{args:?}") };
    assert_eq!(list[0].get("nReceived"), Some(&EventArg::Int(40)));
    assert_eq!(list[0].get("nCompleted"), Some(&EventArg::Int(40)));
    assert_eq!(list[0].get("nNeeded"), Some(&EventArg::Int(100)));
    assert_eq!(list[0].get("strIcon"), Some(&EventArg::Str("Icon_Herb".into())));
    assert_eq!(list[0].get("strSummary"), Some(&EventArg::Str("Look, Me!".into())));
    // Only when it grows.
    let events = g.apply(PathMissionUpdate { mission_id: 67, complete: false, progress: 30, state: 1 });
    assert!(events.iter().all(|(name, _)| *name != "PlayerPathScientistScanData"));
}

#[test]
fn an_experiment_is_solved_here() {
    let mut data = PathData::default();
    data.scientist.experiments.insert(40, ExperimentRow { attempts: 2, patterns: vec![1, 2, 3, 4] });
    for id in 1..=4 {
        let row = PatternRow { name: format!("P{id}"), description: format!("D{id}"), icon: format!("I{id}") };
        data.scientist.patterns.insert(id, row);
    }
    let g = Game::new(2, &[(69, 0x16, 40)], data);
    let patterns = "local t = M[69]:GetScientistExperimentationInfo() \
                    return t.nAttempts, #t.arPatterns, t.arPatterns[2].idPattern, t.arPatterns[2].strIcon, \
                    M[69]:GetScientistExperimentationCurrentPatterns()";
    assert_eq!(g.lua(patterns), "2 4 2 I2 nil");
    assert!(g.units.act_on(UNIT));
    g.settle();
    let opened = g.apply(ExperimentationOpen { unit_id: UNIT, pattern: [3, 1, 3, 2] });
    assert_eq!(opened, [("InvokeScientistExperimentation", vec![EventArg::PathMission(69)])]);
    // The solution's three and one more, in any order.
    let palette = "local ids = {} for _, t in ipairs(M[69]:GetScientistExperimentationCurrentPatterns()) do \
                   ids[#ids + 1] = t.idPattern end table.sort(ids) return table.concat(ids, ',')";
    assert_eq!(g.lua(palette), "1,2,3,4");
    // The result comes before the native returns.
    g.rt.eval(
        "t",
        "Seen = {} Obj = {} function Obj:OnResult(t) Seen[#Seen + 1] = table.concat(t, '') end \
         Apollo.RegisterEventHandler('ScientistExperimentationResult', 'OnResult', Obj)",
    )
    .unwrap();
    let attempt = |code: [u32; 4]| {
        let [a, b, c, d] = code;
        g.lua(&format!(
            "M[69]:AttemptScientistExperimentation(4, {{ Choice1 = {a}, Choice2 = {b}, Choice3 = {c}, Choice4 = {d} }}) \
             return #Seen, Seen[#Seen]"
        ))
    };
    assert_eq!(attempt([3, 2, 1, 4]), "1 2110");
    // Not four: no guess. And there is still one to take, so no new solution.
    g.lua("M[69]:AttemptScientistExperimentation(3, { Choice1 = 3, Choice2 = 1, Choice3 = 3 }) M[69]:RefreshScientistExperimentation()");
    assert!(g.units.drain_requests().is_empty());
    assert_eq!(attempt([4, 4, 4, 4]), "2 0000");
    // Two attempts were all.
    assert_eq!(attempt([3, 1, 3, 2]), "2 0000");
    g.lua("M[69]:RefreshScientistExperimentation()");
    let again = ClientRequest::SetInteraction(SetInteraction { unit_id: UNIT, interaction_type: 0x1d });
    assert_eq!(g.units.drain_requests(), [again]);
    g.apply(ExperimentationOpen { unit_id: UNIT, pattern: [3, 1, 3, 2] });
    assert_eq!(attempt([3, 1, 3, 2]), "3 2222");
    let solved = ClientRequest::ExperimentationSolved(ExperimentationSolved { pattern: [3, 1, 3, 2] });
    assert_eq!(g.units.drain_requests(), [solved]);
}

#[test]
fn missions_tell_their_reward_and_place() {
    let mut data = PathData::default();
    let optional = PathMissionRow { mission_type: 9, object_id: 1, episode: 8, flags: 0x40, ..Default::default() };
    data.missions.insert(62, optional);
    data.settler_hubs.insert(11, SettlerHubRow { resource_locations: [[0; 4], [101, 102, 0, 0], [0; 4]], ..Default::default() });
    let g = Game::new(1, &[(61, 9, 0), (62, 9, 1), (63, 0x13, 11)], data);
    let reward = "local t = M[61]:GetRewardData() return #t, t[1].eType, t[1].nCount, M[61]:GetRewardXp(), #M[62]:GetRewardData()";
    assert_eq!(g.lua(reward), "1 0 3 25 0");
    assert_eq!(g.lua("return M[61]:IsOptional(), M[62]:IsOptional(), M[61]:IsInArea()"), "false true false");
    assert_eq!(g.lua("return #M[63]:GetSettlerResourceRegions(2) > 0, #M[63]:GetSettlerResourceRegions(1)"), "true 0");
    // The arrow leads to the nearest place, and says so once there.
    assert_eq!(g.lua("return M[61]:ShowHintArrow(), M[62]:ShowHintArrow()"), "true false");
    // The one that leads nowhere leaves the other's be.
    assert_eq!(g.units.hint_arrow_views().len(), 1);
    let view = g.units.hint_arrow_views()[0];
    assert_eq!(view.target, [10.0, 0.0, 0.0]);
    g.units.set_player_position([9.0, 0.0, 0.0]);
    let there = g.units.hint_arrow_views()[0];
    assert!(there.key != view.key && there.model != view.model);
    assert_eq!(g.lua("return M[61]:IsInArea()"), "true");
    g.units.hint_arrow_ended(there.key);
    assert!(g.units.hint_arrow_views().is_empty());
}

#[test]
fn missions_come_during_an_episode() {
    let mut data = PathData::default();
    let late = |episode| PathMissionRow { mission_type: 9, episode, ..Default::default() };
    data.missions.extend([(71, late(8)), (72, late(8)), (73, late(8)), (74, late(9)), (75, late(8)), (76, late(8))]);
    data.episodes.insert(9, PathEpisodeRow { path_type: 1, ..Default::default() });
    let g = Game::new(1, &[(61, 9, 0)], data);
    let record = |mission_id, group| PathMissionUnlockRecord { mission_id, reason: 1, group, ..Default::default() };
    // 61 is known already.
    let missions = vec![record(61, 0), record(71, 0), record(72, 5), record(73, 5)];
    let events = g.apply(PathMissionsUnlocked { missions });
    let names: Vec<_> = events.iter().map(|(name, _)| name.trim_start_matches("PlayerPath")).collect();
    let update = ["MissionActivate", "MissionUpdate"];
    assert_eq!(names, [&["MissionUnlocked"][..], &update, &update, &update, &["MissionUnlockedSound", "Add"]].concat());
    let both = EventArg::List(vec![EventArg::PathMission(72), EventArg::PathMission(73)]);
    assert_eq!(events.last().unwrap().1, [both, EventArg::Int(5)]);
    assert_eq!(g.lua("return M[71]:IsStarted(), M[72]:IsStarted(), M[61]:IsStarted()"), "true true true");
    // 74 is of another episode, which ends it: 75 does not come. One that is complete says so.
    let done = PathMissionUnlockRecord { mission_id: 76, complete: true, ..Default::default() };
    let events = g.apply(PathMissionsUnlocked { missions: vec![done, record(74, 0), record(75, 0)] });
    let names: Vec<_> = events.iter().map(|(name, _)| *name).collect();
    assert_eq!(names, ["PlayerPathMissionComplete", "PlayerPathMissionUpdate"]);
}

#[test]
fn a_context_spell_on_the_ground_waits_for_its_place() {
    use openstar_lua::ground_reticle::{Aimed, GroundPlace};
    let g = Game::new(0, &[(61, 4, 0)], PathData::default());
    let m = ContextSpellShortcut { spell4_id: PLACED, owner_type: 1, owner_id: 61, add: true };
    g.units.apply(&AnyMessage::ContextSpellShortcut(m));
    g.settle();
    g.units.objective_key();
    assert!(g.units.drain_requests().is_empty());
    assert_eq!(g.units.ground_reticle().map(|r| (r.of, r.spell4_id)), Some((Aimed::Context, PLACED)));
    // Too soon for the key, which leaves it armed.
    g.units.objective_key();
    assert!(g.units.drain_requests().is_empty() && g.units.ground_reticle().is_some());
    g.units.action_bar_tick(Default::default(), 1000);
    g.units.set_ground_place(Some(GroundPlace { at: [7.0, 0.0, 0.0], in_sight: true }));
    assert!(g.units.reticle_clicked());
    let sent = g.units.drain_requests();
    let [ClientRequest::CastSpell(m)] = &sent[..] else { panic!("{sent:?}") };
    assert_eq!((m.spell_id, m.target_unit_id, m.position.x), (PLACED, 0, 7.0));
    assert_eq!(g.units.ground_reticle(), None);
}
