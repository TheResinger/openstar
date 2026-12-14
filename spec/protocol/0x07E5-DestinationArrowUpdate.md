---
opcode: 0x07E5
name: DestinationArrowUpdate
direction: S2C
client_functions:
  read: FUN_14008f650
  handler: 0x1403ee7a5 -> FUN_1403aa3a0
status: derived
date: 2026-11-18
---

# 0x07E5 DestinationArrowUpdate (S2C)

Sets a 3D guidance target at `world + 0x7f00..+0x7f14` and spawns a blue directional arrow model (`Explorer_Arrow_01_BLU.m3` or `Destination_Arrow_01_BLU.m3`, stored at `world + 0x7f18`) pointing toward `(pos_x, pos_y, pos_z)`.

**Where in the flow:** in world (Level 1+): server-driven 3D guidance/hint arrow.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | f32 | `pos_x` | target world X coordinate (`+0x00`, unpacked into `world + 0x7f00`) |
| 1 | 32 | f32 | `pos_y` | target world Y coordinate (`+0x04`, unpacked into `world + 0x7f04`) |
| 2 | 32 | f32 | `pos_z` | target world Z coordinate (`+0x08`, unpacked into `world + 0x7f08`) |
| 3 | 32 | f32 | `distance_param` | float parameter stored at `world + 0x7f10` and tested by `FUN_1404860d0` to select `Explorer_Arrow_01_BLU.m3` (`0`) vs `Destination_Arrow_01_BLU.m3` (`!= 0`) (`+0x0c`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (4x `f32` = `128` bits via `FUN_14006c1c0`), `XMM` unpack at `0x1403ee7a5` into `world + 0x7f00`, and `.m3` arrow FX spawning in `FUN_1403aa3a0` are `[code]`-proven.
