//! The personal PvP ratings: 0x0140 PvpRatingSnapshot, 0x05ED PvpRatingUpdate, `PvpRatingUpdated` and
//! `MatchMakingLib.GetPvpRatingByType` with its `PvPRatingFloor.tbl` floor.

use std::rc::Rc;

use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{AnyMessage, PvpRatingEntry, PvpRatingSnapshot, PvpRatingUpdate};
use openstar_lua::pvp_rating::PvpRatingFloorRow;
use openstar_lua::{LuaRuntime, MatchMakingLib, Units};

/// Seasons as in the shipped `GameFormula.tbl`: row 815 is (5, 1), so types 0..3 are in season 5 and Warplot (4)
/// in season 1; row 816 gives a default rating of 0, replaced here by 1500 to tell it apart.
fn formulas() -> Formulas {
    Formulas::from_rows([
        (815, FormulaRow { ints: [5, 1, 0, 0, 0], ..Default::default() }),
        (816, FormulaRow { ints: [1500, 0, 0, 0, 0], ..Default::default() }),
    ])
}

fn floor(id: u32, flags: u32, rating_type: u32, floor_value: u32) -> PvpRatingFloorRow {
    PvpRatingFloorRow { id, flags, rating_type, floor_value, label: format!("F{id}") }
}

/// Type 0 has floors 0 and 800 (as in the table) plus 1600 with flag 1; type 1 starts at 1000; type 2 has none.
fn floors() -> Vec<PvpRatingFloorRow> {
    vec![floor(2, 0, 0, 0), floor(12, 0, 0, 800), floor(22, 1, 0, 1600), floor(3, 0, 1, 1000)]
}

fn runtime(formulas: Formulas) -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(formulas).with_pvp_rating_floors(floors()));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(MatchMakingLib).unwrap();
    rt.eval(
        "t",
        "require 'MatchMakingLib' Log = {} Obj = {} \
         function Obj:OnPvpRatingUpdated(e) Log[#Log + 1] = tostring(e) end \
         Apollo.RegisterEventHandler('PvpRatingUpdated', 'OnPvpRatingUpdated', Obj)",
    )
    .unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

fn log(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    let v = rt.eval("t", "local s = table.concat(Log, ' ') Log = {} return s").unwrap();
    v.iter().next().and_then(|v| v.as_string()).map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
}

fn rating(rt: &LuaRuntime, t: u32) -> String {
    eval(
        rt,
        &format!(
            "local r = MatchMakingLib.GetPvpRatingByType({t}) \
             return r.nRating, r.nWins, r.nLosses, r.nDraws, r.nRatingFloor, r.bRatingGainOnLoss, r.strFloorLabel"
        ),
    )
}

fn entry(season: u8, rating_type: u8, rating: u32, wins: u32) -> PvpRatingEntry {
    PvpRatingEntry { season, rating_type, rating, wins, losses: 2, draws: 1 }
}

fn snapshot(units: &Units, entries: Vec<PvpRatingEntry>) {
    units.apply(&AnyMessage::PvpRatingSnapshot(PvpRatingSnapshot { entries }));
}

fn update(units: &Units, rating_type: u8, rating: u32, wins: u32) {
    let m = PvpRatingUpdate { rating, wins, losses: 3, draws: 0, rating_type };
    units.apply(&AnyMessage::PvpRatingUpdate(m));
}

#[test]
fn no_snapshot_gives_the_default_rating_and_no_floor() {
    let (rt, _units) = runtime(formulas());
    assert_eq!(
        rating(&rt, 0),
        r#"Integer(1500) Integer(0) Integer(0) Integer(0) Integer(0) Boolean(false) String("")"#
    );
    // Without GameFormula 816 the default is 0.
    let (rt, _units) = runtime(Formulas::from_rows([]));
    assert_eq!(rating(&rt, 3), r#"Integer(0) Integer(0) Integer(0) Integer(0) Integer(0) Boolean(false) String("")"#);
}

#[test]
fn the_first_snapshot_is_silent_and_later_ones_fire_on_changes() {
    let (rt, units) = runtime(formulas());
    snapshot(&units, vec![entry(5, 0, 900, 4), entry(5, 1, 1200, 6), entry(1, 4, 700, 1)]);
    assert_eq!(log(&rt), "");
    assert_eq!(
        rating(&rt, 0),
        r#"Integer(900) Integer(4) Integer(2) Integer(1) Integer(800) Boolean(false) String("F12")"#
    );
    // Warplot is read from season 1 (GameFormula 815's dataint01).
    assert_eq!(eval(&rt, "return MatchMakingLib.GetPvpRatingByType(4).nRating"), "Integer(700)");

    // Equal rating: nothing changes, not even the wins. A changed rating overwrites; a new type is inserted.
    snapshot(&units, vec![entry(5, 0, 900, 9), entry(5, 1, 1250, 7), entry(5, 3, 1000, 2)]);
    assert_eq!(log(&rt), "1 3");
    assert_eq!(eval(&rt, "return MatchMakingLib.GetPvpRatingByType(0).nWins"), "Integer(4)");
    let r = eval(&rt, "local r = MatchMakingLib.GetPvpRatingByType(1) return r.nRating, r.nWins");
    assert_eq!(r, "Integer(1250) Integer(7)");
    assert_eq!(units.pvp_rating(5, 3).unwrap().rating, 1000);
}

#[test]
fn an_update_writes_the_current_season_and_fires() {
    let (rt, units) = runtime(formulas());
    update(&units, 2, 1100, 3);
    assert_eq!(log(&rt), "2");
    let r = eval(&rt, "local r = MatchMakingLib.GetPvpRatingByType(2) return r.nRating, r.nWins, r.nLosses");
    assert_eq!(r, "Integer(1100) Integer(3) Integer(3)");
    assert_eq!(units.pvp_rating(5, 2).unwrap().wins, 3);
    update(&units, 4, 800, 1);
    assert_eq!(log(&rt), "4");
    assert_eq!(units.pvp_rating(1, 4).unwrap().rating, 800);
    // The store is no longer empty, so a snapshot after it is not silent.
    snapshot(&units, vec![entry(5, 0, 900, 4)]);
    assert_eq!(log(&rt), "0");
}

#[test]
fn a_missing_type_in_a_known_season_gets_the_default_record() {
    let (rt, units) = runtime(formulas());
    snapshot(&units, vec![entry(5, 1, 1200, 6)]);
    assert_eq!(units.pvp_rating(5, 0), None);
    // Type 0 has no record in season 5: the lookup inserts { 1500, 0, 0, 0 } and the floor applies to it.
    assert_eq!(
        rating(&rt, 0),
        r#"Integer(1500) Integer(0) Integer(0) Integer(0) Integer(800) Boolean(false) String("F12")"#
    );
    assert_eq!(units.pvp_rating(5, 0).unwrap().rating, 1500);
    // A type past 4 has no season: the default rating, no record and no floor.
    let r = rating(&rt, 5);
    assert_eq!(r, r#"Integer(1500) Integer(0) Integer(0) Integer(0) Integer(0) Boolean(false) String("")"#);
}

#[test]
fn the_floor_is_the_last_row_at_or_below_the_rating() {
    let (rt, units) = runtime(formulas());
    snapshot(&units, vec![entry(5, 0, 0, 0), entry(5, 1, 999, 0), entry(5, 2, 2000, 0)]);
    let floor = |t: u32| {
        let code = format!(
            "local r = MatchMakingLib.GetPvpRatingByType({t}) \
             return r.nRatingFloor, r.bRatingGainOnLoss, r.strFloorLabel"
        );
        eval(&rt, &code)
    };
    assert_eq!(floor(0), r#"Integer(0) Boolean(false) String("F2")"#);
    // Below the type's first floor, and a type with no rows: the all-zero default entry.
    assert_eq!(floor(1), r#"Integer(0) Boolean(false) String("")"#);
    assert_eq!(floor(2), r#"Integer(0) Boolean(false) String("")"#);
    update(&units, 0, 799, 0);
    assert_eq!(floor(0), r#"Integer(0) Boolean(false) String("F2")"#);
    update(&units, 0, 800, 0);
    assert_eq!(floor(0), r#"Integer(800) Boolean(false) String("F12")"#);
    // Above the last floor, whose flag 1 is bRatingGainOnLoss.
    update(&units, 0, 2400, 0);
    assert_eq!(floor(0), r#"Integer(1600) Boolean(true) String("F22")"#);
    update(&units, 1, 1000, 0);
    assert_eq!(floor(1), r#"Integer(1000) Boolean(false) String("F3")"#);
}
