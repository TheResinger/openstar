//! The windows a path's units open once the server answers the interaction: 0x066D for the Settler's depot, 0x0676 for the
//! Soldier's tower defense and 0x0667 for the Scientist's experiment, and the activation rows that lead there.

use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use openstar_lua::activation::{ActivationTables, CreatureActivation};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::*;
use openstar_lua::path_episode::{PathData, PathEpisodeRow, PathMissionRow};
use openstar_lua::settler_hub::{SettlerHubRow, SettlerImprovementGroupRow};
use openstar_lua::soldier_event::SoldierEventRow;
use openstar_lua::ui_event::EventArg;
use openstar_lua::{ClientRequest, LuaRuntime, UnitState, Units};

const PLAYER: u32 = 1;
const UNIT: u32 = 2;
const CREATURE: u32 = 10;
const EVENT: u32 = 5;
const HUB: u32 = 6;
const EXPERIMENT: u32 = 7;

/// A player on `path`, whose episode 8 has the mission 71 of type `mission_type` about `object_id`, 2 m from a unit of
/// the creature row `c`.
fn store(path: u8, mission_type: u32, object_id: u32, c: CreatureActivation) -> Units {
    let mut d = PathData::default();
    d.episodes.insert(8, PathEpisodeRow { path_type: path.into(), ..Default::default() });
    d.missions.insert(71, PathMissionRow { mission_type, object_id, episode: 8, path_type: path.into(), ..Default::default() });
    d.soldier_events.insert(EVENT, SoldierEventRow { kind: 4, ..Default::default() });
    d.settler_hubs.insert(HUB, SettlerHubRow::default());
    d.settler_depots.insert(CREATURE, HUB);
    d.settler_groups.insert(40, SettlerImprovementGroupRow { hub: HUB, name: "Taxi".into(), avenue: 2 });
    d.settler_groups.insert(41, SettlerImprovementGroupRow { hub: 99, ..Default::default() });
    let tables = ActivationTables { creatures: HashMap::from([(CREATURE, c)]), ..Default::default() };
    let u = Units::new(Formulas::from_rows([])).with_path_data(d).with_activation_tables(tables);
    u.insert(PLAYER, UnitState { kind: 20, path: path.into(), ..Default::default() });
    u.insert(UNIT, UnitState { creature_id: CREATURE, ..Default::default() });
    u.set_player(Some(PLAYER));
    u.set_player_position([0.0; 3]);
    u.set_unit_positions([(UNIT, [0.0, 0.0, -2.0])].into_iter());
    u.apply(&AnyMessage::PathInitialization(PathInitialization {
        active_path: path,
        path_xp: [0; 4],
        unlocked_paths: 0xf,
        last_change_days: 0.0,
    }));
    mission(&u, false);
    u.apply(&AnyMessage::PathSetCurrentEpisode(PathSetCurrentEpisode { episode_id: 8, ..Default::default() }));
    settle(&u);
    u
}

fn mission(u: &Units, complete: bool) {
    let record = PathMissionRecord { mission_id: 71, complete, ..Default::default() };
    let m = PathEpisodeSnapshot { episode_id: 8, missions: vec![record], ..Default::default() };
    u.apply(&AnyMessage::PathEpisodeSnapshot(m));
    settle(u);
}

fn settle(u: &Units) {
    u.activations_changed();
    u.drain_ui_events();
    u.drain_requests();
}

fn fired(u: &Units, name: &str) -> Option<Vec<EventArg>> {
    u.drain_ui_events().into_iter().find(|e| e.name == name).map(|e| e.args)
}

fn interact(u: &Units, row: u8) {
    assert_eq!(u.primary_activation(UNIT).id, u32::from(row));
    assert!(u.act_on(UNIT));
    let sent = ClientRequest::SetInteraction(SetInteraction { unit_id: UNIT, interaction_type: row });
    assert_eq!(u.drain_requests(), [sent]);
}

#[test]
fn a_tower_defense_is_built_in_its_setup() {
    let u = store(0, 0, EVENT, CreatureActivation { soldier_mission: 71, ..Default::default() });
    let status = |mode| {
        let m = SoldierHoldoutStatus { event_id: EVENT as u16, mode, ..Default::default() };
        u.apply(&AnyMessage::SoldierHoldoutStatus(m));
        settle(&u);
    };
    let open = AnyMessage::SoldierBuildOpen(SoldierBuildOpen { unit_id: UNIT, event_id: EVENT as u16, tower_ids: vec![3, 9] });
    interact(&u, 0x21);
    // Not in setup.
    u.apply(&open);
    assert_eq!(fired(&u, "InvokeSoldierBuild"), None);
    status(1);
    assert_eq!(u.primary_activation(UNIT).name, "SoldierBuild");
    u.apply(&open);
    assert_eq!(fired(&u, "InvokeSoldierBuild"), Some(vec![EventArg::Unit(UNIT), EventArg::SoldierEvent(EVENT)]));
    assert_eq!(u.holdout_status(EVENT).built, BTreeSet::from([3, 9]));
    // Under way it offers nothing, and nothing opens without the interaction.
    status(3);
    assert_eq!(u.primary_activation(UNIT).name, "");
    status(1);
    u.end_interaction();
    u.drain_ui_events();
    u.apply(&open);
    assert_eq!(fired(&u, "InvokeSoldierBuild"), None);
}

#[test]
fn a_depot_offers_its_improvements() {
    let u = Rc::new(store(1, 0x13, HUB, CreatureActivation::default()));
    let open = |group_ids| {
        u.apply(&AnyMessage::SettlerDepotOpen(SettlerDepotOpen { depot_unit_id: UNIT, group_ids }));
        fired(&u, "InvokeSettlerBuild")
    };
    assert_eq!(open(vec![40]), None);
    interact(&u, 0x1E);
    assert_eq!(open(vec![]), None);
    // One without a hub and one without a row are left out.
    let list = EventArg::List(vec![EventArg::SettlerImprovement(40)]);
    assert_eq!(open(vec![40, 41, 42]), Some(vec![EventArg::Unit(UNIT), list]));

    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&u));
    rt.eval(
        "t",
        "Obj = {} function Obj:OnBuild(unit, list) Got = #list .. list[1]:GetName() .. list[1]:GetAvenueType() end \
         Apollo.RegisterEventHandler('InvokeSettlerBuild', 'OnBuild', Obj)",
    )
    .unwrap();
    u.apply(&AnyMessage::SettlerDepotOpen(SettlerDepotOpen { depot_unit_id: UNIT, group_ids: vec![40] }));
    rt.fire_unit_events();
    assert_eq!(rt.lua().load("return Got").eval::<String>().unwrap(), "1Taxi2");
}

#[test]
fn an_experiment_opens_for_a_mission_in_progress() {
    let u = store(2, 0x16, EXPERIMENT, CreatureActivation { experimentation: EXPERIMENT, ..Default::default() });
    let open = || {
        u.apply(&AnyMessage::ExperimentationOpen(ExperimentationOpen { unit_id: UNIT, pattern: [1, 2, 3, 1] }));
        fired(&u, "InvokeScientistExperimentation")
    };
    assert_eq!(open(), None);
    interact(&u, 0x1D);
    assert_eq!(open(), Some(vec![EventArg::PathMission(71)]));
    mission(&u, true);
    assert_eq!(open(), None);
    assert_eq!(u.primary_activation(UNIT).name, "");
}
