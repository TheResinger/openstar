//! `GameLib.RequestRewardUpdate` and the reward rotation manager's per-type send limit.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::{ClientRequest, GameInfo, GameLib, LuaRuntime, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "GameLib = require 'GameLib'").unwrap();
    (rt, units)
}

fn sent(units: &Units) -> Vec<u32> {
    units
        .drain_requests()
        .into_iter()
        .map(|r| match r {
            ClientRequest::RequestRewardUpdate(m) => m.content_type,
            other => panic!("unexpected request {other:?}"),
        })
        .collect()
}

#[test]
fn each_content_type_sends_once_a_second() {
    let (rt, units) = runtime();
    units.set_clock(500);
    // The MatchMaker's loop over every content type: each sends, the first time at once.
    rt.eval("t", "for i = 0, 6 do GameLib.RequestRewardUpdate(i) end").unwrap();
    assert_eq!(sent(&units), [0, 1, 2, 3, 4, 5, 6]);
    // Again within the second: dropped.
    units.set_clock(1499);
    rt.eval("t", "GameLib.RequestRewardUpdate(2) GameLib.RequestRewardUpdate('3')").unwrap();
    assert!(sent(&units).is_empty());
    // A second after the window began, a new one starts.
    units.set_clock(1500);
    rt.eval("t", "GameLib.RequestRewardUpdate(2) GameLib.RequestRewardUpdate(2)").unwrap();
    assert_eq!(sent(&units), [2]);
}

#[test]
fn out_of_range_types_send_nothing_and_non_numbers_raise() {
    let (rt, units) = runtime();
    rt.eval("t", "GameLib.RequestRewardUpdate(7) GameLib.RequestRewardUpdate(-1)").unwrap();
    assert!(sent(&units).is_empty());
    assert!(rt.eval("t", "GameLib.RequestRewardUpdate('dungeon')").is_err());
    assert!(rt.eval("t", "GameLib.RequestRewardUpdate()").is_err());
}
