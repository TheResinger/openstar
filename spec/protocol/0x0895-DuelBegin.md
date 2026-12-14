---
opcode: 0x0895
name: DuelBegin
direction: S2C
client_functions:
  read: FUN_14007a040
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403ed37b)
  uses: FUN_14042cea0 (DuelStateChanged), FUN_14055bac0
status: derived
date: 2026-11-18
---

# 0x0895 DuelBegin (S2C)

Transitions both duelists into active combat (`CodeEnumDuelState.Dueling = 3`) when the countdown expires.

**Where in the flow:** in world (Level 1+): sent ~5 seconds after [0x0893 DuelAccepted](0x0893-DuelAccepted.md); fires `DuelStateChanged(Dueling, unitOpponent)`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `challenger_unit_id` | first duelist's world unit ID (`+0x00`) |
| 1 | 32 | u32 | `target_unit_id` | second duelist's world unit ID (`+0x04`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (two `u32`s via `FUN_14007a040`) and inline handler `0x1403ed37b` (`world + 0x6ee4 = 3` `Dueling`, `FUN_14042cea0`, `FUN_14055bac0`) are `[code][lua]`-proven.
