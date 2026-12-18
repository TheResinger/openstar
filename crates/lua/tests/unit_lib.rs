//! The `Unit` library beside the `Game.Unit` class, the `PathMission` and `P2PTrading` libraries `TargetFrame`
//! requires, and `Apollo.RegisterSlashCommand`.

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::{
    class_vital_names, LuaRuntime, LuaUnit, MoneyLib, P2PTradingLib, PathMissionLib, UnitLib, UnitState, Units,
};

fn runtime() -> LuaRuntime {
    let vitals = BTreeMap::from([(1, "Health".to_string()), (5, "Focus".to_string())]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_vital_names(vitals));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(units);
    rt.register(UnitLib).unwrap();
    rt.register(PathMissionLib).unwrap();
    rt.register(P2PTradingLib).unwrap();
    rt.register(MoneyLib).unwrap();
    rt
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

#[test]
fn unit_is_preloaded_with_the_clients_enums() {
    let rt = runtime();
    assert_eq!(
        eval(
            &rt,
            "assert(Unit == nil) require 'Unit' \
             return Unit.CodeEnumDisposition.Friendly, Unit.CodeEnumCCState.Vulnerability, \
             Unit.CodeEnumCCState.AbilityRestriction, Unit.CodeEnumRank.Elite, Unit.CodeEnumCastBarType.Telegraph_Evade, \
             Unit.CodeEnumProperties.BaseVigor, Unit.CodeEnumArchetype.Iconic, Unit.CodeEnumFaction.ExilesPlayer"
        ),
        ["Integer(2)", "Integer(9)", "Integer(27)", "Integer(5)", "Integer(3)", "Integer(196)", "Integer(23)", "Integer(167)"]
    );
}

#[test]
fn unit_is_and_vital_table() {
    let rt = runtime();
    rt.lua().globals().set("u", LuaUnit(7)).unwrap();
    assert_eq!(
        eval(
            &rt,
            "require 'Unit' local t = Unit.GetVitalTable() \
             return Unit.is(u), Unit.is({}), Unit.is(nil), t[1].strName, t[5].strName, t[2]"
        ),
        ["Boolean(true)", "Boolean(false)", "Boolean(false)", "String(\"Health\")", "String(\"Focus\")", "Nil"]
    );
}

/// A resource vital is named after the player's class: the vital its `Class.tbl` column holds, or a Warrior's and an
/// Engineer's fixed texts. The other vitals, and columns without a vital, keep the vital's own name.
#[test]
fn vital_table_names_the_players_class_resources() {
    let name = |id: u32, n: &str| (id, n.to_string());
    let vitals =
        BTreeMap::from([name(1, "Health"), name(5, "Focus"), name(6, "Resource1"), name(8, "Resource3"), name(12, "Suit Power")]);
    let resources = HashMap::from([(5, [5, 13, 13, 12, 9, 10, 11, 16]), (1, [5, 4, 6, 6, 4, 4, 4, 16])]);
    let names = class_vital_names(&resources, &vitals, &|id| format!("text {id:#x}"));
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_vital_names(vitals).with_class_vital_names(names));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(UnitLib).unwrap();
    let table = "require 'Unit' local t = Unit.GetVitalTable() \
                 return t[1].strName .. ',' .. t[5].strName .. ',' .. t[6].strName .. ',' .. t[8].strName";
    let names = || eval(&rt, table).remove(0);
    assert_eq!(names(), "String(\"Health,Focus,Resource1,Resource3\")");
    for (id, class_id, expected) in
        [(7, 5, "Health,Focus,Resource1,Suit Power"), (8, 1, "Health,text 0x109c,text 0x80f2,Resource3")]
    {
        units.insert(id, UnitState { class_id, ..UnitState::default() });
        units.set_player(Some(id));
        assert_eq!(names(), format!("String(\"{expected}\")"));
    }
}

#[test]
fn path_mission_and_trading_with_nothing_open() {
    let rt = runtime();
    assert_eq!(
        eval(
            &rt,
            "require 'PathMission' require 'P2PTrading' require 'Money' \
             return PathMission.PathMissionDisplayType.Explorer_Vista, PathMission.is({}), P2PTrading.IsTrading(), \
             #P2PTrading.GetTradeItems(), P2PTrading.GetMyTradeMoney():GetAmount(), P2PTrading.AmICommitted()"
        ),
        ["Integer(31)", "Boolean(false)", "Boolean(false)", "Integer(0)", "Integer(0)", "Boolean(false)"]
    );
}

#[test]
fn slash_command_is_a_slashcmd_event_handler() {
    let rt = runtime();
    rt.eval(
        "t",
        "Obj = { n = 0 } function Obj:OnFocus() self.n = self.n + 1 end \
         Apollo.RegisterSlashCommand('focus', 'OnFocus', Obj) Apollo.RegisterSlashCommand('', 'OnFocus', Obj)",
    )
    .unwrap();
    rt.fire_event("SlashCmd_focus", ()).unwrap();
    assert_eq!(eval(&rt, "return Obj.n"), ["Integer(1)"]);
}
