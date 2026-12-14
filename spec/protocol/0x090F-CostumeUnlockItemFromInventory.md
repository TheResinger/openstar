---
opcode: 0x090F
name: CostumeUnlockItemFromInventory
direction: C2S
client_functions:
  write: FUN_140088d70
  size: FUN_140088d60
  sender: FUN_1403b8f00 (ActionConfirmButton FUN_14051f440)
  uses: FUN_1400a8c80
status: derived
date: 2026-11-18
---

# 0x090F CostumeUnlockItemFromInventory (C2S)

Requests unlocking an inventory/equipped/bank item's appearance into the Holo-Wardrobe catalog by its `ItemLocation`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+ Holo-Wardrobe): sent when confirming 'Unlock Costume Item' via `ActionConfirmButton` (`FUN_14051f440` -> `FUN_1403b8f00`); server replies with [0x0259 CostumeItemUnlockSingleResult](0x0259-CostumeItemUnlockSingleResult.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemLocation | `item_location` | source `(9-bit location, u32 slot)` of the item to imprint (`+0x00..+0x07`, `41` bits `0x29` via `FUN_1400a8c80`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`ItemLocation` = `41` bits `0x29` via `FUN_140088d60` / `FUN_140088d70` -> `FUN_1400a8c80`), sender `FUN_1403b8f00` (verifying capacity, duplicate check in `world + 0x568`, and credit cost `itemLevel * config_0x4b4 <= world + 0x15f8`), and `ActionConfirmButton` `FUN_14051f440` are `[code]`-proven.
