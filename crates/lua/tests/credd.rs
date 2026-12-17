//! `CREDDExchangeLib.RequestExchangeInfo` (`FUN_1407123c0`).

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::{ClientRequest, CreddExchangeLib, LuaRuntime, Units};

#[test]
fn the_exchange_info_request_is_sent() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(CreddExchangeLib).unwrap();
    let v = rt.eval("t", "return select('#', require('CREDDExchangeLib').RequestExchangeInfo())").unwrap();
    assert_eq!(format!("{v:?}"), "MultiValue([Integer(0)])");
    let sent = units.drain_requests();
    assert!(matches!(sent.as_slice(), [ClientRequest::RequestCreddExchangeInfo(_)]), "{sent:?}");
}

#[test]
fn the_history_request_is_sent_five_times_a_second() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    units.set_clock(10_000);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(CreddExchangeLib).unwrap();
    let ask = |rt: &LuaRuntime, n: usize| {
        let v = rt
            .eval("t", &format!("local c = require('CREDDExchangeLib') local n = 0 for i = 1, {n} do n = n + select('#', c.GetCREDDHistory()) end return n"))
            .unwrap();
        assert_eq!(format!("{v:?}"), "MultiValue([Integer(0)])");
        units.drain_requests().into_iter().filter(|r| matches!(r, ClientRequest::RequestCreddHistory(_))).count()
    };
    assert_eq!(ask(&rt, 7), 5);
    units.set_clock(10_999);
    assert_eq!(ask(&rt, 1), 0);
    // Within the reset time a new window begins where the last one ended, keeping the count: one send a second.
    units.set_clock(11_000);
    assert_eq!(ask(&rt, 7), 1);
    units.set_clock(12_000);
    assert_eq!(ask(&rt, 7), 1);
    // Past it (5000 ms from the last window's start), the count starts again.
    units.set_clock(17_000);
    assert_eq!(ask(&rt, 7), 5);
}
