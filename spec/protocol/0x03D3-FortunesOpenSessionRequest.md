---
opcode: 0x03D3
name: FortunesOpenSessionRequest
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_1404d6290 (OpenFortunes, via FUN_1400161d0 selector 19)
status: derived
date: 2026-11-18
---

# 0x03D3 FortunesOpenSessionRequest (C2S)

Empty C2S request sent on the account/storefront channel (`0x038C` selector `19`) to open Madam Fay's Fortunes and fetch the current session state and loot pool. Sent through `FUN_1400161d0`: `0x0244{0x038C{frame}}` with `0x038C` selector `19` (`0x13`).

**Where in the flow:** in world (Level 1+ Madam Fay's Fortunes): sent by `FUN_1404d6290` (`OpenFortunes`) alongside [0x0793 OpenFortunesWorldNotify](0x0793-OpenFortunesWorldNotify.md); server replies with [0x03D1 FortunesSessionAndDrawResult](0x03D1-FortunesSessionAndDrawResult.md) and [0x03D2 FortunesLootPoolSnapshot](0x03D2-FortunesLootPoolSnapshot.md) (or [0x03D0 FortunesErrorOrStatus](0x03D0-FortunesErrorOrStatus.md)).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`size FUN_140001b70`, `write FUN_140001ba0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`0` bits) and sender `FUN_1404d6290` (`FUN_1400161d0` selector `19`) are `[code][lua]`-proven.
