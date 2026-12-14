---
opcode: 0x06DB
name: PostCommodityOrderResult
direction: S2C
client_functions:
  read: FUN_14009b140
  handler: FUN_14042b720 (world dispatcher case 0x1403f0c26)
status: derived
date: 2026-11-18
---

# 0x06DB PostCommodityOrderResult (S2C)

Delivers the server outcome of [0x06DA PostCommodityOrder](0x06DA-PostCommodityOrder.md), firing `PostCommodityOrderResult(eAuctionPostResult, orderSource, monActualCost)`.

**Where in the flow:** in world (Level 12+ Commodities Exchange): server reply to [0x06DA PostCommodityOrder](0x06DA-PostCommodityOrder.md) (`MarketplaceCommodity.lua` `OnPostCommodityOrderResult`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `result_code` | `MarketplaceLib.AuctionPostResult` (`+0x00`: `0` `Ok`, `19` `NotEnoughToFillQuantity`, `20` `NotEnoughCash`, `90` `CannotFillOrder`, `94` `TooManyOrders`, `95` `OrderTooBig`, `124` `CommodityDisabled`, etc.) |
| 1 | struct | CommodityOrderRecord | `order` | submitted/created `CommodityOrderRecord` (`+0x08..+0x3f`, `FUN_140099bb0`, 2nd arg `orderSource`) |
| 2 | 64 | u64 | `actual_cost` | actual total Credits paid/earned or listing fee (`+0x40`, wrapped as Credits `Game.Money` 3rd arg `nActualCost`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`8`-bit `result_code`, `CommodityOrderRecord`, `u64 actual_cost` via `FUN_14009b140`) and `FUN_14042b720` (`PostCommodityOrderResult` `"idm"`) are `[code][lua]`-proven.
