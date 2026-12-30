---
opcode: 0x08C7
name: VehiclePassengerRemove
direction: S2C
client_functions:
  read: FUN_14007a040
  handler: world dispatcher case 0x1403ed5f9 -> FUN_14047b9b0 (vehicle) + FUN_14047bac0 (rider)
status: verified
date: 2026-11-25
---

# 0x08C7 VehiclePassengerRemove (S2C)

Removes a rider/passenger unit from a vehicle, mount, or taxi (`kind == 3`, `kind == 7`, or `kind == 9`), detaching **both** the vehicle's passenger list (`vehicle + 0x190`) and the rider's attachment link (`rider + 0xc0 / +0xc4`), and firing Lua `"Mount"(false)` when the rider is the local player.

**Where in the flow:** in world: at the end of a taxi flight (after [0x083A TaxiRideEffect](0x083A-TaxiRideEffect.md) and before despawning the taxi with [0x0355 UnitDestroy](0x0355-UnitDestroy.md)), or when a unit disembarks from a `kind == 3` vehicle or `kind == 7` mount (answering [0x01AF VehicleDisembarkRequest](0x01AF-VehicleDisembarkRequest.md), a dismount/eject bar spell, quest completion, or vehicle death). Paired with [0x086F VehiclePassengerAdd](0x086F-VehiclePassengerAdd.md). See [_VEHICLES.md](_VEHICLES.md), [_MOUNTS.md](_MOUNTS.md), [_TAXI.md](_TAXI.md), and [../rules/vehicles.md](../rules/vehicles.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `vehicle_unit_id` | world unit ID of the vehicle (`msg[0]`) (`[code]`) |
| 1 | 32 | u32 | `rider_unit_id` | world unit ID of the passenger being removed (`msg[1]`) (`[code]`) |

Total payload: 64 bits (8 bytes). Uses the shared `u32, u32` reader `FUN_14007a040`.

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- **Dispatcher (`0x1403ed5f9`, `[code]`):** executes two independent lookups so partial state still cleans up cleanly if either unit has already left AOI:
  1. If `vehicle = FUN_1403d90d0(world, msg.vehicle_unit_id)` is non-null, calls `FUN_14047b9b0(vehicle, msg.rider_unit_id)`:
     - Scans the 12-byte seat array `vehicle + 0x190` (`count` at `vehicle + 0x198`, `{u32 seat_type, u8 seat_index (+3 pad), u32 rider_unit_id}`) for an entry whose `+0x08` equals `rider_unit_id`.
     - If `entry.seat_type == 0` or `(UnitVehicle.flags & 0x2000) != 0`, sets `*(u32 *)(vehicle + 0xd00) = 1` (visual/model refresh dirty).
     - Removes the entry via `FUN_140480db0(vehicle + 0x190, idx)`, sets `*(u32 *)(vehicle + 0x18a8) = 1` (re-evaluating `ActivationType 0x1B` `"Vehicle"` in `FUN_140479560` so persistent world vehicles immediately become clickable again), and if `rider_unit_id == local_player->unit_id`, emits client event `0x19` via `FUN_14060b2b0`.
  2. If `rider = FUN_1403d90d0(world, msg.rider_unit_id)` is non-null, calls `FUN_14047bac0(rider)`:
     - Marks `*(u32 *)(rider + 0x18a8) = 1` (and `*(u32 *)(world + 0x6f98) = 1` if local player).
     - Clears `*(u32 *)(rider + 0xc0) = 0` (`vehicle_unit_id = 0`) and `*(u64 *)(rider + 0xc4) = 3` (`seat_type = 3`, `seat_index = 0`).
     - Calls `FUN_14039e4d0(world, rider)` to refresh rider camera, posture, and movement state.
     - If `rider == world->local_player` (`world + 0x78`), fires Lua event **`"Mount"(0)`** (`false` / dismounted).
- **Ordering on exit (`[code]` constraint):**
  - On non-taxi vehicles, clear `VehicleBar` ([0x016C](0x016C-ActionBarShortcutBar.md) `{0, 0, 0}`) and send `0x08C7` **before** [0x0355 UnitDestroy](0x0355-UnitDestroy.md) on temporary vehicles, then clear the platform and place the player in world coordinates via [0x0638 UnitCommands](0x0638-UnitCommands.md) (`[SetTime(server_ms), SetPlatform(0), SetPosition(exit_pos, false), SetRotation({yaw, 0, 0}, false)]` — without `SetPlatform(0)` + world `SetPosition`, a player regaining control reports platform-relative `{0, 0, 0}`!), and restore movement authority via [0x0636 SetControlledUnit](0x0636-SetControlledUnit.md) (`unit_id = player_unit_id`); see [_VEHICLES.md](_VEHICLES.md#8-exiting-a-vehicle-client-triggers--mandatory-s2c-exit-sequence).
  - On taxi arrival, send [0x083A TaxiRideEffect](0x083A-TaxiRideEffect.md) **before** `0x08C7` (because `0x083A` requires `player + 0xc0` to still reference the kind-9 taxi unit), and send `0x08C7` + `0x0638(SetPlatform(0), dest)` + `0x0636` **before** `0x0355` (see [_TAXI.md](_TAXI.md#44-landing--dismount-sequence-codeinferred)).

## Evidence

- Registry entry: opcode 2247 (`0x08C7`); world dispatcher case 2247.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` row 2247: `struct_size = 8`, `read = FUN_14007a040`, world dispatcher case `0x1403ed5f9`, `FUN_14047b9b0`, `FUN_14047bac0`, `FUN_1405b5070`) matched the 64-bit (`32 + 32`) wire layout, independent vehicle/rider detach handlers, and `SetPlatform(0)` exit placement invariant field-for-field. Promoted `status` from `derived` to `verified`.
