//! `Unit:GetUnitProperty` (`FUN_140651850`) over 0x093A UnitProperties.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, UnitProperties, UnitPropertyValue};
use openstar_lua::unit_property::PropertyRow;
use openstar_lua::{GameInfo, GameLib, LuaRuntime, UnitState, Units};

#[test]
fn a_players_property_has_its_value_base_and_row() {
    let rows = HashMap::from([
        (7, PropertyRow { flags: 0x24, name: "Crit Chance".into(), tooltip_order: 3 }),
        // Listed (0x40) but not shown (no 0x4): an empty table.
        (8, PropertyRow { flags: 0x40, name: "Hidden".into(), tooltip_order: 0 }),
        // Not offered to Lua.
        (9, PropertyRow { flags: 0x4, name: "Internal".into(), tooltip_order: 0 }),
    ]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_property_rows(rows));
    units.insert(1, UnitState { kind: 20, name: "Ana".into(), ..Default::default() });
    units.insert(2, UnitState { kind: 0, ..Default::default() });
    units.set_player(Some(1));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval("t", "GameLib = require 'GameLib' P = GameLib.GetPlayerUnit() C = GameLib.GetUnitById(2)").unwrap();
    let props = vec![UnitPropertyValue { property: 7, base_value: 0.05, value: 0.25 }];
    units.apply(&AnyMessage::UnitProperties(UnitProperties { unit_id: 1, properties: props }));
    let eval = |code: &str| -> String {
        rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
    };
    assert_eq!(
        eval("local p = P:GetUnitProperty(7) return p.idProperty, p.fValue, p.fBase, p.strDisplayName, p.nTooltipDisplayOrder"),
        format!("Integer(7) Number({}) Number({}) String(\"Crit Chance\") Integer(3)", 0.25f32 as f64, 0.05f32 as f64)
    );
    assert_eq!(eval("return next(P:GetUnitProperty(8)), P:GetUnitProperty(9), C:GetUnitProperty(7)"), "Nil Nil Nil");
}
