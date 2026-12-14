---
opcode: 0x0258
name: CostumeItemUnlockBatchResult
direction: S2C
client_functions:
  read: FUN_14007a550
  handler: FUN_1403cc000 (world dispatcher case 0x1403edd9c)
  uses: FUN_140431520, FUN_140431570
status: derived
date: 2026-11-18
---

# 0x0258 CostumeItemUnlockBatchResult (S2C)

Applies a batch Holo-Wardrobe item unlock (`result == 0`) or forget (`result == 4`) outcome across `count` `Item2.tbl` IDs in the 7 sorted unlock buckets at `world + 0x568`, firing `CostumeUnlockResult` or `CostumeForgetResult` for each entry.

**Where in the flow:** in world (Level 1+ Holo-Wardrobe): multi-item counterpart to [0x0259 CostumeItemUnlockSingleResult](0x0259-CostumeItemUnlockSingleResult.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `result` | outcome enum (`+0x00`): `0` = unlock success (`CostumeUnlockResult`), `1, 2, 3, 6, 7` = unlock failure (`CostumeUnlockResult`), `4` = forget success (`CostumeForgetResult`), `5, 8, 9` = forget failure (`CostumeForgetResult`) |
| 1 | 32 | u32 | `count` | number of `Item2.tbl` IDs (`+0x04`) |
| 2 | count x 32 | u32[count] | `item_ids` | raw block of `count x 4` bytes (`*(+0x08)`, `FUN_140337160`): `Item2.tbl` row IDs |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 result` + `u32 count` + `u32[count] item_ids` via `FUN_14007a550`), `result` switch `0..9` in `FUN_1403cc000`, 7-bucket slot mapping (`ItemSlot` `1..6 -> 0..5`, `20 -> 6`) at `world + 0x568`, and `CostumeUnlockResult` / `CostumeForgetResult` emission (`FUN_140431520` / `FUN_140431570`) are `[code]`-proven.
