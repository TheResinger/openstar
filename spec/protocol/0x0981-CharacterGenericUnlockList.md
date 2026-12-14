---
opcode: 0x0981
name: CharacterGenericUnlockList
direction: S2C
client_functions:
  read: FUN_14008eaa0
  handler: FUN_140452d90 (via FUN_140014f10 -> FUN_140452670, pregame and world)
status: derived
date: 2026-11-18
---

# 0x0981 CharacterGenericUnlockList (S2C)

Marks a list of `GenericUnlockEntry.tbl` IDs as unlocked at character scope (`node + 0x08 = 1`) in the shared unlock manager `DAT_140c65910`.

**Where in the flow:** pregame and world entry: dispatched through `FUN_140014f10 -> FUN_140452670` (called by `FUN_140020ea0`, `FUN_140045a70`, and world dispatcher default branch `0x1403f12cb`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `GenericUnlockEntry.tbl` IDs (`+0x00`) |
| 1 | count x 32 | u32[count] | `entry_ids` | raw block of `count x 4` bytes (`FUN_140337160`): `GenericUnlockEntry.tbl` IDs marked unlocked at character scope (`node + 0x08 = 1`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count` + `u32[count]`) and `FUN_140452d90` setting `node + 0x08 = 1` on `DAT_140c65910` are `[code]`-proven.
- Note: unlike `0x0984` (which clears account-scope flags first), `FUN_140452d90` sets `node + 0x08 = 1` for each listed entry without clearing prior character flags.
