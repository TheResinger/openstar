---
opcode: 0x0070
name: MovementSendIntervalUpdate
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: FUN_1403d1e10 (world dispatcher case 0x1403ef663)
status: derived
date: 2026-11-18
---

# 0x0070 MovementSendIntervalUpdate (S2C)

Configures the client's C2S movement-packet transmission interval (`DAT_140c3a004`), clamping the server-supplied millisecond value to `[25, 1000]` ms.

**Where in the flow:** world entry / dynamic load control: server tuning message for [0x0637 MovementCommands](0x0637-ClientUnitCommands.md) cadence.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `interval_ms` | desired movement send interval in milliseconds (`+0x00`; clamped `< 0x19 -> 0x19` (25 ms) and `> 1000 -> 1000` (1000 ms), stored in `DAT_140c3a004`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32`-bit `u32`) and `[25, 1000]` ms clamp into `DAT_140c3a004` in `FUN_1403d1e10` are `[code]`-proven.
