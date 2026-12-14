//! `GameLib.GetTextTypeMaxLength` from the word filter's length table.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::{GameInfo, GameLib, LuaRuntime, Units};

#[test]
fn max_lengths_by_type() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(units);
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let v = rt
        .eval(
            "t",
            "local G = require 'GameLib' local E = G.CodeEnumUserText \
             return G.GetTextTypeMaxLength(E.CharacterName), G.GetTextTypeMaxLength(E.GuildName), \
               G.GetTextTypeMaxLength(E.Chat), G.GetTextTypeMaxLength(3), G.GetTextTypeMaxLength(27), \
               G.GetTextTypeMaxLength(28), select('#', G.GetTextTypeMaxLength(29)), select('#', G.GetTextTypeMaxLength(-1))",
        )
        .unwrap();
    // Type 27 without GameFormula row 1213: 500 000 - 1.
    assert_eq!(
        format!("{v:?}"),
        "MultiValue([Integer(30), Integer(25), Integer(499), Integer(0), Integer(499999), Integer(1023), Integer(0), Integer(0)])"
    );
}
