---
opcode: 0x00EA
name: DuelForfeit
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_1407011b0 (GameLib.ForfeitDuel), FUN_14063e610 (/forfeit, /surrender, /yield)
status: derived
date: 2026-11-18
---

# 0x00EA DuelForfeit (C2S)

Empty C2S request forfeiting an active duel (`duel_state == Dueling`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (active duel): sent by `GameLib.ForfeitDuel()` (`FUN_1407011b0`) or slash commands `/forfeit` (`0x69566`), `/surrender` (`0x69563`), `/yield` (`0x69564`) (`FUN_14063e610`). Server broadcasts [0x0894 DuelFinished](0x0894-DuelFinished.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`size FUN_140001b70`, `write FUN_140001ba0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits), `GameLib.ForfeitDuel` (`FUN_1407011b0`, requiring `*(world + 0x6ee4) == 3` `Dueling`), and `/forfeit`/`/surrender`/`/yield` (`FUN_14063e610`) are `[code][lua][table]`-proven.
