//! `GameLib.GetTutorialLayouts` (`FUN_1406fd3b0`) over `TutorialLayout.tbl`.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::tutorial::TutorialLayout;
use openstar_lua::{GameInfo, GameLib, LuaRuntime, Units};

fn runtime(layouts: Vec<TutorialLayout>) -> LuaRuntime {
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::new(Units::new(Formulas::from_rows([])).with_tutorial_layouts(layouts)));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

#[test]
fn layouts_in_row_order() {
    let rt = runtime(vec![
        TutorialLayout { id: 3, form: "TutorialPrompt_Small".into(), flags: 0 },
        TutorialLayout { id: 1, form: "TutorialPrompt_Relative".into(), flags: 3 },
    ]);
    assert_eq!(
        eval(
            &rt,
            "require 'GameLib' local t = GameLib.GetTutorialLayouts() \
             return #t, t[1].nId, t[1].strForm, t[1].bIsRelative, t[2].nId, t[2].strForm, t[2].bIsRelative"
        ),
        [
            "Integer(2)",
            "Integer(3)",
            "String(\"TutorialPrompt_Small\")",
            "Boolean(false)",
            "Integer(1)",
            "String(\"TutorialPrompt_Relative\")",
            "Boolean(true)",
        ]
    );
}

#[test]
fn nothing_without_rows() {
    let rt = runtime(Vec::new());
    assert_eq!(eval(&rt, "require 'GameLib' return GameLib.GetTutorialLayouts()"), ["Nil"]);
}

#[test]
fn pending_tutorials() {
    let mut rt = LuaRuntime::new().unwrap();
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    // Nothing before the character's first popup.
    assert_eq!(eval(&rt, "require 'GameLib' return GameLib.GetPendingTutorials()"), ["Nil"]);
    units.set_pending_tutorials(Some([40, 7].into_iter().collect()));
    assert_eq!(
        eval(&rt, "local t = GameLib.GetPendingTutorials() return #t, t[1].nTutorialId, t[2].nTutorialId"),
        ["Integer(2)", "Integer(7)", "Integer(40)"]
    );
}
