---
opcode: 0x0114
name: DuelLeftArea
direction: S2C
client_functions:
  read: FUN_14007d8e0
  handler: FUN_14042cfb0 (world dispatcher case 0x1403ed2e0)
status: derived
date: 2026-11-18
---

# 0x0114 DuelLeftArea (S2C)

Empty S2C warning that the player stepped outside the duel area, firing `DuelLeftArea(fTimeRemaining)` (`10.0` s from `GameFormula.tbl` row `953`).

**Where in the flow:** in world (active duel): starts the out-of-bounds forfeit countdown (`Duel.lua` `OnDuelLeftArea`); canceled by [0x00C1 DuelCancelWarning](0x00C1-DuelCancelWarning.md) if the player re-enters the duel area in time.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`read FUN_14007d8e0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits via `FUN_14007d8e0`), `GameFormula.tbl` row `953` (`0x3b9`, `dataint0 = 10000` ms -> `10.0` s), and `DuelLeftArea(fTimeRemaining)` (`"f"`) in `FUN_14042cfb0` are `[code][lua][table]`-proven.
