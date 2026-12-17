//! `MacrosLib` over the player's macros: listing, creating, changing, deleting and running them, and the icon list.

use std::rc::Rc;

use openstar_lua::macros::{IconGroup, Macro};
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

fn runtime(units: Units) -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(units);
    let info = Rc::new(GameInfo::default());
    *info.character_name.borrow_mut() = "Me".into();
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(info)).unwrap();
    rt.register(MacrosLib).unwrap();
    rt.eval("t", "MacrosLib = require 'MacrosLib'").unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    format!("{:?}", rt.eval("t", code).unwrap())
}

#[test]
fn create_macro_hands_out_ids_past_the_highest() {
    let mac = Macro { id: 7, global: true, ..Macro::default() };
    let (rt, units) = runtime(Units::new(Formulas::from_rows([])).with_macros(vec![mac]));
    assert_eq!(
        eval(&rt, "local a, b = MacrosLib.CreateMacro(), MacrosLib.CreateMacro() local m = MacrosLib.GetMacro(a) \
                   return a, b, m.strName, m.strSprite, m.bIsGlobal, #m.arCommands"),
        r#"MultiValue([Integer(8), Integer(9), String("new"), String(""), Boolean(true), Integer(0)])"#
    );
    assert_eq!(units.macros_for("Someone").len(), 3);
    // Without macros the first id is 1.
    let (rt, _) = runtime(Units::new(Formulas::from_rows([])));
    assert_eq!(eval(&rt, "return MacrosLib.CreateMacro()"), "MultiValue([Integer(1)])");
}

#[test]
fn set_macro_data_replaces_the_fields_and_splits_the_commands() {
    let (rt, units) = runtime(Units::new(Formulas::from_rows([])));
    rt.eval("t", "Id = MacrosLib.CreateMacro() MacrosLib.SetMacroData(Id, false, 'Hi', 'Icon_SkillMisc_x', \
                  '/s hi\\n\\n/wave\\n')").unwrap();
    let m = units.macro_by_id(1).unwrap();
    assert_eq!(
        m,
        Macro {
            id: 1,
            global: false,
            character: "Me".into(),
            name: "Hi".into(),
            sprite: "Icon_SkillMisc_x".into(),
            commands: vec!["/s hi".into(), "/wave".into()],
        }
    );
    // Made global it drops its character; any value but nil and false is true; numbers coerce, others are "".
    rt.eval("t", "MacrosLib.SetMacroData(Id, 0, 12, {}, nil)").unwrap();
    let m = units.macro_by_id(1).unwrap();
    assert_eq!((m.global, m.character.as_str(), m.name.as_str(), m.sprite.as_str()), (true, "", "12", ""));
    assert!(m.commands.is_empty());
    // An unknown id does nothing.
    rt.eval("t", "MacrosLib.SetMacroData(5, true, 'x', 'y', 'z')").unwrap();
    assert!(units.macro_by_id(5).is_none());
}

#[test]
fn delete_macro_removes_the_id() {
    let (rt, units) = runtime(Units::new(Formulas::from_rows([])));
    rt.eval("t", "MacrosLib.CreateMacro() MacrosLib.CreateMacro() MacrosLib.DeleteMacro(1) MacrosLib.DeleteMacro(9) \
                  MacrosLib.DeleteMacro('x')").unwrap();
    assert!(units.macro_by_id(1).is_none());
    assert!(units.macro_by_id(2).is_some());
    assert_eq!(eval(&rt, "return #MacrosLib.GetMacrosList()"), "MultiValue([Integer(1)])");
}

#[test]
fn do_macro_runs_each_line_as_a_command() {
    let (rt, _) = runtime(Units::new(Formulas::from_rows([])));
    rt.eval(
        "t",
        "Log = {} Obj = { OnFoo = function(self, c, rest) Log[#Log + 1] = c .. ' ' .. rest end } \
         Apollo.RegisterSlashCommand('foo', 'OnFoo', Obj) \
         Id = MacrosLib.CreateMacro() MacrosLib.SetMacroData(Id, true, 'M', '', '/foo a\\n/foo b') \
         MacrosLib.DoMacro(Id) MacrosLib.DoMacro(Id + 1)",
    )
    .unwrap();
    assert_eq!(eval(&rt, "return table.concat(Log, '|')"), r#"MultiValue([String("foo a|foo b")])"#);
}

#[test]
fn the_icon_list_holds_the_skill_groups_sprites() {
    let group = |name: &str, sprites: &[&str]| IconGroup {
        name: name.into(),
        sprites: sprites.iter().map(|s| format!("{name}{s}")).collect(),
    };
    let groups = vec![
        group("Icon_ItemMisc_", &["grass"]),
        group("Icon_Skill_", &["a", "b"]),
        group("Icon_SkillElemental_", &["c"]),
        group("Icon_SkillMisc_", &["d"]),
        group("Icon_SkillTemporary_", &["e"]),
    ];
    let (rt, _) = runtime(Units::new(Formulas::from_rows([])).with_macro_icon_groups(groups));
    assert_eq!(
        eval(&rt, "return table.concat(MacrosLib.GetMacroIconList(), ' ')"),
        r#"MultiValue([String("Icon_Skill_a Icon_Skill_b Icon_SkillMisc_d")])"#
    );
    let (rt, _) = runtime(Units::new(Formulas::from_rows([])));
    assert_eq!(eval(&rt, "return #MacrosLib.GetMacroIconList()"), "MultiValue([Integer(0)])");
}
