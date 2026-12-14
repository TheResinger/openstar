---
opcode: 0x03D4
name: FortunesSpendCoinRequest
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_14072a600 (via FUN_1400161d0 selector 19)
status: derived
date: 2026-11-18
---

# 0x03D4 FortunesSpendCoinRequest (C2S)

Empty C2S request that spends one Fortune Coin (`Mystic Shiny`) to start a new 3-card Madam Fay's Fortunes draw. Sent through `FUN_1400161d0`: `0x0244{0x038C{frame}}` with `0x038C` selector `19` (`0x13`).

**Where in the flow:** in world (Level 1+ Madam Fay's Fortunes): sent by `FUN_14072a600` when clicking the coin-insert button in Fortunes state `4` (moving to waiting state `5`); server responds with [0x03D1 FortunesSessionAndDrawResult](0x03D1-FortunesSessionAndDrawResult.md) (`status == 3`) or [0x03D0 FortunesErrorOrStatus](0x03D0-FortunesErrorOrStatus.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`size FUN_140001b70`, `write FUN_140001ba0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`0` bits) and sender `FUN_14072a600` (checking state `4`, transitioning to state `5`, and calling `FUN_1400161d0` selector `19`) are `[code]`-proven.
