---
opcode: 0x01AF
name: VehicleDisembarkRequest
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_14039e400 (Lua `GameLib.Disembark` FUN_1406f73c0, GCBar 8 `FUN_14077eff0`, auto-dismount in cast/craft/stuck/water paths)
status: verified
date: 2026-11-25
---

# 0x01AF VehicleDisembarkRequest (C2S)

Requests that the server remove the local player from their current vehicle or mount. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world: the player clicks a `GCBar 8` (`Disembark`) button (`FUN_14077eff0`), presses the `Dismount` keybind (`InputAction 0x25`), calls `GameLib.Disembark()` (`FUN_1406f73c0`), casts a dismount-on-cast player spell, touches ground on a glider (`vehicleTypeEnum == 6`) or swims on a non-hoverboard personal mount (`kind == 7`), starts crafting, or triggers `SupportStuck`. See [_VEHICLES.md](_VEHICLES.md) and [_MOUNTS.md](_MOUNTS.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | no payload: `FUN_140001b70` adds 0 bits and `FUN_140001ba0` writes nothing (`[code]`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- **Client guards in `FUN_14039e400` (`[code]`):**
  1. Resolves the local player's attached unit via `FUN_1403d90d0(world, *(u32 *)(local_player + 0xc0))` and checks `vtable+0x20(vehicle) != 0` (accepting `kind == 3` Vehicle and `kind == 7` Mount). If none, returns without sending.
  2. **Explicitly blocks kind-9 taxis:** if `*(int *)(vehicle + 0x80) == 9`, returns without sending. (`GameLib.CanDisembarkVehicle` `FUN_140702890` additionally returns `false` when `vehicle->kind != 3` or `UnitVehicle.vehicleTypeEnum == 5`, i.e. Taxi/Shuttle.)
  3. **Explicitly blocks `vehicleTypeEnum == 7` (`Starship` / `Airship`):** calls `FUN_14039e1a0(world)`; if `vehicle + 0xb8` has `*(int *)(unit_vehicle + 0x04) == 7` (e.g. `UnitVehicle` `470, 491, 557` Dominion/Exile Airships and Attack Ships), returns without sending. Quest vehicles that lock standard disembarking (`vehicleTypeEnum == 7`) use either server-scripted exit or a bar spell (`shortcutType = 6`, [0x0096 CastIndexedAction](0x0096-CastIndexedAction.md)).
  4. **3000 ms client debounce:** compares `dt = DAT_140c636a8 - *(int *)(world + 0x66e4)`; only proceeds if `dt < 1 || dt >= 3000`.
  5. Clears `*(u32 *)(world + 0x67b0) = 0`, sends `0x01AF` (`FUN_1403f4900(world, 0x1af, &empty)`), and records `*(int *)(world + 0x66e4) = DAT_140c636a8`.
- **Auto-dismount on player spell cast (`FUN_14047bfd0`, `[code]`):**
  - Cast-initiation callers (`FUN_140397850`, `FUN_140397ce0`, `FUN_1403a0f80`, `FUN_1403a12a0`) only auto-dismount via `FUN_14039e400` when `FUN_14047bfd0(local_player)` returns `1`: `vehicle->kind != 9`, `vehicleTypeEnum != 7` (`FUN_14047c120 == 0`), **and** `controlled_unit->unit_id == local_player->vehicle_unit_id`. Thus a passive passenger (whose `controlled_unit` is not the vehicle) or a caster of a `shortcutType = 7` vehicle-bar spell (`caster = vehicle`) does not auto-send `0x01AF`.
- **Note on `Mount` keybind (`InputAction 0xC5`, `GCBar 26` `FUN_14077fc00` / `FUN_14077fc70`, `[code]`):**
  - *(Correction: `FUN_14077ef10` is `GCBar 6` `ToggleWalk` (vtable `0x140b6d390` `+0x40`, which `FUN_1405b3270` stores in `DAT_140c89db0`, slot 6; `GameLib.CodeEnumGameCommandType.ToggleWalk` is 6; slot 7 is never built); `GCBar 26` is `FUN_14077fc00` / `FUN_14077fc70`.)* Unlike `Dismount` (`InputAction 0x25` / `GCBar 8` `FUN_14077eff0`), the `Mount` toggle key (`0xC5`) and `ActionBarFrame` `MountFlyout` button (`GCBar 26`) invoke the selected mount ability slot (`world + 0x7f6c`) through `FUN_1405c9b90` / `FUN_1405c9900 -> FUN_1403bd6d0 -> FUN_14039a040`. In `FUN_14039a040`, a `SpellEffectType == 36` mount spell only auto-sends `0x01AF` (`FUN_14039e400`) when `FUN_14039e0a0` is true (already riding a `kind == 7` personal mount), ignoring `kind == 3` vehicles (`FUN_14047bfd0` auto-dismounts a `kind == 3` pilot only if the spell were castable, and standard mount spells fail prerequisites while in a vehicle). Vehicle action bars therefore include an explicit `GCBar 8` (`shortcutType = 3, objectId = 8`) button when clickable disembarking is intended (`[code]`+`[table]`+`[lua]`).
- **Server response (`[code]` handlers, `[inferred]` pairing):**
  - For a `kind == 3` vehicle (seated via [0x086F](0x086F-VehiclePassengerAdd.md)), the server clears any active `VehicleBar` ([0x016C](0x016C-ActionBarShortcutBar.md) `{0, 0, 0}`), removes the rider with [0x08C7 VehiclePassengerRemove](0x08C7-VehiclePassengerRemove.md) (`{vehicle_unit_id, player_unit_id}`), places the player if needed ([0x0638](0x0638-UnitCommands.md)), restores control ([0x0636](0x0636-SetControlledUnit.md) to `player_unit_id`), and destroys temporary vehicles ([0x0355](0x0355-UnitDestroy.md)); see [_VEHICLES.md](_VEHICLES.md#8-exiting-a-vehicle-client-triggers--mandatory-s2c-exit-sequence).
  - For a `kind == 7` personal mount linked via [0x089B UnitMountLink](0x089B-UnitMountLink.md), clearing the mount buff / sending `0x089B {player_unit_id, 0, 3, 0}` (and `0x0355` if spawned) detaches `player + 0xc0` (see [_MOUNTS.md](_MOUNTS.md)).

## Evidence

- Registry entry: opcode 431 (`0x01AF`).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` row 431: `struct_size = 1`, `size = FUN_140001b70`, `write = FUN_140001ba0`, `FUN_14039e400`, `senders-world.tsv` selector `3`) matched the 0-bit payload, `kind == 9` and `vehicleTypeEnum == 7` blocks, `3000 ms` debounce (`world + 0x66e4`), and `SetPlatform(0)` + `0x08C7` + `0x0636` exit pairing field-for-field. Promoted `status` from `derived` to `verified`.
