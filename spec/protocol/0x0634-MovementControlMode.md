---
opcode: 0x0634
name: MovementControlMode
direction: S2C
client_functions:
  read: FUN_14007ab50 (32 bits)
  write: FUN_14007d010 (registered; no client sender found)
  handler: inline at world dispatcher case 0x1403ec7fc
status: verified
date: 2026-11-19
---

# 0x0634 MovementControlMode (S2C)

Sets the local debug/GM free-fly / noclip control mode (`world + 0x70a4`) read by the input handler (`FUN_1404d7a10`) and local movement update (`FUN_1403a25c0`) `[code]`.

**Where in the flow:** in world: optional (GM / debug flight / noclip only; normal players and flying vehicles keep `mode = 0`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `mode` | stored at `world + 0x70a4` (`+0x00`: `0` = normal movement, `1` = `Control`-toggleable 3D free-fly with terrain clamp, `2` = `Control`-toggleable 3D free-fly + terrain noclip; initial value `0`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- **Default (`mode == 0`):** `FUN_1403a25c0` forces the toggle flag `*(int *)(world + 0x70a8) = 0` every frame (`0x1403a29bc`) and uses normal ground/water/air physics. Flying quest vehicles (`UnitVehicle.vehicleTypeEnum` in `{2, 3, 7}`) do **not** use `0x0634` (`FUN_14039e130`; see [_VEHICLES.md](_VEHICLES.md#7-control-movement-physics-speed-and-camera)) `[code]`.
- **Free-fly mode (`mode != 0`):** releasing `InputAction 9` (`'Control'` in `InputAction.tbl`, `case 9` in `FUN_1404d7a10` at `0x1404d7aa9`) toggles `*(u32 *)(world + 0x70a8)` between `0` and `1`; while `1`, `FUN_1403a25c0` bypasses root/snare checks (`FUN_14045e630`, `FUN_14045e6d0`), enables vertical ascend/descend in air domain `3` at speed tier `5`, and skips floor snap (`0x1403a5d2d`) `[code][table]`.
- **Noclip (`mode == 2`):** in addition to `mode != 0` free-fly, `FUN_1403a25c0` skips the terrain heightmap clamp (`0x1403a494b`, `*(int *)(world + 0x70a4) != 2`) `[code]`.

## Evidence

- Registry entry: opcode 1588 (`struct_size = 4`, `read = FUN_14007ab50`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007ab50`, `FUN_1403ec6a0` at `0x1403ec7fc`, `FUN_1404d7a10`, `FUN_1403a25c0`) matched the 32-bit `mode` field and `0`/`1`/`2` free-fly/noclip semantics field-for-field. Promoted to `status: verified`.
