---
opcode: 0x0933
name: UnitVisualSlotsUpdate
direction: S2C
client_functions:
  read: FUN_1400978c0
  handler: FUN_1403da490 (world dispatcher case 0x1403ed982)
  uses: FUN_140466d20
status: derived
date: 2026-11-18
---

# 0x0933 UnitVisualSlotsUpdate (S2C)

Applies incremental `Visual16` equipment/costume/dye slot updates to a spawned unit (`FUN_140466d20`) without rebuilding the entire unit model.

**Where in the flow:** in world (Level 1+): broadcast to nearby players (and self) whenever a unit equips gear, swaps costumes, or changes dyes.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target unit ID (`+0x00`) |
| 1 | 32 | u32 | `count` | number of `Visual16` slot updates (`+0x04`) |
| 2 | count x struct | Visual16[count] | `visuals` | slot appearance + `ItemColorSet` dye entries (`*(+0x08)`, `FUN_1400ab890`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 unit_id`, `u32 count`, `Visual16[count]`) and `FUN_1403da490` -> `FUN_140466d20` are `[code]`-proven.
