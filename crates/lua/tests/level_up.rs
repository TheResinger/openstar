//! `GameLib.GetLevelUpUnlock` over the `LevelUpUnlock.tbl` rows.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::level_up::LevelUpUnlockRow;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::{GameInfo, GameLib, LuaRuntime, Units};

fn runtime() -> LuaRuntime {
    let contracts = LevelUpUnlockRow {
        id: 190,
        level: 50,
        type_id: 28,
        header: "New Feature".into(),
        description: "Contracts are available.".into(),
        icon: "Icon_Windows_UI_CRB_LevelUp_NewGeneralFeature".into(),
        ..Default::default()
    };
    let zone = LevelUpUnlockRow { id: 11, level: 6, type_id: 3, prerequisite: 19, ..Default::default() };
    let rows = HashMap::from([(190, contracts), (11, zone)]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_level_up_unlocks(rows));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(units);
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt
}

#[test]
fn an_unlock_is_its_row() {
    let rt = runtime();
    let got = rt
        .eval(
            "t",
            "require 'GameLib' local u = GameLib.GetLevelUpUnlock(GameLib.LevelUpUnlock.Contracts) \
             return u.nId, u.nLevel, u.nType, u.strHeader, u.strIcon, u.nExtraData, u.bViewed",
        )
        .unwrap();
    assert_eq!(
        format!("{got:?}"),
        r#"MultiValue([Integer(190), Integer(50), Integer(28), String("New Feature"), String("Icon_Windows_UI_CRB_LevelUp_NewGeneralFeature"), Integer(0), Boolean(false)])"#
    );
}

#[test]
fn unknown_ids_give_nothing_and_prerequisites_raise() {
    let rt = runtime();
    assert_eq!(format!("{:?}", rt.eval("t", "require 'GameLib' return select('#', GameLib.GetLevelUpUnlock(9999))").unwrap()), "MultiValue([Integer(0)])");
    assert!(rt.eval("t", "require 'GameLib' return GameLib.GetLevelUpUnlock(11)").is_err());
}
