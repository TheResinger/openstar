---
opcode: 0x0833
name: SubmitSuggestion
direction: C2S
client_functions:
  write: FUN_14007ae80
  size: FUN_14007ae30
  sender: FUN_14063b9f0 (/suggest)
status: derived
date: 2026-11-18
---

# 0x0833 SubmitSuggestion (C2S)

Submits player feedback text entered via `/suggest <text>`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+): sent by `/suggest` (`LocalizedText` `0xbd22` in `FUN_14063ae00` -> `FUN_14063b9f0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `suggestion` | UTF-16 feedback text (`*(param_1 + 8)`, `FUN_140336040`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`wstring`), `/suggest` (`LocalizedText` `0xbd22`), and sender `FUN_14063b9f0` are `[code][table]`-proven.
