---
opcode: 0x0885
name: PlayerModifierRemove
direction: S2C
client_functions:
  read: FUN_14007ad00
  handler: FUN_1403cb770 (world dispatcher case 0x1403ee6bd)
  uses: FUN_1405da6d0
status: derived
date: 2026-11-18
---

# 0x0885 PlayerModifierRemove (S2C)

Removes a 14-bit modifier/entry key from the local player's `world+0x1bb0` table when `unit_id` matches the local player (`world+0x78`). Counterpart to [0x08D7 PlayerModifierSet](0x08D7-PlayerModifierSet.md).

**Where in the flow:** in world (Level 1+): dynamic removal of a keyed float modifier on the local player.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target unit ID (`+0x00`; applied only when `unit == *(world + 0x78)`) |
| 1 | 14 | bits | `key_id` | 14-bit table key removed from `world+0x1bb0` via `FUN_1405da6d0` (`+0x04`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32` bits + `14` bits) and removal from `world+0x1bb0` in `FUN_1403cb770` are `[code]`-proven.
