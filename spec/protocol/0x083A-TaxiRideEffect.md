---
opcode: 0x083A
name: TaxiRideEffect
direction: S2C
client_functions:
  read: FUN_14007d8e0 (reads nothing)
  handler: FUN_1403da300 (world dispatcher case 0x1403f10c4)
status: derived
date: 2026-11-18
---

# 0x083A TaxiRideEffect (S2C)

Plays the taxi vehicle's landing sound effect (`UnitVehicle.soundEventIdLanding`) on the local player while the player is still seated in a kind-9 taxi.

**Where in the flow:** in world: sent as a taxi flight approaches / reaches its destination, **before** detaching the passenger with [0x08C7 VehiclePassengerRemove](0x08C7-VehiclePassengerRemove.md) and destroying the taxi unit with [0x0355 UnitDestroy](0x0355-UnitDestroy.md). See [_TAXI.md](_TAXI.md#44-landing--dismount-sequence-codeinferred).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | no payload: `FUN_14007d8e0` reads 0 bits |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- **Handler (`FUN_1403da300`, [code]+[table]):**
  1. Checks `player = *(world + 0x78) != 0`.
  2. Resolves `taxi = FUN_14039def0(world)` (the native backing of Lua `GameLib.GetPlayerTaxiUnit()`, `FUN_1406f7190`): looks up `*(u32 *)(player + 0xc0)`, requires `taxi->vtable+0x60() != 0`, and requires `*(int *)(taxi + 0x80) == 9` (`CreationTypeEnum == 9`).
  3. Reads `UnitVehicle.soundEventIdLanding` at `*(int *)(*(taxi + 0xb8) + 0x68)` (`UnitVehicle.tbl` row stored at `taxi + 0xb8` during [0x0262 RegisterWorldUnit](0x0262-RegisterWorldUnit.md) kind-9 setup; e.g. `60620` on `UnitVehicle` `335`, whereas `soundEventIdTakeoff` at `+0x64` = `60621` is played automatically by `FUN_14039e4d0` on takeoff when [0x086F VehiclePassengerAdd](0x086F-VehiclePassengerAdd.md) or `0x0262` attaches the player).
  4. If `soundEventIdLanding != 0` and `*(player + 0x1588) != 0`, plays the sound via `FUN_140560a90(*(player + 0x1588), soundEventIdLanding)`.
- **Ordering requirement ([code]):** `0x083A` does **not** create, move, or detach the taxi. If sent after [0x08C7 VehiclePassengerRemove](0x08C7-VehiclePassengerRemove.md) (which zeroes `player + 0xc0`) or after [0x0355 UnitDestroy](0x0355-UnitDestroy.md), `FUN_14039def0` returns `0` and `0x083A` is a silent no-op. Exact lead time before touchdown in retail is not proven by client code (requires capture).

## Evidence

- Registry entry: opcode 2106 (`0x083A`); world dispatcher case 2106.
- Capture verification is pending.
