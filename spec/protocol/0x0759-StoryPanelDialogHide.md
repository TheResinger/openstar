---
opcode: 0x0759
name: StoryPanelDialogHide
direction: S2C
client_functions:
  read: FUN_14007d8e0
  handler: 0x1403ee72a (inline in FUN_1403ec6a0 -> FUN_1400ea3e0)
status: derived
date: 2026-11-18
---

# 0x0759 StoryPanelDialogHide (S2C)

Empty S2C notification that dismisses the active story/narrative overlay by firing Apollo event `StoryPanelDialog_Hide`.

**Where in the flow:** in world (Level 1+): sent by scripts/encounters to close an active Story Panel.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`read FUN_14007d8e0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits) and `StoryPanelDialog_Hide` emission at `0x1403ee72a` are `[code]`-proven.
