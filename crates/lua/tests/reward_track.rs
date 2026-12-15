//! `RewardTrackLib.GetActiveRewardTracks` (`FUN_1406f2e90`), `GetActiveRewardTrackByType` (`FUN_1406f2fd0`) and
//! the `Game.RewardTrack` getters over the tracks 0x07D3 / 0x07CD / 0x07D5 keep.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, RewardTrackEntry, RewardTrackEntryUpdate, RewardTrackProgressUpdate, RewardTracksSnapshot,
};
use openstar_lua::reward_track::RewardTrackTables;
use openstar_lua::{LuaRuntime, RewardTrackLib, RewardTrackTypeLib, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let tables = RewardTrackTables {
        // Loyalty (2), two Challenge (3) tracks, a ContractPvE (1) one and one of type 6.
        kinds: [(10, 2), (20, 3), (21, 3), (30, 1), (40, 6)].into_iter().collect(),
        rewards: [1, 2, 3].into_iter().collect(),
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
