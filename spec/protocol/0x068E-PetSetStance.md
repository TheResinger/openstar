---
opcode: 0x068E
name: PetSetStance
direction: C2S
client_functions:
  write: FUN_1400898b0
  size: FUN_140089240
  sender: FUN_14050a270 (Lua Pet_SetStance)
status: derived
date: 2026-11-18
---

# 0x068E PetSetStance (C2S)

Requests changing a controlled pet's active AI stance (`Assist`, `Stay`, `Passive`, `Defensive`, `Aggressive`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+ Engineer bots & combat pets): sent when Lua calls `Pet_SetStance(petUnitId, eStance)` (`FUN_14050a270`); server confirms via [0x068F PetStanceChanged](0x068F-PetStanceChanged.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `pet_unit_id` | world unit ID of the controlled pet (`+0x00`, Lua arg 1) |
| 1 | 5 | bits | `stance_mask` | 5-bit stance mask (`+0x04`, `DAT_140b6a874[eStance]`, validated `1..31` before send) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32 + 5 = 37` bits `0x25` in `FUN_140089240` / `FUN_1400898b0`) and `Pet_SetStance` (`FUN_14050a270`) mapping `eStance` through `DAT_140b6a874` are `[code][lua]`-proven.
- Unproven: exact per-index values in `DAT_140b6a874` (`1, 2, 4, 8, 16` single-bit masks are `[inferred]` from the `(mask - 1U) < 0x1f` check and `Pet_GetValidStances` bitmask pairing).
