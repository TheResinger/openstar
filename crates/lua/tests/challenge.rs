//! `ChallengesLib.GetActiveChallengeList` (`FUN_1407109c0`) and the `Game.Challenges` getters over the entries
//! 0x00C7 ChallengeStateList keeps (`FUN_14048ded0`).

use std::rc::Rc;

use openstar_lua::challenge::{ChallengeDef, ChallengeTables};
use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{
    AnyMessage, ChallengeActionRequest, ChallengeEntry, ChallengeEventNotify, ChallengeStateList, RewardProperties,
    RewardPropertyEntry,
};
use openstar_lua::{ChallengesLib, ChallengesTypeLib, ClientRequest, LuaRuntime, UnitState, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let def = |kind, flags, name: &str| ChallengeDef {
        kind,
        flags,
        completion_total: -1,
        restriction_zone: 7,
        zone: 5,
        tier_counts: vec![1, 2, 3],
        name: name.into(),
        description: "Kill them".into(),
        location_name: "Hill".into(),
        ..Default::default()
    };
    let tables = ChallengeTables {
        defs: [(100, def(0, 0x8, "Kill")), (101, def(5, 0x10, "Collect")), (102, def(2, 0, "Ride")), (103, def(0, 0, "Fight"))]
            .into_iter()
            .collect(),
    };
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_challenge_tables(tables));
    units.insert(1, UnitState { kind: 20, ..Default::default() });
    units.set_player(Some(1));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(ChallengesLib).unwrap();
    rt.register(ChallengesTypeLib).unwrap();
    rt.eval(
        "t",
        "ChallengesLib = require 'ChallengesLib' Challenges = require 'Challenges' Log = {} \
         Obj = { Time = function(_, id) Log[#Log + 1] = 'time:' .. id end, \
                 Updated = function(_, id) Log[#Log + 1] = 'updated:' .. id end } \
         Apollo.RegisterEventHandler('ChallengeTimeUpdated', 'Time', Obj) \
         Apollo.RegisterEventHandler('ChallengeUpdated', 'Updated', Obj)",
    )
    .unwrap();
    (rt, units)
}

fn entry(id: u16, kind: u8, in_area: bool, activated: bool) -> ChallengeEntry {
    ChallengeEntry {
        challenge_id: id,
        challenge_type: kind,
        in_start_area: in_area,
        is_activated: activated,
        ..Default::default()
    }
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    let v = rt.eval("t", code).unwrap();
    v.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

fn log(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    eval(rt, "local s = table.concat(Log, ',') Log = {} return s")
}

const LIST: &str = "local ids = {} for id, c in pairs(ChallengesLib.GetActiveChallengeList()) do \
    ids[#ids + 1] = id .. '/' .. c:GetId() .. '/' .. c:GetType() .. '/' .. tostring(c:IsActivated()) end \
    table.sort(ids) return table.concat(ids, ';')";

#[test]
fn the_running_and_nearby_challenges_are_listed() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, LIST), "String(\"\")");
    let list = |entries| AnyMessage::ChallengeStateList(ChallengeStateList { entries });
    units.apply(&list(vec![
        entry(100, 0, false, true),
        entry(101, 4, true, false),
        entry(102, 2, false, false),
        // Kept, but not listed: no Challenge.tbl row.
        entry(999, 1, true, true),
    ]));
    assert_eq!(log(&rt), "String(\"time:100,updated:100,time:101,time:102,time:999,updated:999\")");
    assert_eq!(eval(&rt, LIST), "String(\"100/100/0/true;101/101/4/false\")");
    assert_eq!(units.challenges().active(0), Some(100));
    assert_eq!(
        eval(&rt, "local c = ChallengesLib.GetActiveChallengeList()[100] \
                   return Challenges.is(c), Challenges.is({}), c == ChallengesLib.GetActiveChallengeList()[100]"),
        "Boolean(true) Boolean(false) Boolean(true)"
    );

    // Still running: ChallengeUpdated again. Stopped: the slot empties, with no ChallengeUpdated.
    units.apply(&list(vec![entry(100, 0, false, true)]));
    assert_eq!(log(&rt), "String(\"time:100,updated:100\")");
    units.apply(&list(vec![entry(100, 0, false, false)]));
    assert_eq!(log(&rt), "String(\"time:100\")");
    assert_eq!(units.challenges().active(0), None);
    assert_eq!(eval(&rt, LIST), "String(\"101/101/4/false\")");
}

#[test]
fn the_getters_read_the_entry_and_definition() {
    let (rt, units) = runtime();
    units.set_clock(10_000);
    let running = ChallengeEntry {
        active_time_remaining_ms: 90_000,
        duration_ms: 120_000,
        current_tier: 2,
        completion_count: 4,
        ..entry(100, 0, false, true)
    };
    let cooling = ChallengeEntry { cooldown_remaining_ms: 35_000, is_in_cooldown: true, ..entry(102, 2, true, false) };
    // Charged (flags 0x10) with no charges left: in cooldown whatever the flag says.
    let charged = ChallengeEntry { remaining_charges: 0, ..entry(101, 4, true, false) };
    units.apply(&AnyMessage::ChallengeStateList(ChallengeStateList { entries: vec![running, cooling, charged] }));
    units.set_clock(40_000);
    let get = |id: u32| {
        eval(
            &rt,
            &format!(
                "local c = ChallengesLib.GetActiveChallengeList()[{id}] \
                 return c:GetTimer(), c:GetDuration(), tostring(c:IsInCooldown()), c:GetCurrentTier(), \
                 c:GetCompletionCount(), c:GetCompletionTotal(), tostring(c:IsTimeTiered()), c:GetName() .. '/' .. c:GetDescription()"
            ),
        )
    };
    assert_eq!(get(100), "Number(60.000003814697266) Number(120.00000762939453) String(\"false\") Integer(2) Integer(4) Integer(-1) String(\"true\") String(\"Kill/Kill them\")");
    assert_eq!(get(102), "Integer(5) Integer(0) String(\"true\") Integer(0) Integer(0) Integer(-1) String(\"false\") String(\"Ride/Kill them\")");
    assert_eq!(get(101), "Integer(0) Integer(0) String(\"true\") Integer(0) Integer(0) Integer(-1) String(\"false\") String(\"Collect/Kill them\")");
}

#[test]
fn zone_info_names_the_zones() {
    use openstar_lua::zone::ZoneRow;
    let tables = ChallengeTables {
        defs: [(
            100,
            ChallengeDef { zone: 5, restriction_zone: 7, location_name: "Hill".into(), tier_counts: vec![1], ..Default::default() },
        )]
        .into_iter()
        .collect(),
    };
    let zones = [(5, ZoneRow { name: "Algoroc".into(), ..Default::default() })].into_iter().collect();
    let units =
        Rc::new(Units::new(Formulas::from_rows([])).with_challenge_tables(tables).with_world_zones(zones));
    units.insert(1, UnitState { kind: 20, ..Default::default() });
    units.set_player(Some(1));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(ChallengesLib).unwrap();
    units.apply(&AnyMessage::ChallengeStateList(ChallengeStateList { entries: vec![entry(100, 0, true, false)] }));
    let v = rt
        .eval(
            "t",
            "local c = require('ChallengesLib').GetActiveChallengeList()[100] \
             local z, r = c:GetZoneInfo(), c:GetZoneRestrictionInfo() \
             return z.idZone, z.strZoneName, r.idSubZone, r.strLocationName, r.strSubZoneName",
        )
        .unwrap();
    assert_eq!(
        format!("{v:?}"),
        "MultiValue([Integer(5), String(\"Algoroc\"), Integer(7), String(\"Hill\"), String(\"\")])"
    );
}

#[test]
fn distance_is_to_the_picked_location_in_the_start_area() {
    use openstar_lua::path_episode::{PathData, WorldLocation};
    use openstar_lua::quest_direction::{QuestDirectionEntryRow, QuestDirectionRow, QuestDirectionTables};
    use openstar_lua::{GameInfo, GameLib};
    let def = |start, indicator, qd| ChallengeDef {
        restriction_zone: 3,
        start_location: start,
        indicator,
        quest_directions: [0, qd],
        tier_counts: vec![1],
        ..Default::default()
    };
    let tables = ChallengeTables {
        defs: [(100, def(501, 502, 0)), (101, def(0, 502, 0)), (102, def(501, 502, 9)), (103, def(501, 502, 4))]
            .into_iter()
            .collect(),
    };
    // Quest direction 4: one entry with no zone, at 503 (6 m south).
    let mut directions = QuestDirectionTables::default();
    directions.entries.insert(1, QuestDirectionEntryRow { location: 503, ..Default::default() });
    directions.directions.insert(4, QuestDirectionRow { entries: vec![1], ..Default::default() });
    let mut path = PathData::default();
    path.world_locations
        .insert(501, WorldLocation { radius: 2.0, position: [3.0, 0.0, 4.0], world: 7, phases: 1, ..Default::default() });
    path.world_locations.insert(502, WorldLocation { position: [0.0, 0.0, 10.0], world: 7, phases: 1, ..Default::default() });
    path.world_locations.insert(503, WorldLocation { position: [0.0, 0.0, -6.0], world: 7, phases: 1, ..Default::default() });
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_challenge_tables(tables)
            .with_path_data(path)
            .with_quest_directions(directions),
    );
    units.insert(1, UnitState { kind: 20, ..Default::default() });
    units.set_player(Some(1));
    units.set_player_position([0.0, 0.0, 0.0]);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(ChallengesLib).unwrap();
    let info = Rc::new(GameInfo::default());
    info.world_id.set(7);
    rt.register(GameLib::new(Rc::clone(&info))).unwrap();
    let list = |entries| AnyMessage::ChallengeStateList(ChallengeStateList { entries });
    // 100 points at its start location (not less the radius), 101 (no start location) at its indicator; 102's
    // inactive quest direction 9 is not in the table, so the empty one's fallback finds nothing and the start
    // location stands; 103's quest direction 4 points at 503.
    let entries = vec![entry(100, 0, true, false), entry(101, 1, true, false), entry(102, 2, true, false), entry(103, 3, true, false)];
    units.apply(&list(entries));
    rt.eval("t", "C = require('ChallengesLib').GetActiveChallengeList()").unwrap();
    let dist = |id: u32| rt.eval("t", &format!("return C[{id}]:GetDistance()"));
    assert_eq!(format!("{:?}", dist(100).unwrap()), "MultiValue([Integer(5)])");
    assert_eq!(format!("{:?}", dist(101).unwrap()), "MultiValue([Integer(10)])");
    assert_eq!(format!("{:?}", dist(102).unwrap()), "MultiValue([Integer(5)])");
    assert_eq!(format!("{:?}", dist(103).unwrap()), "MultiValue([Integer(6)])");
    // Running: the indicator; out of the start area: FLT_MAX.
    units.apply(&list(vec![entry(100, 0, true, true), entry(101, 1, false, false)]));
    assert_eq!(format!("{:?}", dist(100).unwrap()), "MultiValue([Integer(10)])");
    assert_eq!(format!("{:?}", dist(101).unwrap()), "MultiValue([Number(340282346638528860000000000000000000000)])");
}

#[test]
fn counts_and_tiers_follow_the_first_entry() {
    let (rt, units) = runtime();
    let plain = ChallengeEntry {
        current_count: 3,
        total_count: 5,
        current_tier: 1,
        tier_goal_counts: [10, 20, u32::MAX],
        ..entry(102, 2, true, false)
    };
    // Time-tiered (flags 0x8): the count is `+0x1c`, the goals in seconds.
    let timed = ChallengeEntry {
        total_count: 2,
        progress_or_checklist_bits: 45,
        tier_goal_counts: [30_000, 60_000, 90_000],
        ..entry(100, 0, true, false)
    };
    // A Combat challenge counting in percent: through tier 1 (goal 10) towards the last goal (40).
    let percent = ChallengeEntry {
        total_count: 80,
        progress_or_checklist_bits: 50,
        current_tier: 1,
        tier_goal_counts: [10, 20, 40],
        ..entry(103, 0, true, false)
    };
    units.apply(&AnyMessage::ChallengeStateList(ChallengeStateList { entries: vec![plain.clone(), timed, percent] }));
    // A later entry changes the counts but neither the goals nor the display tier.
    let later = ChallengeEntry { current_count: 4, current_tier: 2, tier_goal_counts: [7, 8, 9], ..plain };
    units.apply(&AnyMessage::ChallengeStateList(ChallengeStateList { entries: vec![later] }));
    let get = |id: u32| {
        eval(
            &rt,
            &format!(
                "local c = ChallengesLib.GetActiveChallengeList()[{id}] local g = {{}} \
                 for i, t in ipairs(c:GetAllTierCounts()) do g[i] = t.nGoalCount end \
                 return c:GetCurrentCount(), c:GetTotalCount(), c:GetDisplayTier(), table.concat(g, ',')"
            ),
        )
    };
    assert_eq!(get(102), r#"Integer(4) Integer(5) Integer(1) String("10,20")"#);
    assert_eq!(get(100), r#"Integer(45) Integer(100) Integer(0) String("30,60,90")"#);
    assert_eq!(get(103), r#"Integer(14) Integer(100) Integer(1) String("100,100,100")"#);
}

#[test]
fn a_zone_names_no_reward_track_without_a_listed_challenge() {
    let (rt, _units) = runtime();
    assert_eq!(eval(&rt, "return tostring(ChallengesLib.GetRewardTrackByZone(0))"), "String(\"nil\")");
    assert_eq!(eval(&rt, "return tostring(ChallengesLib.GetRewardTrackByZone(17))"), "String(\"nil\")");
}

/// Northern Wilds' challenges all name track 16 (`Challenge.tbl` `rewardTrackId`): once 0x00C7 lists one, its zone
/// names the track `ChallengeLog.lua` draws, and the challenge's own track equals it.
#[test]
fn a_listed_challenge_gives_its_zone_its_reward_track() {
    let def = |zone, reward_track| ChallengeDef { zone, reward_track, tier_counts: vec![1], ..Default::default() };
    let tables = ChallengeTables {
        defs: [(105, def(35, 16)), (106, def(36, 17)), (107, def(37, 0)), (108, def(0, 18))].into_iter().collect(),
    };
    let (rt, units) = lib(Units::new(Formulas::from_rows([])).with_challenge_tables(tables));
    units.insert(1, UnitState { kind: 20, ..Default::default() });
    units.set_player(Some(1));
    let entries = vec![entry(105, 0, true, false), entry(107, 0, true, false), entry(108, 0, true, false)];
    units.apply(&AnyMessage::ChallengeStateList(ChallengeStateList { entries }));
    let track = |zone: u32| eval(&rt, &format!("local t = ChallengesLib.GetRewardTrackByZone({zone}) return t ~= nil"));
    // Zone 36's challenge is not listed, 37's has no track, 108 has no zone.
    let named: Vec<_> = [35, 36, 37, 0].into_iter().map(track).collect();
    assert_eq!(named, ["Boolean(true)", "Boolean(false)", "Boolean(false)", "Boolean(false)"]);
    assert_eq!(units.challenges().zone_track(35), Some(16));
    let own = "local l = ChallengesLib.GetActiveChallengeList() \
        return l[105]:GetRewardTrack() == ChallengesLib.GetRewardTrackByZone(35), l[107]:GetRewardTrack()";
    assert_eq!(eval(&rt, own), "Boolean(true) Nil");
}

/// A runtime over `units` with `ChallengesLib` loaded and the `GenericError` events logged.
fn lib(units: Units) -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(units);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(ChallengesLib).unwrap();
    rt.eval(
        "t",
        "ChallengesLib = require 'ChallengesLib' Log = {} \
         Obj = { Err = function(_, e, s) Log[#Log + 1] = e .. ':' .. s end } \
         Apollo.RegisterEventHandler('GenericError', 'Err', Obj)",
    )
    .unwrap();
    (rt, units)
}

fn actions(units: &Units) -> Vec<(u16, u8)> {
    units
        .drain_requests()
        .into_iter()
        .map(|r| match r {
            ClientRequest::ChallengeAction(ChallengeActionRequest { challenge_id, action, aux_param: 0 }) => {
                (challenge_id, action)
            }
            other => panic!("unexpected request {other:?}"),
        })
        .collect()
}

#[test]
fn activate_and_abandon_send_the_challenge_action() {
    let texts = [(0x7F1F8, "You cannot do that while dead.".to_string())].into_iter().collect();
    let (rt, units) = lib(Units::new(Formulas::from_rows([])).with_ui_texts(texts));
    // No player: activating raises generic error 0x39 and sends nothing; abandoning still sends.
    assert_eq!(eval(&rt, "return select('#', ChallengesLib.ActivateChallenge(100))"), "Integer(0)");
    assert_eq!(eval(&rt, "ChallengesLib.AbandonChallenge(100)"), "");
    assert_eq!(actions(&units), [(100, 2)]);
    assert_eq!(log(&rt), r#"String("57:You cannot do that while dead.")"#);
    // A living player.
    units.insert(1, UnitState { kind: 20, ..Default::default() });
    units.set_player(Some(1));
    eval(&rt, "ChallengesLib.ActivateChallenge(101) ChallengesLib.ActivateChallenge(7.9)");
    assert_eq!(actions(&units), [(101, 1), (7, 1)]);
    assert_eq!(log(&rt), r#"String("")"#);
    // A dead one.
    units.update(1, |u| u.dead = true);
    eval(&rt, "ChallengesLib.ActivateChallenge(102) ChallengesLib.AbandonChallenge(102)");
    assert_eq!(actions(&units), [(102, 2)]);
    assert_eq!(log(&rt), r#"String("57:You cannot do that while dead.")"#);
}

#[test]
fn reward_track_points_are_the_formula_times_the_property() {
    let row = FormulaRow { ints: [10, 20, 30, 40, 55], ..Default::default() };
    let (rt, units) = lib(Units::new(Formulas::from_rows([(1268, row)])));
    let points = |rt: &LuaRuntime| {
        eval(
            rt,
            "local t = {} for e = -1, 5 do t[#t + 1] = ChallengesLib.GetRewardTrackPoints(e) end \
             t[#t + 1] = ChallengesLib.GetRewardTrackPoints() return table.concat(t, ',')",
        )
    };
    assert_eq!(points(&rt), r#"String("0,10,20,30,40,55,0,10")"#);
    let entry = |property_id, object_id, value_type, value| RewardPropertyEntry {
        property_id,
        object_id,
        value_type,
        value,
        ..Default::default()
    };
    // Only the (4, 3) float property scales them, truncated.
    let m = RewardProperties { entries: vec![entry(4, 3, 0, 1.5f32.to_bits()), entry(4, 0, 0, 9.0f32.to_bits())] };
    assert!(units.apply(&AnyMessage::RewardProperties(m)));
    assert_eq!(points(&rt), r#"String("0,15,30,45,60,82,0,15")"#);
    // No row: nothing.
    let (rt, _units) = lib(Units::new(Formulas::from_rows([])));
    assert_eq!(points(&rt), r#"String("0,0,0,0,0,0,0,0")"#);
}

#[test]
fn the_hint_arrow_needs_a_player() {
    let (rt, units) = lib(Units::new(Formulas::from_rows([])));
    assert_eq!(eval(&rt, "return select('#', ChallengesLib.ShowHintArrow(100))"), "Integer(0)");
    assert_eq!(units.challenges().hint_arrow(), None);
    units.insert(1, UnitState { kind: 20, ..Default::default() });
    units.set_player(Some(1));
    eval(&rt, "ChallengesLib.ShowHintArrow(100) ChallengesLib.ShowHintArrow(101)");
    assert_eq!(units.challenges().hint_arrow(), Some(101));
}

#[test]
fn time_remaining_reads_the_first_running_timer_asked_for() {
    let (rt, units) = lib(Units::new(Formulas::from_rows([])));
    units.set_clock(1000);
    let e = ChallengeEntry {
        is_activated: true,
        is_in_cooldown: true,
        left_area_flag: true,
        active_time_remaining_ms: 5000,
        cooldown_remaining_ms: 9000,
        left_area_remaining_ms: 2500,
        ..entry(100, 0, false, true)
    };
    let stopped = ChallengeEntry { is_activated: false, active_time_remaining_ms: 5000, ..entry(101, 1, false, false) };
    assert!(units.apply(&AnyMessage::ChallengeStateList(ChallengeStateList { entries: vec![e, stopped] })));
    units.set_clock(2000);
    // Flags 2 / 4 / 8 pick the run, cooldown and out-of-area timers, first match wins; 0 for none or no entry.
    assert_eq!(
        eval(
            &rt,
            "local t = {} for _, f in ipairs({2, 4, 8, 14, 12, 1, 0}) do t[#t + 1] = ChallengesLib.GetTimeRemaining(100, f) end \
             t[#t + 1] = ChallengesLib.GetTimeRemaining(101, 2) t[#t + 1] = ChallengesLib.GetTimeRemaining(5, 2) \
             return table.concat(t, ',')"
        ),
        // The client multiplies by 0.001 in f32.
        r#"String("4,8,1.5000001192093,4,8,0,0,0,0")"#
    );
}

#[test]
fn shared_challenges_are_answered_with_actions_14_and_15() {
    let (rt, units) = lib(Units::new(Formulas::from_rows([])));
    eval(
        &rt,
        "ChallengesLib.AcceptSharedChallenge(100) ChallengesLib.RejectSharedChallenge(101) \
         ChallengesLib.AcceptSharedChallenge() ChallengesLib.RejectSharedChallenge(0) \
         ChallengesLib.AcceptSharedChallenge('x')",
    );
    assert_eq!(actions(&units), [(100, 14), (101, 15)]);
}

#[test]
fn reward_track_info_sums_the_tiers() {
    let row = FormulaRow { ints: [10, 25, 33, 40, 55], ..Default::default() };
    let (rt, units) = lib(Units::new(Formulas::from_rows([(1268, row)])));
    const INFO: &str = "local t = ChallengesLib.GetRewardTrackInfo() \
        return table.concat({t.tBase.nBronze, t.tBase.nSilver, t.tBase.nGold, \
                             t.tFinal.nBronze, t.tFinal.nSilver, t.tFinal.nGold, tostring(t.tBonuses)}, ',')";
    assert_eq!(eval(&rt, INFO), r#"String("10,35,68,10,35,68,nil")"#);
    // Each type is scaled and truncated on its own: 15 + 37 + 49.
    let m = RewardProperties {
        entries: vec![RewardPropertyEntry { property_id: 4, object_id: 3, value: 1.5f32.to_bits(), ..Default::default() }],
    };
    assert!(units.apply(&AnyMessage::RewardProperties(m)));
    assert_eq!(eval(&rt, INFO), r#"String("10,35,68,15,52,101,nil")"#);
}

/// Logs an event of 0x00C6 with its arguments, a challenge as its id.
const EVENT_LOG: &str = "for _, n in ipairs({'Unlocked', 'Activate', 'Abandon', 'FailTime', 'FailArea', 'FailGeneric', \
      'AreaRestriction', 'Completed', 'TierAchieved', 'TypeAlreadyActive', 'CooldownActive', 'LeftArea', 'FailSound', \
      'CompletedSound'}) do \
    Obj[n] = function(_, ...) local s = {} for i = 1, select('#', ...) do local v = select(i, ...) \
      s[i] = type(v) == 'userdata' and '#' .. v:GetId() or tostring(v) end \
      Log[#Log + 1] = n .. '(' .. table.concat(s, ',') .. ')' end \
    Apollo.RegisterEventHandler('Challenge' .. n, n, Obj) end";

fn event(units: &Units, challenge_id: u16, event_type: u8, value: u32) {
    units.apply(&AnyMessage::ChallengeEventNotify(ChallengeEventNotify { challenge_id, event_type, value }));
}

#[test]
fn what_happened_to_a_challenge_reaches_the_addons() {
    let (rt, units) = runtime();
    rt.eval("t", EVENT_LOG).unwrap();
    let log = || {
        rt.fire_unit_events();
        rt.eval("t", "local s = table.concat(Log, ' ') Log = {} return s").unwrap()[0].to_string().unwrap()
    };
    // Without an entry of 0x00C7, or without a definition, nothing.
    event(&units, 102, 1, 0);
    event(&units, 999, 1, 0);
    assert_eq!(log(), "");
    units.apply(&AnyMessage::ChallengeStateList(ChallengeStateList { entries: vec![entry(102, 2, true, true)] }));
    event(&units, 102, 1, 0);
    assert_eq!(log(), "time:102 updated:102 Activate(#102) updated:102");
    // Out of time without a tier, then with one.
    event(&units, 102, 4, 0);
    assert_eq!(log(), "FailSound(102) FailTime(#102,,,5000) updated:102");
    let with_tier = ChallengeEntry { current_tier: 1, ..entry(102, 2, true, true) };
    units.apply(&AnyMessage::ChallengeStateList(ChallengeStateList { entries: vec![with_tier] }));
    log();
    event(&units, 102, 4, 0);
    assert_eq!(log(), "CompletedSound(102) FailTime(#102,Ride,,5000) updated:102");
    event(&units, 102, 9, 1);
    assert_eq!(log(), "TierAchieved(102,2) updated:102");
    assert_eq!(units.challenges().display_tier(102), 2);
    // The last of three tiers: the tier, then the challenge.
    event(&units, 102, 8, 2);
    assert_eq!(log(), "TierAchieved(102,3) CompletedSound(102) Completed(102,,,10000) updated:102");
    event(&units, 102, 10, 0);
    assert_eq!(log(), "TypeAlreadyActive(102,102) updated:102");
    event(&units, 102, 12, 0);
    assert_eq!(log(), "LeftArea(102,Ride,,false) updated:102");
    // Kind 2 is none.
    event(&units, 102, 2, 0);
    assert_eq!(log(), "updated:102");
    event(&units, 102, 16, 0);
    assert_eq!(log(), "Abandon(102,) updated:102");
    assert!(units.challenges().get(102).is_none());
    // Kind 13 comes with id 0 and drops them all in silence.
    units.apply(&AnyMessage::ChallengeStateList(ChallengeStateList { entries: vec![entry(100, 0, true, true)] }));
    log();
    event(&units, 0, 13, 0);
    assert_eq!(log(), "");
    assert!(units.challenges().get(100).is_none());
}
