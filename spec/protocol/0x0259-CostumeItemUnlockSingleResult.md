---
opcode: 0x0259
name: CostumeItemUnlockSingleResult
direction: S2C
client_functions:
  read: FUN_140095ed0
  handler: FUN_1403cbdf0 (world dispatcher case 0x1403edd87)
  uses: FUN_140431520, FUN_140431570
status: derived
date: 2026-11-18
---

# 0x0259 CostumeItemUnlockSingleResult (S2C)

Applies a single Holo-Wardrobe item unlock (`result == 0`) or forget (`result == 4`) outcome for one 18-bit `Item2.tbl` ID in `world + 0x568` and fires `CostumeUnlockResult(item_id, result)` or `CostumeForgetResult(item_id, result)`.

**Where in the flow:** in world (Level 1+ Holo-Wardrobe): direct S2C response to [0x090F CostumeUnlockItemFromInventory](0x090F-CostumeUnlockItemFromInventory.md) or [0x038B CostumeForgetUnlockedItem](0x038B-CostumeForgetUnlockedItem.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `item_id` | 18-bit `Item2.tbl` row ID (`+0x00`) |
| 1 | 32 | u32 | `result` | outcome enum (`+0x04`): `0` = unlock success, `1, 2, 3, 6, 7` = unlock error (`CostumeUnlockResult`); `4` = forget success, `5, 8, 9` = forget error (`CostumeForgetResult`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`18 + 32 = 50` bits via `FUN_140095ed0`) and `FUN_1403cbdf0` updating `world + 0x568` and firing `CostumeUnlockResult` / `CostumeForgetResult` across `result` values `0..9` are `[code]`-proven.
