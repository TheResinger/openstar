---
opcode: 0x07ED
name: PetSetFlairInSlot
direction: C2S
client_functions:
  write: FUN_14008b520
  size: FUN_14007d830
  sender: FUN_1403a9940 (PetCustomization:SetFlairInSlot FUN_1406b7040 / ClearFlairInSlot FUN_1406b7140)
  uses: FUN_1406f3de0
status: derived
date: 2026-11-19
---

# 0x07ED PetSetFlairInSlot (C2S)

Equips or clears a `PetFlair.tbl` customization piece in one of a mount/pet's 4 flair slots (`0..3`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+ Mount/Hoverboard/Scanbot Customization): sent by `PetCustomization:SetFlairInSlot(pcFlair, eSlotId)` (`flair_id != 0`) or `PetCustomization:ClearFlairInSlot(eSlotId)` (`flair_id = 0`); server replies with [0x012F PetCustomizationUpdate](0x012F-PetCustomizationUpdate.md) or [0x068B PetCustomizationFailed](0x068B-PetCustomizationFailed.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 2 | bits | `pet_type` | `PetCustomizationLib.PetType` (`+0x00`, `*(cust + 0x00)`): `0` = `Scanbot`, `1` = `GroundMount`, `2` = `HoverBoard` (`FUN_1406f3de0`) `[code]` |
| 1 | 32 | u32 | `pet_id` | `PathScientistScanBotProfile.tbl` ID (`pet_type == 0`) or tier-1 `Spell4.tbl` ID (`pet_type` `1` or `2`) (`+0x04`, `*(cust + 0x04)`) `[code][table]` |
| 2 | 16 | u16 | `flair_slot_index` | 0-based flair slot index (`+0x08`, `FUN_1400a7360`, `0..3`; `eSlotId` is already 0-based in Lua: `MountSlot` `Front=0, Back=1, Left=2, Right=3`; `HoverboardSlot` `Front=0, Back=1, Sides=2`) `[code][lua]` |
| 3 | 14 | bits | `flair_id` | `PetFlair.tbl` row ID to equip (`+0x0c`, `maxid = 1340`), or `0` to clear the slot `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`2 + 32 + 16 + 14 = 64` bits `0x40` in `FUN_14007d830` / `FUN_14008b520`) and Lua bindings `SetFlairInSlot` (`FUN_1406b7040`) / `ClearFlairInSlot` (`FUN_1406b7140`) -> `FUN_1403a9940` are `[code][table][lua]`-proven.
