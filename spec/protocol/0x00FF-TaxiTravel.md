---
opcode: 0x00FF
name: TaxiTravel
direction: C2S
client_functions:
  write: FUN_140089490
  size: FUN_140089470
  sender: FUN_1404acfa0 (Lua Unit.PurchaseFlightPath FUN_14065e6c0), FUN_1404ad250 (Lua Unit.TakeShuttle FUN_14065e720)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x00FF TaxiTravel (C2S)

Requests a multi-leg flight or single-leg shuttle ride from the taxi NPC of the active interaction `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — the player selects a destination on `TaxiMap` (`Unit:PurchaseFlightPath(idNode)`) or confirms a shuttle (`Unit:TakeShuttle()`) `[code][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of route legs (`+0x00`) `[code]` |
| 1 | count x 32 | u32[count] | `taxi_route_ids` | `TaxiRoute.tbl` row IDs in travel order (`+0x08`, raw `count * 4` bytes via `FUN_140336fc0`; shuttles send `count == 1`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- The taxi unit is implicit from the active [0x07EA SetInteraction](0x07EA-SetInteraction.md) (types `0x2D..0x30`), whose origin node is `Creature2.taxiNodeId` (`+0x180`, cached at `+0x74`). See [_TAXI.md](_TAXI.md#3-taxi--shuttle-npc-interaction--route-request-0x07ea---0x00ff) `[code][table]`.
- **Flight (`0x2E` Settler, `0x2F` FlightPathNew, `0x30` FlightPath):** sent only when origin and destination are both unlocked (`0x0188` / `0x0186` or auto-unlocked via `(flags & 1)` with `taxiNodeTypeEnum` in `{0, 1}`) or both have Settler `flags & 4`, and `FUN_1404ad310` finds a shortest Euclidean-distance path in `T + 0x60` (`FUN_1404ae460`). Intermediate transit nodes on a multi-leg path are NOT required to be unlocked in `T + 0x108` `[code][table]`.
- **Pricing (`FUN_1404ae170`):** `TaxiRoute.tbl`'s `price` column (`100`) is ignored by the client; the displayed price is $\sum_i \lfloor \text{dest}_i.\text{contentTier}^2 \times \text{GameFormula}[952].\text{datafloat0} \rfloor$ copper (`GameFormula[952].datafloat0 = 132.75`) `[code][table]`.
- **Shuttle (`0x2D`):** `Unit:TakeShuttle()` (`FUN_1404ad250`) sends `count = 1` with the unique outgoing route from `T + 0x60` (same-world) or `T + 0xF0` (the 7 cross-world shuttles in `TaxiRoute.tbl`: `11, 12, 51, 52, 53, 77, 78`) `[code][table]`.
- **Close quirk (`Event_CancelTaxiVendor` `FUN_14042efb0`):** `Event_CancelTaxiVendor()` sends `0x07EA {0, 0x65}` only when `world + 0x6644` is `0x30` or `0x2E` (omitting `0x2F` and `0x2D`), so the server should send S2C [0x0237 InteractionClose](0x0237-InteractionClose.md) `{npc_unit_id}` when starting a ride `[code]`.
- **Flight ride sequence:** revoke player control ([0x0639](0x0639-ControlRevoked.md)), spawn kind-9 taxi ([0x0262](0x0262-RegisterWorldUnit.md)), seat passenger via [0x086F VehiclePassengerAdd](0x086F-VehiclePassengerAdd.md) (`{taxi_unit_id, seat_type = 1, seat_index = 0, player_unit_id}`), drive along `Spline2` leg(s) via [0x0638 UnitCommands](0x0638-UnitCommands.md), play landing SFX via [0x083A TaxiRideEffect](0x083A-TaxiRideEffect.md), detach via [0x08C7 VehiclePassengerRemove](0x08C7-VehiclePassengerRemove.md), place player (`0x0638`), restore control ([0x0636](0x0636-SetControlledUnit.md)), and despawn taxi ([0x0355](0x0355-UnitDestroy.md)) `[code]`.

## Client state at ride start

`GetPlayerTaxiUnit` checks the local player's vehicle link and requires a linked world unit of kind `9` (`0x14039def0–0x14039df44`) `[code]`:
- **Recommended:** register the kind-9 vehicle with `passenger_count = 0` (`0x0262`), then send [0x086F VehiclePassengerAdd](0x086F-VehiclePassengerAdd.md) `{taxi_unit_id, 1, 0, player_unit_id}` (populates both `vehicle + 0x190` and `rider + 0xC0/+0xC4/+0xC8`, plays `UnitVehicle.soundEventIdTakeoff`, and fires `"Mount"(true)`) `[code]`.
- Inline `0x0262` passenger array populates `vehicle + 0x190` and `rider + 0xC0/+0xC4/+0xC8` without firing `"Mount"(true)` `[code]`.
- [0x089B UnitMountLink](0x089B-UnitMountLink.md) (`FUN_14047b710`) writes `rider + 0xC0/+0xC4/+0xC8` and fires `"Mount"(true)` without inserting into `vehicle + 0x190` `[code]`.

## Evidence

- Registry entry: opcode 255 (`struct_size = 16`, `size = FUN_140089470`, `write = FUN_140089490`), from `FUN_14006c290` at `0x140070ba9` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140070ba9`, `FUN_140089470`, `FUN_140089490`, `FUN_1404acfa0`, `FUN_1404ad250`, `TaxiRoute.tbl`) matched the `32 + count * 32` layout and flight/shuttle route logic field-for-field. Promoted `status` from `derived` to `verified`.
