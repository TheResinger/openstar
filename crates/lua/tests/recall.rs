//! `GameLib.GetDefaultRecallCommand` / `SetDefaultRecallCommand`.

use std::rc::Rc;

use openstar_lua::{GameInfo, GameLib, LuaRuntime};

#[test]
fn default_recall_command() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let v = rt
        .eval(
            "t",
            "local G = require 'GameLib' local E = G.CodeEnumRecallCommand \
             local a = G.GetDefaultRecallCommand() \
             G.SetDefaultRecallCommand(E.Thayd) local b = G.GetDefaultRecallCommand() \
             G.SetDefaultRecallCommand(20) G.SetDefaultRecallCommand(-1) local c = G.GetDefaultRecallCommand() \
             G.SetDefaultRecallCommand(E.Warplot) \
             return a == E.BindPoint, b, c, G.GetDefaultRecallCommand(), select('#', G.SetDefaultRecallCommand(18))",
        )
        .unwrap();
    assert_eq!(
        format!("{v:?}"),
        "MultiValue([Boolean(true), Integer(29), Integer(29), Integer(21), Integer(0)])"
    );
}

#[test]
fn bind_point_from_server() {
    use std::collections::HashMap;

    use openstar_lua::openstar_rules::Formulas;
    use openstar_lua::openstar_wire::{AnyMessage, BindPointSet};
    use openstar_lua::Units;

    let texts = HashMap::from([(openstar_lua::recall::BIND_POINT_TEXT, "$?b/$bindpoint/Unbound/;".to_string())]);
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_ui_texts(texts)
            .with_bind_points(HashMap::from([(7, "Thayd Transmat".to_string())])),
    );
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let ask = |rt: &LuaRuntime| {
        format!("{:?}", rt.eval("t", "local G = require 'GameLib' return G.HasBindPoint(), G.GetBindPoint()").unwrap())
    };
    assert_eq!(ask(&rt), r#"MultiValue([Boolean(false), String("Unbound")])"#);
    units.apply(&AnyMessage::BindPointSet(BindPointSet { bind_point_id: 7 }));
    assert_eq!(ask(&rt), r#"MultiValue([Boolean(true), String("Thayd Transmat")])"#);
    // An ID with no row is not a bind point.
    units.apply(&AnyMessage::BindPointSet(BindPointSet { bind_point_id: 9 }));
    assert_eq!(ask(&rt), r#"MultiValue([Boolean(false), String("Unbound")])"#);
}
