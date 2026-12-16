//! `GameLib.GetReputationLevels`.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::reputation::REPUTATION_LEVEL_TEXTS;
use openstar_lua::{GameInfo, GameLib, LuaRuntime, Units};

#[test]
fn reputation_levels() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    // No world: nil.
    let v = rt.eval("t", "return require('GameLib').GetReputationLevels()").unwrap();
    assert_eq!(format!("{v:?}"), "MultiValue([Nil])");

    let names = ["Neutral", "Liked", "Accepted", "Popular", "Esteemed", "Beloved"];
    let texts: HashMap<u32, String> =
        REPUTATION_LEVEL_TEXTS[5..].iter().zip(names).map(|(&id, n)| (id, n.to_string())).collect();
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_ui_texts(texts));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(units);
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let v = rt
        .eval(
            "t",
            "local l = require('GameLib').GetReputationLevels() local out = {} \
             for i, e in ipairs(l) do out[#out + 1] = i .. ':' .. e.strName .. ':' .. e.nMin .. ':' .. e.nMax end \
             return #l, table.concat(out, ' ')",
        )
        .unwrap();
    assert_eq!(
        format!("{v:?}"),
        r#"MultiValue([Integer(6), String("1:Neutral:0:2000 2:Liked:2000:4000 3:Accepted:4000:8000 4:Popular:8000:16000 5:Esteemed:16000:32000 6:Beloved:32000:32000")])"#
    );
}
