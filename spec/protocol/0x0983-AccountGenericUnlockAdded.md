---
opcode: 0x0983
name: AccountGenericUnlockAdded
direction: S2C
client_functions:
  read: FUN_14008eaa0
  handler: FUN_140453040 (via FUN_140014f10 -> FUN_140452670, pregame and world)
status: derived
date: 2026-11-18
---

# 0x0983 AccountGenericUnlockAdded (S2C)

Incrementally marks one or more `GenericUnlockEntry.tbl` IDs as unlocked at account scope (`node + 0x04 = 1`) in `DAT_140c65910` without clearing existing account unlocks.

**Where in the flow:** pregame and in world: sent when an account-wide `GenericUnlockSet` / `GenericUnlockEntry` (such as mounts, dyes, costumes, or pets) is newly unlocked.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of newly unlocked `GenericUnlockEntry.tbl` IDs (`+0x00`) |
| 1 | count x 32 | u32[count] | `entry_ids` | raw block of `count x 4` bytes (`FUN_140337160`): `GenericUnlockEntry.tbl` IDs marked `node + 0x04 = 1` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count` + `u32[count]`) and incremental account-scope flag `node + 0x04 = 1` in `FUN_140453040` are `[code]`-proven.
