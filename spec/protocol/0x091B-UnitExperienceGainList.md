---
opcode: 0x091B
name: UnitExperienceGainList
direction: S2C
client_functions:
  read: FUN_140096120
  handler: FUN_1403d9950 (world dispatcher case 0x1403ed3c6)
  uses: FUN_14046a3d0
status: derived
date: 2026-11-18
---

# 0x091B UnitExperienceGainList (S2C)

Delivers a batch of `StatExperienceEntry` progression/reputation/XP delta records (`FUN_140095660`), applying every positive entry via `FUN_14046a3d0`.

**Where in the flow:** in world (Level 1+): XP, reputation, or Tradeskill/Path stat gain notifications.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `StatExperienceEntry` records (`+0x00`) |
| 1 | count x struct | StatExperienceEntry[count] | `entries` | progression gain entries (`*(+0x08)`, `85` bits each via `FUN_140095660`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count` + `StatExperienceEntry[count]`) and `amount > 0.0f` dispatch to `FUN_14046a3d0` in `FUN_1403d9950` are `[code]`-proven.
- Unproven: individual `kind` (`0..7`) enum names inside `FUN_14046a3d0`.
