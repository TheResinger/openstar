---
opcode: 0x038B
name: CostumeForgetUnlockedItem
direction: C2S
client_functions:
  write: FUN_140085420
  size: FUN_140085410
  sender: FUN_1403b90b0 (ActionConfirmButton FUN_14051fa40)
status: derived
date: 2026-11-18
---

# 0x038B CostumeForgetUnlockedItem (C2S)

Requests removing (forgetting) a previously unlocked `Item2.tbl` appearance from the Holo-Wardrobe catalog (`world + 0x568`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+ Holo-Wardrobe): sent when confirming 'Forget Item' in the Holo-Wardrobe (`FUN_14051fa40` -> `FUN_1403b90b0`); server replies with [0x0259 CostumeItemUnlockSingleResult](0x0259-CostumeItemUnlockSingleResult.md) (`result == 4` on success).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `item_id` | 18-bit `Item2.tbl` row ID to remove from the Holo-Wardrobe (`+0x00`, verified unlocked in `world + 0x568` before send) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`18` bits `0x12` via `FUN_140085410` / `FUN_140085420`), `world + 0x568` membership check in `FUN_1403b90b0`, and confirm button `FUN_14051fa40` are `[code]`-proven.
