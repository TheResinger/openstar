//! `MacrosLib.GetMacrosList` and `GetMacro` over the player's macros.

use std::rc::Rc;

use openstar_lua::macros::Macro;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::{GameInfo, GameLib, LuaRuntime, MacrosLib, Units};

#[test]
fn the_list_holds_the_global_macros_and_the_players_own() {
    let mac = |id, global, character: &str| Macro {
        id,
        global,
        character: character.into(),
        name: format!("M{id}"),
        sprite: "Icon".into(),
        commands: vec!["/s hi".into(), "/wave".into()],
    };
    let macros = vec![mac(3, false, "Me"), mac(1, true, ""), mac(2, false, "You")];
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_macros(macros));
    let info = Rc::new(GameInfo::default());
    *info.character_name.borrow_mut() = "Me".into();
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(info)).unwrap();
    rt.register(MacrosLib).unwrap();
    let r = rt
        .eval(
            "t",
            "local l = require('MacrosLib').GetMacrosList() \
             return #l, l[1].nId, l[1].bIsGlobal, l[2].nId, l[2].strName, l[2].bIsGlobal, #l[2].arCommands, \
             l[2].arCommands[2]",
        )
        .unwrap();
    assert_eq!(
        format!("{r:?}"),
        concat!(
            r#"MultiValue([Integer(2), Integer(1), Boolean(true), Integer(3), String("M3"), Boolean(false), "#,
            r#"Integer(2), String("/wave")])"#
        )
    );
}

#[test]
fn without_macros_the_list_is_empty() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::new(Units::new(Formulas::from_rows([]))));
    rt.register(MacrosLib).unwrap();
    let r = rt.eval("t", "return #require('MacrosLib').GetMacrosList()").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Integer(0)])");
}

#[test]
fn get_macro_finds_any_characters_macro_by_id() {
    let mac = |id, character: &str| Macro {
        id,
        global: false,
        character: character.into(),
        name: format!("M{id}"),
        sprite: "Icon".into(),
        commands: vec!["/dance".into()],
    };
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_macros(vec![mac(4, "Other")]));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(MacrosLib).unwrap();
    let r = rt
        .eval("t", "local m = require('MacrosLib').GetMacro(4) return m.nId, m.strName, m.arCommands[1], \
               require('MacrosLib').GetMacro(5)")
        .unwrap();
    assert_eq!(format!("{r:?}"), r#"MultiValue([Integer(4), String("M4"), String("/dance"), Nil])"#);
}
