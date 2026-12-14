---
opcode: 0x012E
name: PetCustomizationSnapshot
direction: S2C
client_functions:
  read: FUN_14008f750
  handler: FUN_1403a8920 (world dispatcher case 0x1403f0e64)
  uses: FUN_14008f6c0, FUN_1406f3de0
status: derived
date: 2026-11-19
---

# 0x012E PetCustomizationSnapshot (S2C)

Delivers the character's initial pet/mount flair unlock bitmap (`512` bits) and per-pet/mount `PetCustomizationRecord` list (custom names and equipped `PetFlair.tbl` slots).

**Where in the flow:** world entry (Level 1+ Collectibles / Mount & Hoverboard Flair): initial snapshot populating `world + 0x7e68` (unlocked flairs by type), `world + 0x7ea8` (unlocked flair counts), and `world + 0x7e88` (per-pet customizations).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 bytes | u8[64] | `unlocked_flair_bitmap` | 512-bit (`64`-byte) MSB-first unlock bitmap (`+0x00..+0x3f`, `FUN_140337160`): bit `byte_idx * 8 + bit_idx` is tested as `(byte & (1 << (7 - bit_idx))) != 0` against `PetFlair.tbl` unlock bit indices in `DAT_140c65a18 + 0x10` |
| 1 | 32 | u32 | `customization_count` | number of `PetCustomizationRecord` entries (`+0x40`) |
| 2 | customization_count x struct | PetCustomizationRecord[customization_count] | `customizations` | saved custom names and 4-slot `PetFlair.tbl` assignments (`*(+0x48)`, `FUN_14008f6c0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`64` raw bytes + `u32 customization_count` + `PetCustomizationRecord[customization_count]`), MSB-first bit indexing `(1 << (7 - bit))` in `FUN_1403a8920`, `PetCustomizationLib.PetType` (`0 = Scanbot`, `1 = GroundMount`, `2 = HoverBoard` in `FUN_1406f3de0`), and `PetFlair.tbl` (`unlockBitIndex00` / `unlockBitIndex01`, `type` `0..7`) population of `world + 0x7e68` / `+0x7ea8` / `+0x7e88` are `[code][table]`-proven.
