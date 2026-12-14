---
opcode: 0x03EC
name: RequestOwnedCommodityOrders
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_14075f110 (MarketplaceLib.RequestOwnedCommodityOrders)
status: derived
date: 2026-11-18
---

# 0x03EC RequestOwnedCommodityOrders (C2S)

Empty C2S request for all active Commodities Exchange orders owned by the local player (`MarketplaceLib.RequestOwnedCommodityOrders`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 12+ Commodities Exchange): sent by `MarketplaceLib.RequestOwnedCommodityOrders()` (`FUN_14075f110`, `MarketplaceCommodity.lua`). Server replies with [0x064C OwnedCommodityOrders](0x064C-OwnedCommodityOrders.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`size FUN_140001b70`, `write FUN_140001ba0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- 0-bit wire layout (`FUN_140001b70` / `FUN_140001ba0`) and `MarketplaceLib.RequestOwnedCommodityOrders` (`FUN_14075f110` via `FUN_1403f4900` selector `3`) are `[code][lua]`-proven.
