---
opcode: 0x023C
name: ClientEventTelemetry
direction: C2S
client_functions:
  write: FUN_1400a5060
  size: FUN_1400a5050
  sender: FUN_1405ef190
status: derived
date: 2026-11-18
---

# 0x023C ClientEventTelemetry (C2S)

Sends a 288-bit client diagnostic/telemetry sample from `world+0x7dc0`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world: sent by `FUN_1405ef190` when `world+0x7dc0` telemetry is triggered.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `unknown_00` | 64-bit value (`+0x00`, `FUN_1400a7160`) |
| 1 | 64 | u64 | `unknown_08` | 64-bit value (`+0x08`, `FUN_1400a7160`) |
| 2 | 32 | s32 | `unknown_10` | 32-bit signed integer (`+0x10`, `MOVSXD` in `FUN_1400a5060`) |
| 3 | 32 | f32 | `pos_x` | float X coordinate (`+0x14`, `FUN_14006bd80`) |
| 4 | 32 | f32 | `pos_y` | float Y coordinate (`+0x18`, `FUN_14006bd80`) |
| 5 | 32 | f32 | `pos_z` | float Z coordinate (`+0x1c`, `FUN_14006bd80`) |
| 6 | 32 | u32 | `unknown_20` | 32-bit unsigned value (`+0x20`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`2 x u64` + `s32` + `3 x f32` + `u32` = 288 bits `0x120`) and sender `FUN_1405ef190` are `[code]`-proven.
- Unproven: exact server-side analytics table consuming `unknown_00..unknown_20`.
