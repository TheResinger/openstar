---
opcode: 0x01B0
name: VehicleBoardRequest
direction: C2S
client_functions:
  write: FUN_140089250
  size: FUN_140089240
  sender: FUN_14039e260 (via ActivationType 0x1B "Vehicle" handler FUN_14039d600)
status: verified
date: 2026-11-25
---

# 0x01B0 VehicleBoardRequest (C2S)

Requests that the server seat the local player in a world-interactive vehicle (`ActivationType 0x1B` `"Vehicle"`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world: the player right-clicks or presses `Interact` (`InputAction 0x0C`) on a friendly/neutral world vehicle whose `"Vehicle"` (`0x1B`) interaction state is active. Paired with server response [0x086F VehiclePassengerAdd](0x086F-VehiclePassengerAdd.md), [0x0636 SetControlledUnit](0x0636-SetControlledUnit.md) (or [0x0639 ControlRevoked](0x0639-ControlRevoked.md) for passive seats), and [0x016C ActionBarShortcutBar](0x016C-ActionBarShortcutBar.md). See [_VEHICLES.md](_VEHICLES.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `vehicle_unit_id` | world unit ID of the target vehicle (`*(u32 *)(target_unit + 0x08)`) (`[code]`) |
| 1 | 2 | bits | `seat_type` | requested seat category (`0` = pilot, `1` = passenger, `2` = gunner, `3` = auto/any available seat); client sender `FUN_14039e260` always writes `3` (`[code]`) |
| 2 | 3 | bits | `seat_index` | 0-based seat index within `seat_type` (`0..7`); client sender `FUN_14039e260` always writes `0` (`[code]`) |

Total payload: 37 bits (`0x25` bits in `FUN_140089240`; 5 bytes after the 16-bit opcode header = 7-byte inner frame). In-memory struct size is 12 bytes (`+0x00 u32 vehicle_unit_id`, `+0x04 i32 seat_type`, `+0x08 u8 seat_index`).

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- **Interaction trigger (`ActivationType 0x1B = 27 "Vehicle"`, `[code]`):**
  - Descriptor at `0x140c488e8` specifies default range `5.0f` (`0x40a00000`), label `L"Vehicle"` (`0x140b04f78`), and callback `FUN_14039d600`, which calls `FUN_14039e260(unit, unit)`.
  - `FUN_140479560` enables `ActivationType 0x1B` (`unit + 0x20ac`) automatically on a unit when:
    1. `unit->kind != 7` (not a personal mount) and `vtable+0x20(unit) != 0` (vehicle unit, e.g. `kind == 3`),
    2. `FUN_140482450(unit) == 0`, `(unit_flags & 0x4000) == 0`, and `FUN_14046c6a0(local_player, unit) == 0` (not dead, uninteractable, or hostile),
    3. Local player is either unmounted (`FUN_14039e0e0(world) == 0`) **or** currently riding a `kind == 7` personal mount (`FUN_14039e0a0(world) != 0`),
    4. **`FUN_14047b5c0(unit) != 0`**: `unit + 0xb8` (`UnitVehicle.tbl` row) is non-null and at least one configured seat across `numberPilots`, `numberPassengers`, or `numberGunners` is unoccupied in `unit + 0x190`, and
    5. Local player is not already in `unit + 0x190`.
  - It can also be forced via [0x07EA SetInteraction](0x07EA-SetInteraction.md) bit `27` (`1 << 0x1B = 0x08000000`), though `FUN_14039e260` still runs its own target/range/mount checks below.
- **Client guards in `FUN_14039e260` (`[code]`):**
  1. Requires `world->local_player` (`world + 0x78`) to exist, have `kind == 0x14` (`20`, Player), and pass `FUN_1403ad600(local_player) != 0` (else returns error `0x2c`).
  2. If `FUN_14039e0e0(world) != 0` (local player already attached to a vehicle) and `FUN_14039e0a0(world) == 0` (that vehicle is **not** a `kind == 7` personal mount — i.e., already in a `kind == 3` vehicle or `kind == 9` taxi), aborts with error `0x2b`. Boarding a `kind == 3` vehicle directly from a `kind == 7` personal mount **is permitted** by the client (`[code]`).
  3. Requires `target_vehicle != NULL` and `vtable+0x20(target_vehicle) != 0` (else returns error `0x2d`).
  4. Checks interaction range `FUN_1403ad690(controlled_unit, target_vehicle, min_range, max_range, tolerance)`: uses `5.0f` (`DAT_140b79ff8`) by default, or overrides `min_range`/`max_range` from `Creature2.spell4IdActivate*` (`FUN_14046c580` -> `FUN_1403ad860` / `FUN_1403ad8f0`) if an activate spell is authored on the vehicle's `Creature2` row (else returns error `0x33`).
  5. Sends `0x01B0` with `{vehicle_unit_id = target_vehicle->unit_id, seat_type = 3, seat_index = 0}` (`FUN_1403f4900(world, 0x1b0, &msg)` at `0x14039e3d0`).
- **No client seat-selection UI (`[code]`):** `FUN_14039e260` is the sole caller/sender of `0x01B0` in `WildStar64.exe` and hardcodes `seat_type = 3, seat_index = 0`. Although the 2-bit `seat_type` and 3-bit `seat_index` fields could represent an explicit seat (`0..2`, `0..7`), the retail client always delegates seat selection (`3` = auto) to the server (`[code]`).
- **Expected server handling (`[code]` client requirements, `[inferred]` server validation):**
  1. Validate that `vehicle_unit_id` exists, is boardable by the player (alive, friendly/neutral, within interaction range, quest/phase eligible), and has an open seat in its `UnitVehicle` row (if `seat_type < 3`, validate that specific seat; if `seat_type == 3`, pick the first open seat in priority order, typically Pilot `0` -> Gunner `2` / Passenger `1` (`[inferred]`)).
  2. If the player is currently riding a `kind == 7` personal mount, dismount/remove the mount first.
  3. Send [0x086F VehiclePassengerAdd](0x086F-VehiclePassengerAdd.md) (`{vehicle_unit_id, chosen_seat_type, chosen_seat_index, player_unit_id}`), update control ([0x0636](0x0636-SetControlledUnit.md) if pilot/turret, or [0x0639](0x0639-ControlRevoked.md) if passive passenger), and send [0x016C ActionBarShortcutBar](0x016C-ActionBarShortcutBar.md) (`bar_index = 0`) if the seat has a vehicle bar (`[code]`+`[inferred]`).

## Evidence

- Registry entry: opcode 432 (`0x01B0`); world sender `0x01b0` (`FUN_14039e260` @ `0x14039e3d0`).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` row 432: `struct_size = 12`, `size = FUN_140089240` `0x25 = 37 bits`, `write = FUN_140089250`, `FUN_14039d600`, `FUN_14039e260`, `senders-world.tsv` selector `3`) matched the 37-bit (`32 + 2 + 3`) wire layout, hardcoded `{vehicle_unit_id, seat_type = 3, seat_index = 0}` client request, and `ActivationType 0x1B` range/mount guards field-for-field. Promoted `status` from `derived` to `verified`.
