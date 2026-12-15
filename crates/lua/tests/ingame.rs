//! The in-game globals: the ones built follow their natives, the others name the native they stand for.

use std::rc::Rc;

use openstar_lua::ingame::install_ingame_globals;
use openstar_lua::openstar_rules::formula::Formulas;
use openstar_lua::{LuaRuntime, Units};

fn runtime() -> LuaRuntime {
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::new(Units::new(Formulas::default())));
    install_ingame_globals(rt.lua()).unwrap();
    rt
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

#[test]
fn every_global_is_installed() {
    let rt = runtime();
    assert_eq!(
        eval(&rt, "return type(Print), type(GetMapTrackedUnitData), type(Event_CancelCommunityRegistration)"),
        ["String(\"function\")", "String(\"function\")", "String(\"function\")"]
    );
}

#[test]
fn event_fire_generic_event_reaches_handlers_with_its_arguments() {
    let rt = runtime();
    assert_eq!(
        eval(
            &rt,
            "Got = nil Obj = {} function Obj:OnPing(a, b) Got = a .. b end \
             Apollo.RegisterEventHandler('Ping', 'OnPing', Obj) \
             Event_FireGenericEvent('Ping', 'x', 'y') return Got"
        ),
        ["String(\"xy\")"]
    );
}

#[test]
fn the_simple_globals_answer_as_the_client_does() {
    let rt = runtime();
    assert_eq!(
        eval(
            &rt,
            "return IsInGame(), IsGameValid(), IsDemo(), GetDemoType(), select('#', GetUnit(42)), \
             select('#', GetMouseOverUnit()), String_GetWeaselString('$1n has $2c', 'Bob', 3)"
        ),
        [
            "Boolean(true)",
            "Boolean(true)",
            "Boolean(false)",
            "Integer(0)",
            "Integer(0)",
            "Integer(0)",
            "String(\"Bob has 3\")"
        ]
    );
}

#[test]
fn an_unbuilt_global_names_its_native() {
    let rt = runtime();
    let out = eval(&rt, "local ok, err = pcall(GetConColor) return ok, err");
    assert_eq!(out[0], "Boolean(false)");
    assert!(out[1].contains("_G.GetConColor is not implemented (client FUN_14050be00)"), "{}", out[1]);
}
