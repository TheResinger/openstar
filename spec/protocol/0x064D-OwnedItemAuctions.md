---
opcode: 0x064D
name: OwnedItemAuctions
direction: S2C
client_functions:
  read: FUN_14009af30
  handler: FUN_14042b770 (world dispatcher case 0x1403f0c8d)
status: derived
date: 2026-11-18
---

# 0x064D OwnedItemAuctions (S2C)

Delivers all active `ItemAuctionRecord` listings posted by or bid on by the local player, firing `OwnedItemAuctions(arAuctions)`.

**Where in the flow:** in world (Level 12+ Item Auction House): server response to [0x03ED RequestOwnedItemAuctions](0x03ED-RequestOwnedItemAuctions.md) (`MarketplaceAuction.lua` `OnOwnedItemAuctions`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `ItemAuctionRecord` entries (`+0x00`) |
| 1 | count x struct | ItemAuctionRecord[count] | `auctions` | owned/bid item auctions (`*(+0x08)`, `FUN_140099c90`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count` + `ItemAuctionRecord[count]` via `FUN_14009af30`) and `FUN_14042b770` (`OwnedItemAuctions` `"T"`) are `[code][lua]`-proven.
