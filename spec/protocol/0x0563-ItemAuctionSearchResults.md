---
opcode: 0x0563
name: ItemAuctionSearchResults
direction: S2C
client_functions:
  read: FUN_14009aff0
  handler: FUN_14042b880 (world dispatcher case 0x1403f0caa)
status: derived
date: 2026-11-18
---

# 0x0563 ItemAuctionSearchResults (S2C)

Delivers one page of `ItemAuctionRecord` search hits for [0x07DC RequestItemAuctions](0x07DC-RequestItemAuctions.md), firing `ItemAuctionSearchResults(nPage, nTotalResults, arAuctions)`.

**Where in the flow:** in world (Level 12+ Item Auction House): server response to [0x07DC RequestItemAuctions](0x07DC-RequestItemAuctions.md) (`MarketplaceAuction.lua` `OnItemAuctionSearchResults`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `total_results` | total matching auctions across all pages (`+0x00`, passed **2nd** as `nTotalResults` to `ItemAuctionSearchResults`) |
| 1 | 32 | u32 | `page` | 0-based page index (`+0x04`, passed **1st** as `nPage` to `ItemAuctionSearchResults`) |
| 2 | 32 | u32 | `count` | number of `ItemAuctionRecord` entries on this page (`+0x08`, up to `kAuctionSearchPageSize = 60` / `kAuctionSearchMaxResults = 50`) |
| 3 | count x struct | ItemAuctionRecord[count] | `auctions` | matching auction records (`*(+0x10)`, `FUN_140099c90`, passed 3rd as `arAuctions`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 total_results`, `u32 page`, `u32 count`, `ItemAuctionRecord[count]` via `FUN_14009aff0`) and `FUN_14042b880` swapping wire fields 0 and 1 into `(nPage, nTotalResults, arAuctions)` (`"iiT"`) are `[code][lua]`-proven.
