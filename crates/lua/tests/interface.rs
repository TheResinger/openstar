//! ToggleInterface and `GameLib.ShowUI` over one hidden-interface flag.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::{GameInfo, GameLib, LuaRuntime, Units};

#[test]
fn show_ui_and_toggle_share_the_flag() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "G = require 'GameLib'").unwrap();
    assert!(!units.interface_hidden());
    // Nil, no argument and false hide it; anything else shows it.
    for (call, hidden) in [
        ("G.ShowUI(false)", true),
        ("G.ShowUI(true)", false),
        ("G.ShowUI()", true),
        ("G.ShowUI(1)", false),
        ("G.ShowUI(nil)", true),
    ] {
        rt.eval("t", call).unwrap();
        assert_eq!(units.interface_hidden(), hidden, "{call}");
    }
    units.toggle_interface();
    assert!(!units.interface_hidden());
    units.toggle_interface();
    assert!(units.interface_hidden());
}
