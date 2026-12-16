//! `GameLib.GetGameCommand` (`FUN_140702c60`).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::cast::{SpellCast, SpellCasts};
use openstar_lua::openstar_rules::{FormulaRow, Formulas};
use openstar_lua::openstar_wire::{AnyMessage, PathInitialization};
use openstar_lua::{GameInfo, GameLib, LuaRuntime, UnitState, Units};

const SPRINT_SPELL: u32 = 1316;

fn runtime(player: bool) -> (LuaRuntime, Rc<Units>) {
    let mut spells = SpellCasts::from_spells([(SPRINT_SPELL, SpellCast { base_id: 77, ..Default::default() })]);
    spells.set_icon(77, "Icon_Sprint");
    let formulas = Formulas::from_rows([(415, FormulaRow { ints: [SPRINT_SPELL, 2, 3, 4, 0], floats: [0.0; 5] })]);
    let texts: HashMap<u32, String> =
        openstar_lua::game_command::command_text_ids().map(|id| (id, format!("T{id}"))).collect();
    let units = Rc::new(Units::new(formulas).with_spells(spells).with_ui_texts(texts));
    if player {
        units.insert(1, UnitState { kind: 20, ..Default::default() });
        units.set_player(Some(1));
    }
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    (rt, units)
}

fn ask(rt: &LuaRuntime, id: i32) -> String {
    let code = format!(
        "local c = require('GameLib').GetGameCommand({id}) if c == nil then return 'nil' end \
         return table.concat({{c.nGameCommandId, c.strName, c.eActionType, c.strIcon, \
           c.splAbility and c.splAbility:GetId() or '-', tostring(c.itemAbility)}}, '|')"
    );
    let v = rt.eval("t", &code).unwrap();
    match v.into_iter().next().unwrap() {
        mlua::Value::String(s) => s.to_str().unwrap().to_string(),
        v => panic!("{v:?}"),
    }
}

#[test]
fn needs_a_player() {
    let (rt, _) = runtime(false);
    assert_eq!(ask(&rt, 5), "nil");
}

#[test]
fn commands() {
    let (rt, units) = runtime(true);
    assert_eq!(ask(&rt, 0), "0|T500327|1|Icon_ItemMisc_gadget_0001|-|nil");
    assert_eq!(ask(&rt, 5), "5|T136287|3|Icon_Sprint|1316|nil");
    assert_eq!(ask(&rt, 12), "12|T136293|3|Icon_SkillMisc_UI_misc_dshfwd|-|nil");
    assert_eq!(ask(&rt, 33), "33|T596989|3|IconSprites:Icon_ItemMisc_bag_0001|-|nil");
    // GoToBind has an object but no name.
    assert_eq!(ask(&rt, 18), "18|Unknown game command|3|Icon_ItemMisc_gadget_0001|-|nil");
    // Empty slots and ids out of range.
    for id in [7, 22, 24, 25, 36, -1] {
        assert_eq!(ask(&rt, id), "nil", "{id}");
    }
    // No path yet: the path commands have no name.
    assert_eq!(ask(&rt, 10), "10|Unknown game command|3|Icon_ItemMisc_UI_Item_Donut|-|nil");
    assert_eq!(ask(&rt, 11), "11|Unknown game command|3|Icon_ItemMisc_UI_Item_Donut|-|nil");
    // A Scientist: scan and start scanbot.
    let m = PathInitialization { active_path: 2, unlocked_paths: 0b0100, ..Default::default() };
    units.apply(&AnyMessage::PathInitialization(m));
    assert_eq!(ask(&rt, 10), "10|T136297|3|Icon_ItemMisc_gadget_0001|-|nil");
    assert_eq!(ask(&rt, 11), "11|T166987|3|Icon_ItemMisc_gadget_0001|-|nil");
    // An Explorer: the beacon; the scanbot command is unnamed.
    let m = PathInitialization { active_path: 3, unlocked_paths: 0b1000, ..Default::default() };
    units.apply(&AnyMessage::PathInitialization(m));
    assert_eq!(ask(&rt, 10), "10|T136298|3|Icon_ItemMisc_gadget_0002|-|nil");
    assert_eq!(ask(&rt, 11), "11|Unknown game command|3|Icon_ItemMisc_UI_Item_Donut|-|nil");
}
