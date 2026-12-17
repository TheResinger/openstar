---
opcode: 0x07DC
name: RequestItemAuctions
direction: C2S
client_functions:
  write: FUN_14009a7d0
  size: FUN_14009a710
  sender: FUN_14075fd90 (via RequestItemAuctionsByFamily FUN_140760340, ByCategory FUN_1407603a0, ByType FUN_140760400, ByItems FUN_140760460)
status: derived
date: 2026-11-18
---

# 0x07DC RequestItemAuctions (C2S)

Queries the Item Auction House by item family, category, type, or explicit `Item2.tbl` ID list, with up to 6 `AuctionSearchFilter` predicates, sort mode, and 0-based page index. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 12+ Item Auction House): sent by `MarketplaceLib.RequestItemAuctionsByFamily` (`FUN_140760340`), `RequestItemAuctionsByCategory` (`FUN_1407603a0`), `RequestItemAuctionsByType` (`FUN_140760400`), or `RequestItemAuctionsByItems` (`FUN_140760460`) via `FUN_14075fd90` (`MarketplaceAuction.lua`). Server replies with [0x0563 ItemAuctionSearchResults](0x0563-ItemAuctionSearchResults.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `family_id` | `ItemFamily.tbl` ID when called via `RequestItemAuctionsByFamily`, else `0` (`+0x00`) |
| 1 | 14 | bits | `category_id` | `ItemCategory.tbl` ID when called via `RequestItemAuctionsByCategory`, else `0` (`+0x04`) |
| 2 | 14 | bits | `type_id` | `ItemType.tbl` ID when called via `RequestItemAuctionsByType`, else `0` (`+0x08`) |
| 3 | 32 | u32 | `item_id_count` | number of `Item2.tbl` IDs in `item_ids` when called via `RequestItemAuctionsByItems` (`+0x0c`, `0..kAuctionSearchMaxIds` = `10`) |
| 4 | item_id_count x 32 | u32[item_id_count] | `item_ids` | raw `item_id_count * 4` byte array of `Item2.tbl` IDs (`*(+0x10)`, `FUN_1403360d0`) |
| 5 | 32 | u32 | `filter_count` | number of `AuctionSearchFilter` entries (`+0x18`, `0..kAuctionSearchMaxFilters` = `6`) |
| 6 | filter_count x struct | AuctionSearchFilter[filter_count] | `filters` | typed search filter predicates (`*(+0x20)`, `FUN_14009a620`) |
| 7 | 32 | u32 | `search_flags` | search option bitmask (`+0x28`): bit `0` (`0x01`) = `bReverseSort` (Lua arg 4); bit `1` (`0x02`) = optional Lua bool arg 6; bit `2` (`0x04`) = optional Lua bool arg 7 |
| 8 | 3 | bits | `sort_type` | `MarketplaceLib.AuctionSort` (`+0x2c`, Lua arg 3: `0` `MinBid`, `1` `Buyout`, `2` `TimeLeft`, `3` `Property`) |
| 9 | 8 | u8 | `sort_property` | unit/item stat property ID (`+0x30`, `0..0xC4`, written via 8-bit `FUN_1400a7480`; required when `sort_type == 3`, else `0`) |
| 10 | 32 | u32 | `page` | 0-based result page index (`+0x34`, Lua arg 2 `nPage`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`FUN_14009a710` / `FUN_14009a7d0`), all 7 `AuctionSearchFilter` union arms (`FUN_14075f140` / `FUN_14009a620`), `AuctionSort` (`0..3`), and all four `MarketplaceLib.RequestItemAuctionsBy*` entry points (`FUN_140760340..140760460` -> `FUN_14075fd90`) are `[code][lua]`-proven.
- Senders' own checks: `ByFamily` / `ByCategory` / `ByType` read their id with `FUN_140056d60` and send nothing for 0; `ByItems` takes up to 10 ids, each of which must name an `Item2` record (`FUN_1400b5df0`) that the auctionable tree `DAT_140c65bc0` accepts (its vtable `+8`, `0x1406198c0`: the same test as `FUN_14041fb40`), else "invalid item id: %d".
- Exact server semantics of `search_flags` bits `1` (`0x02`, Lua arg 6) and `2` (`0x04`, Lua arg 7) are `[inferred]` because stock `MarketplaceAuction.lua` always passes `nil, nil` for args 6 and 7.
