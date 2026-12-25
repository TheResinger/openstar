//! The explorer node engine (`spec/rules/paths.md` §3.1): `PathMission:GetExplorerNodeInfo` /
//! `GetSettlerScoutInfo` and the node missions' locations, `PlayerPathLib.GetPathChangeCooldown`, and the pet
//! customization records (0x012E, 0x012F) behind `PlayerPathLib.GetScannerName`.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{
    AnyMessage, PathEpisodeSnapshot, PathInitialization, PathMissionRecord, PathSetCurrentEpisode,
    PetCustomizationRecord, PetCustomizationSnapshot, PetCustomizationUpdate, RegisterUnitKind20,
    RegisterUnitKindBody, RegisterWorldUnit,
};
use openstar_lua::openstar_wire::{RegisterUnitEntries88, RegisterUnitEntries88Body, RegisterUnitEntries88Tag0};
use openstar_lua::path_episode::{
    node_ratio, ExplorerNodeRow, PathData, PathEpisodeRow, PathMissionRow, WorldLocation, SCOUT_PLACE_TEXT,
};
use openstar_lua::wall_clock::{CivilTime, WallClock};
use openstar_lua::{GameInfo, GameLib, LuaRuntime, PathEpisodeLib, PathMissionLib, PlayerPathLib, Units};

const PLAYER: u32 = 0x10;
const WORLD: u32 = 7;

/// A 0x0262 stat list of full health: a unit registered with none is dead.
fn alive() -> Vec<RegisterUnitEntries88> {
    vec![RegisterUnitEntries88 { stat: 0, body: RegisterUnitEntries88Body::Tag0(RegisterUnitEntries88Tag0 { value_0: 100 }) }]
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

fn loc(position: [f32; 3], radius: f32, world: u32) -> WorldLocation {
    WorldLocation { radius, position, world, phases: 1, zone: 0, max_vertical: 0.0 }
}

fn node(id: u32, world_location: u32, button: Option<&str>) -> ExplorerNodeRow {
    ExplorerNodeRow { id, world_location, spline: 0, quest_direction: 0, settler_button: button.map(String::from) }
}

/// Episode 8 (Explorer) with mission 61 (Area, type 3, area 30), 62 (Vista, type 15, area 150), 63 (Settler Scout,
/// type 27, area 270) and 64 (a Settler hub, type 19). Area 30 has nodes 5 (601, 10 m east, radius 8), 7 (602,
/// 40 m north) and 9 (no `WorldLocation2` row). Area 150's nodes stand on a hex centre, in this world and another.
/// Area 270's first node has its own button text, the second none.
fn data() -> PathData {
    let mut d = PathData::default();
    d.episodes.insert(8, PathEpisodeRow { name: "Outback".into(), path_type: 3, ..Default::default() });
    let mission = |mission_type: u32, object_id: u32| PathMissionRow {
        mission_type,
        object_id,
        episode: 8,
        name: format!("Type {mission_type}"),
        ..Default::default()
    };
    d.missions.insert(61, mission(3, 30));
    d.missions.insert(62, mission(15, 150));
    d.missions.insert(63, mission(27, 270));
    d.missions.insert(64, mission(19, 30));
    d.world_locations.insert(601, loc([10.0, 0.0, 0.0], 8.0, WORLD));
    d.world_locations.insert(602, loc([0.0, 0.0, 40.0], 8.0, WORLD));
    // The centre of hex (683, 591), as in `path_episode.rs`'s map region test.
    let (x, z) = (683.0 * 48.0 - 32768.0, 1183.0f32 * 32.0 * 0.866_025_4 - 32768.0);
    d.world_locations.insert(611, loc([x, 5.0, z], 1.0, WORLD));
    d.world_locations.insert(612, loc([x, 5.0, z], 1.0, WORLD + 1));
    d.world_locations.insert(621, loc([0.0, 0.0, 100.0], 4.0, WORLD));
    d.world_locations.insert(622, loc([0.0, 0.0, -100.0], 4.0, WORLD));
    // Listed out of ID order: the area keeps its nodes by ID.
    d.explorer_areas.insert(30, vec![node(5, 601, None), node(7, 602, None), node(9, 999, None)]);
    d.explorer_areas.insert(150, vec![node(1, 611, None), node(2, 612, None)]);
    d.explorer_areas.insert(270, vec![node(3, 621, Some("Survey")), node(4, 622, None)]);
    d
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    runtime_with(Formulas::from_rows([]), data())
}

fn runtime_with(formulas: Formulas, data: PathData) -> (LuaRuntime, Rc<Units>) {
    let texts = HashMap::from([(SCOUT_PLACE_TEXT, "Place".to_string())]);
    let units = Rc::new(Units::new(formulas).with_path_data(data).with_ui_texts(texts));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    let info = Rc::new(GameInfo::default());
    info.world_id.set(WORLD);
    rt.register(GameLib::new(Rc::clone(&info))).unwrap();
    rt.register(PlayerPathLib).unwrap();
    rt.register(PathEpisodeLib).unwrap();
    rt.register(PathMissionLib).unwrap();
    rt.eval("t", "require 'PlayerPathLib' require 'PathEpisode' require 'PathMission'").unwrap();
    let m = RegisterWorldUnit {
        unit_id: PLAYER,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        entries_88: alive(),
        ..Default::default()
    };
    units.apply(&AnyMessage::RegisterWorldUnit(m));
    units.set_player(Some(PLAYER));
    let m = PathInitialization { active_path: 3, path_xp: [0; 4], unlocked_paths: 0b1111, last_change_days: -1.0 };
    units.apply(&AnyMessage::PathInitialization(m));
    units.set_player_position([0.0, 0.0, 0.0]);
    records(&units, &[(61, false, 0), (62, false, 0), (63, false, 0), (64, false, 0)]);
    units.apply(&AnyMessage::PathSetCurrentEpisode(PathSetCurrentEpisode { zone_id: 0, episode_id: 8 }));
    (rt, units)
}

fn records(units: &Units, list: &[(u16, bool, u32)]) {
    let missions = list
        .iter()
        .map(|&(mission_id, complete, progress)| PathMissionRecord { mission_id, complete, progress, state: 0 })
        .collect();
    units.apply(&AnyMessage::PathEpisodeSnapshot(PathEpisodeSnapshot { episode_id: 8, missions }));
}

/// Binds `m` to the current episode's missions by ID.
const MISSIONS: &str =
    "local m = {} for _, x in ipairs(PlayerPathLib.GetCurrentEpisode():GetMissions()) do m[x:GetId()] = x end ";

/// `GetExplorerNodeInfo` of mission `id` as `bCanPlace ratio bIsCompleted nMaxStates` (ratio to 4 places), or `nil`.
fn node_info(rt: &LuaRuntime, id: u32) -> String {
    let code = format!(
        "{MISSIONS} local t = m[{id}]:GetExplorerNodeInfo() if t == nil then return 'nil' end \
         return tostring(t.bCanPlace) .. ' ' .. string.format('%.4f', t.fRatio) .. ' ' .. tostring(t.bIsCompleted) \
         .. ' ' .. tostring(t.nMaxStates)"
    );
    eval(rt, &code).join("")
}

#[test]
fn the_ratio_follows_fun_140720b10() {
    let l = loc([0.0, 0.0, 0.0], 8.0, WORLD);
    assert_eq!(node_ratio(None, [0.0; 3]), (false, 0.0));
    // On the spot: 1, placeable.
    assert_eq!(node_ratio(Some(&l), [0.001, 0.0, 0.0]), (true, 1.0));
    // 2 m off a radius of 8: 0.75, the threshold, placeable; 3 m off: 0.625, not.
    assert_eq!(node_ratio(Some(&l), [2.0, 0.0, 0.0]), (true, 0.75));
    assert_eq!(node_ratio(Some(&l), [3.0, 0.0, 0.0]), (false, 0.625));
    // Outside the radius but within R²: negative.
    assert_eq!(node_ratio(Some(&l), [10.0, 0.0, 0.0]), (false, -0.25));
    // At R² or more (d² >= R⁴): 0.
    assert_eq!(node_ratio(Some(&l), [64.0, 0.0, 0.0]), (false, 0.0));
}

#[test]
fn explorer_node_info_is_the_next_nodes_ratio() {
    let (rt, units) = runtime();
    // 10 m from node 5 (radius 8): -0.25 / 0.75.
    assert_eq!(node_info(&rt, 61), "String(\"false -0.3333 false 0\")");
    // 1 m off: 0.875 / 0.75, placeable.
    units.set_player_position([9.0, 0.0, 0.0]);
    assert_eq!(node_info(&rt, 61), "String(\"true 1.1667 false 4\")");
    // On it.
    units.set_player_position([10.0, 0.0, 0.0]);
    assert_eq!(node_info(&rt, 61), "String(\"true 1.3333 false 5\")");
    // Node 5 placed (bit 0): node 7 is next, 40 m off: 1 - 40 / 8.
    records(&units, &[(61, false, 0b1)]);
    units.set_player_position([0.0, 0.0, 0.0]);
    assert_eq!(node_info(&rt, 61), "String(\"false -5.3333 false 0\")");
    units.set_player_position([0.0, 0.0, 36.0]);
    assert_eq!(node_info(&rt, 61), "String(\"false 0.6667 false 3\")");
    // Both placed: node 9 has no location, so there is no next node.
    records(&units, &[(61, false, 0b11)]);
    assert_eq!(node_info(&rt, 61), "String(\"nil\")");
    // Complete: nil.
    records(&units, &[(61, true, 0)]);
    assert_eq!(node_info(&rt, 61), "String(\"nil\")");
    // A settler hub (type 19) has no node info, and a scout (27) has.
    assert_eq!(node_info(&rt, 64), "String(\"nil\")");
    records(&units, &[(63, false, 0)]);
    assert_eq!(node_info(&rt, 63), "String(\"false 0.0000 false 0\")");
}

#[test]
fn the_nearest_node_wins_and_placed_nodes_are_skipped() {
    let (rt, units) = runtime();
    let max = format!("Number({})", f64::from(f32::MAX));
    // GetSettlerScoutInfo answers only a Settler (`DAT_140c65970 + 0x08` == 1).
    let scout = format!("{MISSIONS} local t = m[63]:GetSettlerScoutInfo() return t.strButton, m[63]:GetDistance()");
    assert!(rt.eval("t", &scout).is_err());
    let m = PathInitialization { active_path: 1, path_xp: [0; 4], unlocked_paths: 0b1111, last_change_days: -1.0 };
    units.apply(&AnyMessage::PathInitialization(m));
    records(&units, &[(61, false, 0), (62, false, 0), (63, false, 0), (64, false, 0)]);
    let info = format!("{MISSIONS} local t = m[63]:GetSettlerScoutInfo() return t.eState, t.nMaxStates, t.bIsCompleted");
    assert_eq!(eval(&rt, &info), ["Integer(0)", "Nil", "Boolean(false)"]);
    // From the origin node 3 (100 m north) and node 4 (100 m south) tie: the first is kept.
    assert_eq!(eval(&rt, &scout), ["String(\"Survey\")", "Integer(96)"]);
    // Nearer the south one: it has no text of its own, so "Place".
    units.set_player_position([0.0, 0.0, -50.0]);
    assert_eq!(eval(&rt, &scout), ["String(\"Place\")", "Integer(46)"]);
    // Node 4 placed: back to node 3, 150 m off.
    records(&units, &[(63, false, 0b10)]);
    assert_eq!(eval(&rt, &scout), ["String(\"Survey\")", "Integer(146)"]);
    // The area mission's distance is to its next node, FLT_MAX once there is none.
    units.set_player_position([0.0, 0.0, 0.0]);
    records(&units, &[(61, false, 0)]);
    assert_eq!(eval(&rt, &format!("{MISSIONS} return m[61]:GetDistance()")), ["Integer(2)"]);
    records(&units, &[(61, false, 0b11)]);
    assert_eq!(eval(&rt, &format!("{MISSIONS} return m[61]:GetDistance()")), [max]);
}

#[test]
fn node_missions_count_their_nodes_and_map_the_unvisited_ones() {
    let (rt, units) = runtime();
    records(&units, &[(61, false, 0b101), (62, false, 0)]);
    assert_eq!(
        eval(&rt, &format!("{MISSIONS} return m[61]:GetNumCompleted(), m[61]:GetNumNeeded(), m[62]:GetNumNeeded()")),
        ["Integer(2)", "Integer(3)", "Integer(2)"]
    );
    // The vista's regions: node 1's hex; node 2 is in another world.
    let regions = format!("{MISSIONS} return #m[62]:GetMapRegions()");
    assert_eq!(eval(&rt, &regions), ["Integer(1)"]);
    records(&units, &[(62, false, 0b1)]);
    assert_eq!(eval(&rt, &regions), ["Integer(0)"]);
}

#[derive(Debug)]
struct TestClock(AtomicU64);

impl WallClock for TestClock {
    fn local_now(&self) -> CivilTime {
        CivilTime::default()
    }
    fn utc_now(&self) -> u64 {
        self.0.load(Ordering::Relaxed)
    }
    fn format_time(&self, _: &CivilTime) -> Option<String> {
        None
    }
}

#[test]
fn the_path_change_cooldown_is_timed_by_the_wall_clock() {
    const NOW: u64 = 133_000_000_000_000_000;
    // GameFormula 2366: 1800 s.
    let formulas = Formulas::from_rows([(0x93e, FormulaRow { ints: [1800, 10, 0, 0, 0], ..Default::default() })]);
    let units = Rc::new(Units::new(formulas));
    let clock = Arc::new(TestClock(AtomicU64::new(NOW)));
    units.set_wall_clock(Arc::clone(&clock) as Arc<dyn WallClock + Send + Sync>);
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(PlayerPathLib).unwrap();
    rt.eval("t", "require 'PlayerPathLib'").unwrap();
    // No connection: nil.
    assert_eq!(eval(&rt, "return PlayerPathLib.GetPathChangeCooldown()"), ["Nil"]);
    rt.attach_units(Rc::clone(&units));
    assert_eq!(eval(&rt, "return PlayerPathLib.GetPathChangeCooldown()"), ["Nil"]);
    // A change 1350 s (1/64 day) before 0x06BC: 450 s left, then 150 after 300 s, then none.
    let init = |days: f32| {
        let m = PathInitialization { active_path: 1, path_xp: [0; 4], unlocked_paths: 0b0011, last_change_days: days };
        units.apply(&AnyMessage::PathInitialization(m));
    };
    init(-1.0 / 64.0);
    assert_eq!(eval(&rt, "return PlayerPathLib.GetPathChangeCooldown()"), ["Integer(450)"]);
    clock.0.store(NOW + 300 * 10_000_000, Ordering::Relaxed);
    assert_eq!(eval(&rt, "return PlayerPathLib.GetPathChangeCooldown(), PlayerPathLib.GetPathStatuses().fCooldownRemaining"), ["Integer(150)", "Integer(150)"]);
    clock.0.store(NOW + 2000 * 10_000_000, Ordering::Relaxed);
    assert_eq!(eval(&rt, "return PlayerPathLib.GetPathChangeCooldown()"), ["Integer(0)"]);
    // A change in the future reads as passed.
    init(1.0);
    assert_eq!(eval(&rt, "return PlayerPathLib.GetPathChangeCooldown()"), ["Integer(0)"]);
}

fn record(pet_type: u8, pet_id: u32, name: &str, flair: [u32; 4]) -> PetCustomizationRecord {
    PetCustomizationRecord { pet_type, pet_id, custom_name: name.into(), flair_slot_ids: flair }
}

#[test]
fn the_scanner_name_is_pet_customization_zero() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(PlayerPathLib).unwrap();
    rt.eval(
        "t",
        "require 'PlayerPathLib' Log = {} Obj = {} \
         function Obj:OnPetCustomizationUpdated(c, extra) Log[#Log + 1] = type(c) .. ':' .. tostring(extra) end \
         Apollo.RegisterEventHandler('PetCustomizationUpdated', 'OnPetCustomizationUpdated', Obj)",
    )
    .unwrap();
    assert_eq!(eval(&rt, "return PlayerPathLib.GetScannerName()"), ["Nil"]);
    rt.attach_units(Rc::clone(&units));
    // Not a Scientist (`DAT_140c65970 + 0x08` != 2): nil.
    assert_eq!(eval(&rt, "return PlayerPathLib.GetScannerName()"), ["Nil"]);
    let m = PathInitialization { active_path: 2, path_xp: [0; 4], unlocked_paths: 0b1111, last_change_days: -1.0 };
    units.apply(&AnyMessage::PathInitialization(m));
    // No record: "", and an empty one is made.
    assert_eq!(eval(&rt, "return PlayerPathLib.GetScannerName()"), ["String(\"\")"]);
    assert_eq!(units.pet_customization(0, 0).name, "");
    // The snapshot's records: (0, 0) names the scanner; the name keeps 31 UTF-16 units and the slots their low 16
    // bits.
    let long = "A".repeat(40);
    let snapshot = PetCustomizationSnapshot {
        unlocked_flair_bitmap: [0; 64],
        customizations: vec![record(0, 0, "Beepo", [1, 0, 0, 0]), record(1, 5, &long, [0x1_0002, 3, 0, 0])],
    };
    units.apply(&AnyMessage::PetCustomizationSnapshot(snapshot));
    assert_eq!(eval(&rt, "return PlayerPathLib.GetScannerName()"), ["String(\"Beepo\")"]);
    let mount = units.pet_customization(1, 5);
    assert_eq!((mount.name.len(), mount.flair), (31, [2, 3, 0, 0]));
    // An update changes one record and fires PetCustomizationUpdated with its Game.PetCustomization.
    let update = PetCustomizationUpdate { customization: record(0, 0, "Zap", [4, 0, 0, 0]) };
    units.apply(&AnyMessage::PetCustomizationUpdate(update));
    rt.fire_unit_events();
    assert_eq!(eval(&rt, "return PlayerPathLib.GetScannerName(), table.concat(Log, ' ')"), ["String(\"Zap\")", "String(\"userdata:nil\")"]);
    assert_eq!(units.pet_customization(0, 0).flair, [4, 0, 0, 0]);
}

/// `CanExplorerShowHint` (`FUN_1406ef590`) and `ExplorerShowHint` (`FUN_1406ef710`): the next node's hint shows
/// when the node has a spline and the player is within GameFormula 474 `datafloat0` of its location.
#[test]
fn the_explorer_hint_needs_a_spline_and_the_player_near() {
    let mut d = data();
    // Node 5 (10 m east) has a spline, node 7 (40 m north) none.
    d.explorer_areas.get_mut(&30).unwrap()[0].spline = 88;
    let range = FormulaRow { floats: [20.0, 0.0, 0.0, 0.0, 0.0], ..Default::default() };
    let formulas = Formulas::from_rows([(474, range)]);
    let (rt, units) = runtime_with(formulas, d);
    let hint = |id: u32| {
        let p = "PlayerPathLib";
        eval(&rt, &format!("{MISSIONS} return {p}.CanExplorerShowHint(m[{id}]), {p}.ExplorerShowHint(m[{id}])"))
    };
    assert_eq!(hint(61), ["Boolean(true)", "Boolean(true)"]);
    // 30 m off: out of range.
    units.set_player_position([-20.0, 0.0, 0.0]);
    assert_eq!(hint(61), ["Boolean(false)", "Boolean(false)"]);
    // Node 5 placed: node 7 is next, with no spline.
    units.set_player_position([0.0, 0.0, 38.0]);
    records(&units, &[(61, false, 0b1)]);
    assert_eq!(hint(61), ["Boolean(false)", "Boolean(false)"]);
    // No next node, or complete: nil and false.
    records(&units, &[(61, false, 0b11)]);
    assert_eq!(hint(61), ["Nil", "Boolean(false)"]);
    records(&units, &[(61, true, 0)]);
    assert_eq!(hint(61), ["Nil", "Boolean(false)"]);
    // Not a node mission: nil and false.
    assert_eq!(hint(64), ["Nil", "Boolean(false)"]);
    let odd = "return PlayerPathLib.CanExplorerShowHint(5), PlayerPathLib.ExplorerShowHint()";
    assert_eq!(eval(&rt, odd), ["Nil", "Boolean(false)"]);
    // Another path: false.
    let m = PathInitialization { active_path: 2, path_xp: [0; 4], unlocked_paths: 0b1111, last_change_days: -1.0 };
    units.apply(&AnyMessage::PathInitialization(m));
    let none = "return PlayerPathLib.CanExplorerShowHint(), PlayerPathLib.ExplorerShowHint()";
    assert_eq!(eval(&rt, none), ["Boolean(false)", "Boolean(false)"]);
}
