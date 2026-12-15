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
