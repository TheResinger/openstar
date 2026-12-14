---
opcode: 0x0255
name: CostumeSaveRequest
direction: C2S
client_functions:
  write: FUN_1400a64c0
  size: FUN_1400a6480
  sender: FUN_14073fe40 (Costume:SaveChanges FUN_140740f60; confirm button FUN_14051fe90)
status: derived
date: 2026-11-18
---

# 0x0255 CostumeSaveRequest (C2S)

Saves changes (imprinted Holo-Wardrobe items, visibility mask, and 3-channel dyes across 7 costume slots) to a `Game.Costume` outfit. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+ Holo-Wardrobe): sent when Lua calls `Costume:SaveChanges()` (`FUN_140740f60`, `use_service_tokens = 0`) or clicks the dye/costume `ActionConfirmButton` (`FUN_14051fe90`, which also supports `use_service_tokens = 1`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | s32 | `costume_index` | costume slot index (`+0x00`, `*(costume + 0x08)`, `MOVSXD` in `FUN_1400a64c0`) |
| 1 | 2 | bits | `costume_scope_or_gender` | 2-bit costume header field (`+0x04`, `*(costume + 0x0c) & 3`, passed to `CostumeSaveResult`) |
| 2 | 64 | u64 | `costume_guid_or_owner` | 64-bit value (`+0x08`, `*(costume + 0x10)`, `FUN_1400a7160`) |
| 3 | 7 x struct | CostumeSlotEntry[7] | `slots` | the 7 customizable costume slots (`+0x10..+0x7f`, `114` bits each via `FUN_1400a63a0`: 18-bit item/unlock ID + 12 bytes of 3 `u32` dye IDs) |
| 4 | 32 | u32 | `slot_visibility_mask` | per-slot visibility/sheath flags (`+0x80`, `*(costume + 0x34)`) |
| 5 | 1 | bool | `use_service_tokens` | `0` = pay in currency (`Costume:SaveChanges`), `1` = pay with Service Tokens (`ActionConfirmButton` `param_2`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32 + 2 + 64 + 7*114 + 32 + 1 = 929` bits `0x3a1`), `CostumeSlotEntry[7]` (`FUN_1400a63a0`), `Costume:SaveChanges` (`FUN_140740f60`), and `ActionConfirmButton` (`FUN_14051fe90` -> `CostumeSaveResult`) are `[code][lua]`-proven.
