//! `DialogSys`: the state constants, the natives with no dialog open, and ending a dialog from Lua and from 0x0358.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, DialogEnd};
use openstar_lua::{DialogSysLib, LuaRuntime, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(DialogSysLib).unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

/// Counts `Dialog_Close` in the global `Closed`.
const COUNT_CLOSES: &str = "require 'DialogSys' Closed = 0 Obj = {} \
     function Obj:OnDialog_Close(...) Closed = Closed + 1 + select('#', ...) * 100 end \
     Apollo.RegisterEventHandler('Dialog_Close', 'OnDialog_Close', Obj)";

#[test]
fn dialog_sys_is_preloaded_with_the_state_constants() {
    let (rt, _) = runtime();
    assert_eq!(
        eval(
            &rt,
            "assert(DialogSys == nil) require 'DialogSys' \
             return DialogSys.DialogState_Inactive, DialogSys.DialogState_TopicChoice, \
             DialogSys.DialogState_QuestIncomplete, DialogSys.DialogState_Vending, DialogSys.DialogState_CraftingStation"
        ),
        ["Integer(0)", "Integer(1)", "Integer(4)", "Integer(5)", "Integer(8)"]
    );
}

#[test]
fn no_dialog_is_open() {
    let (rt, _) = runtime();
    assert_eq!(
        eval(
            &rt,
            "require 'DialogSys' local d = DialogSys \
             return d.GetState(), select('#', d.GetResponses(5)), select('#', d.GetViewableQuest(5)), \
             select('#', d.GetNPC()), select('#', d.GetCommCreatureId()), d.GetResponseText(), select('#', d.IsItemQuestGiver())"
        ),
        ["Integer(0)", "Integer(0)", "Integer(0)", "Integer(0)", "Integer(0)", "Nil", "Integer(0)"]
    );
}

#[test]
fn end_fires_dialog_close() {
    let (rt, _) = runtime();
    rt.eval("t", COUNT_CLOSES).unwrap();
    rt.eval("t", "DialogSys.End() DialogSys.End()").unwrap();
    assert_eq!(eval(&rt, "return Closed, DialogSys.GetState()"), ["Integer(2)", "Integer(0)"]);
}

#[test]
fn dialog_end_message_queues_dialog_close() {
    let (rt, units) = runtime();
    rt.eval("t", COUNT_CLOSES).unwrap();
    assert!(units.apply(&AnyMessage::DialogEnd(DialogEnd { unknown_0: 42 })));
    assert_eq!(eval(&rt, "return Closed"), ["Integer(0)"]);
    assert_eq!(rt.fire_unit_events(), 1);
    assert_eq!(eval(&rt, "return Closed"), ["Integer(1)"]);
}
