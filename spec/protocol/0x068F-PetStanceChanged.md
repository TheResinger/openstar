---
opcode: 0x068F
name: PetStanceChanged
direction: S2C
client_functions:
  read: FUN_14008ce80
  handler: FUN_1403c0a80 (world dispatcher case 0x1403f0b74)
status: derived
date: 2026-11-18
---

# 0x068F PetStanceChanged (S2C)

Updates a controlled pet's active stance mask in `world + 0x6fa0` (`entry + 0x08`) and fires Apollo event `PetStanceChanged(pet_unit_id)`.

**Where in the flow:** in world (Level 1+ Engineer bots & combat pets): server confirmation/state update following [0x068E PetSetStance](0x068E-PetSetStance.md) or server-side stance resets.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `pet_unit_id` | world unit ID of the pet (`+0x00`, looked up in `world + 0x6fa0` and passed to `PetStanceChanged`) |
| 1 | 5 | bits | `stance_mask` | updated 5-bit active stance mask (`+0x04`, read via `FUN_14006be30`, stored at `entry + 0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32 + 5 = 37` bits via `FUN_14008ce80`), `entry + 0x08` update in `FUN_1403c0a80`, and `PetStanceChanged` emission are `[code]`-proven.
