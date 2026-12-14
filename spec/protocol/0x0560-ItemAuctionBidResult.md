---
opcode: 0x0560
name: ItemAuctionBidResult
direction: S2C
client_functions:
  read: FUN_14009b1a0
  handler: world dispatcher inline case 0x1403f0d55 (-> FUN_1400ea3e0)
status: derived
date: 2026-11-18
---

# 0x0560 ItemAuctionBidResult (S2C)

Delivers the server outcome of [0x055E PlaceItemAuctionBid](0x055E-PlaceItemAuctionBid.md), firing `ItemAuctionBidResult(eAuctionPostResult, aucCurr)`.

**Where in the flow:** in world (Level 12+ Item Auction House): server reply to [0x055E PlaceItemAuctionBid](0x055E-PlaceItemAuctionBid.md) (`MarketplaceAuction.lua` `OnItemAuctionBidResult`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `result_code` | `MarketplaceLib.AuctionPostResult` (`+0x00`: `0` `Ok`, `5` `DbFailure`, `6` `Item_BadId`, `19` `NotEnoughToFillQuantity`, `20` `NotEnoughCash`, `89` `NotReady`, `90` `CannotFillOrder`, `94` `TooManyOrders`, `95` `OrderTooBig`, `96` `NotFound`, `97` `BidTooLow`, `98` `OwnItem`, `99` `BidTooHigh`, `100` `AlreadyHasBid`, `123` `ItemAuctionDisabled`, `146` `TooManyBids`) |
| 1 | struct | ItemAuctionRecord | `auction` | target `ItemAuctionRecord` (`+0x08..+0x77`, `FUN_140099c90`, 2nd arg `aucCurr`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`8`-bit `result_code` + `ItemAuctionRecord` via `FUN_14009b1a0`), `MarketplaceLib.AuctionPostResult` enum values (`FUN_140761170`), and inline dispatcher `0x1403f0d55` (`ItemAuctionBidResult` `"iD"`) are `[code][lua]`-proven.
