//! `HousingLib`'s edit and control modes with no housing plot (`housing.rs`).

use std::rc::Rc;

use openstar_lua::{HousingLib, LuaRuntime, Units};
use openstar_rules::formula::Formulas;

#[test]
fn edit_mode_fires_only_on_change() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(HousingLib).unwrap();
    let r = rt
        .eval(
            "t",
            "local H = require('HousingLib')
             H.SetEditMode(false)
             H.SetEditMode(true)
             H.SetEditMode(1)
             H.SetEditMode(nil)
             return H.GetControlMode() == H.DecorControlMode.Local and next(H.GetDecorColorOptions()) == nil",
        )
        .unwrap();
    assert_eq!(format!("{:?}", r[0]), "Boolean(true)");
    let events: Vec<_> = units.drain_ui_events().into_iter().map(|e| (e.name, format!("{:?}", e.args))).collect();
    assert_eq!(
        events,
        [
            ("HousingEditModeChanged", "[Bool(true)]".to_string()),
            ("HousingEditModeChanged", "[Bool(false)]".to_string()),
        ]
    );
}

#[test]
fn housing_identifiers_set_the_owned_residence() {
    use openstar_lua::openstar_wire::{AnyMessage, HousingIdentifiers};
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(HousingLib).unwrap();
    let owner = |rt: &LuaRuntime| format!("{:?}", rt.eval("t", "return require('HousingLib').IsResidenceOwner()").unwrap()[0]);
    assert_eq!(owner(&rt), "Boolean(false)");
    let ids = |id, flags| AnyMessage::HousingIdentifiers(HousingIdentifiers { owned_residence_id: id, unknown_8: 0, flags });
    units.apply(&ids(42, 0));
    assert_eq!(owner(&rt), "Boolean(true)");
    // HousingPrivacyUpdated only when bit 0x1 changes.
    units.apply(&ids(42, 0x1));
    units.apply(&ids(0, 0x3));
    assert_eq!(owner(&rt), "Boolean(false)");
    let events: Vec<_> = units.drain_ui_events().into_iter().map(|e| e.name).collect();
    assert_eq!(
        events,
        ["HousingBasicsUpdated", "HousingBasicsUpdated", "HousingPrivacyUpdated", "HousingBasicsUpdated"]
    );
}

#[test]
fn get_residence_returns_nothing_without_a_plot() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(HousingLib).unwrap();
    let r = rt.eval("t", "return select('#', require('HousingLib').GetResidence())").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Integer(0)])");
    let r = rt.eval("t", "return select('#', require('HousingLib').GetPlot(1))").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Integer(0)])");
    // RequestVendorList sends nothing with no residence.
    let r = rt.eval("t", "return select('#', require('HousingLib').RequestVendorList())").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Integer(0)])");
    assert!(units.drain_requests().is_empty());
    let r = rt.eval("t", "return require('HousingLib').IsOnMyResidence()").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Boolean(false)])");
    // SetControlMode changes nothing with no plot.
    let r = rt.eval("t", "local H = require('HousingLib'); H.SetControlMode(2); H.SetControlMode('x'); return H.GetControlMode()").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Integer(1)])");
    let r = rt.eval("t", "return require('HousingLib').IsOnMyCommunity()").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Boolean(false)])");
}

#[test]
fn refresh_ui_closes_the_housing_panels_without_a_plot() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    units.insert(1, openstar_lua::UnitState { kind: 20, ..Default::default() });
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(HousingLib).unwrap();
    // No controlled unit: nothing.
    let r = rt.eval("t", "return select('#', require('HousingLib').RefreshUI())").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Integer(0)])");
    assert!(units.drain_ui_events().is_empty());
    units.set_player(Some(1));
    rt.eval("t", "require('HousingLib').RefreshUI()").unwrap();
    let events: Vec<_> = units.drain_ui_events().into_iter().map(|e| e.name).collect();
    assert_eq!(events, ["HousingPanelControlClose", "WarPartyBattleClose"]);
}

#[test]
fn is_housing_world_by_world_type() {
    use openstar_lua::map_zone::MapZones;
    use openstar_lua::{GameInfo, GameLib};
    let types = std::collections::HashMap::from([(10, 5), (11, 3), (12, 7), (13, 2), (14, 8)]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_map_zones(MapZones::new(vec![], Default::default(), types)));
    let info = Rc::new(GameInfo::default());
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::clone(&info))).unwrap();
    rt.register(HousingLib).unwrap();
    for (world, expect) in [(10, true), (11, false), (12, true), (13, true), (14, false), (99, false)] {
        info.world_id.set(world);
        let r = rt.eval("t", "return require('HousingLib').IsHousingWorld()").unwrap();
        assert_eq!(format!("{r:?}"), format!("MultiValue([Boolean({expect})])"), "world {world}");
    }
}
