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

mod orders {
    //! `Game.CREDDExchangeOrder` (`FUN_1406f1c70`), `CREDDExchangeOrder.newBuyOrder` / `newSellOrder`
    //! (`FUN_1406f1e00` / `FUN_1406f1e50`) and `CREDDExchangeLib.CancelOrder` (`FUN_140712400`).

    use std::rc::Rc;

    use openstar_lua::openstar_rules::Formulas;
    use openstar_lua::{ClientRequest, CreddExchangeLib, CreddOrder, LuaCreddOrder, LuaRuntime, MoneyLib, Units};

    fn runtime() -> (LuaRuntime, Rc<Units>) {
        let units = Rc::new(Units::new(Formulas::from_rows([])));
        units.set_clock(10_000);
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::clone(&units));
        rt.register(MoneyLib).unwrap();
        rt.register(CreddExchangeLib).unwrap();
        rt.register_catalog().unwrap();
        rt.eval(
            "t",
            "Money = require 'Money' CREDDExchangeOrder = require 'CREDDExchangeOrder' \
             CREDDExchangeLib = require 'CREDDExchangeLib'",
        )
        .unwrap();
        (rt, units)
    }

    fn eval(rt: &LuaRuntime, code: &str) -> String {
        rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
    }

    fn err(rt: &LuaRuntime, code: &str) -> String {
        rt.eval("t", code).unwrap_err().to_string()
    }

    fn posted(rt: &LuaRuntime, id: u64) {
        let order = CreddOrder {
            order_id: id,
            price: 5_000_000,
            is_buy: true,
            list_time: 133_000_000_000_000_000,
            expiration_time: 133_000_600_000_000_000,
        };
        rt.lua().globals().set("posted", LuaCreddOrder::new(order)).unwrap();
    }

    #[test]
    fn a_new_order_and_its_price() {
        let (rt, _) = runtime();
        assert_eq!(
            eval(
                &rt,
                "local b, s = CREDDExchangeOrder.newBuyOrder(), CREDDExchangeOrder.newSellOrder() \
                 return b:IsBuy(), s:IsBuy(), b:GetPrice():GetAmount(), b:IsPosted(), b:CanPost(), \
                 b:GetListTime() == nil, b:GetExpirationTime() == nil, CREDDExchangeOrder.is(b), \
                 CREDDExchangeOrder.is({}), b == s, b == CREDDExchangeOrder.newBuyOrder()"
            ),
            "Boolean(true) Boolean(false) Integer(0) Boolean(false) Boolean(false) Boolean(true) Boolean(true) \
             Boolean(true) Boolean(false) Boolean(false) Boolean(true)"
        );
        assert_eq!(
            eval(
                &rt,
                "local b, m = CREDDExchangeOrder.newBuyOrder(), Money.new() m:SetAmount(250) \
                 return b:SetPrice(4), b:SetPrice(m), b:GetPrice():GetAmount(), b:CanPost(), select('#', b:Post())"
            ),
            "Boolean(false) Boolean(true) Integer(250) Boolean(true) Integer(0)"
        );
        assert!(err(&rt, "local m = Money.new(2) m:SetAmount(5) CREDDExchangeOrder.newBuyOrder():SetPrice(m)")
            .contains("price must be in credits"));
        assert!(err(&rt, "CREDDExchangeOrder.newBuyOrder():SetPrice(Money.new())").contains("greater than zero"));
        assert!(err(&rt, "CREDDExchangeOrder.newBuyOrder():Post()").contains("invalid CREDD exchange order"));
        assert!(err(&rt, "CREDDExchangeOrder.newBuyOrder():Cancel()").contains("CREDD exchange order is not posted"));
    }

    #[test]
    fn a_posted_order() {
        let (rt, _) = runtime();
        posted(&rt, 77);
        assert_eq!(
            eval(
                &rt,
                "local m = Money.new() m:SetAmount(9) \
                 return posted:IsPosted(), posted:CanPost(), posted:GetListTime() ~= nil, \
                 posted:GetExpirationTime() ~= nil, posted:SetPrice(m), \
                 posted:GetPrice():GetAmount(), select('#', posted:Cancel())"
            ),
            "Boolean(true) Boolean(false) Boolean(true) Boolean(true) Boolean(false) Integer(5000000) Integer(0)"
        );
        assert!(err(&rt, "posted:Post()").contains("already posted"));
    }

    #[test]
    fn cancel_order_sends_its_id_within_the_exchange_limit() {
        let (rt, units) = runtime();
        posted(&rt, 77);
        assert_eq!(
            eval(
                &rt,
                "return select('#', CREDDExchangeLib.CancelOrder(posted)), select('#', CREDDExchangeLib.CancelOrder({}))"
            ),
            "Integer(0) Integer(0)"
        );
        let sent = units.drain_requests();
        assert!(
            matches!(sent.as_slice(), [ClientRequest::CancelCreddOrder(m)]
                if m.order_id == 77 && m.unknown_0 == 0 && m.unknown_8 == 0),
            "{sent:?}"
        );
        // The history request shares the limit: 1 cancel + 4 history requests fill the window.
        eval(&rt, "for i = 1, 5 do CREDDExchangeLib.GetCREDDHistory() end CREDDExchangeLib.CancelOrder(posted)");
        assert_eq!(units.drain_requests().len(), 4);
    }
}
