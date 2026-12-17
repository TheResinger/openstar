//! `GameLib.GetErrorCategories` (`FUN_1406ffbf0`), `GameLib.ReportBug` (`FUN_140700340`) and the `PlayerTicket_*`
//! globals (`FUN_14050e160`, `FUN_14050e4b0`).

use std::rc::Rc;

use openstar_lua::bug_report::{BugCategory, TicketTables};
use openstar_lua::ingame::install_ingame_globals;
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

#[test]
fn ticket_categories_and_their_subtypes() {
    let tables = TicketTables {
        categories: vec![(1, Some("Account".into())), (2, None), (5, Some("Other".into()))],
        subcategories: vec![
            (1, 1, Some("Login".into())),
            (3, 5, Some("Misc".into())),
            (4, 1, None),
            (6, 1, Some("Billing".into())),
        ],
    };
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_ticket_tables(tables));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(units);
    install_ingame_globals(rt.lua()).unwrap();
    let eval = |code: &str| -> Vec<String> { rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect() };
    // The row without a text leaves its slot empty.
    assert_eq!(
        eval("local c = PlayerTicket_GetErrorTypeList() return c[1].index, c[1].localizedText, c[2], c[3].index"),
        ["Integer(1)", "String(\"Account\")", "Nil", "Integer(5)"]
    );
    assert_eq!(
        eval("local s = PlayerTicket_GetSubtype(1) return #s, s[1].index, s[2].index, s[2].localizedText"),
        ["Integer(2)", "Integer(1)", "Integer(6)", "String(\"Billing\")"]
    );
    assert_eq!(eval("return select('#', PlayerTicket_GetSubtype(0))"), ["Integer(0)"]);
}

/// `GameLib.ReportBug` sends 0x0830 on every call: the category truncated to 16 bits, a unit's id (0 for anything
/// else), the context id (0 when nil) and the description.
#[test]
fn report_bug_sends_0x0830() {
    use openstar_lua::openstar_wire::ReportBug;
    use openstar_lua::ClientRequest;

    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval(
        "t",
        "local G = require('GameLib') \
         G.ReportBug(0x10005, 'not a unit', 42, 'falls through the floor') \
         G.ReportBug(nil, nil, nil, 12) \
         G.ReportBug('3', nil, nil, {})",
    )
    .unwrap();
    let report = |category_id, context_id, text: &str| {
        ClientRequest::ReportBug(ReportBug {
            category_id,
            target_unit_id: 0,
            context_id,
            description: text.into(),
        })
    };
    assert_eq!(
        units.drain_requests(),
        [report(5, 42, "falls through the floor"), report(0, 0, "12"), report(3, 0, "")]
    );
    // A non-number category is an argument error.
    assert!(rt.eval("t", "require('GameLib').ReportBug({})").is_err());
}
