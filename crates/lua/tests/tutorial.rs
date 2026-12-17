//! `GameLib.GetTutorialLayouts` (`FUN_1406fd3b0`) over `TutorialLayout.tbl`, the pending tutorials and the viewed
//! set (`FUN_1406fd2b0`, `FUN_1406fd350`), the tutorial lists and pages (`FUN_140438080`, `FUN_1406fbfe0`) and the
//! visibility flags (`FUN_1406fd6d0`, `FUN_1406fd980`, `FUN_1406fd9e0`, `FUN_1406fd940`).

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, RegisterUnitKind20, RegisterUnitKindBody, RegisterWorldUnit};
use openstar_lua::tutorial::{Tutorial, TutorialAnchor, TutorialLayout, TutorialPage};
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

#[test]
fn marking_a_tutorial_viewed() {
    let mut rt = LuaRuntime::new().unwrap();
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let viewed = |rt: &LuaRuntime| eval(rt, "require 'GameLib' return GameLib.IsTutorialViewed(7)");
    assert_eq!(viewed(&rt), ["Boolean(false)"]);
    // Nothing happens without a player.
    eval(&rt, "GameLib.MarkTutorialViewed(7, true)");
    assert_eq!(viewed(&rt), ["Boolean(false)"]);
    let m = RegisterWorldUnit {
        unit_id: 3,
        kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20::default()),
        ..Default::default()
    };
    assert!(units.apply(&AnyMessage::RegisterWorldUnit(m)));
    units.set_player(Some(3));
    units.set_pending_tutorials(Some([7, 40].into_iter().collect()));
    eval(&rt, "GameLib.MarkTutorialViewed(7, true)");
    assert_eq!(viewed(&rt), ["Boolean(true)"]);
    // Viewing it also takes it off the pending list.
    assert_eq!(
        eval(&rt, "local t = GameLib.GetPendingTutorials() return #t, t[1].nTutorialId"),
        ["Integer(1)", "Integer(40)"]
    );
    eval(&rt, "GameLib.MarkTutorialViewed(7, false)");
    assert_eq!(viewed(&rt), ["Boolean(false)"]);
    // Id 0 is never viewed.
    eval(&rt, "GameLib.MarkTutorialViewed(0, true)");
    assert_eq!(eval(&rt, "return GameLib.IsTutorialViewed(0)"), ["Boolean(false)"]);
}

fn page(page: u32, title: &str) -> TutorialPage {
    TutorialPage {
        page,
        layout: 3,
        title: Some(title.into()),
        bodies: [Some(format!("{title} body")), None, Some("last".into())],
        sprites: ["Sprite1".into(), String::new(), String::new()],
        sound: if page == 1 { 77 } else { 0 },
    }
}

fn tutorial_units() -> Rc<Units> {
    let tutorials = [
        (5, Tutorial { flags: 4, category: 2, pages: vec![page(0, "Moving"), page(1, "Jumping")] }),
        // Hidden from the lists by flags & 8.
        (6, Tutorial { flags: 8, category: 2, pages: vec![page(0, "Hidden")] }),
        // No pages: left out, and GetTutorial gives nil.
        (7, Tutorial { flags: 0, category: 2, pages: Vec::new() }),
        (9, Tutorial { flags: 0, category: 4, pages: vec![page(0, "Combat"), page(1, "Blocking")] }),
    ];
    let layouts = vec![TutorialLayout { id: 3, form: "TutorialPrompt_Small".into(), flags: 0 }];
    let units = Units::new(Formulas::from_rows([])).with_tutorial_layouts(layouts);
    Rc::new(units.with_tutorials(tutorials.into_iter().collect()))
}

#[test]
fn tutorial_lists() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(tutorial_units());
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    assert_eq!(
        eval(
            &rt,
            "require 'GameLib' local t = GameLib.GetAllTutorials() \
             return #t, t[1].id, t[1].title, t[1].tutorialCategoryEnum, t[1].viewed, t[2].id, t[2].title"
        ),
        [
            "Integer(2)",
            "Integer(5)",
            "String(\"Moving\")",
            "Integer(2)",
            "Boolean(false)",
            "Integer(9)",
            "String(\"Combat\")"
        ]
    );
    assert_eq!(
        eval(&rt, "local t = GameLib.GetTutorialsForCategory(4) return #t, t[1].id"),
        ["Integer(1)", "Integer(9)"]
    );
    assert_eq!(eval(&rt, "return #GameLib.GetTutorialsForCategory(3)"), ["Integer(0)"]);
    assert_eq!(
        eval(
            &rt,
            "return GameLib.IsTutorialNoPageAlert(5), GameLib.IsTutorialNoPageAlert(9), \
             GameLib.IsTutorialNoPageAlert(1)"
        ),
        ["Boolean(true)", "Boolean(false)", "Nil"]
    );
}

#[test]
fn tutorial_pages() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(tutorial_units());
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    assert_eq!(
        eval(
            &rt,
            "require 'GameLib' local t = GameLib.GetTutorial(5) \
             return t.nTutorialId, t.eTutorialCategory, t.bIsViewed, #t, t[2].strTitle, t[1].nLayoutId, \
             t[1].strLayoutForm, #t[1].tSprites, t[1].tSprites[1], #t[1].tBody, t[1].tBody[1], t[1].tBody[2]"
        ),
        [
            "Integer(5)",
            "Integer(2)",
            "Boolean(false)",
            "Integer(2)",
            "String(\"Jumping\")",
            "Integer(3)",
            "String(\"TutorialPrompt_Small\")",
            "Integer(1)",
            "String(\"Sprite1\")",
            "Integer(2)",
            "String(\"Moving body\")",
            "String(\"last\")"
        ]
    );
    assert_eq!(eval(&rt, "return GameLib.GetTutorial(7), GameLib.GetTutorial(1)"), ["Nil", "Nil"]);
}

#[test]
fn visibility_flags_and_reset() {
    let mut rt = LuaRuntime::new().unwrap();
    let units = tutorial_units();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    // Every category starts visible.
    assert_eq!(
        eval(
            &rt,
            "require 'GameLib' local t = GameLib.GetTutorialVisibilityFlags() \
             return #t, t[1], t[31], GameLib.IsTutorialCategoryVisible(4)"
        ),
        ["Integer(31)", "Boolean(true)", "Boolean(true)", "Boolean(true)"]
    );
    eval(&rt, "GameLib.ToggleTutorialVisibilityFlags(4)");
    assert_eq!(
        eval(
            &rt,
            "return GameLib.IsTutorialCategoryVisible(4), GameLib.GetTutorialVisibilityFlags()[5], \
             GameLib.IsTutorialCategoryVisible(36), GameLib.IsTutorialCategoryVisible(3)"
        ),
        ["Boolean(false)", "Boolean(false)", "Boolean(false)", "Boolean(true)"]
    );
    units.set_pending_tutorials(Some([5].into_iter().collect()));
    eval(&rt, "GameLib.ResetTutorials()");
    assert_eq!(
        eval(&rt, "return GameLib.IsTutorialCategoryVisible(4), #GameLib.GetPendingTutorials()"),
        ["Boolean(true)", "Integer(0)"]
    );
}

#[test]
fn tutorial_sounds() {
    let mut rt = LuaRuntime::new().unwrap();
    let units = tutorial_units();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    // Pages are 1-based; the second page of each tutorial has a sound.
    assert_eq!(
        eval(
            &rt,
            "require 'GameLib' return GameLib.HasTutorialSound(9), GameLib.HasTutorialSound(9, 2), \
             GameLib.HasTutorialSound(9, 3), GameLib.HasTutorialSound(1, 2)"
        ),
        ["Boolean(false)", "Boolean(true)", "Boolean(false)", "Nil"]
    );
    eval(&rt, "GameLib.PlayTutorialSound(9, 1)");
    assert_eq!(units.tutorial_sound(), None);
    eval(&rt, "GameLib.PlayTutorialSound(9, 2)");
    assert_eq!(units.tutorial_sound(), Some(77));
    eval(&rt, "GameLib.StopTutorialSound()");
    assert_eq!(units.tutorial_sound(), None);
    // A hidden category plays nothing.
    eval(&rt, "GameLib.ToggleTutorialVisibilityFlags(4) GameLib.PlayTutorialSound(9, 2)");
    assert_eq!(units.tutorial_sound(), None);
}

#[test]
fn disabling_a_tutorials_category() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(tutorial_units());
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    // Tutorial 9 is category 4; 0 and an unknown tutorial change nothing; disabling twice keeps the bit clear.
    eval(&rt, "require 'GameLib' GameLib.DisableTutorialType(0) GameLib.DisableTutorialType(40)");
    assert_eq!(eval(&rt, "return GameLib.IsTutorialCategoryVisible(4)"), ["Boolean(true)"]);
    eval(&rt, "GameLib.DisableTutorialType(9) GameLib.DisableTutorialType(9)");
    assert_eq!(
        eval(&rt, "return GameLib.IsTutorialCategoryVisible(4), GameLib.IsTutorialCategoryVisible(2)"),
        ["Boolean(false)", "Boolean(true)"]
    );
}

/// `GameLib.GetTutorialAnchorInfo` (`FUN_1406fdcd0`): the `TutorialAnchor.tbl` row, offsets signed, nothing without
/// a row.
#[test]
fn tutorial_anchor_info() {
    let anchors = [
        (2, TutorialAnchor { orientation: 4, h_offset: -15, v_offset: 30, flags: 1 }),
        (5, TutorialAnchor { orientation: 8, h_offset: 0, v_offset: 0, flags: 2 }),
    ];
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::new(Units::new(Formulas::from_rows([])).with_tutorial_anchors(anchors.into())));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    assert_eq!(
        eval(
            &rt,
            "require 'GameLib' local a = GameLib.GetTutorialAnchorInfo(2) \
             return a.eTutorialAnchorOrientation, a.nHorizOffset, a.nVertOffset, a.bOrientToBottom, \
             GameLib.GetTutorialAnchorInfo(5).bOrientToBottom"
        ),
        ["Integer(4)", "Integer(-15)", "Integer(30)", "Boolean(true)", "Boolean(false)"]
    );
    assert!(rt.eval("t", "return GameLib.GetTutorialAnchorInfo(3)").unwrap().is_empty());
}
