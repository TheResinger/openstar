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
