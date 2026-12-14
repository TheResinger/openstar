---
opcode: 0x00E4
name: TargetPlayerResurrectCast
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_140397ce0
status: derived
date: 2026-11-18
---

# 0x00E4 TargetPlayerResurrectCast (C2S)

Empty C2S request that asks the server to begin the local player's out-of-combat/class resurrect interaction on a dead player target (`*(target + 0x250) != 0`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+): sent by `FUN_140397ce0` when interacting with or casting revive on a dead friendly player.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`FUN_140001b70` / `FUN_140001ba0`; uses server-tracked current target or interact unit) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits) and dead-player target check (`*(target + 0x250) != 0`) in `FUN_140397ce0` are `[code]`-proven.
