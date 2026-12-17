//! The local player's spell thresholds (0x0814..0x0817), their Apollo events and
//! `GameLib.GetSpellThresholdTimePrcntDone` (`FUN_1403c0340`).

use std::rc::Rc;

use openstar_lua::openstar_rules::{Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{
    AnyMessage, SpellThresholdCancel, SpellThresholdClear, SpellThresholdStart, SpellThresholdUpdate,
};
use openstar_lua::ui_event::EventArg;
use openstar_lua::{GameInfo, GameLib, LuaRuntime, Units};

/// Cast method 2 (press and hold), thresholdTime 2000, three rows.
const HOLD: u32 = 100;
/// Cast method 7 (charge and release), thresholdTime 3000, three rows of 1000 / 400 / 800.
const CHARGE: u32 = 200;
/// Cast method 6, thresholdTime 1000, no rows.
const TAP: u32 = 300;

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let mut spells = SpellCasts::from_spells([
        (HOLD, SpellCast { cast_method: 2, threshold_time_ms: 2000, ..Default::default() }),
        (CHARGE, SpellCast { cast_method: 7, threshold_time_ms: 3000, ..Default::default() }),
        (TAP, SpellCast { cast_method: 6, threshold_time_ms: 1000, ..Default::default() }),
    ]);
    spells.set_thresholds(HOLD, vec![(101, 500), (102, 500), (103, 500)]);
    spells.set_thresholds(CHARGE, vec![(201, 1000), (202, 400), (203, 800)]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_spells(spells));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "GameLib = require 'GameLib'").unwrap();
    (rt, units)
}

fn start(spell4_id: u32) -> AnyMessage {
    AnyMessage::SpellThresholdStart(SpellThresholdStart { spell4_id, unknown_4: 7, unknown_8: 0, unknown_c: 42 })
}

fn update(spell4_id: u32, threshold_index: u8) -> AnyMessage {
    AnyMessage::SpellThresholdUpdate(SpellThresholdUpdate { spell4_id, threshold_index })
}

fn events(units: &Units) -> Vec<(&'static str, Vec<EventArg>)> {
    units.drain_ui_events().into_iter().map(|e| (e.name, e.args)).collect()
}

fn ints(v: &[i64]) -> Vec<EventArg> {
    v.iter().map(|&i| EventArg::Int(i)).collect()
}

fn percent(rt: &LuaRuntime, arg: &str) -> f64 {
    let out = rt.eval("t", &format!("return GameLib.GetSpellThresholdTimePrcntDone({arg})")).unwrap();
    match out.into_iter().next() {
        Some(mlua::Value::Number(n)) => n,
        Some(mlua::Value::Integer(n)) => n as f64,
        other => panic!("not a number: {other:?}"),
    }
}

#[test]
fn hold_starts_counts_rows_plus_one_and_tracks_the_window() {
    let (rt, units) = runtime();
    units.set_clock(10_000);
    assert!(units.apply(&start(HOLD)));
    assert_eq!(events(&units), [("StartSpellThreshold", ints(&[HOLD as i64, 4, 2]))]);
    let e = units.spell_threshold(HOLD).unwrap();
    let timers = (e.window_deadline, e.stage_deadline);
    assert_eq!((e.spell4_base_id, e.casting_id, timers), (7, 42, (Some(12_000), Some(10_500))));

    // Method 2 reads the window timer against thresholdTime.
    assert_eq!(percent(&rt, &HOLD.to_string()), 0.0);
    units.set_clock(10_500);
    assert!((percent(&rt, &HOLD.to_string()) - 0.25).abs() < 1e-6);
    // A numeric string is converted, a fraction truncated.
    assert!((percent(&rt, &format!("'{HOLD}'")) - 0.25).abs() < 1e-6);
    assert!((percent(&rt, &format!("{HOLD}.7")) - 0.25).abs() < 1e-6);

    // A second start for the same spell is ignored.
    units.apply(&start(HOLD));
    assert!(events(&units).is_empty());

    // An update stores the index and fires index + 1; method 2 starts nothing more.
    units.apply(&update(HOLD, 1));
    assert_eq!(events(&units), [("UpdateSpellThreshold", ints(&[HOLD as i64, 2]))]);
    assert_eq!(units.spell_threshold(HOLD).unwrap().index, 1);
    // At the row count the final flag is set.
    units.apply(&update(HOLD, 3));
    assert!(units.spell_threshold(HOLD).unwrap().final_reached);
    events(&units);

    // The window running out clears a method-2 entry.
    units.set_clock(12_000);
    assert_eq!(events(&units), [("ClearSpellThreshold", ints(&[HOLD as i64]))]);
    assert!(units.spell_threshold(HOLD).is_none());
    assert_eq!(percent(&rt, &HOLD.to_string()), 0.0);
}

#[test]
fn charge_counts_rows_and_restarts_its_stage_timer() {
    let (rt, units) = runtime();
    units.set_clock(1000);
    units.apply(&start(CHARGE));
    // Method 7: the row count, and the stage timer from row 1.
    assert_eq!(events(&units), [("StartSpellThreshold", ints(&[CHARGE as i64, 3, 7]))]);
    assert_eq!(units.spell_threshold(CHARGE).unwrap().stage_deadline, Some(1400));
    assert_eq!(units.threshold_duration_ms(CHARGE), 400);
    units.set_clock(1100);
    assert!((percent(&rt, &CHARGE.to_string()) - 0.25).abs() < 1e-6);

    // Index 1 < 3 - 1: the stage timer restarts for row 2 and a new start fires.
    units.apply(&update(CHARGE, 1));
    assert_eq!(
        events(&units),
        [("UpdateSpellThreshold", ints(&[CHARGE as i64, 2])), ("StartSpellThreshold", ints(&[CHARGE as i64, 2, 7]))]
    );
    assert_eq!(units.threshold_duration_ms(CHARGE), 800);
    assert_eq!(units.spell_threshold(CHARGE).unwrap().stage_deadline, Some(1900));
    units.set_clock(1500);
    assert!((percent(&rt, &CHARGE.to_string()) - 0.5).abs() < 1e-6);

    // Index 2 reaches the end: the final flag, and the duration steps back a row.
    units.apply(&update(CHARGE, 2));
    assert_eq!(events(&units), [("UpdateSpellThreshold", ints(&[CHARGE as i64, 3]))]);
    assert!(units.spell_threshold(CHARGE).unwrap().final_reached);
    assert_eq!(units.threshold_duration_ms(CHARGE), 800);

    // The window running out on method 7 only sets the expired flag: 1.0 until an update clears it.
    units.set_clock(4000);
    assert!(events(&units).is_empty());
    assert!(units.spell_threshold(CHARGE).unwrap().window_expired);
    assert_eq!(percent(&rt, &CHARGE.to_string()), 1.0);
    units.apply(&update(CHARGE, 2));
    assert!(!units.spell_threshold(CHARGE).unwrap().window_expired);
    events(&units);

    // 0x0814 removes the entry and fires the clear.
    units.apply(&AnyMessage::SpellThresholdClear(SpellThresholdClear { spell4_id: CHARGE, unknown_4: true }));
    assert_eq!(events(&units), [("ClearSpellThreshold", ints(&[CHARGE as i64]))]);
    assert!(units.spell_threshold(CHARGE).is_none());
}

#[test]
fn cancel_runs_the_window_expiry() {
    let (rt, units) = runtime();
    units.apply(&start(TAP));
    assert_eq!(events(&units), [("StartSpellThreshold", ints(&[TAP as i64, 1, 6]))]);
    units.set_clock(250);
    assert!((percent(&rt, &TAP.to_string()) - 0.25).abs() < 1e-6);
    units.apply(&AnyMessage::SpellThresholdCancel(SpellThresholdCancel { spell4_id: TAP }));
    assert_eq!(events(&units), [("ClearSpellThreshold", ints(&[TAP as i64]))]);
    assert!(units.spell_threshold(TAP).is_none());

    // On method 7 a cancel only marks the window expired.
    units.apply(&start(CHARGE));
    events(&units);
    units.apply(&AnyMessage::SpellThresholdCancel(SpellThresholdCancel { spell4_id: CHARGE }));
    assert!(events(&units).is_empty());
    assert_eq!(percent(&rt, &CHARGE.to_string()), 1.0);
}

#[test]
fn no_entry_or_unknown_spell_reads_zero_and_fires_nothing() {
    let (rt, units) = runtime();
    assert_eq!(percent(&rt, &HOLD.to_string()), 0.0);
    assert_eq!(percent(&rt, "0"), 0.0);
    assert_eq!(percent(&rt, "'x'"), 0.0);
    assert_eq!(percent(&rt, "999"), 0.0);
    // Unknown spells and spell 0 start nothing; an update without an entry is ignored.
    units.apply(&start(999));
    units.apply(&start(0));
    units.apply(&update(HOLD, 0));
    assert!(events(&units).is_empty());
    assert!(units.spell_threshold(999).is_none());
    // Without an entry the duration is thresholdTime.
    assert_eq!(units.threshold_duration_ms(CHARGE), 3000);
}
