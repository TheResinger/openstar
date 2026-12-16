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
