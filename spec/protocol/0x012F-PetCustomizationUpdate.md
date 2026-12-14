---
opcode: 0x012F
name: PetCustomizationUpdate
direction: S2C
client_functions:
  read: FUN_14008f820
  handler: FUN_1403a8d60 (world dispatcher case 0x1403f0e97)
  uses: FUN_14008f6c0, FUN_1403a8810
status: derived
date: 2026-11-18
---

# 0x012F PetCustomizationUpdate (S2C)

Updates a single mount/pet's custom name and 4 flair slots (`PetCustomizationRecord`) in `world + 0x7e88` and fires Apollo event `PetCustomizationUpdated(petCustomization)`.

**Where in the flow:** in world (Level 1+ Mount/Hoverboard Customization): server confirmation following [0x07ED PetSetFlairInSlot](0x07ED-PetSetFlairInSlot.md) or pet rename.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | PetCustomizationRecord | `customization` | updated `(pet_type, pet_id)`, `custom_name`, and 4 `PetFlair.tbl` slot IDs (`+0x00..+0x1f`, `FUN_14008f6c0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`PetCustomizationRecord` via `FUN_14008f820` -> `FUN_14008f6c0`), `world + 0x7e88` upsert (`FUN_1403a8810`), and `PetCustomizationUpdated` emission in `FUN_1403a8d60` are `[code][table]`-proven.
