---
opcode: 0x025A
name: CostumeUnlockedItemsSnapshot
direction: S2C
client_functions:
  read: FUN_14008eaa0
  handler: FUN_1403cbd10 (world dispatcher case 0x1403edd75)
  uses: FUN_1403d3260, FUN_1403d2b70
status: derived
date: 2026-11-18
---

# 0x025A CostumeUnlockedItemsSnapshot (S2C)

Replaces the account/character's Holo-Wardrobe unlocked appearance catalog (`world + 0x568`) with `count` `Item2.tbl` IDs partitioned across the 7 equipment/weapon slot buckets.

**Where in the flow:** world entry (Level 1+ Holo-Wardrobe): initial Holo-Wardrobe unlocked items snapshot (live changes arrive via [0x0258](0x0258-CostumeItemUnlockBatchResult.md) and [0x0259](0x0259-CostumeItemUnlockSingleResult.md)).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of unlocked `Item2.tbl` IDs (`+0x00`) |
| 1 | count x 32 | u32[count] | `item_ids` | raw block of `count x 4` bytes (`*(+0x08)`, `FUN_140337160`): `Item2.tbl` row IDs |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count` + `u32[count] item_ids` via `FUN_14008eaa0`) and `FUN_1403cbd10` clearing `world + 0x568` (`FUN_1403d3260`), bucketing by `Item2` slot (`1..6 -> 0..5`, `20 -> 6`), and sorting (`FUN_1403d2b70`) are `[code]`-proven.
