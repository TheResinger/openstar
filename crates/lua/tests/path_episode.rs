//! The player's path episodes (0x06B5, 0x06BF), `PlayerPathLib.GetCurrentEpisode` and the `Game.PathEpisode` /
//! `Game.PathMission` objects.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, PathEpisodeSnapshot, PathInitialization, PathMissionRecord, PathMissionUpdate, PathRefresh,
    PathSetCurrentEpisode, RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit, UnitPath,
};
use openstar_lua::path_episode::{PathData, PathEpisodeRow, PathMissionRow, SettlerBoardRow};
use openstar_lua::prerequisite::{PrerequisiteEntry, PrerequisiteRow, Prerequisites};
use openstar_lua::zone::ZoneRow;
use openstar_lua::{LuaRuntime, PathEpisodeLib, PathMissionLib, PlayerPathLib, Units};

const PLAYER: u32 = 0x10;
const EXILE: u16 = 167;

fn mission(episode: u32, mission_type: u32, faction: u32, name: &str) -> PathMissionRow {
    PathMissionRow { mission_type, display_type: 5, object_id: mission_type * 10 + faction, name: name.into(), episode, faction, ..Default::default() }
}

/// Episode 8 (Settler, zone 5) with missions 33 (Exile), 34 (Dominion), 35 (either), 36 (a Scientist scan
/// checklist, type 14) and 38 (an Explorer mission, type 3); episode 9 with mission 37, which has a prerequisite;
/// episode 10 of no path (5).
fn data() -> PathData {
    let mut d = PathData::default();
    d.episodes.insert(8, PathEpisodeRow { name: "Settling In".into(), world_zone: 5, path_type: 1, ..Default::default() });
    d.episodes.insert(9, PathEpisodeRow { name: "Later".into(), world_zone: 5, path_type: 1, ..Default::default() });
    d.episodes.insert(10, PathEpisodeRow { name: "None".into(), world_zone: 5, path_type: 5, ..Default::default() });
    d.missions.insert(35, mission(8, 9, 0, "Either"));
    d.missions.insert(
        33,
        PathMissionRow {
            summary: "Build a depot, $n(target).".into(),
            unlock: "The colony needs a depot.".into(),
            ..mission(8, 9, 1, "Exile Depot")
        },
    );
    d.missions.insert(34, mission(8, 9, 2, "Dominion Depot"));
    d.missions.insert(36, PathMissionRow { summary: "Scan the plants.".into(), ..mission(8, 14, 0, "Scan It") });
    d.missions.insert(38, mission(8, 3, 0, "Explore It"));
    d.missions.insert(37, PathMissionRow { prerequisite: 77, ..mission(9, 9, 0, "Gated") });
    d
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    runtime_with(data())
}

fn runtime_with(data: PathData) -> (LuaRuntime, Rc<Units>) {
    runtime_from(data, HashMap::new())
}

fn runtime_from(data: PathData, prerequisites: Prerequisites) -> (LuaRuntime, Rc<Units>) {
    let zones = HashMap::from([(5, ZoneRow { name: "Algoroc".into(), ..ZoneRow::default() })]);
    let units = Rc::new(
        Units::new(Formulas::from_rows([])).with_path_data(data).with_world_zones(zones).with_prerequisites(prerequisites),
    );
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(PlayerPathLib).unwrap();
    rt.register(PathEpisodeLib).unwrap();
    rt.register(PathMissionLib).unwrap();
    rt.eval(
        "t",
        "require 'PlayerPathLib' require 'PathEpisode' require 'PathMission' Log = {} Obj = {} \
         function Obj:OnPlayerPathRefresh() Log[#Log + 1] = 'refresh' end \
         Apollo.RegisterEventHandler('PlayerPathRefresh', 'OnPlayerPathRefresh', Obj)",
    )
    .unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

fn log(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    let v: String = rt.lua().load("local s = table.concat(Log, ' ') Log = {} return s").eval().unwrap();
    v
}

/// An Exile player who is a Settler with Settler and Scientist unlocked.
fn player(rt: &LuaRuntime, units: &Units) {
    let m = RegisterWorldUnit {
        unit_id: PLAYER,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20 { name_18: "Tessa".into(), ..Default::default() }),
        field_d8: EXILE,
        ..Default::default()
    };
    units.apply(&AnyMessage::RegisterWorldUnit(m));
    units.set_player(Some(PLAYER));
    let m = PathInitialization { active_path: 1, path_xp: [0; 4], unlocked_paths: 0b0110, last_change_days: 0.0 };
    units.apply(&AnyMessage::PathInitialization(m));
    log(rt);
}

fn current(units: &Units, episode: u16) {
    units.apply(&AnyMessage::PathSetCurrentEpisode(PathSetCurrentEpisode { zone_id: 0, episode_id: episode }));
}

fn record(mission_id: u16, complete: bool, state: u32) -> PathMissionRecord {
    PathMissionRecord { mission_id, complete, progress: 0, state }
}

fn snapshot(units: &Units, episode: u16, missions: Vec<PathMissionRecord>) {
    units.apply(&AnyMessage::PathEpisodeSnapshot(PathEpisodeSnapshot { episode_id: episode, missions }));
}

#[test]
fn the_current_episode_is_nil_until_0x06bf_names_a_known_one() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return PlayerPathLib.GetCurrentEpisode()"), ["Nil"]);
    player(&rt, &units);
    assert_eq!(eval(&rt, "return PlayerPathLib.GetCurrentEpisode()"), ["Nil"]);
    // No such episode, and one of no path: nothing changes and nothing fires.
    current(&units, 99);
    current(&units, 10);
    assert_eq!(log(&rt), "");
    assert_eq!(eval(&rt, "return PlayerPathLib.GetCurrentEpisode()"), ["Nil"]);
    // Without a snapshot the episode is created empty: two refreshes.
    current(&units, 8);
    assert_eq!(log(&rt), "refresh refresh");
    assert_eq!(
        eval(
            &rt,
            "local e = PlayerPathLib.GetCurrentEpisode() \
             return e:GetName(), e:GetWorldZone(), e:GetPathType(), PathEpisode.is(e), PathEpisode.is({}), \
               e == PlayerPathLib.GetCurrentEpisode()"
        ),
        ["String(\"Settling In\")", "String(\"Algoroc\")", "Integer(1)", "Boolean(true)", "Boolean(false)", "Boolean(true)"]
    );
    // Selecting it again finds it stored: one refresh.
    current(&units, 8);
    assert_eq!(log(&rt), "refresh");
    // 0 clears it.
    current(&units, 0);
    assert_eq!(log(&rt), "refresh");
    assert_eq!(eval(&rt, "return PlayerPathLib.GetCurrentEpisode()"), ["Nil"]);
}

#[test]
fn get_missions_lists_the_ones_the_player_sees_in_id_order() {
    let (rt, units) = runtime();
    player(&rt, &units);
    current(&units, 8);
    // 34 is Dominion's, 38 an Explorer mission (not unlocked).
    assert_eq!(
        eval(
            &rt,
            "local ids = {} for _, m in ipairs(PlayerPathLib.GetCurrentEpisode():GetMissions()) do \
               ids[#ids + 1] = m:GetId() .. (PathMission.is(m) and '' or '?') end return table.concat(ids, ' ')"
        ),
        ["String(\"33 35 36\")"]
    );
    assert_eq!(
        eval(&rt, "local m = PlayerPathLib.GetCurrentEpisode():GetMissions()[1] return m:GetEpisode():GetName()"),
        ["String(\"Settling In\")"]
    );
}

#[test]
fn a_missions_state_comes_from_the_snapshot() {
    let (rt, units) = runtime();
    player(&rt, &units);
    snapshot(&units, 8, vec![record(33, false, 0), record(35, true, 0), record(36, false, 0)]);
    assert_eq!(log(&rt), "refresh");
    current(&units, 8);
    log(&rt);
    let ms = "local m = {} for _, x in ipairs(PlayerPathLib.GetCurrentEpisode():GetMissions()) do m[x:GetId()] = x end ";
    // 33: shown (3), 35: complete (4), 36: a scan checklist not yet revealed (1, read as 0).
    assert_eq!(
        eval(&rt, &format!("{ms} return m[33]:GetMissionState(), m[35]:GetMissionState(), m[36]:GetMissionState()")),
        ["Integer(3)", "Integer(4)", "Integer(0)"]
    );
    assert_eq!(
        eval(&rt, &format!("{ms} return m[33]:GetName(), m[33]:GetType(), m[33]:GetDisplayType(), m[33]:GetMapIcon()")),
        ["String(\"Exile Depot\")", "Integer(9)", "Integer(5)", "String(\"sprMM_SmallIconSettler\")"]
    );
    // A hidden mission shows nothing.
    assert_eq!(
        eval(&rt, &format!("{ms} return m[36]:GetName(), m[36]:GetType(), m[36]:GetDisplayType(), m[36]:GetMapIcon()")),
        ["String(\"\")", "Integer(28)", "Integer(-1)", "String(\"\")"]
    );
    // The summary (FUN_14067b9c0), with `target` the player; "" while hidden.
    assert_eq!(
        eval(&rt, &format!("{ms} return m[33]:GetSummary(), m[36]:GetSummary()")),
        ["String(\"Build a depot, Tessa.\")", "String(\"\")"]
    );
    // The unlock text (FUN_14067c550) likewise.
    assert_eq!(
        eval(&rt, &format!("{ms} return m[33]:GetUnlockString(), m[36]:GetUnlockString()")),
        ["String(\"The colony needs a depot.\")", "String(\"\")"]
    );
    // Revealed (state bit 0), the checklist is shown.
    snapshot(&units, 8, vec![record(36, false, 1)]);
    assert_eq!(eval(&rt, &format!("{ms} return m[36]:GetSummary()")), ["String(\"Scan the plants.\")"]);
    assert_eq!(eval(&rt, &format!("{ms} return m[36]:GetMissionState(), m[33]:GetMissionState()")), ["Integer(3)", "Integer(0)"]);
}

#[test]
fn a_repeated_mission_ends_the_snapshot_without_a_refresh() {
    let (rt, units) = runtime();
    player(&rt, &units);
    snapshot(&units, 8, vec![record(33, false, 0), record(33, true, 0), record(35, true, 0)]);
    assert_eq!(log(&rt), "");
    let episodes = units.path_episodes();
    assert_eq!(episodes.episodes[&8].keys().copied().collect::<Vec<_>>(), [33]);
    // An unknown episode installs nothing.
    snapshot(&units, 99, vec![record(33, false, 0)]);
    assert!(!units.path_episodes().episodes.contains_key(&99));
}

#[test]
fn a_mission_with_a_prerequisite_is_listed_when_it_passes() {
    let listed = |entry: PrerequisiteEntry| {
        let row = PrerequisiteRow { flags: 0, entries: [entry, Default::default(), Default::default()] };
        let (rt, units) = runtime_from(data(), HashMap::from([(77, row)]));
        player(&rt, &units);
        current(&units, 9);
        eval(&rt, "return #PlayerPathLib.GetCurrentEpisode():GetMissions()")
    };
    // Type 250: the base faction, as the shipped prerequisites 18 and 19 ask.
    let faction = |value| PrerequisiteEntry { kind: 250, comparison: 1, object: 0, value };
    assert_eq!(listed(faction(u32::from(EXILE))), ["Integer(1)"]);
    assert_eq!(listed(faction(166)), ["Integer(0)"]);
    // A type that is not built leaves the mission out, without an error.
    assert_eq!(listed(PrerequisiteEntry { kind: 38, comparison: 1, object: 0, value: 1 }), ["Integer(0)"]);
    // So does a prerequisite that has no row, as in the client.
    let (rt, units) = runtime();
    player(&rt, &units);
    current(&units, 9);
    assert_eq!(eval(&rt, "return #PlayerPathLib.GetCurrentEpisode():GetMissions()"), ["Integer(0)"]);
}

#[test]
fn path_refresh_clears_the_episodes() {
    let (rt, units) = runtime();
    player(&rt, &units);
    current(&units, 8);
    units.apply(&AnyMessage::PathRefresh(PathRefresh::default()));
    assert_eq!(eval(&rt, "return PlayerPathLib.GetCurrentEpisode()"), ["Nil"]);
    assert!(units.path_episodes().episodes.is_empty());
}

fn episode_ids(rt: &LuaRuntime, call: &str) -> String {
    let code = format!("local ids = {{}} for _, e in ipairs({call}) do ids[#ids + 1] = e:GetName() end return table.concat(ids, ', ')");
    rt.lua().load(code.as_str()).eval::<String>().unwrap()
}

#[test]
fn get_episodes_lists_the_current_one_and_those_under_way() {
    let (rt, units) = runtime();
    assert_eq!(episode_ids(&rt, "PlayerPathLib.GetEpisodes()"), "");
    player(&rt, &units);
    // Episode 8 holds only a hidden scan checklist (state 1): not listed.
    snapshot(&units, 8, vec![record(36, false, 0)]);
    assert_eq!(episode_ids(&rt, "PlayerPathLib.GetEpisodes()"), "");
    // Current, it is.
    current(&units, 8);
    assert_eq!(episode_ids(&rt, "PlayerPathLib.GetEpisodes()"), "Settling In");
    // Episode 9's mission is shown (3): listed after 8, in ID order.
    snapshot(&units, 9, vec![record(37, false, 0)]);
    assert_eq!(episode_ids(&rt, "PlayerPathLib.GetEpisodes()"), "Settling In, Later");
    assert_eq!(episode_ids(&rt, "PlayerPathLib.GetEpisodes(1)"), "Settling In, Later");
    // Another path, or none.
    assert_eq!(episode_ids(&rt, "PlayerPathLib.GetEpisodes(2)"), "");
    assert_eq!(episode_ids(&rt, "PlayerPathLib.GetEpisodes(4)"), "");
}

#[test]
fn is_complete_and_is_started_read_the_record() {
    let (rt, units) = runtime();
    player(&rt, &units);
    snapshot(&units, 8, vec![record(33, false, 0), record(35, true, 0), record(36, false, 0)]);
    current(&units, 8);
    assert_eq!(
        eval(
            &rt,
            "local m = {} for _, x in ipairs(PlayerPathLib.GetCurrentEpisode():GetMissions()) do m[x:GetId()] = x end \
             return m[33]:IsComplete(), m[33]:IsStarted(), m[35]:IsComplete(), m[35]:IsStarted(), m[36]:IsStarted()"
        ),
        ["Boolean(false)", "Boolean(true)", "Boolean(true)", "Boolean(false)", "Boolean(false)"]
    );
}

#[test]
fn num_completed_follows_the_mission_type() {
    // Mission 36 (type 14) reads the checklist count of its PathScientistCreatureInfo row (object 140).
    let mut d = data();
    d.scientist_creature_checklist.insert(140, 4);
    // Mission 39 (Settler, type 0x19) counts its progress bits; 40 (type 0x13) is the progress itself.
    d.missions.insert(39, mission(8, 0x19, 0, "Count Bits"));
    d.missions.insert(40, mission(8, 0x13, 0, "Raw Count"));
    let (rt, units) = runtime_with(d);
    player(&rt, &units);
    let rec = |id, complete, progress, state| PathMissionRecord { mission_id: id, complete, progress, state };
    // 39: the progress bits counted; 40: the progress; 36 (type 14): bits * 100 / 4; 33 (type 9): 0.
    snapshot(
        &units,
        8,
        vec![rec(39, false, 0b1011, 0), rec(40, false, 7, 0), rec(36, false, 0b11, 1), rec(33, false, 5, 0)],
    );
    current(&units, 8);
    let ms = "local m = {} for _, x in ipairs(PlayerPathLib.GetCurrentEpisode():GetMissions()) do m[x:GetId()] = x end ";
    assert_eq!(
        eval(
            &rt,
            &format!(
                "{ms} return m[39]:GetNumCompleted(), m[40]:GetNumCompleted(), m[36]:GetNumCompleted(), \
                 m[33]:GetNumCompleted()"
            )
        ),
        ["Integer(3)", "Integer(7)", "Integer(50)", "Integer(0)"]
    );
    // A complete scan checklist is 100; a hidden one (state below 2) is 0.
    snapshot(&units, 8, vec![rec(36, true, 0, 0)]);
    assert_eq!(eval(&rt, &format!("{ms} return m[36]:GetNumCompleted()")), ["Integer(100)"]);
    snapshot(&units, 8, vec![rec(36, false, 0b11, 0)]);
    assert_eq!(eval(&rt, &format!("{ms} return m[36]:GetNumCompleted()")), ["Integer(0)"]);
}

#[test]
fn num_needed_reads_the_objective_table() {
    // Mission 39 (type 0x19) needs its PathSettlerMayor count, 40 (type 0x13) its hub's; 36 (type 14) is a
    // percentage, so 100; 33 (type 9) has no objective table.
    let mut d = data();
    d.missions.insert(39, mission(8, 0x19, 0, "Mayor"));
    d.missions.insert(40, mission(8, 0x13, 0, "Hub"));
    d.needed.insert((0x19, 0x19 * 10), 5);
    d.needed.insert((0x13, 0x13 * 10), 12);
    let (rt, units) = runtime_with(d);
    player(&rt, &units);
    let rec = |id, state| PathMissionRecord { mission_id: id, complete: false, progress: 0, state };
    snapshot(&units, 8, vec![rec(39, 0), rec(40, 0), rec(36, 1), rec(33, 0)]);
    current(&units, 8);
    let ms = "local m = {} for _, x in ipairs(PlayerPathLib.GetCurrentEpisode():GetMissions()) do m[x:GetId()] = x end ";
    assert_eq!(
        eval(
            &rt,
            &format!(
                "{ms} return m[39]:GetNumNeeded(), m[40]:GetNumNeeded(), m[36]:GetNumNeeded(), m[33]:GetNumNeeded()"
            )
        ),
        ["Integer(5)", "Integer(12)", "Integer(100)", "Integer(0)"]
    );
    // A hidden scan (state below 2) needs 0.
    snapshot(&units, 8, vec![rec(36, 0)]);
    assert_eq!(eval(&rt, &format!("{ms} return m[36]:GetNumNeeded()")), ["Integer(0)"]);
}

#[test]
fn sub_type_reads_the_objective_row() {
    // Mission 36 (type 14) reads its PathScientistCreatureInfo row (object 140); 33 (type 9) has none, so -1.
    let mut d = data();
    d.scientist_creature_type.insert(140, 3);
    let (rt, units) = runtime_with(d);
    player(&rt, &units);
    let rec = |id, state| PathMissionRecord { mission_id: id, complete: false, progress: 0, state };
    snapshot(&units, 8, vec![rec(36, 1), rec(33, 0)]);
    current(&units, 8);
    let ms = "local m = {} for _, x in ipairs(PlayerPathLib.GetCurrentEpisode():GetMissions()) do m[x:GetId()] = x end ";
    assert_eq!(
        eval(&rt, &format!("{ms} return m[36]:GetSubType(), m[33]:GetSubType()")),
        ["Integer(3)", "Integer(-1)"]
    );
}

#[test]
fn distance_is_to_the_nearest_location_in_the_world() {
    use openstar_lua::path_episode::WorldLocation;
    use openstar_lua::{GameInfo, GameLib};
    let loc = |x: f32, z: f32, radius: f32, world: u32, phases: u32| WorldLocation {
        radius,
        position: [x, 0.0, z],
        world,
        phases,
        ..Default::default()
    };
    let mut d = data();
    // 501 is 10 m east with a 2 m radius, 502 30 m north; 503 is in another world, 504 in another phase.
    d.world_locations.insert(501, loc(10.0, 0.0, 2.0, 7, 1));
    d.world_locations.insert(502, loc(0.0, 30.0, 0.0, 7, 3));
    d.world_locations.insert(503, loc(1.0, 0.0, 0.0, 8, 1));
    d.world_locations.insert(504, loc(1.0, 0.0, 0.0, 7, 2));
    // 41 (type 9) points at all four; 42 (type 4) at its first until started, then the other three; 43 (type
    // 0x19, a mayor) at its nearest open slot; 44 has only other-world locations; 45 (type 3) has no area; 46 (a
    // quest direction the table lacks) has no location.
    d.missions.insert(41, PathMissionRow { world_locations: [503, 502, 504, 501], ..mission(8, 9, 0, "All") });
    d.missions.insert(42, PathMissionRow { world_locations: [502, 501, 503, 0], ..mission(8, 4, 0, "First") });
    d.missions.insert(43, mission(8, 0x19, 0, "Mayor"));
    d.slot_locations.insert((0x19, 0x19 * 10), vec![(502, 0), (501, 0)]);
    d.missions.insert(44, PathMissionRow { world_locations: [503, 0, 0, 0], ..mission(8, 0x13, 0, "Away") });
    d.missions.insert(45, PathMissionRow { world_locations: [501, 0, 0, 0], ..mission(8, 3, 1, "Area") });
    d.missions.insert(46, PathMissionRow { quest_direction: 12, ..mission(8, 0x16, 0, "Directed") });
    let (mut rt, units) = runtime_with(d);
    let info = Rc::new(GameInfo::default());
    info.world_id.set(7);
    rt.register(GameLib::new(Rc::clone(&info))).unwrap();
    player(&rt, &units);
    units.set_player_position([0.0, 0.0, 0.0]);
    // Every path unlocked, for the Soldier and Explorer missions.
    let m = PathInitialization { active_path: 1, path_xp: [0; 4], unlocked_paths: 0b1111, last_change_days: 0.0 };
    units.apply(&AnyMessage::PathInitialization(m));
    let rec = |id, complete, progress, state| PathMissionRecord { mission_id: id, complete, progress, state };
    snapshot(
        &units,
        8,
        vec![
            rec(41, false, 0, 0),
            rec(42, false, 0, 0),
            rec(43, false, 0, 0),
            rec(44, false, 0, 0),
            rec(45, false, 0, 0),
            rec(46, false, 0, 0),
            rec(36, false, 0, 0),
            rec(35, true, 0, 0),
        ],
    );
    current(&units, 8);
    let ms = "local m = {} for _, x in ipairs(PlayerPathLib.GetCurrentEpisode():GetMissions()) do m[x:GetId()] = x end ";
    let max = format!("Number({})", f64::from(f32::MAX));
    // 41: 501 is 10 m off less its 2 m radius; 42: its first, 502; 43: of its two open slots 501 is nearer.
    assert_eq!(
        eval(&rt, &format!("{ms} return m[41]:GetDistance(), m[42]:GetDistance(), m[43]:GetDistance()")),
        ["Integer(8)", "Integer(30)", "Integer(8)"]
    );
    // 44: no location in this world; 36: a hidden scan (state 1); 35: complete.
    assert_eq!(eval(&rt, &format!("{ms} return m[44]:GetDistance(), m[36]:GetDistance(), m[35]:GetDistance()")), [max.clone(), max.clone(), max]);
    // Started (state bit 0), 42 points at the other three: 501. The mayor's slot 1 done, 43 points at 502.
    snapshot(&units, 8, vec![rec(42, false, 0, 1), rec(43, false, 0b10, 0)]);
    assert_eq!(
        eval(&rt, &format!("{ms} return m[42]:GetDistance(), m[43]:GetDistance()")),
        ["Integer(8)", "Integer(30)"]
    );
    // From elsewhere the nearest changes.
    units.set_player_position([0.0, 0.0, 25.0]);
    snapshot(&units, 8, vec![rec(41, false, 0, 0)]);
    assert_eq!(eval(&rt, &format!("{ms} return m[41]:GetDistance()")), ["Integer(5)"]);
    snapshot(&units, 8, vec![rec(45, false, 0, 0), rec(46, false, 0, 0)]);
    // 45's area (`objectId` 31) is not in the explorer node manager: no next node.
    assert_eq!(eval(&rt, &format!("{ms} return m[45]:GetDistance()")), [format!("Number({})", f64::from(f32::MAX))]);
    // 46's quest direction 12 is not in the table, so it has no say; its own locations are all 0.
    assert_eq!(eval(&rt, &format!("{ms} return m[46]:GetDistance()")), [format!("Number({})", f64::from(f32::MAX))]);
}

#[test]
fn only_a_holdout_has_a_soldier_holdout() {
    let (rt, units) = runtime();
    player(&rt, &units);
    snapshot(&units, 8, vec![record(33, false, 0)]);
    current(&units, 8);
    // 33 is a Settler mission (type 9): nil; 35 has no record: nil.
    assert_eq!(
        eval(
            &rt,
            "local m = {} for _, x in ipairs(PlayerPathLib.GetCurrentEpisode():GetMissions()) do m[x:GetId()] = x end \
             return m[33]:GetSoldierHoldout(), m[35]:GetSoldierHoldout()"
        ),
        ["Nil", "Nil"]
    );
}

#[test]
fn get_spell_is_the_mission_s_context_shortcut() {
    use openstar_lua::openstar_wire::ContextSpellShortcut;
    let (mut rt, units) = runtime();
    rt.register(openstar_lua::GameLib::new(Rc::default())).unwrap();
    player(&rt, &units);
    // 36 is a scan checklist: hidden (state 1) until its state bit 0 is set.
    snapshot(&units, 8, vec![record(33, false, 0), record(36, false, 0)]);
    current(&units, 8);
    let shortcut = |owner_type: u8, owner_id: u32, spell4_id: u32, add: bool| {
        let m = ContextSpellShortcut { spell4_id, owner_type, owner_id, add };
        units.apply(&AnyMessage::ContextSpellShortcut(m));
    };
    let spells = "require 'GameLib' local m = {} for _, x in ipairs(PlayerPathLib.GetCurrentEpisode():GetMissions()) do m[x:GetId()] = x end \
                  local out = {} for _, id in ipairs({33, 35, 36}) do local s = m[id]:GetSpell() \
                  local n = s and '?' or '-' \
                  for _, spell in ipairs({4321, 4322, 4323}) do if s == GameLib.GetSpell(spell) then n = spell end end \
                  out[#out + 1] = n end return table.concat(out, ' ')";
    assert_eq!(eval(&rt, spells), ["String(\"- - -\")"]);
    // A quest's shortcut with the same ID is not the mission's; 35 has no record.
    shortcut(1, 33, 100, true);
    shortcut(0, 33, 4321, true);
    shortcut(0, 35, 4322, true);
    shortcut(0, 36, 4323, true);
    assert_eq!(eval(&rt, spells), ["String(\"4321 - -\")"]);
    snapshot(&units, 8, vec![record(36, false, 1)]);
    assert_eq!(eval(&rt, spells), ["String(\"- - 4323\")"]);
    shortcut(0, 36, 4323, false);
    assert_eq!(eval(&rt, spells), ["String(\"- - -\")"]);
}

#[test]
fn map_regions_are_the_hexes_around_the_shown_locations() {
    use openstar_lua::path_episode::WorldLocation;
    use openstar_lua::{GameInfo, GameLib};
    // The centre of hex (683, 591): column 683 * 1.5 * 32, half-row (683 % 2 + 2 * 591) * 32 * 0.8660254.
    let (x, z) = (683.0 * 48.0 - 32768.0, 1183.0f32 * 32.0 * 0.866_025_4 - 32768.0);
    let loc = |radius: f32, world: u32| WorldLocation { radius, position: [x, 5.0, z], world, phases: 1, zone: 0, max_vertical: 0.0 };
    let mut d = data();
    d.world_locations.insert(501, loc(1.0, 7));
    d.world_locations.insert(502, loc(60.0, 7));
    d.world_locations.insert(503, loc(1.0, 8));
    // 51 is a scan (type 2): its locations show once the record's state bit 0 is set.
    d.missions.insert(51, PathMissionRow { world_locations: [501, 503, 0, 502], ..mission(8, 2, 0, "Scan") });
    let (mut rt, units) = runtime_with(d);
    let info = Rc::new(GameInfo::default());
    info.world_id.set(7);
    rt.register(GameLib::new(Rc::clone(&info))).unwrap();
    player(&rt, &units);
    snapshot(&units, 8, vec![record(51, false, 0)]);
    current(&units, 8);
    let get = "local m for _, x in ipairs(PlayerPathLib.GetCurrentEpisode():GetMissions()) do if x:GetId() == 51 then m = x end end \
               local r = m:GetMapRegions() local out = { #r } \
               for _, g in ipairs(r) do local h = {} for _, v in ipairs(g.tHexes) do h[#h + 1] = v.x .. ',' .. v.y end \
               out[#out + 1] = table.concat(h, ' ') .. ' @' .. g.tIndicator.y .. ' ' .. tostring(Vector3.Is(g.tIndicator)) end \
               return table.concat(out, ' | ')";
    assert_eq!(eval(&rt, get), ["String(\"0\")"]);
    snapshot(&units, 8, vec![record(51, false, 1)]);
    // 503 is in another world. 502's 60 m reach takes the six neighbours (55.4 m off), by row then column.
    assert_eq!(
        eval(&rt, get),
        ["String(\"2 | 683,591 @5 true | 683,590 682,591 683,591 684,591 682,592 683,592 684,592 @5 true\")"]
    );
    snapshot(&units, 8, vec![record(51, true, 1)]);
    assert_eq!(eval(&rt, get), ["String(\"0\")"]);
}

#[test]
fn an_episodes_completed_count_is_its_complete_records() {
    let (rt, units) = runtime();
    player(&rt, &units);
    // Held with no records yet: 0.
    current(&units, 8);
    snapshot(&units, 9, vec![record(37, true, 4)]);
    log(&rt);
    assert_eq!(eval(&rt, "return PlayerPathLib.GetCurrentEpisode():GetNumCompleted()"), ["Integer(0)"]);
    // Every complete record counts, whether the player sees the mission (34 is Dominion's) or not.
    snapshot(&units, 8, vec![record(33, true, 4), record(34, true, 4), record(35, false, 3)]);
    log(&rt);
    assert_eq!(eval(&rt, "return PlayerPathLib.GetCurrentEpisode():GetNumCompleted()"), ["Integer(2)"]);
}

#[test]
fn datacube_discovery_points_at_the_zone_s_open_datacubes() {
    use openstar_lua::datacube::{DatacubeRow, DatacubeTables};
    use openstar_lua::openstar_wire::ZoneCompletionUpdate;
    use openstar_lua::path_episode::WorldLocation;
    use openstar_lua::{GameInfo, GameLib};
    let loc = |x: f32, z: f32| WorldLocation { position: [x, 0.0, z], world: 7, phases: 1, ..Default::default() };
    let mut d = data();
    d.world_locations.insert(501, loc(10.0, 0.0));
    d.world_locations.insert(502, loc(0.0, 30.0));
    // Mission 50 (type 0x18, object 240) and 51 (type 0x10 with a discovery row, object 160): zone 40.
    d.missions.insert(50, mission(8, 0x18, 0, "Discovery"));
    d.missions.insert(51, mission(8, 0x10, 0, "Cartography"));
    d.datacube_discovery_zone.insert(240, 40);
    d.datacube_discovery_zone.insert(160, 40);
    // Zone 40's datacubes: 1 (Exile, at 501), 2 (both, at 502), 3 (Dominion) and 4 (a chronicle), which the
    // Exile player's map leaves out.
    let cube = |kind, faction, world_location| DatacubeRow { kind, faction, zone: 40, world_location, ..Default::default() };
    let mut t = DatacubeTables::default();
    t.datacubes.insert(1, cube(0, 1, 501));
    t.datacubes.insert(2, cube(0, 0, 502));
    t.datacubes.insert(3, cube(0, 2, 501));
    t.datacubes.insert(4, cube(1, 0, 501));
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_path_data(d)
            .with_world_zones(HashMap::from([(5, ZoneRow { name: "Algoroc".into(), ..ZoneRow::default() })]))
            .with_datacube_tables(t),
    );
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(PlayerPathLib).unwrap();
    rt.register(PathEpisodeLib).unwrap();
    rt.register(PathMissionLib).unwrap();
    let info = Rc::new(GameInfo::default());
    info.world_id.set(7);
    rt.register(GameLib::new(Rc::clone(&info))).unwrap();
    rt.eval("t", "require 'PlayerPathLib' require 'PathEpisode' require 'PathMission' Log = {}").unwrap();
    player(&rt, &units);
    units.set_player_position([0.0, 0.0, 0.0]);
    let m = PathInitialization { active_path: 2, path_xp: [0; 4], unlocked_paths: 0b1111, last_change_days: 0.0 };
    units.apply(&AnyMessage::PathInitialization(m));
    let rec = |id, complete, progress| PathMissionRecord { mission_id: id, complete, progress, state: 0 };
    snapshot(&units, 8, vec![rec(50, false, 1), rec(51, false, 0)]);
    current(&units, 8);
    let ms = "local m = {} for _, x in ipairs(PlayerPathLib.GetCurrentEpisode():GetMissions()) do m[x:GetId()] = x end ";
    // The two datacubes the faction sees; 1 at 501 is the nearer, 10 m off.
    assert_eq!(
        eval(&rt, &format!("{ms} return m[50]:GetNumNeeded(), m[50]:GetNumCompleted(), m[50]:GetDistance(), m[51]:GetDistance()")),
        ["Integer(2)", "Integer(1)", "Integer(10)", "Integer(10)"]
    );
    // Once 1 is collected, 502 is left.
    units.apply(&AnyMessage::ZoneCompletionUpdate(ZoneCompletionUpdate { datacube_id: 1, progress_bitmask: 1 }));
    assert_eq!(eval(&rt, &format!("{ms} return m[50]:GetDistance()")), ["Integer(30)"]);
    // Cartography with no exploration of map zone 160 is 0, and 100 once complete.
    assert_eq!(eval(&rt, &format!("{ms} return m[51]:GetNumCompleted(), m[51]:GetNumNeeded()")), ["Integer(0)", "Integer(100)"]);
    snapshot(&units, 8, vec![rec(51, true, 0)]);
    assert_eq!(eval(&rt, &format!("{ms} return m[51]:GetNumCompleted()")), ["Integer(100)"]);
}

/// Logs the path events with their mission's or episode's id, and the tutorials.
const PATH_LOG: &str = "local function on(name) Obj['On' .. name] = function(_, a) \
       Log[#Log + 1] = name:gsub('PlayerPath', '') .. (type(a) == 'userdata' and a.GetId and ':' .. a:GetId() or '') end \
     Apollo.RegisterEventHandler(name, 'On' .. name, Obj) end \
     for _, n in ipairs({'Activate', 'Advanced', 'Complete', 'CompleteSound', 'Deactivate', 'Unlocked', 'Update'}) do \
       on('PlayerPathMission' .. n) end \
     on('PlayerPathRewardAvailable')";

fn update(units: &Units, mission_id: u16, complete: bool, progress: u32, state: u32) {
    units.apply(&AnyMessage::PathMissionUpdate(PathMissionUpdate { mission_id, complete, progress, state }));
}

#[test]
fn a_mission_update_changes_the_held_mission_and_tells_the_addons() {
    let (rt, units) = runtime();
    player(&rt, &units);
    rt.eval("t", PATH_LOG).unwrap();
    // Without a record there is nothing to update.
    update(&units, 35, false, 1, 0);
    assert_eq!(log(&rt), "");
    snapshot(&units, 8, vec![record(33, false, 0), record(35, false, 0), record(36, false, 0)]);
    // In an episode that is not current: no mission is active.
    update(&units, 35, false, 1, 0);
    assert_eq!(log(&rt), "refresh MissionUpdate:35 MissionAdvanced:35 MissionUpdate:35");
    current(&units, 8);
    assert_eq!(log(&rt), "MissionActivate:33 MissionActivate:35 MissionActivate:36 refresh");
    // The same values again.
    update(&units, 35, false, 1, 0);
    assert_eq!(log(&rt), "");
    // A scan's progress shows at once.
    update(&units, 36, false, 0, 1);
    assert_eq!(log(&rt), "MissionUpdate:36 MissionUnlocked:36 MissionUpdate:36");
    update(&units, 36, false, 3, 1);
    assert_eq!(log(&rt), "MissionUpdate:36 MissionAdvanced:36 MissionUpdate:36");
    // Completion, then a change to a complete mission.
    update(&units, 35, true, 2, 0);
    assert_eq!(log(&rt), "MissionComplete:35 MissionDeactivate:35 MissionCompleteSound:35 MissionUpdate:35");
    update(&units, 35, true, 3, 0);
    assert_eq!(log(&rt), "MissionUpdate:35 MissionAdvanced:35");
    // Leaving the episode puts the others to rest.
    current(&units, 0);
    assert_eq!(log(&rt), "MissionDeactivate:33 MissionDeactivate:36 refresh");
}

#[test]
fn the_last_mission_makes_the_episodes_reward_available() {
    let mut d = data();
    for m in [34, 36, 38] {
        d.missions.remove(&m);
    }
    let (rt, units) = runtime_with(d);
    player(&rt, &units);
    units.apply(&AnyMessage::UnitPath(UnitPath { unit_id: PLAYER, path: 1 }));
    rt.eval("t", PATH_LOG).unwrap();
    snapshot(&units, 8, vec![record(33, true, 0), record(35, false, 0)]);
    log(&rt);
    let complete = "return PlayerPathLib.GetEpisodes()[1]:IsComplete()";
    assert_eq!(eval(&rt, complete), ["Boolean(false)"]);
    update(&units, 35, true, 0, 0);
    assert_eq!(log(&rt), "MissionComplete:35 RewardAvailable MissionUpdate:35");
    assert_eq!(eval(&rt, complete), ["Boolean(true)"]);
}

#[test]
fn an_episodes_and_a_missions_texts_know_the_player() {
    let mut d = data();
    d.episodes.get_mut(&8).unwrap().summary = "Go, $n(target)!".into();
    d.missions.get_mut(&35).unwrap().completed = "Well done, $1n.".into();
    let (rt, units) = runtime_with(d);
    player(&rt, &units);
    snapshot(&units, 8, vec![record(33, false, 0), record(35, true, 0)]);
    current(&units, 8);
    let code = "local e = PlayerPathLib.GetCurrentEpisode() local m = e:GetMissions() \
        return e:GetSummary(), m[2]:GetCompletedString(), m[1]:GetSettlerMayorInfo(), m[1]:GetSettlerSheriffInfo()";
    assert_eq!(eval(&rt, code), ["String(\"Go, Tessa!\")", "String(\"Well done, Tessa.\")", "Nil", "Nil"]);
}

#[test]
fn a_settlers_boards_list_their_slots_and_title() {
    let mut d = data();
    d.missions.insert(41, PathMissionRow { mission_type: 0x19, object_id: 3, ..mission(8, 9, 0, "Mayor") });
    d.missions.insert(42, PathMissionRow { mission_type: 0x1a, object_id: 3, ..mission(8, 9, 0, "Sheriff") });
    let texts = |a: &str, c: &str| {
        let mut t: [String; 8] = Default::default();
        (t[0], t[2]) = (a.into(), c.into());
        t
    };
    d.settler_boards.insert((0x19, 3), SettlerBoardRow { texts: texts("Well", "Barn"), title: 7, ..Default::default() });
    d.settler_boards.insert((0x1a, 3), SettlerBoardRow { texts: texts("Rob", "Bob"), title: 8, ..Default::default() });
    let (rt, units) = runtime_with(d);
    player(&rt, &units);
    let slots = |mission_id| PathMissionRecord { mission_id, complete: false, progress: 0b100, state: 0 };
    snapshot(&units, 8, vec![slots(41), slots(42)]);
    let code = "local r = {} for _, m in ipairs(PlayerPathLib.GetEpisodes()[1]:GetMissions()) do \
          for _, t in ipairs({m:GetSettlerMayorInfo() or false, m:GetSettlerSheriffInfo() or false}) do if t then \
            local s = '' for _, e in ipairs(t) do s = s .. e.strDescription .. (e.bIsComplete and '+ ' or '- ') end \
            r[#r + 1] = #t .. ' ' .. s .. type(t.titleReward) .. ' ' .. type(t.arTitles) end end end \
        return table.concat(r, '|')";
    // Not before the episode is current, when its missions become active.
    assert_eq!(eval(&rt, code), ["String(\"\")"]);
    current(&units, 8);
    assert_eq!(eval(&rt, code), ["String(\"2 Well- Barn+ userdata nil|8 Rob- - Bob+ - - - - - nil userdata\")"]);
}
