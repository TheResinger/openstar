---
opcode: 0x06DD
name: PostItemAuctionResult
direction: S2C
client_functions:
  read: FUN_14009b1a0
  handler: world dispatcher inline case 0x1403f0d36 (-> FUN_1400ea3e0)
status: derived
date: 2026-11-18
---

# 0x06DD PostItemAuctionResult (S2C)

Delivers the server outcome of [0x06DC PostItemAuction](0x06DC-PostItemAuction.md), firing `PostItemAuctionResult(eAuctionPostResult, aucCurr)`.

**Where in the flow:** in world (Level 12+ Item Auction House): server reply to [0x06DC PostItemAuction](0x06DC-PostItemAuction.md) (`MarketplaceAuction.lua` `OnPostItemAuctionResult`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `result_code` | `MarketplaceLib.AuctionPostResult` (`+0x00`: `0` `Ok`, `5` `DbFailure`, `6` `Item_BadId`, `20` `NotEnoughCash`, `94` `TooManyOrders`, `123` `ItemAuctionDisabled`, etc.) |
| 1 | struct | ItemAuctionRecord | `auction` | newly created `ItemAuctionRecord` (`+0x08..+0x77`, `FUN_140099c90`, 2nd arg `aucCurr`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`8`-bit `result_code` + `ItemAuctionRecord` via `FUN_14009b1a0`) and inline dispatcher `0x1403f0d36` (`PostItemAuctionResult` `"iD"`, `0x140afc648`) are `[code][lua]`-proven.
