//! The Settler hubs (`spec/rules/paths.md` §2.1, §2.4): 0x08B7's avenue totals, 0x0674's infrastructure state,
//! 0x0675, and `PlayerPathLib.GetSettlerHubValues`, `GetCurrentSettlerHubMission`,
//! `GetCurrentSettlerInfrastructure` and `GetInfrastructureStatusForMission`. Synthetic data only.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{
    AnyMessage, ItemAdd, ItemLocation, ItemRecord, PathEpisodeSnapshot, PathInitialization, PathMissionRecord,
    PathSetCurrentEpisode, SettlerHubValues, SettlerInfrastructureStarted, SettlerInfrastructureUpdate,
};
use openstar_lua::path_episode::{PathData, PathEpisodeRow, PathMissionRow, WorldLocation};
use openstar_lua::settler_hub::{SettlerHubRow, SettlerInfrastructureRow, AVENUE_TEXTS};
use openstar_lua::zone::ZoneRow;
use openstar_lua::{
    Item2Row, ItemData, LuaRuntime, PathEpisodeLib, PathMissionLib, PlayerPathLib, UnitState, Units,
};

const PLAYER: u32 = 0x10;
const DEPOT_UNIT: u32 = 0x30;
const HUB: u32 = 7;
const OTHER_HUB: u32 = 8;
const INFRA: u32 = 50;
const DEPOT: u32 = 6000;
const LUMBER: u32 = 900;

/// Settler episode 30 in zone 100: hub mission 301 (hub 7, zone 100), hub mission 302 (hub 8, reached through its
/// depot only) and infrastructure mission 303 (infrastructure 50 of hub 7).
fn data() -> PathData {
    let mut d = PathData::default();
    d.episodes.insert(30, PathEpisodeRow { name: "Outpost".into(), world_zone: 100, path_type: 1, ..Default::default() });
    let mission = |mission_type, object_id| PathMissionRow {
        path_type: 1,
        mission_type,
        object_id,
        episode: 30,
        world_locations: [1, 2, 3, 4],
        ..Default::default()
    };
    d.missions.insert(301, mission(0x13, HUB));
    d.missions.insert(302, mission(0x13, OTHER_HUB));
    d.missions.insert(303, mission(0x15, INFRA));
    let hub = |world_zone| SettlerHubRow {
        max_avenue: [10, 20, 30],
        improvement: ["Shops".into(), "Guards".into(), "Parks".into()],
        world_zone,
        flags: 0,
        resources: [LUMBER, 901, 0],
    };
    d.settler_hubs.insert(HUB, hub(100));
    d.settler_hubs.insert(OTHER_HUB, hub(999));
    d.settler_infrastructures.push(SettlerInfrastructureRow {
        id: INFRA,
        hubs: [HUB, 0],
        objective: "Build the wall".into(),
        world_zone: 100,
        count: 40,
        max_time: 60000,
        depot: 5000,
    });
    d.settler_depots.insert(DEPOT, OTHER_HUB);
    for id in 1..=4 {
        let loc = WorldLocation { radius: 5.0, position: [id as f32, 0.0, 0.0], world: 0, phases: 1, ..Default::default() };
        d.world_locations.insert(id, loc);
    }
    d
}

fn items() -> ItemData {
    let rows = [Item2Row { id: LUMBER, max_stack: 50, name_text: 1, ..Item2Row::default() }];
    ItemData::from_rows(&rows, HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new())
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let texts: HashMap<u32, String> =
        AVENUE_TEXTS.iter().zip(["Economy", "Security", "Quality of Life"]).map(|(&id, s)| (id, s.into())).collect();
    let formula = FormulaRow { floats: [0.1, 0.0, 0.0, 0.0, 0.0], ..Default::default() };
    let zones = HashMap::from([(100, ZoneRow::default()), (101, ZoneRow { parent: 100, ..ZoneRow::default() })]);
    let units = Rc::new(
        Units::new(Formulas::from_rows([(514, formula)]))
            .with_path_data(data())
            .with_ui_texts(texts)
            .with_world_zones(zones),
    );
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.attach_items(Rc::new(items()));
    rt.register(PlayerPathLib).unwrap();
    rt.register(PathEpisodeLib).unwrap();
    rt.register(PathMissionLib).unwrap();
    rt.eval("t", "require 'PlayerPathLib' require 'PathEpisode' require 'PathMission'").unwrap();
    units.insert(PLAYER, UnitState { kind: 20, path: 1, ..Default::default() });
    units.set_player(Some(PLAYER));
    units.insert(DEPOT_UNIT, UnitState { kind: 1, creature_id: DEPOT, ..Default::default() });
    let m = PathInitialization { active_path: 1, path_xp: [0; 4], unlocked_paths: 0b1111, last_change_days: -1.0 };
    units.apply(&AnyMessage::PathInitialization(m));
    let missions = [301, 302, 303]
        .into_iter()
        .map(|mission_id| PathMissionRecord { mission_id, complete: false, progress: 0, state: 0 })
        .collect();
    units.apply(&AnyMessage::PathEpisodeSnapshot(PathEpisodeSnapshot { episode_id: 30, missions }));
    units.apply(&AnyMessage::PathSetCurrentEpisode(PathSetCurrentEpisode { zone_id: 0, episode_id: 30 }));
    units.set_player_zone(101);
    rt.fire_unit_events();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

const MISSIONS: &str =
    "local m = {} for _, x in ipairs(PlayerPathLib.GetCurrentEpisode():GetMissions()) do m[x:GetId()] = x end ";

#[test]
fn the_current_hub_is_the_zones_unless_a_depot_is_targeted() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return PlayerPathLib.GetCurrentSettlerHubMission():GetId()"), ["Integer(301)"]);
    // Targeting hub 8's depot picks hub 8's mission.
    units.update(PLAYER, |u| u.target = DEPOT_UNIT);
    assert_eq!(eval(&rt, "return PlayerPathLib.GetCurrentSettlerHubMission():GetId()"), ["Integer(302)"]);
    // Another path: no hub is live.
    units.update(PLAYER, |u| u.target = 0);
    let m = PathInitialization { active_path: 0, path_xp: [0; 4], unlocked_paths: 0b1111, last_change_days: -1.0 };
    units.apply(&AnyMessage::PathInitialization(m));
    assert_eq!(eval(&rt, "return PlayerPathLib.GetCurrentSettlerHubMission()"), ["Nil"]);
}

#[test]
fn the_hub_values_cap_the_totals_and_count_the_resources() {
    let (rt, units) = runtime();
    rt.eval("t", "seen = 0 H = {} function H:U() seen = seen + 1 end \
                  Apollo.RegisterEventHandler('SettlerHubUpdated', 'U', H)").unwrap();
    // An unknown hub is dropped.
    units.apply(&AnyMessage::SettlerHubValues(SettlerHubValues { hub_id: 99, avenue_values: [1, 1, 1] }));
    units.apply(&AnyMessage::SettlerHubValues(SettlerHubValues { hub_id: HUB as u16, avenue_values: [4, 25, 30] }));
    rt.fire_unit_events();
    let record = ItemRecord {
        item_guid: 1,
        item_id: LUMBER,
        location: ItemLocation { location: 1, slot: 0 },
        stack_count: 6,
        durability: 1.0,
        ..ItemRecord::default()
    };
    assert!(units.apply(&AnyMessage::ItemAdd(ItemAdd { item: record, reason: 49 })));
    assert_eq!(
        eval(&rt, "local v = PlayerPathLib.GetSettlerHubValues() local a = v.arAvenues \
                   return seen, a[1].strName, a[1].strImprovement, a[1].nValue, a[1].nMax, a[2].strName, a[2].nValue, \
                      a[3].strImprovement, a[3].nValue, #v.arResources, v.arResources[1].itemResource:GetItemId(), \
                      v.arResources[1].nCount, v.pmHubMission:GetId(), v.pmInfrastructure:GetId()"),
        ["Integer(1)", r#"String("Economy")"#, r#"String("Shops")"#, "Integer(4)", "Integer(10)",
         r#"String("Security")"#, "Integer(20)", r#"String("Parks")"#, "Integer(30)", "Integer(1)",
         "Integer(900)", "Integer(6)", "Integer(301)", "Integer(303)"]
    );
    // With a mission argument, its `objectId`'s hub: the infrastructure mission names no hub.
    assert_eq!(eval(&rt, &format!("{MISSIONS} return PlayerPathLib.GetSettlerHubValues(m[303])")), ["Nil"]);
    assert_eq!(
        eval(&rt, &format!("{MISSIONS} return PlayerPathLib.GetSettlerHubValues(m[302]).arAvenues[1].nValue")),
        ["Integer(0)"]
    );
}

#[test]
fn the_infrastructure_status_follows_its_state() {
    let (rt, units) = runtime();
    rt.eval("t", "seen = '' H = {} function H:U(...) seen = seen .. 'u' .. select('#', ...) end \
                  function H:S(...) seen = seen .. 's' .. select('#', ...) end \
                  Apollo.RegisterEventHandler('SettlerInfrastructureUpdated', 'U', H) \
                  Apollo.RegisterEventHandler('SettlerInfrastructureStarted', 'S', H)").unwrap();
    let status = format!(
        "{MISSIONS} local s = PlayerPathLib.GetInfrastructureStatusForMission(m[303]) \
         return s.eState, s.nCurrentCount, s.nMaxCount, s.nRemainingTime, s.nMaxTime, s.nTimePerContribution, \
            s.nPercent, s.strObjective, s.pmInfrastructure:GetId()"
    );
    // Inactive: every number 0 but the percent.
    assert_eq!(
        eval(&rt, &status),
        ["Integer(0)", "Integer(0)", "Integer(0)", "Integer(0)", "Integer(0)", "Integer(0)", "Integer(0)",
         r#"String("Build the wall")"#, "Integer(303)"]
    );
    let update = |state, percent| {
        let m = SettlerInfrastructureUpdate { infrastructure_id: INFRA, state, percent };
        units.apply(&AnyMessage::SettlerInfrastructureUpdate(m));
    };
    update(1, 37.5);
    units.apply(&AnyMessage::SettlerInfrastructureStarted(SettlerInfrastructureStarted { unused: 9 }));
    rt.fire_unit_events();
    // Building: 40 * 37.5% = 15 of 40.
    assert_eq!(
        eval(&rt, &status),
        ["Integer(1)", "Integer(15)", "Integer(40)", "Integer(0)", "Integer(0)", "Integer(0)", "Integer(37)",
         r#"String("Build the wall")"#, "Integer(303)"]
    );
    // Built: 60000 ms * 50% left, 60000 * 0.1 per contribution.
    update(2, 50.0);
    rt.fire_unit_events();
    assert_eq!(
        eval(&rt, &status),
        ["Integer(2)", "Integer(0)", "Integer(0)", "Integer(30000)", "Integer(60000)", "Integer(6000)",
         "Integer(50)", r#"String("Build the wall")"#, "Integer(303)"]
    );
    assert_eq!(eval(&rt, "return seen"), [r#"String("u0s0u0")"#]);
    // Not an infrastructure mission.
    assert_eq!(eval(&rt, &format!("{MISSIONS} return PlayerPathLib.GetInfrastructureStatusForMission(m[301])")), ["Nil"]);
    assert_eq!(
        eval(&rt, "local s = PlayerPathLib.GetCurrentSettlerInfrastructure() \
                   return s.eState, s.nPercent, s.strObjective, s.pmInfrastructure:GetId()"),
        ["Integer(2)", "Integer(50)", r#"String("Build the wall")"#, "Integer(303)"]
    );
    // Outside the infrastructure's zone there is none.
    units.set_player_zone(999);
    assert_eq!(eval(&rt, "return PlayerPathLib.GetCurrentSettlerInfrastructure()"), ["Nil"]);
}

#[test]
fn an_infrastructure_mission_points_at_its_state_s_locations() {
    let (rt, units) = runtime();
    let regions = format!("{MISSIONS} return #m[303]:GetMapRegions()");
    assert_eq!(eval(&rt, &regions), ["Integer(1)"]);
    let m = SettlerInfrastructureUpdate { infrastructure_id: INFRA, state: 1, percent: 10.0 };
    units.apply(&AnyMessage::SettlerInfrastructureUpdate(m));
    assert_eq!(eval(&rt, &regions), ["Integer(3)"]);
}
