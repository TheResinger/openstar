---
opcode: 0x086F
name: VehiclePassengerAdd
direction: S2C
client_functions:
  read: FUN_140097990
  handler: world dispatcher case 0x1403ed5d4 -> FUN_1403d90d0 + FUN_14047b820
status: verified
date: 2026-11-25
---

# 0x086F VehiclePassengerAdd (S2C)

Adds a rider/passenger unit to a seat on a world vehicle, mount, or taxi (`kind == 3`, `kind == 7`, or `kind == 9`), updating **both** the vehicle's passenger list (`vehicle + 0x190`) and — when the rider unit is already registered — the rider's attachment link (`rider + 0xc0 / +0xc4 / +0xc8`), posture/animation, indoor clearance check (`kind == 7`) or takeoff sound (`kind == 9`), and Lua `"Mount"` event.

**Where in the flow:** in world: seats a player or NPC into a spawned vehicle, mount, or taxi after [0x0262 RegisterWorldUnit](0x0262-RegisterWorldUnit.md) (including in answer to [0x01B0 VehicleBoardRequest](0x01B0-VehicleBoardRequest.md), a summon/mount spell, or a quest script; for `kind == 7` mounts spawned with `passenger_count = 0`, `0x086F` populates `(0, 0, rider_unit_id)` in `mount + 0x190` so `FUN_1405b45e0` applies `MountSpeedMultiplier` `prop 191`). Paired with [0x08C7 VehiclePassengerRemove](0x08C7-VehiclePassengerRemove.md) on arrival / disembark. See [_VEHICLES.md](_VEHICLES.md), [_MOUNTS.md](_MOUNTS.md), [_TAXI.md](_TAXI.md), and [../rules/vehicles.md](../rules/vehicles.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `vehicle_unit_id` | world unit ID of the vehicle (`msg[0]`); ignored if unknown in `FUN_1403d90d0` (`[code]`) |
| 1 | 2 | bits | `seat_type` | `0` = pilot (`numberPilots` / `pilotPosture`), `1` = passenger (`numberPassengers` / `passengerPosture`), `2` = gunner (`numberGunners` / `gunnerPosture`) (`[code]`+`[table]`) |
| 2 | 3 | bits | `seat_index` | 0-based seat index within `seat_type` (`0..7`; `UnitVehicle.tbl` authors up to `0..1` pilots and `0..5` passengers/gunners) (`[code]`+`[table]`) |
| 3 | 32 | u32 | `rider_unit_id` | world unit ID of the seated passenger (`msg[3]`) (`[code]`) |

Total payload: 69 bits (9 bytes padded). Notice the field order differs from [0x089B UnitMountLink](0x089B-UnitMountLink.md) (`rider_unit_id, vehicle_unit_id, seat_type, seat_index`).

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- **Dispatcher (`0x1403ed5d4`, `[code]`):** resolves `vehicle = FUN_1403d90d0(world, msg.vehicle_unit_id)`. If non-null, calls `FUN_14047b820(vehicle, &msg)`.
- **Vehicle passenger list (`FUN_14047b820`, `[code]`):**
  1. Scans `vehicle + 0x190` (`count` at `vehicle + 0x198`, 12-byte `{u32 seat_type, u8 seat_index (+3 pad), u32 rider_unit_id}` entries matching `&msg[1]`, stride `0x0c` / `piVar + 3`). If an entry with matching `(seat_type, seat_index)` already has a nonzero `rider_unit_id`, returns `0` without overwriting the occupied seat.
  2. Inserts/updates `&msg[1]` (`{seat_type, seat_index, rider_unit_id}`) into `vehicle + 0x190` via `FUN_140480d00`, sets `*(u32 *)(vehicle + 0x18a8) = 1` (marks interaction state dirty so `FUN_140479560` re-evaluates `ActivationType 0x1B` open-seat availability via `FUN_14047b5c0`), and if `seat_type == 0` or `(UnitVehicle.flags & 0x2000) != 0`, sets `*(u32 *)(vehicle + 0xd00) = 1` (visual/model refresh dirty).
- **Rider link, takeoff sound, and Lua `"Mount"` (`FUN_14047b820` -> `FUN_14039e4d0`, `[code]`):**
  - Resolves `rider = FUN_1403d90d0(world, rider_unit_id)`. If the rider unit is present:
    1. Calls `FUN_140470650(rider, 1, 1)` and sets `*(u32 *)(rider + 0x18a8) = 1` (plus `*(u32 *)(world + 0x6f98) = 1` if `rider == world->local_player`).
    2. Writes `*(u32 *)(rider + 0xc0) = vehicle_unit_id`, `*(u32 *)(rider + 0xc4) = seat_type`, `*(u32 *)(rider + 0xc8) = seat_index`.
    3. Calls `FUN_14039e4d0(world, rider)`: when `rider == world->local_player` (`world + 0x78`), refreshes camera/targeting and, if `*(int *)(vehicle + 0x80) == 9` (kind-9 taxi) and `UnitVehicle.soundEventIdTakeoff` (`*(int *)(*(vehicle + 0xb8) + 0x64)`) is nonzero, plays the takeoff sound on `player + 0x1588` (e.g. `60621` on `UnitVehicle` `335` DTA Dropship).
    4. If `rider == world->local_player`, fires Lua event **`"Mount"(1)`** (`true` / mounted).
- **Difference vs `0x0262` inline passengers and `0x089B` (`[code]`):**
  - Spawning a kind-3 or kind-9 vehicle via `0x0262` with inline passenger entries populates `vehicle + 0x190`, writes `rider + 0xc0/+0xc4/+0xc8`, and calls `FUN_14039e4d0`, **without** firing Lua `"Mount"(1)`.
  - Sending `0x089B UnitMountLink` writes `rider + 0xc0/+0xc4/+0xc8`, calls `FUN_14039e4d0`, and fires `"Mount"(1)`, **without** adding the rider to `vehicle + 0x190` (leaving `FUN_14047b5c0` unaware that the seat is occupied).
  - Spawning a vehicle via `0x0262` with `passenger_count = 0` and then sending `0x086F` updates **both** sides (`vehicle + 0x190` and `rider + 0xc0..+0xc8`), updates `ActivationType 0x1B` seat occupancy, plays `soundEventIdTakeoff` for kind-9 taxis, and fires `"Mount"(1)`.
- **Platform channel pairing (`EntityCommand 1 SetPlatform`, `FUN_1407135f0` & `FUN_1405b5070`, `[code]`):**
  - After handing control (`0x0636` to `vehicle_unit_id` for a pilot, or `0x0639` for a passive passenger so `rider + 0xD50 == 0`), send [0x0638 UnitCommands](0x0638-UnitCommands.md) on `rider_unit_id` (`reset_commands = true, server_controlled = true`) carrying `[SetTime(server_ms), SetPlatform(vehicle_unit_id), SetPosition({0, 0, 0}, blend = false), SetRotation({0, 0, 0}, blend = false)]`. `FUN_1405b5070` (`unit + 0xf00 = platform`) transforms the rider's local origin into `vehicle_unit_id`'s world matrix (`+0x11b0..+0x11ec`), matching `FUN_140459330` seat-bone attachment (rig-verified on `kind == 7` mounts and `kind == 9` taxis).

## Evidence

- Registry entry: opcode 2159 (`0x086F`); world dispatcher case 2159.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` row 2159: `struct_size = 16`, `read = FUN_140097990` -> `FUN_1400966e0`, world dispatcher case `0x1403ed5d4`, `FUN_14047b820`, `FUN_1405b5070`) matched the 69-bit (`32 + 2 + 3 + 32`) wire layout, dual `vehicle + 0x190` / `rider + 0xc0..+0xc8` state update, and `SetPlatform` attachment contract field-for-field. Promoted `status` from `derived` to `verified`.
