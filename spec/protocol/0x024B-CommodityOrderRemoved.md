---
opcode: 0x024B
name: CommodityOrderRemoved
direction: S2C
client_functions:
  read: FUN_14009aee0
  handler: world dispatcher inline case 0x1403f0c43 (-> FUN_1400ea3e0)
status: derived
date: 2026-11-18
---

# 0x024B CommodityOrderRemoved (S2C)

Notifies the owner that a posted `CommodityOrderRecord` was completely filled, expired, or canceled, firing `CommodityAuctionRemoved(eAuctionEventType, orderRemoved)`.

**Where in the flow:** in world (Level 12+ Commodities Exchange): server push after [0x0093 CancelCommodityOrder](0x0093-CancelCommodityOrder.md), full order fill, or expiration (`MarketplaceCommodity.lua` `OnCommodityAuctionRemoved`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | CommodityOrderRecord | `order` | removed `CommodityOrderRecord` (`+0x00..+0x37`, `FUN_140099bb0`, passed 2nd as `orderRemoved`) |
| 1 | 32 | u32 | `event_type` | `MarketplaceLib.AuctionEventType` (`+0x38`, passed 1st as `eAuctionEventType`: `0..2` post/bid/fill, `3` `Expire`, `4` `Cancel`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`CommodityOrderRecord` + `u32` via `FUN_14009aee0`), inline dispatcher `0x1403f0c43` (`CommodityAuctionRemoved` `"id"`), and `MarketplaceCommodity:OnCommodityAuctionRemoved(eAuctionEventType, orderRemoved)` are `[code][lua]`-proven.
