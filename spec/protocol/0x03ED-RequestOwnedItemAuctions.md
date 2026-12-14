---
opcode: 0x03ED
name: RequestOwnedItemAuctions
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_1407607f0 (MarketplaceLib.RequestOwnedItemAuctions)
status: derived
date: 2026-11-18
---

# 0x03ED RequestOwnedItemAuctions (C2S)

Empty C2S request for all active Item Auction House listings and bids involving the local player (`MarketplaceLib.RequestOwnedItemAuctions`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 12+ Item Auction House): sent by `MarketplaceLib.RequestOwnedItemAuctions()` (`FUN_1407607f0`, `MarketplaceAuction.lua`). Server replies with [0x064D OwnedItemAuctions](0x064D-OwnedItemAuctions.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`size FUN_140001b70`, `write FUN_140001ba0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- 0-bit wire layout (`FUN_140001b70` / `FUN_140001ba0`) and `MarketplaceLib.RequestOwnedItemAuctions` (`FUN_1407607f0` via `FUN_1403f4900` selector `3`) are `[code][lua]`-proven.
