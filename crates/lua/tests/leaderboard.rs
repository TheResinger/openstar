//! `LeaderboardLib.GetLeaderboard` / `GetNextUpdate` (`FUN_14076dc20`, `FUN_14076dac0`) over the PvP boards from
//! 0x057A, and the 0x0799 requests a stale board sends (`FUN_1404d3b40`).

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::leaderboard::{NEXT_UPDATE_TEXT, NO_NAME_TEXT, UPDATE_SOON_TEXT};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, LeaderboardTeamMember, PvpLeaderboardData, PvpLeaderboardEntry, PvpLeaderboardRequest, WString,
};
use openstar_lua::unit::{ClientRequest, UnitState};
use openstar_lua::wall_clock::{CivilTime, WallClock};
use openstar_lua::{GameInfo, GameLib, LeaderboardLib, LuaRuntime, Units};

const START: u64 = 133_000_000_000_000_000;
const SECOND: u64 = 10_000_000;

#[derive(Debug)]
struct Clock(Rc<Cell<u64>>);

impl WallClock for Clock {
    fn local_now(&self) -> CivilTime {
        CivilTime::default()
    }
    fn utc_now(&self) -> u64 {
        self.0.get()
    }
    fn format_time(&self, _: &CivilTime) -> Option<String> {
        None
    }
}

fn runtime() -> (LuaRuntime, Rc<Units>, Rc<Cell<u64>>) {
    let texts = HashMap::from([
        (NO_NAME_TEXT, "---".to_string()),
        (NEXT_UPDATE_TEXT, "Next update in $1t".to_string()),
        (UPDATE_SOON_TEXT, "Next update coming soon!".to_string()),
    ]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_ui_texts(texts));
    units.insert(
        1,
        UnitState {
            kind: 20,
            class_id: 2,
            character: Some((1, 77)),
            ..Default::default()
        },
    );
    units.set_player(Some(1));
    let now = Rc::new(Cell::new(START));
    let info = Rc::new(GameInfo::default());
    *info.wall_clock.borrow_mut() = Some(Rc::new(Clock(Rc::clone(&now))));
    *info.character_name.borrow_mut() = "Me".into();
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(info)).unwrap();
    rt.register(LeaderboardLib).unwrap();
    rt.eval(
        "t",
        "L = require 'LeaderboardLib' Updates = {} \
         Obj = { Update = function(_, e) Updates[#Updates + 1] = e end } \
         Apollo.RegisterEventHandler('LeaderboardUpdate', 'Update', Obj)",
    )
    .unwrap();
    (rt, units, now)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

fn entry(id: u64, name: &str, rank: u32, rating: u32) -> PvpLeaderboardEntry {
    PvpLeaderboardEntry {
        character_id: id,
        class_id: 2,
        rating,
        rank,
        last_rank: rank + 1,
        name: WString::from(name),
        team_members: vec![LeaderboardTeamMember {
            name: WString::from("Mate"),
            class_id: 4,
        }],
    }
}

#[test]
fn a_stale_board_asks_for_an_update_every_five_seconds() {
    let (rt, units, now) = runtime();
    let get = "local r = L.GetLeaderboard(L.CodeEnumLeaderboardType.BattlegroundEngineer) \
               return r.bReady, r.bUpdateRequested";
    assert_eq!(eval(&rt, get), ["Boolean(false)", "Boolean(true)"]);
    let sent = units.drain_requests();
    assert!(matches!(
        sent.as_slice(),
        [ClientRequest::PvpLeaderboard(PvpLeaderboardRequest {
            leaderboard_type: 2
        })]
    ));

    now.set(START + 4 * SECOND);
    assert_eq!(eval(&rt, get), ["Boolean(false)", "Boolean(false)"]);
    now.set(START + 5 * SECOND);
    assert_eq!(eval(&rt, get), ["Boolean(false)", "Boolean(true)"]);
    assert_eq!(units.drain_requests().len(), 1);

    // No board past the PvP types (the PvE boards are not built), nor for type 10, the default.
    assert_eq!(
        eval(
            &rt,
            "return select('#', L.GetLeaderboard(7)), select('#', L.GetLeaderboard())"
        ),
        ["Integer(0)", "Integer(0)"]
    );
    assert_eq!(
        eval(&rt, "return L.GetNextUpdate(2)"),
        ["String(\"Next update coming soon!\")"]
    );
}

#[test]
fn a_snapshot_lists_its_entries_and_the_players_own() {
    let (rt, units, now) = runtime();
    let m = PvpLeaderboardData {
        leaderboard_type: 2,
        generated_filetime: START,
        entries: vec![entry(5, "Top", 1, 2000), entry(77, "Me", 3, 1500)],
    };
    assert!(units.apply(&AnyMessage::PvpLeaderboardData(m)));
    rt.fire_unit_events();
    assert_eq!(eval(&rt, "return Updates[1]"), ["Integer(2)"]);

    now.set(START + 60 * SECOND);
    let r = "local r = L.GetLeaderboard(2) local e = r.tEntries[1] local o = r.tOwnEntry \
             return r.bReady, r.eType, #r.tEntries, e.strName, e.nRank, e.nLastRank, e.nRating, e.eClass, \
             e.tTeamMembers[1].strName, e.tTeamMembers[1].eClass, o.strName, o.nRank, o.nLastRank, o.nRating";
    assert_eq!(
        eval(&rt, r),
        [
            "Boolean(true)",
            "Integer(2)",
            "Integer(2)",
            "String(\"Top\")",
            "Integer(1)",
            "Integer(2)",
            "Integer(2000)",
            "Integer(2)",
            "String(\"Mate\")",
            "Integer(4)",
            "String(\"Me\")",
            "Integer(3)",
            "Integer(4)",
            "Integer(1500)"
        ]
    );
    assert!(units.drain_requests().is_empty());
    assert_eq!(
        eval(&rt, "return L.GetNextUpdate(2)"),
        ["String(\"Next update in 0:59:00\")"]
    );

    // On another class's board the player is "---" with nothing of its own.
    units.update(1, |u| u.class_id = 7);
    assert_eq!(
        eval(&rt, "local o = L.GetLeaderboard(2).tOwnEntry return o.strName, o.nRank"),
        ["String(\"---\")", "Integer(0)"]
    );

    // An hour on, the snapshot is stale again.
    now.set(START + 3601 * SECOND);
    assert_eq!(eval(&rt, "return L.GetLeaderboard(2).bReady"), ["Boolean(false)"]);
    assert_eq!(
        eval(&rt, "return L.GetNextUpdate(2)"),
        ["String(\"Next update coming soon!\")"]
    );
}
