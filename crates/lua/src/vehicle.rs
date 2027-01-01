//! Riders and vehicles: who rides what (`unit + 0xc0..+0xc8`), a vehicle's seats (`unit + 0x190`), and
//! `GameLib.GetPlayerTaxiUnit` / `GetPlayerMountUnit` / `GetPlayerVehicleUnit` / `GetPlayerGenericVehicleUnit`.
//!
//! - 0x086F VehiclePassengerAdd (`FUN_14047b820`, `spec/protocol/0x086F-VehiclePassengerAdd.md`): for a known
//!   vehicle, a seat already held by a rider is left alone; otherwise the seat is set, and a known rider gets its
//!   link and, when it is the local player, `Mount(true)`.
//! - 0x08C7 VehiclePassengerRemove (`FUN_14047b9b0`, `FUN_14047bac0`): the vehicle loses the rider's seat and the
//!   rider its link (vehicle 0, seat type 3, index 0); the local player fires `Mount(false)`.
//! - 0x089B UnitMountLink (`FUN_14047b710`): only the rider's link, and `Mount(true)` for the local player when the
//!   vehicle is non-zero.
//! - `GetPlayerTaxiUnit` (`FUN_1406f7190` -> `FUN_14039def0`): the unit the player rides when it is a taxi (kind 9).
//! - `Unit:IsMounted` (`FUN_140661900`) / `Unit:IsInVehicle` (`FUN_140661880`): whether the unit rides a known unit
//!   of kind 7 (a mount) / 3 (a vehicle).
//!
//! - Getting off (`FUN_14039e400`, 0x01AF, [`Units::disembark`]): the Dismount key and the disembark built-in, the mount key
//!   on a mount, and what cannot be done riding, which gets the player off first and is done once they are
//!   ([`Held`], world `+0x6648`).
//! - `GameLib.Disembark` (`FUN_1406f73c0`) and `GameLib.CanDisembarkVehicle` (`FUN_140702890`).
//!
//! PROVISIONAL / not done: the takeoff sound, the check that a mount fits where it is summoned (`FUN_14039e4d0`), the zones
//! that allow no mount (`FUN_1403a6590`), the vehicle's `vtable + 0x20` check (taken as true for the kinds 3, 7 and 9), and
//! whether a detaching 0x089B fires `Mount(false)` (nothing is fired).

use mlua::{Lua, Table};
use openstar_rules::vehicle::{may_disembark, vehicle_type, DISEMBARK_WAIT_MS, SEAT_PILOT};
use openstar_rules::{SpellCast, UnitVehicle, Vehicles};
use openstar_wire::{
    DismountRequest, RegisterUnitKindBody, RegisterWorldUnit, UnitMountLink, VehiclePassengerAdded, VehiclePassengerRemoved,
};

use crate::ui_event::EventArg;
use crate::unit::{push_unit, units, ClientRequest, Units};

/// `unit + 0x80` of a taxi.
pub const KIND_TAXI: u32 = 9;
/// `unit + 0x80` of a mount.
pub const KIND_MOUNT: u32 = 7;
/// `unit + 0x80` of a vehicle.
pub const KIND_VEHICLE: u32 = 3;
/// The seat type 0x08C7 leaves on a rider.
const NO_SEAT: u32 = 3;
/// `Spell4Conditions` states of a rider and the `Spell4CastResult` ids of what must not be so (`FUN_1403afb10`): in the
/// pilot's seat or on a mount, on a taxi, in any vehicle.
const RIDER_STATES: [(u32, u16); 3] = [(0x20, CANNOT_BE_PILOTING), (0x80, 71), (0x40, CANNOT_BE_EMBARKED)];
const CANNOT_BE_PILOTING: u16 = 67;
const CANNOT_BE_EMBARKED: u16 = 69;
/// `CCStates.tbl` 27, `DisableAbilities`.
const CC_DISABLE_ABILITIES: u8 = 27;

/// What was asked for that the player had to get off for, done once they are (world `+0x6648`, `0x14039eaf0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Held {
    /// Kind 0: the activation spell of a unit.
    Activate(u32),
    /// Kinds 4 and 10: an ability cast (0x009A) and an ability pressed (0x04DB), by its index.
    Cast(u16),
    Press(u16),
    /// Kind 5: a context shortcut's spell (0x009D).
    Spell(u32),
    /// Kind 1: an item used.
    Item(crate::item_use::ItemUse),
    /// Kind 3: the spell in a slot of a shortcut bar (0x0096).
    Bar { place: (u8, u8), spell4_id: u32 },
}

/// The last 0x01AF and what waits for the player to be off.
#[derive(Debug, Default)]
pub struct Disembark {
    /// World `+0x66e4` on the game's clock; `None` before the player first got on or off anything.
    last: Option<u32>,
    held: Option<Held>,
}

/// The `UnitVehicle.tbl` row a unit is registered with.
pub(crate) fn unit_vehicle(body: &RegisterUnitKindBody) -> u32 {
    match body {
        RegisterUnitKindBody::Vehicle(v) => v.unit_vehicle_id.into(),
        RegisterUnitKindBody::Mount(m) => m.unit_vehicle_id.into(),
        RegisterUnitKindBody::Taxi(t) => t.unit_vehicle_id.into(),
        _ => 0,
    }
}

impl Units {
    /// The same store with `UnitVehicle.tbl` and the riders' postures.
    pub fn with_vehicles(mut self, vehicles: Vehicles) -> Units {
        self.vehicles = vehicles;
        self
    }

    pub fn vehicles(&self) -> &Vehicles {
        &self.vehicles
    }

    /// The `UnitVehicle` row of `unit` (`unit + 0xb8`).
    pub fn unit_vehicle(&self, unit: u32) -> Option<&UnitVehicle> {
        let row = self.get(unit)?.unit_vehicle;
        self.vehicles.get(row)
    }

    /// The seats 0x0262 has riders in already: a known rider gets its link, without an event (`FUN_140456960`).
    pub(crate) fn seat_registered(&self, m: &RegisterWorldUnit) {
        let passengers = match &m.kind_body_08 {
            RegisterUnitKindBody::Vehicle(v) => &v.passengers,
            RegisterUnitKindBody::Mount(m) => &m.passengers,
            RegisterUnitKindBody::Taxi(t) => &t.passengers,
            _ => return,
        };
        for p in passengers {
            let (seat_type, seat_index) = (u32::from(p.seat_type), u32::from(p.seat_index));
            self.update(m.unit_id, |v| v.seats.push((seat_type, seat_index, p.unit_id)));
            self.set_riding(p.unit_id, (m.unit_id, seat_type, seat_index));
        }
    }

    /// `FUN_14039e4d0`: the player got on or off something. The wait for the next 0x01AF is over, and off it, what was
    /// held back is done.
    fn player_seated(&self) {
        let last = self.clock().wrapping_sub(DISEMBARK_WAIT_MS);
        self.disembark.borrow_mut().last = Some(last);
        if self.player_ridden(&[KIND_VEHICLE, KIND_MOUNT, KIND_TAXI]).is_some() {
            return;
        }
        let held = self.disembark.borrow_mut().held.take();
        match held {
            Some(Held::Activate(unit)) => self.activate_again(unit),
            Some(Held::Cast(index)) => self.ability_again(index, false),
            Some(Held::Press(index)) => self.ability_again(index, true),
            Some(Held::Spell(spell4_id)) => _ = self.cast_context_spell(spell4_id),
            Some(Held::Bar { place, spell4_id }) => {
                let settings = self.action_bar.borrow().settings;
                let caster = self.player().unwrap_or(0);
                if let Err(reason) = self.cast_bar_spell(caster, place, spell4_id, settings) {
                    self.cast_refused(spell4_id, reason);
                }
            }
            Some(Held::Item(item)) => self.use_item_again(item),
            None => {}
        }
    }

    /// `FUN_14039e400`: asks the server to let the player off what they ride, at most once in three seconds. Not off a
    /// taxi, nor out of a vehicle that keeps its rider ([`UnitVehicle::holds_rider`]).
    pub fn disembark(&self) -> bool {
        let Some(vehicle) = self.player_ridden(&[KIND_VEHICLE, KIND_MOUNT]) else { return false };
        let now = self.clock();
        let last = self.disembark.borrow().last;
        if self.unit_vehicle(vehicle).is_some_and(UnitVehicle::holds_rider)
            || last.is_some_and(|last| !may_disembark(now, last))
        {
            return false;
        }
        self.push_request(ClientRequest::Disembark(DismountRequest::default()));
        self.disembark.borrow_mut().last = Some(now);
        true
    }

    /// Why `spell`'s caster conditions keep the player from it for what they ride (`FUN_1403afb10`, `0x1403afdbd` on).
    /// **PROVISIONAL**: only the states a rider must not be in.
    ///
    /// `ignored` are the conditions not asked, as a button's check has them.
    pub(crate) fn riding_failure(&self, spell: &SpellCast, ignored: u32) -> Option<u16> {
        let player = self.get(self.player()?)?;
        let kind = self.get(player.riding.0)?.kind;
        let (mask, value) = self.spells.caster_conditions(spell);
        let mask = mask & !ignored;
        let states = [player.riding.1 == SEAT_PILOT || kind == KIND_MOUNT, kind == KIND_TAXI, true];
        let refused = RIDER_STATES.iter().zip(states).find(|((bit, _), now)| *now && mask & bit != 0 && value & bit == 0);
        refused.map(|((_, reason), _)| *reason)
    }

    /// Whether `spell4_id` cannot be cast only for what the player rides and steers, in which case they get off it and
    /// `held` is done once they are (`FUN_1403988d0`, `FUN_14047bfd0`).
    pub(crate) fn disembark_for(&self, spell4_id: u32, held: Held) -> bool {
        let Some(spell) = self.spells.get(spell4_id) else { return false };
        let riding = self.riding_failure(spell, 0);
        if !matches!(riding, Some(CANNOT_BE_PILOTING | CANNOT_BE_EMBARKED)) {
            return false;
        }
        // PROVISIONAL: the pilot of a vehicle is taken to steer it (world `+0x6490`).
        let Some(player) = self.player() else { return false };
        let steers = self.get(player).is_some_and(|p| p.riding.1 == SEAT_PILOT);
        let disabled = !matches!(held, Held::Activate(_)) && self.in_cc_state(player, CC_DISABLE_ABILITIES);
        // `FUN_1403988d0` takes `Queued` (317) from its second check as it takes no failure.
        let queue_max_ms = if matches!(held, Held::Activate(_)) { 0 } else { self.action_bar.borrow().settings.queue_max_ms };
        let check = self.cast_check(spell4_id, queue_max_ms);
        let others = match held {
            Held::Activate(_) => check.failures.iter().any(|&f| Some(f) != riding),
            _ => self.sent_check(spell4_id, &check).is_err_and(|(f, _)| Some(f) != riding),
        };
        if !steers || disabled || others {
            return false;
        }
        self.disembark.borrow_mut().held = Some(held);
        self.disembark();
        true
    }

    /// A mount's spell cast from a mount (`FUN_14039a040`): the player gets off, and if the spell is of another mount
    /// than the one they were on, it is cast once they are.
    pub(crate) fn mount_again(&self, index: u16, spell4_id: u32) -> bool {
        let Some(effect) = self.mounts.effects.get(&spell4_id) else { return false };
        let Some(mount) = self.player_ridden(&[KIND_MOUNT]) else { return false };
        let same = self.get(mount).is_some_and(|m| m.creature_id == effect.data0);
        self.disembark.borrow_mut().held = (!same).then_some(Held::Cast(index));
        self.disembark();
        true
    }

    fn set_riding(&self, rider: u32, riding: (u32, u32, u32)) -> bool {
        self.update(rider, |u| u.riding = riding)
    }

    /// 0x086F.
    pub(crate) fn vehicle_passenger_added(&self, m: &VehiclePassengerAdded) {
        let p = &m.passenger;
        let (seat_type, seat_index, rider) = (u32::from(p.seat_type), u32::from(p.seat_index), p.unit_id);
        let mut taken = false;
        let known = self.update(m.vehicle_unit_id, |v| {
            match v.seats.iter_mut().find(|s| s.0 == seat_type && s.1 == seat_index) {
                Some(s) if s.2 != 0 => taken = true,
                Some(s) => s.2 = rider,
                None => v.seats.push((seat_type, seat_index, rider)),
            }
        });
        if !known || taken {
            return;
        }
        if self.set_riding(rider, (m.vehicle_unit_id, seat_type, seat_index)) && self.player() == Some(rider) {
            self.fire("Mount", vec![EventArg::Bool(true)]);
            self.player_seated();
        }
    }

    /// 0x08C7.
    pub(crate) fn vehicle_passenger_removed(&self, m: &VehiclePassengerRemoved) {
        let rider = m.passenger_unit_id;
        self.update(m.vehicle_unit_id, |v| {
            if let Some(i) = v.seats.iter().position(|s| s.2 == rider) {
                v.seats.remove(i);
            }
        });
        if self.set_riding(rider, (0, NO_SEAT, 0)) && self.player() == Some(rider) {
            self.fire("Mount", vec![EventArg::Bool(false)]);
            self.player_seated();
        }
    }

    /// 0x089B.
    pub(crate) fn unit_mount_link(&self, m: &UnitMountLink) {
        let riding = (m.vehicle_unit_id, u32::from(m.unknown_8), u32::from(m.unknown_c));
        if self.set_riding(m.unit_id, riding) && self.player() == Some(m.unit_id) && m.vehicle_unit_id != 0 {
            self.fire("Mount", vec![EventArg::Bool(true)]);
        }
    }

    /// Whether `unit` rides a known unit of `kind` (`unit + 0xc0`, then its `+0x80`).
    pub fn rides_kind(&self, unit: u32, kind: u32) -> bool {
        self.get(unit).and_then(|u| self.get(u.riding.0)).is_some_and(|v| v.kind == kind)
    }

    /// Which `dataint` of the sprint formulas is the player's (`FUN_1403982a0`): 1 on a hoverboard
    /// (`FUN_14047be40`, `UnitVehicle.vehicleTypeEnum` 4), 2 in a vehicle of type 7 (`FUN_14039e1a0`), else 3 on a
    /// mount (a unit of kind 7), else 0 (on foot).
    ///
    /// Without the `UnitVehicle` row the unit was registered with (`unit + 0xb8`), the row of the vehicle's creature
    /// stands in, known for the creatures the mount spells summon.
    pub(crate) fn sprint_state_index(&self) -> usize {
        let vehicle = self.player().and_then(|p| self.get(p)).and_then(|p| self.get(p.riding.0));
        let Some(vehicle) = vehicle else { return 0 };
        let row = self.vehicles.get(vehicle.unit_vehicle).map(|v| v.kind);
        match row.or_else(|| self.mounts.vehicles.get(&vehicle.creature_id).map(|v| v.0)) {
            Some(4) => 1,
            Some(7) => 2,
            _ if vehicle.kind == KIND_MOUNT => 3,
            _ => 0,
        }
    }

    /// `FUN_14047b670`: the known unit in a vehicle's first seat of type 0, index 0 (the driver).
    pub fn driver(&self, vehicle: u32) -> Option<u32> {
        let rider = self.get(vehicle)?.seats.iter().find(|s| s.0 == 0 && s.1 == 0).map_or(0, |s| s.2);
        self.get(rider).map(|_| rider)
    }

    /// `FUN_14039def0`: the taxi the player rides.
    pub fn player_taxi(&self) -> Option<u32> {
        self.player_ridden(&[KIND_TAXI])
    }

    /// The known unit the player rides (`player + 0xc0`) when its kind is one of `kinds`.
    pub fn player_ridden(&self, kinds: &[u32]) -> Option<u32> {
        let vehicle = self.get(self.player()?)?.riding.0;
        self.get(vehicle).filter(|v| kinds.contains(&v.kind)).map(|_| vehicle)
    }
}

/// `Unit:GetVehicle` and `Unit:GetUnitMount`.
pub(crate) fn add_vehicle_methods<M: mlua::UserDataMethods<crate::unit::LuaUnit>>(m: &mut M) {
    // FUN_140659010 -> FUN_140649870: the unit it rides (`unit + 0xc0`), nil when that is not known.
    m.add_method("GetVehicle", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(mlua::Value::Nil) };
        let Some(vehicle) = u.get(this.0).map(|s| s.riding.0) else { return Ok(mlua::Value::Nil) };
        push_unit(lua, &u, vehicle)
    });
    // FUN_140661b90: the unit it rides when that is a mount (kind 7). PROVISIONAL: the vehicle's `vtable + 0x20`
    // check is taken as true, as for `GetPlayerTaxiUnit`.
    m.add_method("GetUnitMount", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(mlua::Value::Nil) };
        let Some(vehicle) = u.get(this.0).map(|s| s.riding.0) else { return Ok(mlua::Value::Nil) };
        if u.get(vehicle).is_some_and(|v| v.kind == KIND_MOUNT) {
            push_unit(lua, &u, vehicle)
        } else {
            Ok(mlua::Value::Nil)
        }
    });
}

/// `IsInVehicle()` (`FUN_14050c260`): whether the player rides something (`unit + 0xc0`) that is a vehicle by its vtable
/// `+0x20`. **PROVISIONAL**: that is taken as true of the kinds `GetPlayerGenericVehicleUnit` gives.
pub(crate) fn in_vehicle(u: &Units) -> bool {
    u.player_ridden(&[KIND_VEHICLE, KIND_MOUNT, KIND_TAXI]).is_some()
}

/// Adds `GetPlayerTaxiUnit`, `GetPlayerMountUnit`, `GetPlayerVehicleUnit` and `GetPlayerGenericVehicleUnit` to
/// `GameLib` (`spec/protocol/_VEHICLES.md` §1.1): the unit the player rides when its kind is 9 (`FUN_1406f7190` ->
/// `FUN_14039def0`), 7 (`FUN_1406f7140` -> `FUN_14039de90`), 3 (`FUN_1406f71e0` -> `FUN_14039df50`) or any of them
/// (`FUN_1406f7230` -> `FUN_14039dfb0`, the vehicle's `vtable + 0x20`; PROVISIONAL, taken as those three kinds).
pub(crate) fn add_vehicle_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    const NATIVES: [(&str, &[u32]); 4] = [
        ("GetPlayerTaxiUnit", &[KIND_TAXI]),
        ("GetPlayerMountUnit", &[KIND_MOUNT]),
        ("GetPlayerVehicleUnit", &[KIND_VEHICLE]),
        ("GetPlayerGenericVehicleUnit", &[KIND_VEHICLE, KIND_MOUNT, KIND_TAXI]),
    ];
    for (name, kinds) in NATIVES {
        t.set(
            name,
            lua.create_function(move |lua, ()| {
                let Some(u) = units(lua) else { return Ok(mlua::Value::Nil) };
                match u.player_ridden(kinds) {
                    Some(id) => push_unit(lua, &u, id),
                    None => Ok(mlua::Value::Nil),
                }
            })?,
        )?;
    }
    // `FUN_1406f73c0` -> `FUN_14039e400`.
    t.set(
        "Disembark",
        lua.create_function(|lua, ()| {
            if let Some(u) = units(lua) {
                u.disembark();
            }
            Ok(())
        })?,
    )?;
    // `FUN_140702890`: in a vehicle (kind 3) that is no shuttle.
    t.set(
        "CanDisembarkVehicle",
        lua.create_function(|lua, ()| {
            let Some(u) = units(lua) else { return Ok(false) };
            let vehicle = u.player_ridden(&[KIND_VEHICLE]);
            Ok(vehicle.is_some_and(|v| u.unit_vehicle(v).is_none_or(|row| row.kind != vehicle_type::SHUTTLE)))
        })?,
    )?;
    Ok(())
}
