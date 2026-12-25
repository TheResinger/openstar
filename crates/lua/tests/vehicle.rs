//! Riders and vehicles from 0x086F / 0x08C7 / 0x089B, `GameLib.GetPlayerTaxiUnit`, `Unit:IsMounted` and
//! `Unit:IsInVehicle`, and getting off (0x01AF).

use std::rc::Rc;

use openstar_lua::activation::{ActivationTables, CreatureActivation};
use openstar_lua::openstar_rules::{Formulas, SpellCast, SpellCasts, UnitVehicle, Vehicles};
use openstar_lua::openstar_wire::{
    ActivateTarget, AnyMessage, DismountRequest, UnitMountLink, VehiclePassenger, VehiclePassengerAdded,
    VehiclePassengerRemoved,
};
use openstar_lua::{ClientRequest, GameInfo, GameLib, LuaRuntime, UnitState, Units};

const PLAYER: u32 = 1;
const OTHER: u32 = 2;
const TAXI: u32 = 50;
const MOUNT: u32 = 51;
const VEHICLE: u32 = 52;

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    for (id, kind) in [(PLAYER, 20), (OTHER, 20), (TAXI, 9), (MOUNT, 7), (VEHICLE, 3)] {
        units.insert(id, UnitState { kind, ..Default::default() });
    }
    units.set_player(Some(PLAYER));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval(
        "t",
        "require 'GameLib' Log = {} Obj = { OnMount = function(self, b) Log[#Log + 1] = tostring(b) end } \
         Apollo.RegisterEventHandler('Mount', 'OnMount', Obj)",
    )
    .unwrap();
    (rt, units)
}

fn add(units: &Units, vehicle: u32, seat_type: u8, seat_index: u8, rider: u32) {
    let passenger = VehiclePassenger { seat_type, seat_index, unit_id: rider };
    units.apply(&AnyMessage::VehiclePassengerAdded(VehiclePassengerAdded { vehicle_unit_id: vehicle, passenger }));
}

fn remove(units: &Units, vehicle: u32, rider: u32) {
    let m = VehiclePassengerRemoved { vehicle_unit_id: vehicle, passenger_unit_id: rider };
    units.apply(&AnyMessage::VehiclePassengerRemoved(m));
}

fn state(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    let v = rt
        .eval(
            "t",
            "local t = GameLib.GetPlayerTaxiUnit() local s = table.concat(Log, ' ') Log = {} \
             return tostring(t ~= nil and t == GameLib.GetUnitById(50)) .. ' ' .. s",
        )
        .unwrap();
    v.into_iter().next().and_then(|v| v.as_string().map(|s| s.to_string_lossy())).unwrap()
}

#[test]
fn riding_a_taxi() {
    let (rt, units) = runtime();
    assert_eq!(state(&rt), "false ");
    add(&units, TAXI, 1, 0, PLAYER);
    assert_eq!(units.get(PLAYER).unwrap().riding, (TAXI, 1, 0));
    assert_eq!(state(&rt), "true true");
    // The seat is taken: another rider is not seated.
    add(&units, TAXI, 1, 0, OTHER);
    assert_eq!(units.get(OTHER).unwrap().riding, (0, 0, 0));
    assert_eq!(units.get(TAXI).unwrap().seats, [(1, 0, PLAYER)]);
    remove(&units, TAXI, PLAYER);
    assert_eq!(units.get(PLAYER).unwrap().riding, (0, 3, 0));
    assert!(units.get(TAXI).unwrap().seats.is_empty());
    assert_eq!(state(&rt), "false false");
}

#[test]
fn a_mount_is_not_a_taxi_and_an_unknown_vehicle_seats_no_one() {
    let (rt, units) = runtime();
    let link = UnitMountLink { unit_id: PLAYER, vehicle_unit_id: MOUNT, unknown_8: 0, unknown_c: 0 };
    units.apply(&AnyMessage::UnitMountLink(link));
    assert_eq!(state(&rt), "false true");
    // 0x089B leaves the mount's seats alone.
    assert!(units.get(MOUNT).unwrap().seats.is_empty());
    add(&units, 99, 0, 0, OTHER);
    assert_eq!(units.get(OTHER).unwrap().riding, (0, 0, 0));
}

#[test]
fn is_mounted_and_is_in_vehicle_read_the_ridden_units_kind() {
    let (rt, units) = runtime();
    let q = "local p, o = GameLib.GetUnitById(1), GameLib.GetUnitById(2) \
             return p:IsMounted(), p:IsInVehicle(), o:IsMounted(), o:IsInVehicle()";
    let get = |rt: &LuaRuntime| format!("{:?}", rt.eval("t", q).unwrap());
    let all_false = "MultiValue([Boolean(false), Boolean(false), Boolean(false), Boolean(false)])";
    assert_eq!(get(&rt), all_false);
    units.apply(&AnyMessage::UnitMountLink(UnitMountLink { unit_id: PLAYER, vehicle_unit_id: MOUNT, unknown_8: 0, unknown_c: 0 }));
    add(&units, VEHICLE, 0, 0, OTHER);
    assert_eq!(get(&rt), "MultiValue([Boolean(true), Boolean(false), Boolean(false), Boolean(true)])");
    // A taxi is neither.
    units.apply(&AnyMessage::UnitMountLink(UnitMountLink { unit_id: PLAYER, vehicle_unit_id: TAXI, unknown_8: 0, unknown_c: 0 }));
    remove(&units, VEHICLE, OTHER);
    assert_eq!(get(&rt), all_false);
}

#[test]
fn the_player_mount_vehicle_and_generic_vehicle_units() {
    let (rt, units) = runtime();
    let q = "local function id(u) \
             for _, n in ipairs({50, 51, 52}) do if u and u == GameLib.GetUnitById(n) then return n end end \
             return 0 end \
             return id(GameLib.GetPlayerMountUnit()), id(GameLib.GetPlayerVehicleUnit()), \
             id(GameLib.GetPlayerTaxiUnit()), id(GameLib.GetPlayerGenericVehicleUnit())";
    let get = |rt: &LuaRuntime| format!("{:?}", rt.eval("t", q).unwrap());
    assert_eq!(get(&rt), "MultiValue([Integer(0), Integer(0), Integer(0), Integer(0)])");
    let ride = |vehicle| {
        let link = UnitMountLink { unit_id: PLAYER, vehicle_unit_id: vehicle, unknown_8: 0, unknown_c: 0 };
        units.apply(&AnyMessage::UnitMountLink(link));
    };
    ride(MOUNT);
    assert_eq!(get(&rt), "MultiValue([Integer(51), Integer(0), Integer(0), Integer(51)])");
    ride(VEHICLE);
    assert_eq!(get(&rt), "MultiValue([Integer(0), Integer(52), Integer(0), Integer(52)])");
    ride(TAXI);
    assert_eq!(get(&rt), "MultiValue([Integer(0), Integer(0), Integer(50), Integer(50)])");
    // Riding the other player: none of them.
    ride(OTHER);
    assert_eq!(get(&rt), "MultiValue([Integer(0), Integer(0), Integer(0), Integer(0)])");
}

/// A pilot's seat on `kind` of a vehicle with the `UnitVehicle` row `row`, two seconds after it was taken.
fn riding(row: UnitVehicle, kind: u32, spells: SpellCasts, tables: ActivationTables) -> Units {
    let mut vehicles = Vehicles::default();
    vehicles.add(411, row);
    let u = Units::new(Formulas::from_rows([]))
        .with_vehicles(vehicles)
        .with_spells(spells)
        .with_activation_tables(tables);
    u.insert(PLAYER, UnitState { kind: 20, ..Default::default() });
    u.insert(MOUNT, UnitState { kind, unit_vehicle: 411, ..Default::default() });
    u.insert(OTHER, UnitState { creature_id: 10, ..Default::default() });
    u.set_player(Some(PLAYER));
    u.set_player_position([0.0; 3]);
    u.set_unit_positions([(OTHER, [0.0, 0.0, -2.0])].into_iter());
    add(&u, MOUNT, 0, 0, PLAYER);
    u.drain_requests();
    u
}

fn off() -> ClientRequest {
    ClientRequest::Disembark(DismountRequest::default())
}

#[test]
fn the_dismount_key_gets_the_player_off_once_in_a_while() {
    let board = UnitVehicle { kind: 4, ..Default::default() };
    let u = riding(board, 7, SpellCasts::default(), Default::default());
    // On the release (`0x14077eff0`), and not again for three seconds.
    u.dismount_key(true);
    assert_eq!(u.drain_requests(), []);
    u.dismount_key(false);
    assert_eq!(u.drain_requests(), [off()]);
    u.set_clock(2500);
    u.dismount_key(false);
    assert_eq!(u.drain_requests(), []);
    // Getting off and on again starts afresh.
    remove(&u, MOUNT, PLAYER);
    assert!(!u.disembark());
    add(&u, MOUNT, 0, 0, PLAYER);
    assert!(u.disembark());
    // Neither off a taxi nor out of a starship.
    let taxi = riding(UnitVehicle::default(), 9, SpellCasts::default(), Default::default());
    let ship = riding(UnitVehicle { kind: 7, ..Default::default() }, 3, SpellCasts::default(), Default::default());
    assert!(!taxi.disembark() && !ship.disembark());
}

/// What the real client did at the end of the ride: 0x01AF at the projector, and its 0x0097 once off the board.
#[test]
fn an_object_that_cannot_be_used_riding_is_used_once_off() {
    const SPELL: u32 = 87061;
    let mut creature = CreatureActivation::default();
    creature.spells[0] = (SPELL, 0);
    let tables = || ActivationTables { creatures: [(10, creature.clone())].into_iter().collect(), ..Default::default() };
    let spells = |mask| {
        let spell = SpellCast { caster_conditions_id: 3, max_range: 5.0, ..Default::default() };
        let mut spells = SpellCasts::from_spells([(SPELL, spell)]);
        spells.add_conditions(3, mask, 0);
        spells
    };
    let sent = |u: &Units| -> Vec<ClientRequest> {
        let used = |r: &ClientRequest| matches!(r, ClientRequest::Disembark(_) | ClientRequest::ActivateTarget(_));
        u.drain_requests().into_iter().filter(used).collect()
    };
    let used = |u: &Units| {
        let sent = sent(u);
        matches!(sent[..], [ClientRequest::ActivateTarget(ActivateTarget { target_unit_id: OTHER, .. })])
    };
    let u = riding(UnitVehicle { kind: 4, ..Default::default() }, 7, spells(0x20), tables());
    u.act_on(OTHER);
    assert_eq!(sent(&u), [off()]);
    remove(&u, MOUNT, PLAYER);
    assert!(used(&u));
    // One without that condition is used from the board.
    let u = riding(UnitVehicle { kind: 4, ..Default::default() }, 7, spells(0), tables());
    u.act_on(OTHER);
    assert!(used(&u));
}
