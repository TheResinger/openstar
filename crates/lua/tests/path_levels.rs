//! `PlayerPathLib`'s level natives over `PathLevel.tbl` and `PathReward.tbl` (`GetPathLevelCap`,
//! `GetUnlockedPathLevelCap`, `GetPathXPForLevel`, `GetPathXPForNextLevel`, `GetPathLevelData`), the unlock cost, the
//! Scientist's unlocked scanbot profiles, `SetScannerName` (0x068C), `PathAction2` and `GetPathEpisodeForZone`.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{
    AccountEntitlementUpdate, AnyMessage, PathEpisodeSnapshot, PathInitialization, PathMissionRecord,
    PathSetCurrentEpisode, RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit, ScanBotState, UnitPath,
};
use openstar_lua::path::{PathRewardRow, ScanBotProfileRow};
use openstar_lua::path_episode::{PathData, PathEpisodeRow, PathMissionRow};
use openstar_lua::zone::ZoneRow;
use openstar_lua::{GameInfo, GameLib, LuaRuntime, PathEpisodeLib, PlayerPathLib, Units};

const PLAYER: u32 = 0x10;
const WORLD: u32 = 7;

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

fn reward(id: u32, reward_type: u32, object_id: u32) -> PathRewardRow {
    PathRewardRow { id, reward_type, object_id, ..Default::default() }
}

/// Scientist (2) levels 1 at 0, 2 at 30, 3 at 120, 4 at 270; Soldier (0) one level. Level 2 rewards a spell and an
/// item stack, level 3 scanbot profile 3 and an item of count 0 (one), level 4 a reward behind a prerequisite.
/// Profile 8 comes from mission 2461 (a Scientist mission of episode 302), profile 6 from episode 302 itself.
/// GameFormula 1114 caps the level at 2 without entitlement 10, and 2365 is the unlock cost.
fn runtime() -> (LuaRuntime, Rc<Units>) {
    let levels = HashMap::from([(2, vec![(0, 1), (30, 2), (120, 3), (270, 4)]), (0, vec![(0, 1)])]);
    let rewards = vec![
        PathRewardRow { spell: 224, item: 7360, count: 3, level: Some((2, 2)), ..reward(30, 0, 7) },
        PathRewardRow { scanbot_profile: 3, level: Some((2, 3)), ..reward(31, 0, 8) },
        PathRewardRow { item: 7361, level: Some((2, 3)), ..reward(32, 0, 8) },
        PathRewardRow { item: 7362, prerequisite: 99, level: Some((2, 4)), ..reward(33, 0, 9) },
        // Another path's level 2.
        PathRewardRow { item: 1, level: Some((0, 2)), ..reward(34, 0, 1) },
        PathRewardRow { scanbot_profile: 8, ..reward(35, 1, 2461) },
        PathRewardRow { scanbot_profile: 6, ..reward(36, 2, 302) },
    ];
    let row = ScanBotProfileRow { scan_time_ms: 1000, processing_time_ms: 500, socket_count: 0 };
    let profiles = HashMap::from([(1, row), (3, row), (6, row), (8, row), (9, row)]);
    let formulas = Formulas::from_rows([
        (0x45a, FormulaRow { ints: [2, 0, 0, 0, 0], ..Default::default() }),
        (0x93d, FormulaRow { ints: [600, 0, 0, 0, 0], ..Default::default() }),
    ]);
    let mut d = PathData::default();
    d.episodes.insert(302, PathEpisodeRow { name: "Lab".into(), world: WORLD, world_zone: 50, path_type: 2, ..Default::default() });
    d.episodes.insert(303, PathEpisodeRow { name: "Elsewhere".into(), world: WORLD + 1, world_zone: 40, path_type: 2, ..Default::default() });
    d.episodes.insert(304, PathEpisodeRow { name: "Outer".into(), world: WORLD, world_zone: 40, path_type: 2, ..Default::default() });
    d.episodes.insert(305, PathEpisodeRow { name: "Soldiering".into(), world: WORLD, world_zone: 40, path_type: 0, ..Default::default() });
    let mission = |path_type, mission_type, flags, object_id| PathMissionRow {
        path_type,
        mission_type,
        flags,
        object_id,
        episode: 302,
        name: "m".into(),
        ..Default::default()
    };
    d.missions.insert(2461, mission(2, 0x16, 0, 1));
    d.missions.insert(2462, mission(2, 0x16, 0, 2));
    // Optional: not needed for the episode.
    d.missions.insert(2463, mission(2, 0x16, 0x40, 3));
    let zones = HashMap::from([
        (50, ZoneRow { parent: 40, ..Default::default() }),
        (40, ZoneRow::default()),
        (60, ZoneRow::default()),
    ]);
    let units = Rc::new(
        Units::new(formulas)
            .with_path_levels(levels)
            .with_path_rewards(rewards)
            .with_scanbot_profiles(profiles)
            .with_path_data(d)
            .with_world_zones(zones),
    );
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    let info = Rc::new(GameInfo::default());
    info.world_id.set(WORLD);
    rt.register(GameLib::new(info)).unwrap();
    rt.register(PlayerPathLib).unwrap();
    rt.register(PathEpisodeLib).unwrap();
    rt.eval("t", "PlayerPathLib = require('PlayerPathLib')").unwrap();
    (rt, units)
}

fn player(units: &Units) {
    let m = RegisterWorldUnit {
        unit_id: PLAYER,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        ..Default::default()
    };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
    units.set_player(Some(PLAYER));
    units.apply(&AnyMessage::UnitPath(UnitPath { unit_id: PLAYER, path: 2 }));
}

/// A Scientist with `xp` Scientist XP.
fn scientist(units: &Units, xp: u32) {
    let m =
        PathInitialization { active_path: 2, path_xp: [5, 0, xp, 0], unlocked_paths: 0b0101, last_change_days: -1.0 };
    units.apply(&AnyMessage::PathInitialization(m));
}

fn requests(units: &Units) -> Vec<String> {
    units.drain_requests().iter().map(|r| format!("{r:?}")).collect()
}

#[test]
fn the_level_caps_count_the_paths_rows() {
    let (rt, units) = runtime();
    let caps = "return PlayerPathLib.GetPathLevelCap(), PlayerPathLib.GetUnlockedPathLevelCap()";
    assert_eq!(eval(&rt, caps), ["Nil", "Nil"]);
    scientist(&units, 0);
    // Without entitlement 10, GameFormula 1114.
    assert_eq!(eval(&rt, caps), ["Integer(4)", "Integer(2)"]);
    assert_eq!(
        eval(&rt, "local p = PlayerPathLib return p.GetPathLevelCap(0), p.GetPathLevelCap(3), p.GetPathLevelCap('2')"),
        ["Integer(1)", "Integer(0)", "Integer(4)"]
    );
    let unlock = AccountEntitlementUpdate { entitlement_id: 10, count: 1 };
    assert!(units.apply(&AnyMessage::AccountEntitlementUpdate(unlock)));
    assert_eq!(eval(&rt, caps), ["Integer(4)", "Integer(4)"]);
    assert_eq!(eval(&rt, "return PlayerPathLib.GetUnlockedPathLevelCap(0)"), ["Integer(1)"]);
}

#[test]
fn xp_for_level_is_the_progress_into_the_level_and_its_span() {
    let (rt, units) = runtime();
    let get = "return PlayerPathLib.GetPathXPForLevel(), PlayerPathLib.GetPathXPForNextLevel()";
    // No world player or manager: 1.
    assert_eq!(eval(&rt, get), ["Integer(1)", "Integer(1)"]);
    player(&units);
    scientist(&units, 150);
    // Level 3 (120): 30 into it, 150 to level 4 (270).
    assert_eq!(eval(&rt, get), ["Integer(30)", "Integer(150)"]);
    // At the last level there is no next row: 0.
    scientist(&units, 300);
    assert_eq!(eval(&rt, get), ["Integer(30)", "Integer(0)"]);
    // Soldier (0) with 5 XP; a path without rows answers 1.
    assert_eq!(
        eval(
            &rt,
            "local p = PlayerPathLib return p.GetPathXPForLevel(0), p.GetPathXPForNextLevel(0), p.GetPathXPForLevel(1)"
        ),
        ["Integer(5)", "Integer(0)", "Integer(1)"]
    );
}

#[test]
fn level_data_lists_the_levels_rewards() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return PlayerPathLib.GetPathLevelData(2)"), ["Nil"]);
    player(&units);
    scientist(&units, 0);
    let missing = "return PlayerPathLib.GetPathLevelData(5), PlayerPathLib.GetPathLevelData(0)";
    assert_eq!(eval(&rt, missing), ["Nil", "Nil"]);
    assert_eq!(
        eval(&rt, "local t = PlayerPathLib.GetPathLevelData(2) return t.nPathType, t.nLevel, t.nXp, #t.tRewards"),
        ["Integer(2)", "Integer(2)", "Integer(30)", "Integer(2)"]
    );
    // The item comes first (no item data here, so no `itemReward`), then the spell.
    assert_eq!(
        eval(
            &rt,
            "local r = PlayerPathLib.GetPathLevelData(2).tRewards \
             return r[1].eType, r[1].nCount, r[1].itemReward, r[2].eType, type(r[2].splReward)"
        ),
        ["Integer(0)", "Integer(3)", "Nil", "Integer(1)", "String(\"userdata\")"]
    );
    // Level 3: the scanbot profile, then an item of count 0 counted as one.
    assert_eq!(
        eval(
            &rt,
            "local r = PlayerPathLib.GetPathLevelData(3).tRewards \
             return #r, r[1].eType, r[1].sbpReward:GetScanTime(), r[2].eType, r[2].nCount"
        ),
        ["Integer(2)", "Integer(4)", "Integer(1500)", "Integer(0)", "Integer(1)"]
    );
    // Level 4's reward needs prerequisite 99, which has no row and so fails.
    assert_eq!(eval(&rt, "return #PlayerPathLib.GetPathLevelData(4).tRewards"), ["Integer(0)"]);
    // Another path by argument 2.
    let soldier = "local t = PlayerPathLib.GetPathLevelData(1, 0) return t.nPathType, #t.tRewards";
    assert_eq!(eval(&rt, soldier), ["Integer(0)", "Integer(0)"]);
}

#[test]
fn the_unlock_cost_is_service_tokens() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return select('#', PlayerPathLib.GetPathUnlockCost())"), ["Integer(0)"]);
    scientist(&units, 0);
    assert_eq!(
        eval(&rt, "local m = PlayerPathLib.GetPathUnlockCost() return m:GetAmount(), m:GetMoneyType()"),
        ["Integer(600)", "Integer(15)"]
    );
}

const PROFILE_IDS: &str = "local ids = {} for _, p in ipairs(PlayerPathLib.ScientistAllGetScanBotProfiles()) do \
     ids[#ids + 1] = p:GetScanTime() end return #ids";

#[test]
fn the_scientist_has_the_profiles_its_rewards_unlock() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, PROFILE_IDS), ["Integer(0)"]);
    player(&units);
    scientist(&units, 0);
    // Level 1: only profile 1.
    assert_eq!(eval(&rt, PROFILE_IDS), ["Integer(1)"]);
    // Level 3 unlocks profile 3.
    scientist(&units, 120);
    assert_eq!(eval(&rt, PROFILE_IDS), ["Integer(2)"]);
    // Mission 2461 complete: profile 8. Then the episode's other required mission: profile 6.
    let rec = |mission_id, complete| PathMissionRecord { mission_id, complete, progress: 0, state: 0 };
    let snap = |missions| AnyMessage::PathEpisodeSnapshot(PathEpisodeSnapshot { episode_id: 302, missions });
    units.apply(&snap(vec![rec(2461, true), rec(2462, false)]));
    assert_eq!(eval(&rt, PROFILE_IDS), ["Integer(3)"]);
    units.apply(&snap(vec![rec(2461, true), rec(2462, true)]));
    assert_eq!(eval(&rt, PROFILE_IDS), ["Integer(4)"]);
    // Another path's unit: the rewards' path no longer matches.
    units.apply(&AnyMessage::UnitPath(UnitPath { unit_id: PLAYER, path: 1 }));
    assert_eq!(eval(&rt, PROFILE_IDS), ["Integer(1)"]);
}

#[test]
fn setting_a_profile_needs_it_unlocked() {
    let (rt, units) = runtime();
    player(&units);
    scientist(&units, 0);
    let cvar = "return Apollo.GetConsoleVariable('path.scientistScanbotProfile')";
    // A profile object for row 3, from the level data, before level 3: refused.
    let set = "PlayerPathLib.ScientistSetScanBotProfile(PlayerPathLib.GetPathLevelData(3).tRewards[1].sbpReward)";
    rt.eval("t", set).unwrap();
    assert_eq!(eval(&rt, cvar), ["Integer(1)"]);
    scientist(&units, 120);
    rt.eval("t", set).unwrap();
    assert_eq!(eval(&rt, cvar), ["Integer(3)"]);
    // Not a profile: nothing.
    rt.eval("t", "PlayerPathLib.ScientistSetScanBotProfile(5)").unwrap();
    assert_eq!(eval(&rt, cvar), ["Integer(3)"]);
}

#[test]
fn the_scanner_name_is_sent_with_0x068c() {
    let (rt, units) = runtime();
    player(&units);
    rt.eval("t", "PlayerPathLib.SetScannerName('Bolt')").unwrap();
    assert!(requests(&units).is_empty());
    scientist(&units, 0);
    rt.eval("t", "PlayerPathLib.SetScannerName('An overly long scanbot name')").unwrap();
    let sent = "ScanBotName(ScanBotName { unknown_0: 0, profile_id: 1, name: \"An overly long s\" })";
    assert_eq!(requests(&units), [sent]);
    rt.eval("t", "PlayerPathLib.SetScannerName(42) PlayerPathLib.SetScannerName()").unwrap();
    assert_eq!(requests(&units), ["ScanBotName(ScanBotName { unknown_0: 0, profile_id: 1, name: \"42\" })"]);
}

/// `PathAction2` (`FUN_1406f07c0`): a Scientist without the scanbot out deploys it, and nothing else is sent.
#[test]
fn path_action2_only_deploys_the_scanbot() {
    let (rt, units) = runtime();
    player(&units);
    scientist(&units, 0);
    // GameFormula 1158 has no row here, so the deploy prerequisite (0) fails: nothing.
    rt.eval("t", "PlayerPathLib.PathAction2()").unwrap();
    assert!(requests(&units).is_empty());
    units.apply(&AnyMessage::ScanBotState(ScanBotState { deployed: 77, cooldown_ms: 0 }));
    rt.eval("t", "PlayerPathLib.PathAction2()").unwrap();
    assert!(requests(&units).is_empty());
}

#[test]
fn the_zones_episode_is_found_up_the_parent_chain() {
    let (rt, units) = runtime();
    let get = "local e = PlayerPathLib.GetPathEpisodeForZone() return e and e:GetName() or 'none'";
    assert_eq!(eval(&rt, "return PlayerPathLib.GetPathEpisodeForZone()"), ["Nil"]);
    player(&units);
    scientist(&units, 0);
    units.set_player_zone(50);
    assert_eq!(eval(&rt, get), ["String(\"Lab\")"]);
    // Zone 40 has two Scientist episodes; the one in another world is skipped.
    units.set_player_zone(40);
    assert_eq!(eval(&rt, get), ["String(\"Outer\")"]);
    // The argument is the path.
    assert_eq!(eval(&rt, "return PlayerPathLib.GetPathEpisodeForZone(0):GetName()"), ["String(\"Soldiering\")"]);
    let none = "return PlayerPathLib.GetPathEpisodeForZone(1), PlayerPathLib.GetPathEpisodeForZone(4)";
    assert_eq!(eval(&rt, none), ["Nil", "Nil"]);
    units.set_player_zone(60);
    assert_eq!(eval(&rt, get), ["String(\"none\")"]);
    // A zone without a row ends the walk.
    units.set_player_zone(61);
    assert_eq!(eval(&rt, get), ["String(\"none\")"]);
}

#[test]
fn an_episode_lists_its_rewards_and_the_paths_their_levels() {
    let (rt, units) = runtime();
    player(&units);
    scientist(&units, 130);
    units.apply(&AnyMessage::PathSetCurrentEpisode(PathSetCurrentEpisode { zone_id: 0, episode_id: 302 }));
    let code = "local r = PlayerPathLib.GetCurrentEpisode():GetRewards() return #r, r[1].eType, r[1].sbpReward ~= nil";
    assert_eq!(eval(&rt, code), ["Integer(1)", "Integer(4)", "Boolean(true)"]);
    let code = "local p = PlayerPathLib.GetPathStatuses().tPaths return p[2].nLevel, p[2].nXp, p[0].nLevel, p[0].nXp";
    assert_eq!(eval(&rt, code), ["Integer(3)", "Integer(130)", "Integer(1)", "Integer(5)"]);
}
