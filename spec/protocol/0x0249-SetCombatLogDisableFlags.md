---
opcode: 0x0249
name: SetCombatLogDisableFlags
direction: C2S
client_functions:
  write: FUN_14007d010
  size: FUN_14007d000
  sender: FUN_1403f76b0..FUN_1403f7cc0 (14 bit-setters)
status: derived
date: 2026-11-18
---

# 0x0249 SetCombatLogDisableFlags (C2S)

Sends the updated `world+0x7ba8` combat-log filter/disable bitmask (live update counterpart to field 2 of [0x00D5 ClientOptionsInit](0x00D5-ClientOptionFlags.md)). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world: sent whenever any of the 14 combat-log category filter setters (`FUN_1403f76b0`..`FUN_1403f7cc0`, bits `0x0001`..`0x2000`) changes `world+0x7ba8`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `combat_log_disable_flags` | bitmask of disabled combat-log categories (`world+0x7ba8`, bits `0..13`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32`-bit `u32`) and all 14 bit-setter callers on `world+0x7ba8` are `[code]`-proven.
