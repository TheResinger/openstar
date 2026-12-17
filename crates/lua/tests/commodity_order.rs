//! `Game.CommodityOrder`: `CommodityOrder.newBuyOrder` / `newSellOrder` (`FUN_1406a0940`), the class's methods and
//! the posted orders of 0x064C OwnedCommodityOrders (`FUN_14042b610`).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{AnyMessage, CancelCommodityOrder, CommodityOrderRecord, OwnedCommodityOrders};
use openstar_lua::{ClientRequest, Item2Row, ItemData, LuaRuntime, MoneyLib, Units};

fn runtime(formulas: Formulas) -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(formulas));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    let rows: Vec<Item2Row> = [7, 8].into_iter().map(|id| Item2Row { id, ..Item2Row::default() }).collect();
    let items = ItemData::from_rows(&rows, HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
    rt.attach_items(Rc::new(items));
    rt.register(MoneyLib).unwrap();
    rt.register_catalog().unwrap();
    rt.eval("t", "Money = require 'Money' CommodityOrder = require 'CommodityOrder'").unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

fn err(rt: &LuaRuntime, code: &str) -> String {
    rt.eval("t", code).unwrap_err().to_string()
}

#[test]
fn a_new_order_and_its_setters() {
    let (rt, units) = runtime(Formulas::from_rows([]));
    assert_eq!(
        eval(
            &rt,
            "o = CommodityOrder.newBuyOrder(7) return o:GetItem():GetItemId(), o:GetCount(), \
             o:GetPricePerUnit():GetAmount(), o:IsBuy(), o:IsForceImmediate(), o:IsPosted(), o:CanPost(), \
             o:GetListTime(), CommodityOrder.is(o), CommodityOrder.newSellOrder(8):IsBuy()"
        ),
        "Integer(7) Integer(1) Integer(1) Boolean(true) Boolean(false) Boolean(false) Boolean(true) Nil \
         Boolean(true) Boolean(false)"
    );
    let e = err(&rt, "CommodityOrder.newBuyOrder(12345)"); assert!(e.contains("Item or item id expected, got number"), "{e}");
    assert!(err(&rt, "CommodityOrder.newSellOrder('x')").contains("Item or item id expected, got string"));

    let set = "local m = Money.new() m:SetAmount(250) \
               return o:SetCount(20), o:SetPrices(m), o:SetForceImmediate(1), o:GetCount(), \
               o:GetPricePerUnit():GetAmount(), o:IsForceImmediate(), o:CanPost()";
    assert_eq!(eval(&rt, set), "Boolean(true) Boolean(true) Boolean(true) Integer(20) Integer(250) Boolean(true) Boolean(true)");
    assert!(err(&rt, "o:SetCount(201)").contains("count must be between 1 and 200"));
    assert!(err(&rt, "o:SetCount(0)").contains("count must be between 1 and 200"));
    assert!(err(&rt, "local m = Money.new() return o:SetPrices(m)").contains("price must be greater than zero"));
    assert_eq!(eval(&rt, "return o:SetPrices(5)"), "Boolean(false)");

    // The tax: 20 x 250 at 2% is 100, under the 500 minimum; a sell order pays none.
    assert_eq!(
        eval(&rt, "return o:GetTax():GetAmount(), CommodityOrder.newSellOrder(7):GetTax():GetAmount()"),
        "Integer(500) Integer(0)"
    );
    // An unposted order cannot be cancelled.
    assert!(err(&rt, "o:Cancel()").contains("commodity order is not posted"));
    assert!(units.drain_requests().is_empty());
}

#[test]
fn the_formulas_set_the_cap_and_the_tax() {
    let cap = FormulaRow { ints: [0, 0, 50, 0, 0], ..Default::default() };
    let tax = FormulaRow { ints: [10, 0, 0, 0, 0], floats: [0.05, 0.0, 0.0, 0.0, 0.0] };
    let (rt, _units) = runtime(Formulas::from_rows([(0x439, cap), (0x46a, tax)]));
    assert!(err(&rt, "CommodityOrder.newBuyOrder(7):SetCount(51)").contains("count must be between 1 and 50"));
    assert_eq!(
        eval(
            &rt,
            "local o = CommodityOrder.newBuyOrder(7) local m = Money.new() m:SetAmount(1000) o:SetPrices(m) \
             o:SetCount(3) return o:GetTax():GetAmount()"
        ),
        "Integer(150)"
    );
}

#[test]
fn equality_compares_unposted_records_and_posted_ids() {
    let (rt, _units) = runtime(Formulas::from_rows([]));
    assert_eq!(
        eval(
            &rt,
            "local a, b = CommodityOrder.newBuyOrder(7), CommodityOrder.newBuyOrder(7) \
             local eq1 = a == b b:SetCount(2) return eq1, a == b, a == CommodityOrder.newSellOrder(7)"
        ),
        "Boolean(true) Boolean(false) Boolean(false)"
    );
}

#[test]
fn owned_orders_arrive_posted_and_cancel_sends_0x0093() {
    let (rt, units) = runtime(Formulas::from_rows([]));
    rt.eval(
        "t",
        "Got = nil Obj = {} function Obj:On(t) Got = t end Apollo.RegisterEventHandler('OwnedCommodityOrders', 'On', Obj)",
    )
    .unwrap();
    let order = |id: u64, is_buy: bool, listed: u64| CommodityOrderRecord {
        order_id: id,
        item_id: 8,
        count: 4,
        price_per_unit: 90,
        reserve_price_per_unit: 90,
        is_buy,
        force_immediate: false,
        list_time_filetime: listed,
        expiration_filetime: listed + 10_000_000,
    };
    // 2026-12-17 12:30:05 UTC.
    let listed = 134_419_842_050_000_000;
    units.apply(&AnyMessage::OwnedCommodityOrders(OwnedCommodityOrders {
        orders: vec![order(11, true, listed), order(12, false, listed)],
    }));
    rt.fire_unit_events();
    assert_eq!(
        eval(
            &rt,
            "local a, b = Got[1], Got[2] return #Got, a:IsPosted(), a:CanPost(), a:GetTax(), a:SetCount(2), b:IsBuy(), \
             a:GetListTime() < a:GetExpirationTime(), a:GetListTime() == b:GetListTime(), a == b, \
             tostring(a:GetListTime())"
        ),
        "Integer(2) Boolean(true) Boolean(false) Nil Boolean(false) Boolean(false) Boolean(true) Boolean(true) \
         Boolean(false) String(\"12/17/2026 12:30:05\")"
    );
    rt.eval("t", "Got[2]:Cancel()").unwrap();
    assert_eq!(
        units.drain_requests(),
        vec![ClientRequest::CancelCommodityOrder(CancelCommodityOrder { order_id: 12, item_id: 8, is_buy: false })]
    );
}
