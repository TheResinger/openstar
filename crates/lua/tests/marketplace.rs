//! `MarketplaceLib.RequestOwnedItemAuctions` (`FUN_1407607f0`) and `RequestOwnedCommodityOrders` (`FUN_14075f110`).

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::{ClientRequest, LuaRuntime, MarketplaceLib, Units};

#[test]
fn the_owned_listing_requests_are_sent() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(MarketplaceLib).unwrap();
    let v = rt
        .eval("t", "local M = require 'MarketplaceLib'; return select('#', M.RequestOwnedItemAuctions()), \
                    select('#', M.RequestOwnedCommodityOrders())")
        .unwrap();
    assert_eq!(format!("{v:?}"), "MultiValue([Integer(0), Integer(0)])");
    let sent = units.drain_requests();
    assert!(
        matches!(
            sent.as_slice(),
            [ClientRequest::RequestOwnedItemAuctions(_), ClientRequest::RequestOwnedCommodityOrders(_)]
        ),
        "{sent:?}"
    );
}
