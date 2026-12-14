---
opcode: 0x018C
name: P2PTradeAcceptInvite
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_14074ae30 (P2PTrading.AcceptInvite)
status: derived
date: 2026-11-18
---

# 0x018C P2PTradeAcceptInvite (C2S)

Empty C2S request accepting a pending peer-to-peer trade invitation (`world + 0x6718`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+, or `GameFormula` `1330` = Level 15 on Hybrid realms): sent by `P2PTrading.AcceptInvite()` (`FUN_14074ae30`, `trading.lua`) after receiving [0x0193 P2PTradeInvite](0x0193-P2PTradeInvite.md). Server replies to both peers with [0x0196 P2PTradeResult](0x0196-P2PTradeResult.md) (`PlayerAcceptedInvite = 3`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`size FUN_140001b70`, `write FUN_140001ba0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits) and `P2PTrading.AcceptInvite` (`FUN_14074ae30`, `140b753d0`, verifying `world + 0x6718 != 0` and local player != initiator) are `[code][lua]`-proven.
