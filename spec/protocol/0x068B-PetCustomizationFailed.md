---
opcode: 0x068B
name: PetCustomizationFailed
direction: S2C
client_functions:
  read: FUN_14008f830
  handler: FUN_14042a1a0 (world dispatcher case 0x1403f0ea9)
  uses: FUN_140224d00, FUN_140434100
status: derived
date: 2026-11-18
---

# 0x068B PetCustomizationFailed (S2C)

Reports a failed pet/mount customization attempt (such as [0x07ED PetSetFlairInSlot](0x07ED-PetSetFlairInSlot.md)), firing Apollo event `PetCustomizationFailed(result, tInfo)` with `{ePetType, idPet, nFlairSlotIndex, pcFlair}`.

**Where in the flow:** in world (Level 1+ Mount/Hoverboard Customization): error reply to an invalid flair assignment or pet customization request.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 | bits | `result` | 4-bit failure code (`+0x00`, passed as arg 1 of `PetCustomizationFailed`) |
| 1 | 2 | bits | `pet_type` | `PetCustomizationLib.PetType` (`+0x04`, Lua key `ePetType`, `FUN_1406f3de0`): `0` = `Scanbot`, `1` = `GroundMount`, `2` = `HoverBoard` `[code]` |
| 2 | 32 | u32 | `pet_id` | `PathScientistScanBotProfile.tbl` ID (`pet_type == 0`) or tier-1 `Spell4.tbl` ID (`pet_type` `1` or `2`) (`+0x08`, Lua key `idPet`) `[code][table]` |
| 3 | 16 | u16 | `flair_slot_index` | flair slot index (`+0x0c`, `FUN_14006bf60`, Lua key `nFlairSlotIndex`) |
| 4 | 14 | bits | `flair_id` | `PetFlair.tbl` row ID (`+0x10`, `maxid = 1340`; wrapped as `Game.PetFlair` userdata under Lua key `pcFlair` when non-zero) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`4 + 2 + 32 + 16 + 14 = 68` bits via `FUN_14008f830`), `PetFlair.tbl` lookup (`FUN_140224d00`), Lua table keys (`ePetType`, `idPet`, `nFlairSlotIndex`, `pcFlair`), and `PetCustomizationFailed` emission in `FUN_14042a1a0` are `[code][table][lua]`-proven.
- Unproven: exact numeric enum names of the 4-bit `result` code.
