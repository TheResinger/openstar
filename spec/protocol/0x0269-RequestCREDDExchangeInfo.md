---
opcode: 0x0269
name: RequestCREDDExchangeInfo
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_1407123c0 (CREDDExchangeLib.RequestExchangeInfo)
status: derived
date: 2026-11-18
---

# 0x0269 RequestCREDDExchangeInfo (C2S)

Empty C2S request querying current C.R.E.D.D. Exchange market prices and the player's active C.R.E.D.D. orders (`CREDDExchangeLib.RequestExchangeInfo`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 12+ CREDD Exchange): sent by `CREDDExchangeLib.RequestExchangeInfo()` (`FUN_1407123c0`, `MarketplaceCREDD.lua`) when opening or refreshing the CREDD Exchange window (blocked if `*(int *)(DAT_140c635f0 + 0x1708) != 0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`size FUN_140001b70`, `write FUN_140001ba0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- 0-bit wire layout (`FUN_140001b70` / `FUN_140001ba0`) and `CREDDExchangeLib.RequestExchangeInfo` (`FUN_1407123c0` via `FUN_1403f4900` selector `3`) are `[code][lua]`-proven.
