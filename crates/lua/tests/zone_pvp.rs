//! `GameLib.GetCurrentZonePvpRules`, `GameLib.GetPvpFlagInfo`, the units' PvP flags (0x08BD), the unflag countdown
//! (0x013E / 0x013D) and `UnitPvpFlagsChanged`.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::ingame::install_ingame_globals;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::zone::{ZoneRow, PVP_FLAGGED, PVP_FORCED};
use openstar_lua::{GameInfo, GameLib, LuaRuntime, UnitState, Units};
use openstar_wire::{AnyMessage, PvpFlagCooldownClear, PvpFlagCooldownSet, UnitPvpFlagsUpdate};

const PLAYER: u32 = 7;

fn row(parent: u32, pvp_rules: u32) -> ZoneRow {
    ZoneRow { name: String::new(), parent, pvp_rules, ..Default::default() }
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

fn info(rt: &LuaRuntime) -> String {
    let v = rt
        .eval(
            "t",
            "local i = GameLib.GetPvpFlagInfo() return i.bIsFlagged, i.bIsForced, i.nCooldown, i.bIsInCrossFactionGroup",
        )
        .unwrap();
    v.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

fn events(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    let v = rt.eval("t", "local s = table.concat(Log, ' ') Log = {} return s").unwrap();
    v.iter().map(|v| format!("{v:?}")).collect()
}

#[test]
fn pvp_flag_info_and_the_unflag_countdown() {
    let (rt, units) = runtime();
    assert_eq!(info(&rt), "Boolean(false) Boolean(false) Integer(0) Boolean(false)");
    flags(&units, PVP_FLAGGED);
    events(&rt);
    units.set_clock(1000);
    units.apply(&AnyMessage::PvpFlagCooldownSet(PvpFlagCooldownSet { cooldown_ms: 300_000 }));
    assert_eq!(events(&rt), "String(\"userdata\")");
    units.set_clock(1000 + 299_500);
    assert_eq!(info(&rt), "Boolean(true) Boolean(false) Integer(0) Boolean(false)");
    units.set_clock(1000 + 10_000);
    assert_eq!(info(&rt), "Boolean(true) Boolean(false) Integer(290) Boolean(false)");
    units.apply(&AnyMessage::PvpFlagCooldownClear(PvpFlagCooldownClear {}));
    assert_eq!(events(&rt), "String(\"userdata\")");
    assert_eq!(info(&rt), "Boolean(true) Boolean(false) Integer(0) Boolean(false)");
    // Unflagging the player ends a running countdown.
    units.apply(&AnyMessage::PvpFlagCooldownSet(PvpFlagCooldownSet { cooldown_ms: 60_000 }));
    flags(&units, 0);
    flags(&units, PVP_FLAGGED | PVP_FORCED);
    assert_eq!(info(&rt), "Boolean(true) Boolean(true) Integer(0) Boolean(false)");
    // No player: forced, not flagged.
    units.set_player(None);
    assert_eq!(info(&rt), "Boolean(false) Boolean(true) Integer(0) Boolean(false)");
}

#[test]
fn toggling_the_pvp_flag() {
    use openstar_lua::ClientRequest;
    use openstar_wire::TogglePvpFlags;
    let (rt, units) = runtime();
    let toggle = |rt: &LuaRuntime| {
        rt.eval("t", "GameLib.TogglePvpFlags()").unwrap();
        units.drain_requests()
    };
    let send = |enable_pvp| vec![ClientRequest::TogglePvpFlags(TogglePvpFlags { enable_pvp })];
    // Unflagged: flag.
    assert_eq!(toggle(&rt), send(true));
    // Flagged with no countdown: start unflagging.
    flags(&units, PVP_FLAGGED);
    assert_eq!(toggle(&rt), send(false));
    // While the countdown runs: cancel it (flag).
    units.set_clock(1000);
    units.apply(&AnyMessage::PvpFlagCooldownSet(PvpFlagCooldownSet { cooldown_ms: 60_000 }));
    assert_eq!(toggle(&rt), send(true));
    // Forced, or no player: nothing.
    flags(&units, PVP_FLAGGED | PVP_FORCED);
    assert!(toggle(&rt).is_empty());
    units.set_player(None);
    assert!(toggle(&rt).is_empty());
}

#[test]
fn gamelib_reads_the_players_pvp_flag() {
    let (rt, units) = runtime();
    let read = |rt: &LuaRuntime| format!("{:?}", rt.eval("t", "return GameLib.IsPvpFlagged()").unwrap()[0]);
    assert_eq!(read(&rt), "Boolean(false)");
    flags(&units, PVP_FLAGGED);
    assert_eq!(read(&rt), "Boolean(true)");
    units.set_player(None);
    assert_eq!(read(&rt), "Boolean(false)");
}
