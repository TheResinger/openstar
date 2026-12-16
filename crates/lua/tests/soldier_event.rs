//! Soldier holdouts (`spec/rules/paths.md` §5.1): the path manager's active set behind a holdout mission's state,
//! `PathMission:GetSoldierHoldout` and the `Game.SoldierEvent` object over the statuses 0x067B, 0x0679, 0x067C,
//! 0x0678 and 0x0680 set.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, HoldoutUnit, PathEpisodeSnapshot, PathInitialization, PathMissionRecord, PathSetCurrentEpisode,
    RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit, SoldierBuildCredits, SoldierHoldoutEnd,
    SoldierHoldoutNextWave, SoldierHoldoutStatus, SoldierHoldoutUnitAdd,
};
use openstar_lua::path_episode::{PathData, PathEpisodeRow, PathMissionRow};
use openstar_lua::soldier_event::SoldierEventRow;
use openstar_lua::{LuaRuntime, PathEpisodeLib, PathMissionLib, PlayerPathLib, Units};

const PLAYER: u32 = 0x10;
const DEFENDER: u32 = 0x20;

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

/// Episode 8 (Soldier) with holdouts 71 (event 5: Holdout, waves 0, 1, 2), 72 (event 6: Timed) and 73 (event 99,
/// no row).
fn data() -> PathData {
    let mut d = PathData::default();
    d.episodes.insert(8, PathEpisodeRow { name: "Front".into(), path_type: 0, ..Default::default() });
    let mission = |object_id| PathMissionRow { mission_type: 0, object_id, episode: 8, ..Default::default() };
    d.missions.insert(71, mission(5));
    d.missions.insert(72, mission(6));
    d.missions.insert(73, mission(99));
    let event = |kind, waves: Vec<u32>| SoldierEventRow {
        kind,
        max_time_between_waves: 20000,
        max_event_time: 120000,
        tower_defense_build_time: 30000,
        initial_spawn_time: 2000,
        waves,
    };
    d.soldier_events.insert(5, event(0, vec![0, 1, 2]));
    d.soldier_events.insert(6, event(2, vec![0]));
    d
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_path_data(data()).with_ui_texts(HashMap::new()));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(PlayerPathLib).unwrap();
    rt.register(PathEpisodeLib).unwrap();
    rt.register(PathMissionLib).unwrap();
    rt.eval("t", "require 'PlayerPathLib' require 'PathEpisode' require 'PathMission'").unwrap();
    for id in [PLAYER, DEFENDER] {
        let m = RegisterWorldUnit {
            unit_id: id,
            kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
            ..Default::default()
        };
        units.apply(&AnyMessage::RegisterWorldUnit(m));
    }
    units.set_player(Some(PLAYER));
    let m = PathInitialization { active_path: 0, path_xp: [0; 4], unlocked_paths: 0b1111, last_change_days: -1.0 };
    units.apply(&AnyMessage::PathInitialization(m));
    let missions = [71, 72, 73]
        .into_iter()
        .map(|mission_id| PathMissionRecord { mission_id, complete: false, progress: 0, state: 0 })
        .collect();
    units.apply(&AnyMessage::PathEpisodeSnapshot(PathEpisodeSnapshot { episode_id: 8, missions }));
    units.apply(&AnyMessage::PathSetCurrentEpisode(PathSetCurrentEpisode { zone_id: 0, episode_id: 8 }));
    rt.fire_unit_events();
    (rt, units)
}

const MISSIONS: &str =
    "local m = {} for _, x in ipairs(PlayerPathLib.GetCurrentEpisode():GetMissions()) do m[x:GetId()] = x end ";

/// `e` is mission 71's SoldierEvent.
fn holdout(rt: &LuaRuntime, code: &str) -> Vec<String> {
    eval(rt, &format!("{MISSIONS} local e = m[71]:GetSoldierHoldout() {code}"))
}

fn status(mode: u32, wave_index: u32, elapsed_ms: u32, total_elapsed_ms: u32) -> SoldierHoldoutStatus {
    SoldierHoldoutStatus {
        event_id: 5,
        units: vec![
            HoldoutUnit { unit_id: DEFENDER, kind: 0 },
            HoldoutUnit { unit_id: 0x21, kind: 0 },
            HoldoutUnit { unit_id: 0x22, kind: 1 },
        ],
        anchor_unit_id: DEFENDER,
        boss: false,
        mode,
        elapsed_ms,
        wave_index,
        max_defend_health: 500.0,
        max_aux_health: 3.0,
        total_elapsed_ms,
    }
}

#[test]
fn a_holdout_is_started_until_its_event_is_active() {
    let (rt, _units) = runtime();
    assert_eq!(
        eval(&rt, &format!("{MISSIONS} return m[71]:GetMissionState(), m[71]:IsStarted(), m[73]:GetMissionState()")),
        ["Integer(2)", "Boolean(false)", "Integer(2)"]
    );
    // An event without a row has no object.
    assert_eq!(eval(&rt, &format!("{MISSIONS} return m[73]:GetSoldierHoldout()")), ["Nil"]);
    // The zeroed status: inactive, wave key 0 released one of three waves, the time between waves.
    assert_eq!(
        holdout(&rt, "return e:GetType(), e:GetState(), e:GetWaveCount(), e:GetWavesReleased(), e:GetMaxTime(), \
                      e:IsBoss(), e:IsTimedType(), e:IsDefendType()"),
        ["Integer(0)", "Integer(0)", "Integer(3)", "Integer(1)", "Integer(20000)", "Boolean(false)",
         "Boolean(false)", "Boolean(false)"]
    );
    assert_eq!(
        eval(&rt, &format!("{MISSIONS} return m[71]:GetSoldierHoldout() == m[71]:GetSoldierHoldout(), \
                            m[71]:GetSoldierHoldout() == m[72]:GetSoldierHoldout()")),
        ["Boolean(true)", "Boolean(false)"]
    );
}

#[test]
fn the_status_activates_the_event_and_the_end_takes_it_out() {
    let (rt, units) = runtime();
    rt.eval("t", "seen = '' H = {} \
                  function H:S(e) seen = seen .. 'status ' .. e:GetType() .. ';' end \
                  function H:U(m) seen = seen .. 'update ' .. m:GetId() .. ';' end \
                  function H:E(e, r) seen = seen .. 'end ' .. r .. ';' end \
                  Apollo.RegisterEventHandler('SoldierHoldoutStatus', 'S', H) \
                  Apollo.RegisterEventHandler('PlayerPathMissionUpdate', 'U', H) \
                  Apollo.RegisterEventHandler('SoldierHoldoutEnd', 'E', H)").unwrap();
    units.set_clock(10000);
    units.apply(&AnyMessage::SoldierHoldoutStatus(status(3, 1, 4000, 9000)));
    rt.fire_unit_events();
    assert_eq!(eval(&rt, "return seen"), [r#"String("update 71;status 0;")"#]);
    assert_eq!(
        eval(&rt, &format!("{MISSIONS} return m[71]:GetMissionState(), m[71]:IsStarted(), m[72]:GetMissionState()")),
        ["Integer(3)", "Boolean(true)", "Integer(2)"]
    );
    // Wave key 1: two of three released; the wave's clock runs from its 4000 ms.
    assert_eq!(
        holdout(&rt, "return e:GetState(), e:GetWavesReleased(), e:GetElapsedTime(), e:GetMaxTime(), \
                      e:GetMaxDefendHealth(), e:GetMaxAuxiliaryHealth()"),
        ["Integer(3)", "Integer(2)", "Integer(4000)", "Integer(20000)", "Integer(500)", "Integer(3)"]
    );
    units.set_clock(13000);
    assert_eq!(holdout(&rt, "return e:GetElapsedTime()"), ["Integer(7000)"]);
    // Only the registered units: one defender, no auxiliary.
    let health = units.get(DEFENDER).unwrap().health;
    assert_eq!(
        holdout(&rt, "return #e:GetDefendUnits(), e:GetDefendUnits()[1] ~= nil, e:GetDefendHealth(), \
                      e:GetAuxiliaryHealth(), #e:GetAuxiliaryUnits()"),
        ["Integer(1)", "Boolean(true)", format!("Integer({health})").as_str(),
         "Integer(0)", "Integer(0)"]
    );
    units.apply(&AnyMessage::SoldierHoldoutEnd(SoldierHoldoutEnd { event_id: 5, result: 9 }));
    rt.fire_unit_events();
    assert_eq!(eval(&rt, "return seen"), [r#"String("update 71;status 0;update 71;end 9;")"#]);
    assert_eq!(eval(&rt, &format!("{MISSIONS} return m[71]:GetMissionState()")), ["Integer(2)"]);
}

#[test]
fn the_last_wave_runs_on_the_event_clock() {
    let (rt, units) = runtime();
    units.set_clock(10000);
    units.apply(&AnyMessage::SoldierHoldoutStatus(status(3, 1, 4000, 9000)));
    units.set_clock(13000);
    units.apply(&AnyMessage::SoldierHoldoutNextWave(SoldierHoldoutNextWave { event_id: 5, wave_index: 2, boss: true }));
    // All three released: the whole event's time, since 1000 (10000 less the 9000 ms total).
    assert_eq!(
        holdout(&rt, "return e:GetWavesReleased(), e:GetElapsedTime(), e:GetMaxTime(), e:IsBoss()"),
        ["Integer(3)", "Integer(12000)", "Integer(120000)", "Boolean(true)"]
    );
    // A timed event's wave clock counts back from the elapsed time in mode 3.
    let timed = SoldierHoldoutStatus { event_id: 6, units: Vec::new(), ..status(3, 0, 5000, 5000) };
    units.apply(&AnyMessage::SoldierHoldoutStatus(timed));
    assert_eq!(
        eval(&rt, &format!("{MISSIONS} local e = m[72]:GetSoldierHoldout() \
                            return e:IsTimedType(), e:GetElapsedTime(), e:GetMaxTime()")),
        ["Boolean(true)", "Integer(5000)", "Integer(120000)"]
    );
}

#[test]
fn the_build_messages_need_setup() {
    let (rt, units) = runtime();
    units.apply(&AnyMessage::SoldierHoldoutStatus(status(3, 0, 0, 0)));
    units.apply(&AnyMessage::SoldierBuildCredits(SoldierBuildCredits { event_id: 5, credits: 40 }));
    assert_eq!(holdout(&rt, "return e:GetBuildCredits()"), ["Integer(0)"]);
    units.apply(&AnyMessage::SoldierHoldoutStatus(status(1, 0, 0, 0)));
    units.apply(&AnyMessage::SoldierBuildCredits(SoldierBuildCredits { event_id: 5, credits: 40 }));
    let add = SoldierHoldoutUnitAdd { event_id: 5, unit_id: DEFENDER, kind: 1, max_health: 300.0 };
    units.apply(&AnyMessage::SoldierHoldoutUnitAdd(add));
    assert_eq!(
        holdout(&rt, "return e:GetBuildCredits(), e:GetMaxAuxiliaryHealth(), e:GetAuxiliaryHealth()"),
        ["Integer(40)", "Integer(300)", "Integer(1)"]
    );
}
