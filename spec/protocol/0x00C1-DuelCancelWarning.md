---
opcode: 0x00C1
name: DuelCancelWarning
direction: S2C
client_functions:
  read: FUN_14007d8e0
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403ed2f3)
  uses: FUN_1400ea3e0 (DuelCancelWarning)
status: derived
date: 2026-11-18
---

# 0x00C1 DuelCancelWarning (S2C)

Empty S2C notification canceling an active out-of-bounds duel warning (`DuelCancelWarning()`).

**Where in the flow:** in world (active duel): sent when a player who triggered [0x0114 DuelLeftArea](0x0114-DuelLeftArea.md) returns inside the duel boundary before the 10-second timer expires (`Duel.lua:135` `OnDuelCancelWarning`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`read FUN_14007d8e0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits via `FUN_14007d8e0`), inline handler `0x1403ed2f3` (`DuelCancelWarning`, no args), and `Duel.lua:135` are `[code][lua]`-proven.
