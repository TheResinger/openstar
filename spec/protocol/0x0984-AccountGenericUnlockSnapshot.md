---
opcode: 0x0984
name: AccountGenericUnlockSnapshot
direction: S2C
client_functions:
  read: FUN_14008eaa0
  handler: FUN_140452e40 (via FUN_140014f10 -> FUN_140452670, pregame and world)
status: derived
date: 2026-11-18
---

# 0x0984 AccountGenericUnlockSnapshot (S2C)

Replaces the client's full account-scope `GenericUnlockEntry.tbl` unlock state: clears `node + 0x04 = 0` (`tree_node + 0x28 = 0`) across the entire tree in `DAT_140c65910`, then sets `node + 0x04 = 1` for each listed ID.

**Where in the flow:** login / character select / world entry: full account-wide unlock synchronization.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | total number of unlocked account-scope `GenericUnlockEntry.tbl` IDs (`+0x00`) |
| 1 | count x 32 | u32[count] | `entry_ids` | raw block of `count x 4` bytes (`FUN_140337160`): `GenericUnlockEntry.tbl` IDs set to `node + 0x04 = 1` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count` + `u32[count]`) and full tree reset + repopulation in `FUN_140452e40` are `[code]`-proven.
