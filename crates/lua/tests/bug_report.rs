//! `GameLib.GetErrorCategories` (`FUN_1406ffbf0`).

use std::rc::Rc;

use openstar_lua::bug_report::BugCategory;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::{GameInfo, GameLib, LuaRuntime, Units};

#[test]
fn categories_with_their_subcategories() {
    let cats = vec![
        BugCategory { id: 1, name: "Art".into(), subcategories: vec![(3, "Texture".into()), (1, "Model".into())] },
        BugCategory { id: 4, name: "Quest".into(), subcategories: vec![(7, "Objective".into())] },
    ];
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_bug_categories(cats));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(units);
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let v = rt
        .eval(
            "t",
            "local c = require('GameLib').GetErrorCategories() \
             return #c, c[1].nId, c[1].strName, #c[1].tSubCategories, c[1].tSubCategories[1].nId, \
             c[1].tSubCategories[2].strName, c[2].nId, c[2].tSubCategories[1].strName",
        )
        .unwrap();
    let got: Vec<String> = v.iter().map(|v| format!("{v:?}")).collect();
    assert_eq!(
        got,
        ["Integer(2)", "Integer(1)", "String(\"Art\")", "Integer(2)", "Integer(3)", "String(\"Model\")", "Integer(4)",
         "String(\"Objective\")"]
    );
}
