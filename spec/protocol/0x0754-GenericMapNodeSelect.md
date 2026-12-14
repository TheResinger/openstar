---
opcode: 0x0754
name: GenericMapNodeSelect
direction: C2S
client_functions:
  write: FUN_14007a610
  size: FUN_14007a600
  sender: FUN_14051cec0
status: derived
date: 2026-11-18
---

# 0x0754 GenericMapNodeSelect (C2S)

Sends the selected 14-bit `GenericMapNode.tbl` ID when the player clicks an interactive map node in a `GenericMap` UI control (opened by [0x0758 GenericMapShow](0x0758-GenericMapShow.md)). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+): sent by `FUN_14051cec0` when choosing a node on a `GenericMap` (such as shuttle/teleporter/map selection), firing window event `GenericMapNodeChosen`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `node_id` | `GenericMapNode.tbl` row ID (`+0x00`, `*(control + 0x10)`, nonzero; `maxid = 171`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14` bits) and sender `FUN_14051cec0` (`GenericMapNodeChosen`) are `[code][table]`-proven.
