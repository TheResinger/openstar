---
opcode: 0x089B
name: UnitMountLink
direction: S2C
client_functions:
  read: FUN_1400979e0
  handler: FUN_14047b710 (world dispatcher case 0x1403ed5af)
status: verified
date: 2026-11-19
---

# 0x089B UnitMountLink (S2C)

Attaches or detaches a rider/passenger unit (`unit_id`) to a mount or vehicle unit (`vehicle_unit_id`) and fires `Mount(true)` (`"b"`) when the local player receives a non-zero `vehicle_unit_id` `[code][lua]`.

**Where in the flow:** in world: a unit is attached to or detached from a mount or vehicle `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | rider / passenger unit ID (`+0x00`, resolved via `FUN_1403d90d0`) `[code]` |
| 1 | 32 | u32 | `vehicle_unit_id` | mount / vehicle unit ID (`+0x04` -> `rider+0xc0`; `0` = detached) `[code]` |
| 2 | 2 | bits | `attachment_group` | `UnitVehicle.tbl` seat group (`+0x08` -> `rider+0xc4`): `0` = pilot (`numberPilots` / `pilotPosture00`), `1` = passenger (`numberPassengers` / `passengerPosture00`), `2` = gunner (`numberGunners` / `gunnerPosture00`) `[code][table]` |
| 3 | 3 | bits | `attachment_index` | 0-based seat index within `attachment_group` (`+0x0c`, read via `FUN_14006be30(..., 3)` -> `rider+0xc8`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Attachment lookup & comparison with 0x086F / 0x08C7

- `0x14047bbdf..0x14047bc49` indexes the `UnitVehicle.tbl` row (`vehicle+0xb8`) by `attachment_group` (`0` `+0x08/+0x0c`, `1` `+0x14/+0x18`, `2` `+0x30/+0x34`) and `attachment_index` (`0x14047bce6..0x14047bd59` selects model posture/animation) `[code][table]`.
- `0x089B` (`FUN_14047b710`) updates only `rider+0xc0..+0xc8`, calls `FUN_14039e4d0(rider, rider)`, and fires `Mount(true)` for the local player when `vehicle_unit_id != 0` — unlike [0x086F VehiclePassengerAdd](0x086F-VehiclePassengerAdd.md) and [0x08C7 VehiclePassengerRemove](0x08C7-VehiclePassengerRemove.md), which also maintain `vehicle+0x190` `[code]`.

## Evidence

- Registry entry: opcode 2203 (`struct_size = 16`, `read = FUN_1400979e0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400979e0`, world dispatcher case `0x1403ed5af`, `FUN_14047b710`) matched all four fields (`unit_id`, `vehicle_unit_id`, `2b attachment_group`, `3b attachment_index`) and `UnitVehicle.tbl` seat lookup field-for-field. Promoted to `status: verified`.
