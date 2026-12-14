//! `GameLib`'s quest-unit and settler-structure callout toggles.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::{GameInfo, GameLib, LuaRuntime, Units};

#[test]
fn callout_toggles() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval(
        "t",
        "G = require 'GameLib' N = 0 Obj = { On = function() N = N + 1 end } \
         Apollo.RegisterEventHandler('QuestCalloutToggle', 'On', Obj)",
    )
    .unwrap();
    let ask = |rt: &LuaRuntime| {
        format!("{:?}", rt.eval("t", "return G.AreQuestUnitCalloutsVisible(), G.AreSettlerStructureCalloutsVisible()").unwrap())
    };
    assert_eq!(ask(&rt), "MultiValue([Boolean(true), Boolean(true)])");
    rt.eval("t", "G.ToggleSettlerStructureCallouts()").unwrap();
    assert_eq!(ask(&rt), "MultiValue([Boolean(true), Boolean(false)])");
    // The quest toggle flips the settler flag too.
    rt.eval("t", "G.ToggleQuestUnitCallouts()").unwrap();
    assert_eq!(ask(&rt), "MultiValue([Boolean(false), Boolean(true)])");
    rt.fire_unit_events();
    assert_eq!(format!("{:?}", rt.eval("t", "return N").unwrap()), "MultiValue([Integer(1)])");
}
