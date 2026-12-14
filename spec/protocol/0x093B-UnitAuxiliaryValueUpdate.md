---
opcode: 0x093B
name: UnitAuxiliaryValueUpdate
direction: S2C
client_functions:
  read: FUN_14007a040
  handler: FUN_1403dc280 (world dispatcher case 0x1403edc19)
  uses: FUN_140655100 (Unit:GetRewardInfo), FUN_14048d610, FUN_1405f5860
status: derived
date: 2026-11-19
---

# 0x093B UnitAuxiliaryValueUpdate (S2C)

Updates the 32-bit reward/objective state index at `unit + 0x35f8` on non-local-player units and marks `unit + 0x18a8 = 1` `[code]`.

**Where in the flow:** in world (Level 1+): updates a remote NPC/object's Quest, Challenge, PublicEvent, or Path objective state read by `Unit:GetRewardInfo` (`FUN_140655100`) `[code][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target unit ID (`+0x00`; ignored if `unit_id` is the local player `world+0x6490`) `[code]` |
| 1 | 32 | s32 | `reward_state_index` | signed 32-bit index stored at `unit + 0x35f8` (`+0x04`; `-1` = none, `0..31` = objective/reward slot tested by `FUN_140655100`, `FUN_14048d610`, `FUN_1405f5860`, `FUN_140571850`, `FUN_140573dc0`, and `FUN_1405a8b30`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`2 x 32` bits), `unit + 0x35f8` store in `FUN_1403dc280`, and `Unit:GetRewardInfo` (`FUN_140655100`) / Challenge (`FUN_14048d610`) / PublicEvent (`FUN_1405f5860`) consumers are `[code][lua]`-proven.
- Exact server encoding of per-creature `0..31` slot assignments remains `[unproven]`.
