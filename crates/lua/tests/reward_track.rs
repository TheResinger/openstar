//! `RewardTrackLib.GetActiveRewardTracks` (`FUN_1406f2e90`), `GetActiveRewardTrackByType` (`FUN_1406f2fd0`) and
//! the `Game.RewardTrack` getters over the tracks 0x07D3 / 0x07CD / 0x07D5 keep.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, RewardTrackEntry, RewardTrackEntryUpdate, RewardTrackProgressUpdate, RewardTracksSnapshot,
};
use openstar_lua::reward_track::{RewardRow, RewardTrackTables, RewardTrackTexts};
use openstar_lua::{LuaRuntime, RewardTrackLib, RewardTrackTypeLib, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let tables = RewardTrackTables {
        // Loyalty (2), two Challenge (3) tracks, a ContractPvE (1) one and one of type 6.
        kinds: [(10, 2), (20, 3), (21, 3), (30, 1), (40, 6)].into_iter().collect(),
        rewards: [1, 2, 3].into_iter().collect(),
        costs: [(30, vec![1000, 2000, 3000])].into_iter().collect(),
        reward_rows: [(
            1,
            RewardRow { id: 1, track: 30, flags: 2, currency_type: 1, currency_amount: 500, choices: vec![(1, 77, 1)] },
        )]
        .into_iter()
        .collect(),
        ..Default::default()
    };
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_reward_track_tables(tables));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(RewardTrackLib).unwrap();
    rt.register(RewardTrackTypeLib).unwrap();
    rt.eval(
        "t",
        "RewardTrackLib = require 'RewardTrackLib' RewardTrack = require 'RewardTrack' Log = {} \
         local function id(t) return t and t:GetId() or 'nil' end \
         Obj = { Loaded = function() Log[#Log + 1] = 'loaded' end, \
                 Active = function(_, k, t, p) Log[#Log + 1] = 'active:' .. k .. ':' .. id(t) .. ':' .. id(p) end, \
                 Updated = function(_, t) Log[#Log + 1] = 'updated:' .. t:GetId() end } \
         Apollo.RegisterEventHandler('RewardTracksLoaded', 'Loaded', Obj) \
         Apollo.RegisterEventHandler('RewardTrackActive', 'Active', Obj) \
         Apollo.RegisterEventHandler('RewardTrackUpdated', 'Updated', Obj)",
    )
    .unwrap();
    (rt, units)
}

/// `GetName`, the sprites, `GetParent`, `GetChild` and `GetChildren` over the templates' links (`FUN_1404d25c0`): a
/// second child of a track with `flags & 1`, or the child of an unknown track, loses its template.
#[test]
fn the_tracks_link_to_their_parents() {
    let mut tables = RewardTrackTables::default();
    for id in [9, 10, 11, 12, 20, 21, 22] {
        tables.add_track(id, 2, &[100]);
    }
    tables.texts.insert(
        9,
        RewardTrackTexts { name: "I".into(), summary: "First".into(), image: "Tier01".into(), button_image: "Icon01".into() },
    );
    tables.link_parents(&[(9, 0, 1), (10, 9, 1), (11, 9, 1), (12, 99, 0), (20, 0, 0), (21, 20, 0), (22, 20, 0)]);
    assert_eq!(tables.costs.keys().copied().collect::<Vec<_>>(), [9, 10, 20, 21, 22]);

    let units = Rc::new(Units::new(Formulas::from_rows([])).with_reward_track_tables(tables));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(RewardTrackLib).unwrap();
    rt.register(RewardTrackTypeLib).unwrap();
    units.apply(&AnyMessage::RewardTrackEntryUpdate(RewardTrackEntryUpdate { track: entry(9, 0, &[], true) }));
    let get = "local t = require('RewardTrackLib').GetActiveRewardTrackByType(2) ";
    assert_eq!(
        eval(&rt, &format!("{get} return t:GetName(), t:GetSummary(), t:GetImageAssetPath(), t:GetButtonImageAssetPath()")),
        r#"String("I") String("First") String("Tier01") String("Icon01")"#
    );
    assert_eq!(
        eval(&rt, &format!("{get} local c = t:GetChild() return t:GetParent(), c:GetId(), c:GetParent() == t, c:GetChild(), c:GetName()")),
        r#"Nil Integer(10) Boolean(true) Nil String("")"#
    );
    units.apply(&AnyMessage::RewardTrackEntryUpdate(RewardTrackEntryUpdate { track: entry(20, 0, &[], true) }));
    assert_eq!(
        eval(&rt, &format!("{get} local c = t:GetChildren() return #c, c[1]:GetId(), c[2]:GetId(), c[1]:GetChildren()")),
        "Integer(2) Integer(21) Integer(22) Nil"
    );
}

fn entry(id: u16, points: u32, rewards: &[u32], active: bool) -> RewardTrackEntry {
    RewardTrackEntry {
        reward_track_id: id,
        progress_points: points,
        reward_ids: rewards.to_vec(),
        is_active: active,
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

const ACTIVE: &str = "local a = RewardTrackLib.GetActiveRewardTracks() if a == nil then return 'nil' end \
    local s = '' for _, t in ipairs(a) do s = s .. string.format('%d/%d/%s/%s;', t:GetId(), t:GetType(), \
    tostring(t:IsActive()), tostring(t:GetRewardPointsEarned())) end return s";

#[test]
fn the_active_tracks_by_type() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, ACTIVE), "String(\"nil\")");
    let snap = RewardTracksSnapshot {
        tracks: vec![
            entry(20, 300, &[1, 2], true),
            entry(10, 50, &[3], true),
            // An unknown reward drops the entry; an unknown track or a type of 6 or more is not kept.
            entry(30, 5, &[9], true),
            entry(99, 5, &[], true),
            entry(40, 5, &[], true),
            entry(21, 7, &[], false),
        ],
    };
    units.apply(&AnyMessage::RewardTracksSnapshot(snap));
    assert_eq!(log(&rt), "String(\"loaded\")");
    assert_eq!(eval(&rt, ACTIVE), "String(\"10/2/true/50;20/3/true/300;\")");
    assert_eq!(
        eval(&rt, "local a = RewardTrackLib.GetActiveRewardTrackByType(3) \
                   return a:GetId(), RewardTrackLib.GetActiveRewardTrackByType(1), RewardTrack.is(a), RewardTrack.is(1), \
                   a == RewardTrackLib.GetActiveRewardTracks()[2]"),
        "Integer(20) Nil Boolean(true) Boolean(false) Boolean(true)"
    );

    // 0x07CD makes 21 the active Challenge track, naming the one it replaces.
    units.apply(&AnyMessage::RewardTrackEntryUpdate(RewardTrackEntryUpdate { track: entry(21, 8, &[2], true) }));
    assert_eq!(log(&rt), "String(\"active:3:21:20\")");
    assert_eq!(eval(&rt, ACTIVE), "String(\"10/2/true/50;21/3/true/8;\")");

    // 0x07D5 updates the points, and makes 20 active again.
    let progress = |id, active| RewardTrackProgressUpdate {
        reward_track_id: id,
        progress_points: 600,
        is_active: active,
        ..Default::default()
    };
    units.apply(&AnyMessage::RewardTrackProgressUpdate(progress(20, true)));
    assert_eq!(log(&rt), "String(\"updated:20,active:3:20:21\")");
    // Already active: no event; an unknown track: nothing.
    units.apply(&AnyMessage::RewardTrackProgressUpdate(progress(20, true)));
    units.apply(&AnyMessage::RewardTrackProgressUpdate(progress(30, true)));
    assert_eq!(log(&rt), "String(\"updated:20\")");
    assert_eq!(eval(&rt, ACTIVE), "String(\"10/2/true/50;20/3/true/600;\")");

    // A new snapshot starts over.
    units.apply(&AnyMessage::RewardTracksSnapshot(RewardTracksSnapshot::default()));
    assert_eq!(eval(&rt, ACTIVE), "String(\"nil\")");
}

#[test]
fn a_template_s_costs_are_its_leading_non_decreasing_ones() {
    use openstar_lua::reward_track::template_costs;
    assert_eq!(template_costs(&[800, 1600, 1600, 0, 5000]), Some(vec![800, 1600, 1600]));
    assert_eq!(template_costs(&[1000, 900]), None, "a cost below the one before fails the template");
    assert_eq!(template_costs(&[0, 1000]), None, "no milestones");
    let mut t = RewardTrackTables::default();
    t.add_track(5, 1, &[1000, 500]);
    t.add_track(6, 1, &[1000, 2000, 0]);
    assert!(!t.kinds.contains_key(&5));
    assert_eq!(t.costs.get(&6), Some(&vec![1000, 2000]));
}

#[test]
fn all_rewards_lists_each_milestone_with_its_cost() {
    let (rt, units) = runtime();
    units.apply(&AnyMessage::RewardTrackEntryUpdate(RewardTrackEntryUpdate { track: entry(30, 1500, &[1], true) }));
    let v = eval(
        &rt,
        "local r = RewardTrackLib.GetActiveRewardTrackByType(1):GetAllRewards() \
         return #r, r[2].nRewardIdx, r[3].nCost, r[2].bIsValid, r[2].monReward:GetAmount(), r[2].tRewardChoices",
    );
    assert_eq!(v, "Integer(3) Integer(1) Integer(3000) Boolean(false) Integer(0) Nil", "no reward at 1 and 2");
    let v = eval(
        &rt,
        "local r = RewardTrackLib.GetActiveRewardTrackByType(1):GetAllRewards()[1] local c = r.tRewardChoices[1] \
         return r.idReward, r.bIsValid, r.monReward:GetAmount(), r.nNumRewardChoices, c.eRewardType, \
         type(c.accountItemReward), r.bIsClaimed, r.bCanClaim, r.bIsAutoSoulbind",
    );
    assert_eq!(
        v,
        "Integer(1) Boolean(true) Integer(500) Integer(1) Integer(1) String(\"table\") Boolean(false) Boolean(true) \
         Boolean(true)"
    );
}

#[test]
fn a_reward_s_choices_follow_the_template_rules() {
    use openstar_lua::reward_track::reward_choices;
    assert_eq!(reward_choices(0, &[(0, 5, 1), (1, 6, 1), (0, 0, 1)]), Some(vec![(0, 5, 1), (1, 6, 1)]));
    assert_eq!(reward_choices(0, &[(1, 6, 2)]), None, "an account item counts once");
    assert_eq!(reward_choices(4, &[(0, 5, 1), (0, 6, 1)]), None, "flag 4 takes one choice");
    assert_eq!(reward_choices(0, &[(2, 5, 1)]), None, "no choices");
}
