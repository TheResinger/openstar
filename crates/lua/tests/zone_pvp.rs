//! `GameLib.GetCurrentZonePvpRules`, the units' PvP flags (0x08BD) and `UnitPvpFlagsChanged`.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::ingame::install_ingame_globals;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::zone::{ZoneRow, PVP_FLAGGED, PVP_FORCED};
use openstar_lua::{GameInfo, GameLib, LuaRuntime, UnitState, Units};
use openstar_wire::{AnyMessage, UnitPvpFlagsUpdate};

const PLAYER: u32 = 7;

fn row(parent: u32, pvp_rules: u32) -> ZoneRow {
    ZoneRow { name: String::new(), parent, pvp_rules }
}

fn runtime() -> (LuaRuntime, Rc<Units>) {
    // 1 a sanctuary (3) with child 2; 3 with no rules and no parent; 4 an Exile stronghold (1) inside 3.
    let zones = HashMap::from([(1, row(0, 3)), (2, row(1, 0)), (3, row(0, 0)), (4, row(3, 1))]);
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_world_zones(zones));
    units.insert(PLAYER, UnitState::default());
    units.set_player(Some(PLAYER));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    install_ingame_globals(rt.lua()).unwrap();
    rt.eval(
        "t",
        "GameLib = require 'GameLib' Log = {} Obj = {} \
         function Obj:OnFlags(u) Log[#Log + 1] = type(u) end \
         Apollo.RegisterEventHandler('UnitPvpFlagsChanged', 'OnFlags', Obj)",
    )
    .unwrap();
    (rt, units)
}

fn rules(rt: &LuaRuntime) -> String {
    let v = rt.eval("t", "return GameLib.GetCurrentZonePvpRules()").unwrap();
    v.iter().map(|v| format!("{v:?}")).collect()
}

fn flags(units: &Units, f: u32) {
    units.apply(&AnyMessage::UnitPvpFlagsUpdate(UnitPvpFlagsUpdate { unit_id: PLAYER, pvp_flags: f as u8 }));
}

#[test]
fn the_zone_or_its_parents_give_the_rules() {
    let (rt, units) = runtime();
    units.set_player_zone(1);
    assert_eq!(rules(&rt), "Integer(3)");
    units.set_player_zone(2);
    assert_eq!(rules(&rt), "Integer(3)");
    units.set_player_zone(4);
    assert_eq!(rules(&rt), "Integer(1)");
    units.set_player_zone(3);
    assert_eq!(rules(&rt), "Integer(0)");
}

#[test]
fn a_forced_flag_makes_a_plain_zone_pvp() {
    let (rt, units) = runtime();
    units.set_player_zone(3);
    flags(&units, PVP_FLAGGED);
    assert_eq!(rules(&rt), "Integer(0)");
    flags(&units, PVP_FLAGGED | PVP_FORCED);
    assert_eq!(rules(&rt), "Integer(4)");
    // A zone's own rules come first.
    units.set_player_zone(1);
    assert_eq!(rules(&rt), "Integer(3)");
}

#[test]
fn flag_updates_raise_the_event() {
    let (rt, units) = runtime();
    flags(&units, PVP_FLAGGED);
    assert_eq!(units.get(PLAYER).unwrap().pvp_flags, PVP_FLAGGED);
    // An unknown unit changes nothing and raises nothing.
    units.apply(&AnyMessage::UnitPvpFlagsUpdate(UnitPvpFlagsUpdate { unit_id: 99, pvp_flags: 1 }));
    rt.fire_unit_events();
    let v = rt.eval("t", "return table.concat(Log, ' ')").unwrap();
    assert_eq!(format!("{:?}", v[0]), r#"String("userdata")"#);
}
