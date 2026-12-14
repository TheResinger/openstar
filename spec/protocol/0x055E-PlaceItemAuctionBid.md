---
opcode: 0x055E
name: PlaceItemAuctionBid
direction: C2S
client_functions:
  write: FUN_140099e90
  size: FUN_140099e80
  sender: FUN_1406a0740 (ActionConfirmButton AuctionBuyOrder)
status: derived
date: 2026-11-18
---

# 0x055E PlaceItemAuctionBid (C2S)

Places a bid or buyout (`bid_amount == buyout_price`) on an Item Auction House listing (`ActionConfirmButton` `ItemAuctionBidSubmitted` / `BuyoutSubmitted`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 12+ Item Auction House): sent by `ActionConfirmButton` callback `FUN_1406a0740` (configured by `FUN_14051a130` for bid or buyout in `MarketplaceAuction.lua`). Server replies with [0x0560 ItemAuctionBidResult](0x0560-ItemAuctionBidResult.md) and notifies the seller/previous top bidder via [0x055F](0x055F-ItemAuctionBidPosted.md) / [0x0562](0x0562-ItemAuctionOutbid.md) / [0x0564](0x0564-ItemAuctionWon.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `item_id` | `Item2.tbl` item ID of the auction (`+0x00`, `auction->item_id`) |
| 1 | 64 | u64 | `auction_id` | target `ItemAuctionRecord.auction_id` (`+0x08`) |
| 2 | 64 | u64 | `bid_amount` | bid amount in Credits (`+0x10`; equals `auction->buyout_price` when executing an immediate buyout) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`18`-bit `item_id`, `u64 auction_id`, `u64 bid_amount`, fixed `146` bits = `0x92` via `FUN_140099e80` / `FUN_140099e90`) and `FUN_1406a0740` / `FUN_14051a130` are `[code][lua]`-proven.
