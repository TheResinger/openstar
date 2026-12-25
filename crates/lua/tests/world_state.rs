//! 0x00F1 WorldSettings, the pending-removal warning (0x0689, 0x0687, 0x0688), the nav point flag and the `GameLib`
//! natives over them.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, CancelPendingWorldRemoval0687, CharacterInitialize, CancelPendingWorldRemoval0688, PendingWorldRemovalWarning,
    ServerTimeOfDay, WorldSettings,
};
use openstar_lua::{ClientRequest, GameInfo, GameLib, LuaRuntime, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval(
        "t",
        "require 'GameLib' Log = {} Obj = {} \
         for _, e in ipairs({'PendingWorldRemovalWarning', 'PendingWorldRemovalCancel', 'NavPointSet', 'NavPointCleared', \
           'CityDirectionClear'}) do \
           Obj['On' .. e] = function(self, ...) local a = {e} for i = 1, select('#', ...) do a[#a + 1] = tostring(select(i, ...)) end \
             Log[#Log + 1] = table.concat(a, ':') end \
           Apollo.RegisterEventHandler(e, 'On' .. e, Obj) end",
    )
    .unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

fn log(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    eval(rt, "local s = table.concat(Log, ' ') Log = {} return s")
}

#[test]
fn world_settings_until_the_next_world() {
    let (rt, units) = runtime();
    let read = "local s = GameLib.GetInstanceSettings() \
                return GameLib.GetWorldDifficulty(), GameLib.GetWorldPrimeLevel(), s.eWorldDifficulty, s.bWorldForcesLevelScaling";
    // Before 0x00F1: `None` (2).
    assert_eq!(eval(&rt, read), "Integer(2) Integer(0) Integer(2) Boolean(false)");
    let settings = WorldSettings { difficulty: 1, prime_level: 3, flags: 0x01, movement_send_interval_ms: 250 };
    assert!(units.apply(&AnyMessage::WorldSettings(settings)));
    assert_eq!(eval(&rt, read), "Integer(1) Integer(3) Integer(1) Boolean(true)");
    // A world change puts the difficulty back to `None`; the rest stays until the next 0x00F1.
    units.clear();
    assert_eq!(eval(&rt, read), "Integer(2) Integer(3) Integer(2) Boolean(true)");
}

#[test]
fn the_world_clock_runs_on_from_what_the_server_sent() {
    let (rt, units) = runtime();
    let read = "return GameLib.GetWorldTimeOfDay()";
    assert_eq!(units.time_of_day(), None);
    assert_eq!(eval(&rt, read), "Integer(0)");
    // A day of an hour, 48 seconds before midnight.
    units.set_clock(5_000);
    let m = ServerTimeOfDay { game_seconds: 86_352, unknown_04: 0, day_length_seconds: 3_600 };
    assert!(units.apply(&AnyMessage::ServerTimeOfDay(m)));
    assert_eq!(units.time_of_day(), Some(86_352.0));
    units.set_clock(6_500);
    assert_eq!(units.time_of_day(), Some(86_388.0));
    units.set_clock(8_000);
    assert_eq!(eval(&rt, read), "Integer(24)");
}

#[test]
fn the_removal_warning_counts_down_then_cancels() {
    let (rt, units) = runtime();
    let left = "return GameLib.GetPendingRemovalWarningRemaining()";
    assert_eq!(eval(&rt, left), "Integer(0)");
    // Leaving does nothing without a warning.
    eval(&rt, "GameLib.LeavePendingRemovalInstance()");
    assert!(units.drain_requests().is_empty());

    units.set_clock(1000);
    assert!(units.apply(&AnyMessage::PendingWorldRemovalWarning(PendingWorldRemovalWarning { reason: 2 })));
    assert_eq!(log(&rt), r#"String("PendingWorldRemovalWarning:2")"#);
    // No GameFormula row 1123: the 30 s fallback, in whole seconds.
    assert_eq!(eval(&rt, left), "Integer(30)");
    units.set_clock(1999);
    assert_eq!(eval(&rt, left), "Integer(29)");
    eval(&rt, "GameLib.LeavePendingRemovalInstance()");
    assert!(matches!(units.drain_requests().as_slice(), [ClientRequest::LeavePendingRemoval(_)]));
    units.set_clock(30_999);
    assert_eq!(eval(&rt, left), "Integer(0)");
    assert_eq!(log(&rt), "String(\"\")");
    units.set_clock(31_000);
    assert_eq!(log(&rt), r#"String("PendingWorldRemovalCancel")"#);
    assert_eq!(eval(&rt, left), "Integer(0)");
}

#[test]
fn the_server_cancels_the_warning() {
    let (rt, units) = runtime();
    for cancel in [
        AnyMessage::CancelPendingWorldRemoval0687(CancelPendingWorldRemoval0687 {}),
        AnyMessage::CancelPendingWorldRemoval0688(CancelPendingWorldRemoval0688 {}),
    ] {
        assert!(units.apply(&AnyMessage::PendingWorldRemovalWarning(PendingWorldRemovalWarning { reason: 0 })));
        assert!(units.apply(&cancel));
        assert_eq!(log(&rt), r#"String("PendingWorldRemovalWarning:0 PendingWorldRemovalCancel")"#);
        assert_eq!(eval(&rt, "return GameLib.GetPendingRemovalWarningRemaining()"), "Integer(0)");
    }
}

#[test]
fn clearing_the_nav_point() {
    let (rt, _) = runtime();
    assert_eq!(eval(&rt, "return GameLib.IsNavPointSet()"), "Boolean(false)");
    eval(&rt, "GameLib.ClearNavPoint()");
    assert_eq!(log(&rt), r#"String("NavPointCleared")"#);
    assert_eq!(eval(&rt, "return GameLib.IsNavPointSet()"), "Boolean(false)");
}

#[test]
fn setting_the_nav_point_needs_a_player() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return GameLib.CanSetNavPoint()"), "Boolean(false)");
    eval(&rt, "GameLib.SetNavPoint({x = 1, y = 2, z = 3}, 7)");
    assert_eq!(log(&rt), r#"String("")"#);
    assert_eq!(eval(&rt, "return GameLib.IsNavPointSet()"), "Boolean(false)");
    units.set_player(Some(1));
    assert_eq!(eval(&rt, "return GameLib.CanSetNavPoint()"), "Boolean(true)");
    eval(&rt, "GameLib.SetNavPoint({x = 1, y = 2, z = 3}, 7)");
    rt.eval("t", "Obj.OnNavPointSet = function(_, t) Log[1] = t.x + 10 * t.y + 100 * t.z end").unwrap();
    assert_eq!(log(&rt), r#"String("321")"#);
    assert_eq!(eval(&rt, "return GameLib.IsNavPointSet()"), "Boolean(true)");
    assert_eq!(units.world_state().nav_point, ([1.0, 2.0, 3.0], 7));
    eval(&rt, "GameLib.ClearNavPoint()");
    assert_eq!(units.world_state().nav_point, ([0.0; 3], 0));
}

#[test]
fn the_realm_pvp_flag_comes_from_character_initialize() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return GameLib.IsPvpServer()"), "Boolean(false)");
    units.apply(&AnyMessage::CharacterInitialize(CharacterInitialize { unknown_4f4: true, ..Default::default() }));
    assert_eq!(eval(&rt, "return GameLib.IsPvpServer()"), "Boolean(true)");
    // A world change keeps it (only 0x025E writes it).
    units.clear();
    assert_eq!(eval(&rt, "return GameLib.IsPvpServer()"), "Boolean(true)");
}

#[test]
fn the_interact_hint_arrow_starts_as_none() {
    let (rt, units) = runtime();
    let get = "local o = GameLib.GetInteractHintArrowObject() \
               return o.eHintArrowType, o.nExtraData, type(o.objTarget), tostring(o.objTarget)";
    // World creation's None (FUN_1403e1400): objTarget is the number 0.
    assert_eq!(eval(&rt, get), r#"Integer(10) Integer(0) String("number") String("0")"#);
    // A unit target: the unit while the client knows it, left out once it is gone.
    units.insert(42, openstar_lua::UnitState::default());
    units.set_hint_arrow(6, 42, 0);
    assert_eq!(eval(&rt, "return GameLib.GetInteractHintArrowObject().objTarget == GameLib.GetUnitById(42)"), "Boolean(true)");
    units.set_hint_arrow(6, 99, 0);
    assert_eq!(eval(&rt, get), r#"Integer(6) Integer(0) String("nil") String("nil")"#);
    // A quest the client has no record of, with its objective index as the extra data.
    units.set_hint_arrow(1, 5, 2);
    assert_eq!(eval(&rt, get), r#"Integer(1) Integer(2) String("nil") String("nil")"#);
    // The nav point: what `GetNavPoint` gives.
    units.set_player(Some(42));
    eval(&rt, "GameLib.SetNavPoint({x = 1, y = 2, z = 3}, 7)");
    units.set_hint_arrow(8, 0, 0);
    let point = "local t = GameLib.GetInteractHintArrowObject().objTarget return t.tPosition.y, t.nMapZoneId";
    assert_eq!(eval(&rt, point), "Integer(2) Integer(7)");
}

#[test]
fn a_quest_is_the_hint_arrows_target() {
    use openstar_lua::quest_log::{QuestData, QuestRow};
    let quests = QuestData { quests: [(5, QuestRow::default())].into(), ..Default::default() };
    let units = std::rc::Rc::new(Units::new(Formulas::from_rows([])).with_quest_data(quests));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(std::rc::Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "require 'GameLib'").unwrap();
    rt.lua().globals().set("Q", openstar_lua::LuaQuest(5)).unwrap();
    eval(&rt, "GameLib.SetInteractHintArrowObject(Q, 1)");
    let get = "local o = GameLib.GetInteractHintArrowObject() return o.eHintArrowType, o.nExtraData, o.objTarget == Q";
    assert_eq!(eval(&rt, get), "Integer(1) Integer(1) Boolean(true)");
}


#[test]
fn setting_the_interact_hint_arrow() {
    let (rt, units) = runtime();
    let get = "local o = GameLib.GetInteractHintArrowObject() return o.eHintArrowType, o.nExtraData";
    let target =
        |id: u32| format!("return GameLib.GetInteractHintArrowObject().objTarget == GameLib.GetUnitById({id})");
    units.insert(1, openstar_lua::UnitState::default());
    units.set_player(Some(1));
    units.insert(42, openstar_lua::UnitState::default());
    eval(&rt, "GameLib.SetInteractHintArrowObject(GameLib.GetUnitById(42))");
    assert_eq!(eval(&rt, get), "Integer(6) Integer(0)");
    assert_eq!(eval(&rt, &target(42)), "Boolean(true)");

    // A hostile unit is refused while it and the player are both PvP flagged.
    let flagged = openstar_lua::zone::PVP_FLAGGED;
    units.update(1, |u| u.pvp_flags = flagged);
    let mut foe = openstar_lua::UnitState { pvp_flags: flagged, ..Default::default() };
    foe.aggro.insert(1, 5);
    units.insert(43, foe);
    eval(&rt, "GameLib.SetInteractHintArrowObject(GameLib.GetUnitById(43))");
    assert_eq!(eval(&rt, &target(42)), "Boolean(true)");
    // Without the player's flag it is taken.
    units.update(1, |u| u.pvp_flags = 0);
    eval(&rt, "GameLib.SetInteractHintArrowObject(GameLib.GetUnitById(43))");
    assert_eq!(eval(&rt, &target(43)), "Boolean(true)");

    // Anything else: None, or the nav point once it is not at the origin.
    eval(&rt, "GameLib.SetInteractHintArrowObject(nil)");
    assert_eq!(eval(&rt, get), "Integer(10) Integer(0)");
    eval(&rt, "GameLib.SetNavPoint({x = 1, y = 0, z = 0}, 7)");
    eval(&rt, "GameLib.SetInteractHintArrowObject({})");
    assert_eq!(eval(&rt, get), "Integer(8) Integer(0)");
}

#[test]
fn clearing_the_city_direction_fires_its_id() {
    let (rt, _) = runtime();
    eval(&rt, "GameLib.ClearCityDirection()");
    assert_eq!(log(&rt), r#"String("CityDirectionClear:0")"#);
}

#[test]
fn opening_fortunes_does_nothing_without_a_store_or_fortunes_manager() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return GameLib.OpenFortunes()"), "");
    assert_eq!(log(&rt), r#"String("")"#);
    assert!(units.drain_requests().is_empty());
}

#[test]
fn gear_score_and_attribute_points_come_from_character_initialize() {
    let (rt, units) = runtime();
    const GET: &str = "return GameLib.GetGearScore(), GameLib.GetAttributePoints()";
    assert_eq!(eval(&rt, GET), "Integer(0) Integer(0)");
    let m = CharacterInitialize {
        unknown_4f0: 123.25f32.to_bits(),
        unknown_d8_to_e0: [0, (-3i32) as u32, 0],
        ..Default::default()
    };
    units.apply(&AnyMessage::CharacterInitialize(m));
    assert_eq!(eval(&rt, GET), "Number(123.25) Integer(-3)");
}

#[test]
fn the_nav_point_arrow_follows_the_distance() {
    use openstar_lua::world_state::NavArrow;
    let (rt, units) = runtime();
    // Nothing without a player, then nothing without a nav point.
    eval(&rt, "GameLib.ShowNavPointHintArrow()");
    assert_eq!(units.world_state().nav_arrow, None);
    units.set_player(Some(1));
    eval(&rt, "GameLib.ShowNavPointHintArrow()");
    assert_eq!(units.world_state().nav_arrow, None);
    // Far away: the explorer arrow.
    eval(&rt, "GameLib.SetNavPoint({x = 100, y = 0, z = 0}, 7)");
    eval(&rt, "GameLib.ShowNavPointHintArrow()");
    assert_eq!(units.world_state().nav_arrow, Some(NavArrow::Explorer));
    // Within 5 horizontally and 10 vertically: the destination arrow.
    units.set_player_position([97.0, 9.5, 4.0]);
    eval(&rt, "GameLib.ShowNavPointHintArrow()");
    assert_eq!(units.world_state().nav_arrow, Some(NavArrow::Destination));
    // Close horizontally but over 10 below.
    units.set_player_position([100.0, -10.5, 0.0]);
    eval(&rt, "GameLib.ShowNavPointHintArrow()");
    let model = units.world_state().nav_arrow.map(NavArrow::model);
    assert_eq!(model, Some(openstar_lua::world_state::EXPLORER_ARROW_MODEL));
}

mod instance_settings {
    //! 0x0164 InstanceSettingsDialog, 0x0155 / 0x0154 and `SetInstanceSettings` / `ResetSingleInstance` /
    //! `OnClosedInstanceSettings`.

    use openstar_lua::openstar_wire::{
        AnyMessage, CloseInstanceSettings, InstanceResetError, InstanceResetSingleResult, InstanceSettingsDialog,
        ResetSingleInstance, SelectInstanceSettings, SetInteraction,
    };
    use openstar_lua::ClientRequest;

    use super::{eval, runtime};

    fn dialog(unit_id: u32) -> AnyMessage {
        AnyMessage::InstanceSettingsDialog(InstanceSettingsDialog {
            unit_id,
            difficulty_flags: 2,
            instance_flags: 0x201,
            unknown_c: 1,
            unknown_10: 9,
            unknown_11: 4,
            unknown_12: 50,
            existing_scaling: true,
            unknown_18: 3,
            is_raid: false,
            prime_allowed: true,
        })
    }

    #[test]
    fn the_dialog_event_and_the_reset_results() {
        let (rt, units) = runtime();
        rt.eval(
            "t",
            "Seen = {} Dlg = {} \
             function Dlg:OnShow(t) local k = {} for key, v in pairs(t) do k[#k + 1] = key .. '=' .. tostring(v) end \
               table.sort(k) Seen[#Seen + 1] = table.concat(k, ',') end \
             function Dlg:OnReset(b) Seen[#Seen + 1] = 'reset:' .. tostring(b) end \
             Apollo.RegisterEventHandler('ShowInstanceGameModeDialog', 'OnShow', Dlg) \
             Apollo.RegisterEventHandler('OnInstanceResetResult', 'OnReset', Dlg)",
        )
        .unwrap();
        units.apply(&dialog(77));
        units.apply(&AnyMessage::InstanceResetSingleResult(InstanceResetSingleResult {
            instance_or_world_id: 5,
            succeeded: true,
        }));
        units.apply(&AnyMessage::InstanceResetError(InstanceResetError { error_or_portal_id: 0 }));
        rt.fire_unit_events();
        assert_eq!(
            eval(&rt, "return table.concat(Seen, ' | ')"),
            "String(\"bDifficultyNormal=false,bDifficultyVeteran=true,bExistingScaling=true,bFlagsScaling=true,\
             bHasPrimeLevels=true,bIsRaid=false,bPrimeAllowed=true,nExistingDifficulty=1,nExistingPrimeLevel=3,\
             nMaxPrimeLevelGroup=4,nMaxPrimeLevelWorld=9,nScalingLevel=50 | reset:true | reset:false\")"
        );
        assert_eq!(units.world_state().portal_unit, 77);
    }

    #[test]
    fn enter_reset_and_close_send_the_portal() {
        let (rt, units) = runtime();
        units.apply(&dialog(77));
        rt.eval("t", "GameLib.ResetSingleInstance()").unwrap();
        assert_eq!(
            units.drain_requests(),
            vec![ClientRequest::ResetSingleInstance(ResetSingleInstance { portal_unit_id: 77 })]
        );
        // A difficulty above Veteran sends nothing and keeps the portal.
        rt.eval("t", "GameLib.SetInstanceSettings(2, 1, 4)").unwrap();
        assert!(units.drain_requests().is_empty());
        rt.eval("t", "GameLib.SetInstanceSettings('1', 7, 4)").unwrap();
        assert_eq!(
            units.drain_requests(),
            vec![ClientRequest::SelectInstanceSettings(SelectInstanceSettings {
                portal_unit_id: 77,
                difficulty: 1,
                prime_level: 4,
                rally: 1,
            })]
        );
        assert_eq!(units.world_state().portal_unit, 0);

        // Closing without notifying only forgets the portal; with it, the interaction ends and 0x00D2 goes out.
        units.apply(&dialog(78));
        assert_eq!(eval(&rt, "return GameLib.OnClosedInstanceSettings(false)"), "Boolean(false)");
        assert!(units.drain_requests().is_empty());
        assert_eq!(units.world_state().portal_unit, 0);
        units.apply(&dialog(79));
        rt.eval("t", "GameLib.OnClosedInstanceSettings(true)").unwrap();
        assert_eq!(
            units.drain_requests(),
            vec![
                ClientRequest::SetInteraction(SetInteraction { unit_id: 0, interaction_type: 0x65 }),
                ClientRequest::CloseInstanceSettings(CloseInstanceSettings { portal_unit_id: 79 }),
            ]
        );
    }
}

#[test]
fn a_city_direction_is_marked_at_its_nearest_location_while_the_interaction_is_open() {
    use std::collections::HashMap;

    use openstar_lua::path_episode::{PathData, WorldLocation};
    use openstar_lua::world_state::CityDirectionRow;
    use openstar_lua::zone::ZoneRow;

    let zones = HashMap::from([(10, ZoneRow::default()), (11, ZoneRow { parent: 10, ..ZoneRow::default() })]);
    let mut path = PathData::default();
    let at = |x, y, z| WorldLocation { position: [x, y, z], ..WorldLocation::default() };
    path.world_locations = HashMap::from([(501, at(100.0, 0.0, 0.0)), (502, at(3.0, 4.0, 0.0)), (503, at(-3.0, -4.0, 0.0))]);
    let row = |name: &str, zone| CityDirectionRow { kind: 1, name: name.into(), zone, locations: [501, 502, 503, 999] };
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_world_zones(zones)
            .with_path_data(path)
            .with_city_directions(HashMap::from([(7, row("Bank", 10)), (8, row("Mailbox", 12))])),
    );
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval(
        "t",
        "require 'GameLib' Log = {} Obj = {} \
         function Obj:OnCityDirectionClear(id) Log[#Log + 1] = 'Clear:' .. id end \
         function Obj:OnCityDirectionsClose() Log[#Log + 1] = 'Close' end \
         function Obj:OnCityDirectionMarked(t) \
           Log[#Log + 1] = string.format('Marked:%d:%s:%g,%g,%g', t.idDestination, t.strName, t.tLoc.x, t.tLoc.y, t.tLoc.z) end \
         for _, e in ipairs({'CityDirectionClear', 'CityDirectionsClose', 'CityDirectionMarked'}) do \
           Apollo.RegisterEventHandler(e, 'On' .. e, Obj) end",
    )
    .unwrap();
    units.set_player_zone(11);
    units.set_player_position([1.0, 1.0, 0.0]);
    const MARK: &str = "return GameLib.MarkCityDirection(7)";
    // No interaction: nothing.
    assert_eq!(eval(&rt, MARK), "Boolean(false)");
    units.set_interaction(40, 0x50);
    assert_eq!(eval(&rt, MARK), "Boolean(false)");
    units.set_interaction(40, 0x51);
    // A direction for another zone.
    assert_eq!(eval(&rt, "return GameLib.MarkCityDirection(8)"), "Boolean(false)");
    units.drain_requests();
    // 502 and 503 are equally near; the first wins.
    assert_eq!(eval(&rt, MARK), "Boolean(true)");
    assert_eq!(log(&rt), r#"String("Marked:7:Bank:3,4,0 Close")"#);
    assert_eq!((units.world_state().city_direction, units.world_state().city_direction_location), (7, 502));
    let sent = units.drain_requests();
    assert!(
        matches!(sent.as_slice(), [ClientRequest::SetInteraction(m)] if m.unit_id == 0 && m.interaction_type == 0x65),
        "{sent:?}"
    );
    // The interaction has ended.
    assert_eq!(eval(&rt, MARK), "Boolean(false)");
    // Marking again clears the old one first.
    units.set_interaction(40, 0x51);
    units.set_player_position([-3.0, -4.0, 1.0]);
    assert_eq!(eval(&rt, MARK), "Boolean(true)");
    assert_eq!(log(&rt), r#"String("Clear:7 Marked:7:Bank:-3,-4,0 Close")"#);
    assert_eq!(units.world_state().city_direction_location, 503);
    eval(&rt, "GameLib.ClearCityDirection()");
    assert_eq!(log(&rt), r#"String("Clear:7")"#);
    assert_eq!((units.world_state().city_direction, units.world_state().city_direction_location), (0, 0));
}
