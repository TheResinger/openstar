//! The player's zone, `SubZoneChanged` and `GetCurrentZoneName`.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::ingame::install_ingame_globals;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::zone::ZoneRow;
use openstar_lua::{CsisLib, GameInfo, GameLib, LuaRuntime, Units};

fn row(name: &str, parent: u32) -> ZoneRow {
    ZoneRow { name: name.into(), parent, ..ZoneRow::default() }
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    // 1 "Celestion" with children 2 "Woods" and 3 (unnamed); 4 "Woods" elsewhere; 5 named nowhere.
    let zones = HashMap::from([
        (1, row("Celestion", 0)),
        (2, row("Woods", 1)),
        (3, row("", 1)),
        (4, row("Woods", 0)),
        (5, row("", 0)),
    ]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_world_zones(zones));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.register(CsisLib).unwrap();
    install_ingame_globals(rt.lua()).unwrap();
    rt.eval(
        "t",
        "Log = {} Obj = {} function Obj:OnSub(id, name) Log[#Log + 1] = id .. ':' .. name end \
         Apollo.RegisterEventHandler('SubZoneChanged', 'OnSub', Obj)",
    )
    .unwrap();
    (rt, units)
}

fn log(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    let v = rt.eval("t", "local s = table.concat(Log, ' ') Log = {} return s").unwrap();
    v.iter().map(|v| format!("{v:?}")).collect()
}

fn name(rt: &LuaRuntime) -> String {
    let v = rt.eval("t", "return GetCurrentZoneName(), GetCurrentSubZoneName()").unwrap();
    v.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

#[test]
fn names_walk_up_to_a_named_parent() {
    let (_rt, units) = runtime();
    assert_eq!(units.zone_name(2), "Woods");
    assert_eq!(units.zone_name(3), "Celestion");
    assert_eq!(units.zone_name(5), "");
    assert_eq!(units.zone_name(99), "");
}

#[test]
fn a_new_name_fires_after_half_a_second() {
    let (rt, units) = runtime();
    assert_eq!(name(&rt), r#"String("") String("")"#);
    units.set_clock(1000);
    units.set_player_zone(2);
    assert_eq!(units.zone_state().current, 2);
    assert_eq!(log(&rt), r#"String("")"#);
    assert_eq!(name(&rt), r#"String("Woods") String("Woods")"#);
    // 500 ms later is not yet "more than 500".
    units.set_clock(1500);
    units.set_player_zone(2);
    assert_eq!(log(&rt), r#"String("")"#);
    units.set_clock(1501);
    units.set_player_zone(2);
    assert_eq!(log(&rt), r#"String("2:Woods")"#);
    units.set_clock(3000);
    units.set_player_zone(2);
    assert_eq!(log(&rt), r#"String("")"#, "fires once");
}

#[test]
fn the_same_name_fires_at_once_with_no_name() {
    let (rt, units) = runtime();
    units.set_clock(1000);
    units.set_player_zone(2);
    units.set_clock(2000);
    units.set_player_zone(2);
    log(&rt);
    // Zone 4 is also "Woods": fired now, with an empty name, and nothing pending.
    units.set_clock(2100);
    units.set_player_zone(4);
    assert_eq!(log(&rt), r#"String("4:")"#);
    units.set_clock(5000);
    units.set_player_zone(4);
    assert_eq!(log(&rt), r#"String("")"#);
}

#[test]
fn the_event_names_the_zone_it_settled_in() {
    let (rt, units) = runtime();
    units.set_clock(1000);
    units.set_player_zone(2);
    // Within the delay the player moves on to 3 ("Celestion" through its parent): pending becomes 3.
    units.set_clock(1200);
    units.set_player_zone(3);
    units.set_clock(1800);
    units.set_player_zone(3);
    assert_eq!(log(&rt), r#"String("3:Celestion")"#);
}

#[test]
fn the_zone_id_is_the_one_the_frame_took() {
    let (rt, units) = runtime();
    let id = |rt: &LuaRuntime| format!("{:?}", rt.eval("t", "require 'GameLib' return GameLib.GetCurrentZoneId()").unwrap());
    assert_eq!(id(&rt), "MultiValue([Integer(0)])");
    units.set_player_zone(2);
    assert_eq!(id(&rt), "MultiValue([Integer(2)])");
}

#[test]
fn no_csi_is_running() {
    let (rt, _) = runtime();
    let v = rt.eval("t", "require 'CSIsLib' return CSIsLib.IsCSIRunning(), CSIsLib.ClientSideInteractionType_YesNo").unwrap();
    assert_eq!(format!("{v:?}"), "MultiValue([Boolean(false), Integer(4)])");
    // With no interaction: nil from GetActiveCSI, nothing from the rest.
    let v = rt
        .eval(
            "t",
            "return select('#', CSIsLib.GetActiveCSI()), CSIsLib.GetActiveCSI(), \
             select('#', CSIsLib.StartActiveCSI()) + select('#', CSIsLib.CancelActiveCSI()) \
             + select('#', CSIsLib.CSIProcessInteraction(true)) + select('#', CSIsLib.SelectCSIOption(2)) \
             + select('#', CSIsLib.GetTimeRemainingForActiveCSI())",
        )
        .unwrap();
    assert_eq!(format!("{v:?}"), "MultiValue([Integer(1), Nil, Integer(0)])");
}

#[test]
fn zones_lie_in_their_ancestors() {
    let (rt, _units) = runtime();
    let inside = |a: &str, b: &str| {
        format!("{:?}", rt.eval("t", &format!("require 'GameLib' return GameLib.IsZoneInZone({a}, {b})")).unwrap()[0])
    };
    assert_eq!(inside("2", "1"), "Boolean(true)");
    assert_eq!(inside("'3'", "1"), "Boolean(true)");
    assert_eq!(inside("1", "1"), "Boolean(true)");
    // A zone `WorldZone.tbl` lacks equals only itself.
    assert_eq!(inside("9", "9"), "Boolean(true)");
    assert_eq!(inside("1", "2"), "Boolean(false)");
    assert_eq!(inside("4", "1"), "Boolean(false)");
    assert_eq!(inside("9", "1"), "Boolean(false)");
    assert_eq!(inside("2", "0"), "Boolean(false)");
}

#[test]
fn the_current_zone_lies_in_a_world_zone() {
    let (rt, units) = runtime();
    let inside = |z: &str| {
        format!("{:?}", rt.eval("t", &format!("require 'GameLib' return GameLib.IsInWorldZone({z})")).unwrap()[0])
    };
    // Before any zone the current zone is 0, which only 0 matches.
    assert_eq!(inside("0"), "Boolean(true)");
    assert_eq!(inside("1"), "Boolean(false)");
    units.set_player_zone(2);
    assert_eq!(inside("2"), "Boolean(true)");
    assert_eq!(inside("'1'"), "Boolean(true)");
    assert_eq!(inside("4"), "Boolean(false)");
}
