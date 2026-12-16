//! `CustomerSurveyLib` and `Game.CustomerSurvey` over the pending surveys 0x033E queues (`FUN_1404b40b0`).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, CustomerSurveyRequest};
use openstar_lua::{CustomerSurveyLib, CustomerSurveyTypeLib, LuaRuntime, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_customer_survey_types(HashMap::from([(9, 3)])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(CustomerSurveyLib).unwrap();
    rt.register(CustomerSurveyTypeLib).unwrap();
    rt.eval("t", "CustomerSurveyLib = require 'CustomerSurveyLib' CustomerSurvey = require 'CustomerSurveyTypeLib'")
        .unwrap();
    (rt, units)
}

fn request(units: &Units, survey_id: u16, object_id: u32) {
    assert!(units.apply(&AnyMessage::CustomerSurveyRequest(CustomerSurveyRequest { survey_id, object_id })));
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    format!("{:?}", rt.eval("t", code).unwrap())
}

#[test]
fn requests_queue_once_and_fire_the_count() {
    let (rt, units) = runtime();
    rt.eval("t", "Counts = {} Obj = {} function Obj:On(n) Counts[#Counts + 1] = n end \
                  Apollo.RegisterEventHandler('NewCustomerSurveyRequest', 'On', Obj)")
        .unwrap();
    assert_eq!(eval(&rt, "return CustomerSurveyLib.GetPendingCount(), #CustomerSurveyLib.GetPending()"),
        "MultiValue([Integer(0), Integer(0)])");

    request(&units, 9, 1234);
    request(&units, 2, 55);
    request(&units, 9, 1234); // already queued
    rt.fire_unit_events();
    // The event fires for the repeat too.
    assert_eq!(eval(&rt, "return table.concat(Counts, ' ')"), r#"MultiValue([String("1 2 2")])"#);
    assert_eq!(eval(&rt, "return CustomerSurveyLib.GetPendingCount()"), "MultiValue([Integer(2)])");

    let s = eval(&rt, "local s = CustomerSurveyLib.GetPending(1) \
        return s:GetSurveyId(), s:GetObjectId(), s:GetSurveyType(), CustomerSurvey.isCustomerSurvey(s)");
    assert_eq!(s, "MultiValue([Integer(9), Integer(1234), Integer(3), Boolean(true)])");
    // Survey 2 has no CustomerSurvey.tbl row: no type.
    assert_eq!(eval(&rt, "return select('#', CustomerSurveyLib.GetPending(2):GetSurveyType())"), "MultiValue([Integer(0)])");
    assert_eq!(eval(&rt, "return select('#', CustomerSurveyLib.GetPending(3))"), "MultiValue([Integer(0)])");
    assert_eq!(eval(&rt, "local t = CustomerSurveyLib.GetPending(0) return #t, t[2]:GetSurveyId()"),
        "MultiValue([Integer(2), Integer(2)])");
}

#[test]
fn the_oldest_is_dropped_at_fifty() {
    let (rt, units) = runtime();
    for i in 0..51 {
        request(&units, 1, i);
    }
    assert_eq!(eval(&rt, "return CustomerSurveyLib.GetPendingCount(), CustomerSurveyLib.GetPending(1):GetObjectId()"),
        "MultiValue([Integer(50), Integer(1)])");
}

#[test]
fn surveys_compare_by_both_ids() {
    let (rt, units) = runtime();
    request(&units, 9, 1);
    request(&units, 9, 2);
    assert_eq!(
        eval(&rt, "local a, b = CustomerSurveyLib.GetPending(1), CustomerSurveyLib.GetPending(2) \
            return a == CustomerSurveyLib.GetPending(1), a == b, CustomerSurvey.isCustomerSurvey({}), \
            select('#', CustomerSurvey.GetSurveyId({}))"),
        "MultiValue([Boolean(true), Boolean(false), Boolean(false), Integer(0)])"
    );
    let err = rt.eval("t", "CustomerSurveyLib.GetPending(1):SendResult()").unwrap_err().to_string();
    assert!(err.contains("CustomerSurvey:SendResult is not implemented (client FUN_14073d730)"), "{err}");
}
