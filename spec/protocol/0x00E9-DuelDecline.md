---
opcode: 0x00E9
name: DuelDecline
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_140701180 (GameLib.DeclineDuel)
status: derived
date: 2026-11-18
---

# 0x00E9 DuelDecline (C2S)

Empty C2S request declining a pending duel challenge (`duel_state == WaitingToAccept`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+): sent by `GameLib.DeclineDuel()` (`FUN_140701180`, `Duel.lua`) after receiving [0x0896 DuelRequest](0x0896-DuelRequest.md). Server replies with [0x0894 DuelFinished](0x0894-DuelFinished.md) (`reason = 4` Declined).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`size FUN_140001b70`, `write FUN_140001ba0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits) and `GameLib.DeclineDuel` (`FUN_140701180`, `140b73060`, requiring `*(world + 0x6ee4) == 1`) are `[code][lua]`-proven.
