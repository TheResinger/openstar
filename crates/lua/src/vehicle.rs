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
//! PROVISIONAL / not done: 0x0262's inline passengers, the seat type's model posture, camera and takeoff sound, the
//! vehicle's `vtable + 0x20` check (taken as true for every kind 9 unit), and whether a detaching 0x089B fires
//! `Mount(false)` (nothing is fired).

use mlua::{Lua, Table};
use openstar_wire::{UnitMountLink, VehiclePassengerAdded, VehiclePassengerRemoved};

use crate::ui_event::EventArg;
use crate::unit::{push_unit, units, Units};

/// `unit + 0x80` of a taxi.
pub const KIND_TAXI: u32 = 9;
/// `unit + 0x80` of a mount.
pub const KIND_MOUNT: u32 = 7;
/// `unit + 0x80` of a vehicle.
pub const KIND_VEHICLE: u32 = 3;
/// The seat type 0x08C7 leaves on a rider.
const NO_SEAT: u32 = 3;

impl Units {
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
    /// **PROVISIONAL**: the client reads the `UnitVehicle` row the unit was registered with (`unit + 0xb8`); here it
    /// is the row of the vehicle's creature, known for the creatures the mount spells summon.
    pub(crate) fn sprint_state_index(&self) -> usize {
        let vehicle = self.player().and_then(|p| self.get(p)).and_then(|p| self.get(p.riding.0));
        let Some(vehicle) = vehicle else { return 0 };
        match self.mounts.vehicles.get(&vehicle.creature_id) {
            Some(&(4, _)) => 1,
            Some(&(7, _)) => 2,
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
    Ok(())
}
