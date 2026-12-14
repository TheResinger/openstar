---
opcode: 0x08D7
name: PlayerModifierSet
direction: S2C
client_functions:
  read: FUN_140097e70
  handler: FUN_1403cb6e0 (world dispatcher case 0x1403ee6a8)
  uses: FUN_1405da610
status: derived
date: 2026-11-18
---

# 0x08D7 PlayerModifierSet (S2C)

Sets a 14-bit keyed float modifier (`key_id -> value`) in the local player's `world+0x1bb0` table when `unit_id` matches `world+0x78`. Counterpart to [0x0885 PlayerModifierRemove](0x0885-PlayerModifierRemove.md).

**Where in the flow:** in world (Level 1+): dynamic addition/update of a keyed float modifier on the local player.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target unit ID (`+0x00`; applied only when `unit == *(world + 0x78)`) |
| 1 | 14 | bits | `key_id` | 14-bit table key inserted/updated in `world+0x1bb0` (`+0x04`) |
| 2 | 32 | f32 | `value` | IEEE 754 float value (`+0x08`, read via `FUN_14006c1c0` and passed in `XMM2` to `FUN_1405da610`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32`b `unit_id`, `14`b `key_id`, `32`b `f32 value`) and `XMM2` call to `FUN_1405da610(world + 0x1bb0, key_id, value)` are `[code]`-proven.
