---
opcode: 0x00EC
name: DuelInitiate
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_140701120 (GameLib.InitiateDuel), FUN_14063e5e0 (/duel)
status: derived
date: 2026-11-18
---

# 0x00EC DuelInitiate (C2S)

Empty C2S request challenging the player's currently selected target to a duel. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+): sent by `GameLib.InitiateDuel()` (`FUN_140701120`) or `/duel` (`FUN_14063e5e0`, `LocalizedText` `0x69562`); server uses the player's server-tracked current target (`0x01AD` / unit target) and replies with [0x0896 DuelRequest](0x0896-DuelRequest.md) or [0x00EB DuelErrorNotify](0x00EB-DuelErrorNotify.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`size FUN_140001b70`, `write FUN_140001ba0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits), `GameLib.InitiateDuel` (`FUN_140701120`), and `/duel` (`0x69562`, `FUN_14063e5e0`) are `[code][lua][table]`-proven.
