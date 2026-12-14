---
opcode: 0x018F
name: P2PTradeCancel
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_14074bb60 (P2PTrading.CancelTrade), FUN_1403988d0, FUN_1403a6590, FUN_1404d8a90
status: derived
date: 2026-11-18
---

# 0x018F P2PTradeCancel (C2S)

Empty C2S request that cancels the local player's active peer-to-peer trade session (`world + 0x6718`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+): sent explicitly by `P2PTrading.CancelTrade()` (`FUN_14074bb60`) and automatically when starting a local spell cast (`FUN_1403988d0`), moving out of trade partner range (`FUN_1403a6590`), or pressing Escape (`FUN_1404d8a90`) while `world + 0x6718 != 0`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`size FUN_140001b70`, `write FUN_140001ba0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits), `P2PTrading.CancelTrade` Lua binding (`140b75460` -> `FUN_14074bb60`), and all three automatic `world + 0x6718` cancellation sites are `[code][lua]`-proven ( noting `0x018F` is non-Path).
