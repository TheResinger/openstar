//! The zone completion manager (`DAT_140c65a20`): its per-zone entries (`FUN_1404cedc0`), the counts 0x00C7
//! makes (`FUN_1404cf010`) and `GameLib.GetWorldCompletionPercent` (`FUN_1404cf1a0`).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::challenge::{ChallengeDef, ChallengeTables};
use openstar_lua::map_zone::{MapZoneRow, MapZones, ZoneCompletionRow};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, ChallengeEntry, ChallengeStateList, PathEpisodeSnapshot, PathInitialization, PathMissionRecord,
};
use openstar_lua::path_episode::{PathData, PathEpisodeRow, PathMissionRow};
use openstar_lua::zone::ZoneRow;
use openstar_lua::{GameInfo, GameLib, LuaRuntime, UnitState, Units};

const PLAYER: u32 = 1;
const WORLD: u32 = 22;
const EXILE: u32 = 167;
const SETTLER: u32 = 1;

fn map_zone(id: u32, world_zone: u32, flags: u32) -> MapZoneRow {
    MapZoneRow { id, name: format!("Zone {id}"), continent: 1, world_zone, flags, worlds: vec![WORLD], ..Default::default() }
}

fn goals(episode: u32, challenge: u32) -> [u32; 7] {
    [episode, 0, challenge, 0, 0, 0, 0]
}

/// Map zone 1 (`WorldZone` 100) and 2 (`WorldZone` 200, `flags` bit 0: no exploration). `ZoneCompletion.tbl`:
/// zone 1 for both factions (2 challenges), zone 2 for the Exiles (1 challenge, 3 episode quests), zone 3 for the
/// Dominion (7 challenges). Challenge 50 is in `WorldZone` 110, a child of 100. Settler episode 8 is in zone 100
/// with missions 40 and 41 and the uncounted 42 (`pathMissionFlags` 0x40).
fn units() -> Units {
    let mut zones = MapZones::new(
        vec![map_zone(1, 100, 0), map_zone(2, 200, 1), map_zone(3, 300, 0), MapZoneRow { parent: 1, ..map_zone(4, 999, 0) }],
        HashMap::from([(1, 0)]),
        HashMap::from([(WORLD, 0)]),
    );
    zones.completion = vec![
        ZoneCompletionRow { map_zone: 1, faction: 0, goals: goals(0, 2) },
        ZoneCompletionRow { map_zone: 2, faction: 1, goals: goals(3, 1) },
        ZoneCompletionRow { map_zone: 3, faction: 2, goals: goals(0, 7) },
    ];
    let world_zones = HashMap::from([
        (100, ZoneRow { name: "Algoroc".into(), ..ZoneRow::default() }),
        (110, ZoneRow { parent: 100, ..ZoneRow::default() }),
        (200, ZoneRow::default()),
    ]);
    let tables = ChallengeTables {
        defs: [(50, ChallengeDef { zone: 110, tier_counts: vec![1], ..Default::default() })].into_iter().collect(),
    };
    let mut path = PathData::default();
    path.episodes.insert(8, PathEpisodeRow { world: WORLD, world_zone: 100, path_type: SETTLER, ..Default::default() });
    for (id, flags) in [(40, 0), (41, 0), (42, 0x40)] {
        path.missions.insert(id, PathMissionRow { mission_type: 9, episode: 8, flags, ..Default::default() });
    }
    Units::new(Formulas::from_rows([]))
        .with_map_zones(zones)
        .with_world_zones(world_zones)
        .with_challenge_tables(tables)
        .with_path_data(path)
}

fn runtime(units: Units) -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(units);
    units.insert(PLAYER, UnitState { kind: 20, initial_faction: EXILE, path: SETTLER, ..Default::default() });
    units.set_player(Some(PLAYER));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval(
        "t",
        "GameLib = require 'GameLib' Log = {} Obj = { Up = function(_, id) Log[#Log + 1] = 'zone:' .. id end } \
         Apollo.RegisterEventHandler('ZoneCompletionUpdated', 'Up', Obj)",
    )
    .unwrap();
    (rt, units)
}

fn paths(units: &Units) {
    let m = PathInitialization { active_path: SETTLER as u8, path_xp: [0; 4], unlocked_paths: 0b0010, last_change_days: 0.0 };
    units.apply(&AnyMessage::PathInitialization(m));
}

fn challenge(units: &Units, activated: bool, completion_count: u32) {
    let e = ChallengeEntry { challenge_id: 50, challenge_type: 0, is_activated: activated, completion_count, ..Default::default() };
    units.apply(&AnyMessage::ChallengeStateList(ChallengeStateList { entries: vec![e] }));
}

fn percent(rt: &LuaRuntime) -> String {
    rt.eval("t", "return GameLib.GetWorldCompletionPercent()").unwrap().iter().map(|v| format!("{v:?}")).collect()
}

fn log(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    rt.lua().load("local s = table.concat(Log, ',') Log = {} return s").eval().unwrap()
}

#[test]
fn the_players_faction_picks_the_zones() {
    let (_rt, units) = runtime(units());
    let zc = units.zone_completion();
    // The Exile list: zones 1 and 2, by their WorldZone.
    assert_eq!(zc.zones.keys().copied().collect::<Vec<_>>(), [100, 200]);
    assert_eq!(zc.zones[&200].goals, goals(3, 1));
    assert_eq!(zc.completed, 0);
}

#[test]
fn a_completed_challenge_counts_in_its_zone_or_the_zone_it_lies_in() {
    let (rt, units) = runtime(units());
    // A first entry already completed counts quietly; 110 has no entry, so its parent 100's counts.
    challenge(&units, false, 3);
    assert_eq!(units.zone_completion().zones[&100].counts[2], 1);
    assert_eq!(log(&rt), "");
    // Running, then stopping after its first completion: counted again, with the event naming the map zone.
    challenge(&units, true, 0);
    challenge(&units, false, 1);
    let zc = units.zone_completion();
    assert_eq!((zc.zones[&100].counts[2], zc.completed), (2, 2));
    assert_eq!(log(&rt), "zone:1");
    // At the goal (2) nothing more is counted.
    challenge(&units, true, 1);
    challenge(&units, false, 1);
    assert_eq!(units.zone_completion().completed, 2);
    assert_eq!(log(&rt), "");
}

#[test]
fn the_percentage_needs_the_path_manager() {
    let (rt, units) = runtime(units());
    challenge(&units, false, 1);
    assert_eq!(percent(&rt), "Integer(0)");
    paths(&units);
    // Done: 1 challenge. Total: the Exile goals (2 + 4), zone 1's exploration weight 5 (no GameFormula row),
    // and episode 8's open missions 40 and 41. 1 / 13 = 7%.
    assert_eq!(percent(&rt), "Integer(7)");
    // Mission 40 completed (42's completion does not count): 2 / 13 = 15%.
    let rec = |mission_id| PathMissionRecord { mission_id, complete: true, progress: 0, state: 4 };
    units.apply(&AnyMessage::PathEpisodeSnapshot(PathEpisodeSnapshot { episode_id: 8, missions: vec![rec(40), rec(42)] }));
    assert_eq!(percent(&rt), "Integer(15)");
}

#[test]
fn a_zone_lists_its_categories_path_exploration_and_overall() {
    let (rt, units) = runtime(units());
    assert_eq!(percent(&rt), "Integer(0)");
    assert_eq!(rt.eval("t", "return tostring(GameLib.GetZoneCompletion(1))").unwrap().iter().map(|v| format!("{v:?}")).collect::<String>(), r#"String("nil")"#);
    paths(&units);
    challenge(&units, false, 1);
    // Map zone 4's WorldZone has no row, so its parent map zone 1 answers.
    for id in [1, 4] {
        let got: String = rt
            .lua()
            .load(format!(
                "local z = GameLib.GetZoneCompletion({id}) local r = {{z.strZoneName}} \
                 for _, v in ipairs(z.tZoneValues) do r[#r+1] = v.nComplete .. '/' .. v.nGoal end \
                 local p, e, o = z.tPathValues, z.tExplorationValues, z.tOverallValues \
                 r[#r+1] = 'path ' .. p.nComplete .. '/' .. p.nGoal \
                 r[#r+1] = 'explore ' .. tostring(e.bHideExploration) .. ' ' .. e.nComplete .. '/' .. e.nGoal .. ' ' .. e.nPercent \
                 r[#r+1] = 'overall ' .. o.nComplete .. '/' .. o.nGoal .. ' ' .. o.nPercent \
                 return table.concat(r, ',')"
            ))
            .eval()
            .unwrap();
        assert_eq!(
            got,
            "Algoroc,0/0,0/0,1/2,0/0,0/0,0/0,0/0,path 0/2,explore false 0/5 0,overall 1/9 11",
            "map zone {id}"
        );
    }
    // Map zone 2 does not show exploration.
    let hidden: String = rt
        .lua()
        .load("local e = GameLib.GetZoneCompletion(2).tExplorationValues return tostring(e.bHideExploration) .. e.nGoal")
        .eval()
        .unwrap();
    assert_eq!(hidden, "true0");
}
