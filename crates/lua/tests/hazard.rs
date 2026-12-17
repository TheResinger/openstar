//! `HazardsLib.GetHazardActiveList` (`FUN_140754600`) over the active hazards 0x010A sets, 0x0109 removes and
//! 0x010B scales.

use std::rc::Rc;

use openstar_lua::hazard::HazardRow;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, HazardMarkerPoint, HazardNotify, HazardRegionMarkersUpdate, HazardStateEntry, HazardStateUpdate,
};
use openstar_lua::{HazardsLib, LuaRuntime, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let rows = vec![
        HazardRow { id: 3, name: "Breath".into(), tooltip: "Holding breath".into(), flags: 0, hazard_type: 0, thresholds: [0.0; 3] },
        HazardRow { id: 7, name: String::new(), tooltip: String::new(), flags: 0x80, hazard_type: 1, thresholds: [25.0, 50.0, 75.0] },
    ];
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_hazards(rows));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(HazardsLib).unwrap();
    rt.eval("t", "HazardsLib = require 'HazardsLib'").unwrap();
    (rt, units)
}

const SHOW: &str = "local s = '' for _, h in ipairs(HazardsLib.GetHazardActiveList()) do \
    s = s .. string.format('%d/%d %.1f/%.1f [%s]', h.nId, h.eHazardType, h.fMeterValue, h.fMaxValue, h.strTooltip) \
    if h.tMeterThresholds then s = s .. ' t=' .. table.concat(h.tMeterThresholds, ',') end \
    s = s .. '; ' end return s";

fn show(rt: &LuaRuntime) -> String {
    format!("{:?}", rt.eval("t", SHOW).unwrap())
}

fn entry(id: u16, ty: u8, value: f32, max: f32) -> HazardStateEntry {
    HazardStateEntry { hazard_id: id, hazard_type: ty, meter_value: value, meter_max: max, ..Default::default() }
}

#[test]
fn active_hazards_follow_the_messages() {
    let (rt, units) = runtime();
    assert_eq!(show(&rt), r#"MultiValue([String("")])"#);

    // 99 has no Hazard.tbl row, so it is left out.
    let update = HazardStateUpdate { entries: vec![entry(7, 1, 10.0, 100.0), entry(3, 0, 4.0, 20.0), entry(99, 0, 1.0, 1.0)] };
    assert!(units.apply(&AnyMessage::HazardStateUpdate(update)));
    assert_eq!(
        show(&rt),
        r#"MultiValue([String("3/0 4.0/20.0 [Holding breath]; 7/1 10.0/100.0 [] t=25,50,75; ")])"#
    );

    // Hazard 7 scaled by 2 and offset by 1, type 0 by 0.5.
    let mut by_id = vec![HazardMarkerPoint { scale: 1.0, offset: 0.0, flag: false }; 8];
    by_id[7] = HazardMarkerPoint { scale: 2.0, offset: 1.0, flag: false };
    let by_type = vec![HazardMarkerPoint { scale: 0.5, offset: 0.0, flag: false }];
    assert!(units.apply(&AnyMessage::HazardRegionMarkersUpdate(HazardRegionMarkersUpdate {
        primary_points: by_id,
        secondary_points: by_type,
    })));
    assert_eq!(
        show(&rt),
        r#"MultiValue([String("3/0 4.0/10.0 [Holding breath]; 7/1 10.0/201.0 [] t=25,50,75; ")])"#
    );

    assert!(units.apply(&AnyMessage::HazardNotify(HazardNotify { hazard_id: 7, action: 1 })));
    assert_eq!(show(&rt), r#"MultiValue([String("3/0 4.0/10.0 [Holding breath]; ")])"#);
    assert!(units.apply(&AnyMessage::HazardNotify(HazardNotify { hazard_id: 0, action: 3 })));
    assert_eq!(show(&rt), r#"MultiValue([String("")])"#);
}

#[test]
fn display_string_is_the_rows_name() {
    let (rt, _) = runtime();
    let s = rt
        .eval(
            "t",
            "return HazardsLib.GetHazardDisplayString(3) .. '|' .. HazardsLib.GetHazardDisplayString(7) .. '|' .. \
             HazardsLib.GetHazardDisplayString(99) .. '|' .. HazardsLib.GetHazardDisplayString('x')",
        )
        .unwrap();
    assert_eq!(format!("{s:?}"), format!("{:?}", rt.eval("t", "return 'Breath|||'").unwrap()));
}
