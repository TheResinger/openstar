---
opcode: 0x03E6
name: RequestCommodityInfo
direction: C2S
client_functions:
  write: FUN_140085420
  size: FUN_140085410
  sender: FUN_14075f0d0 (MarketplaceLib.RequestCommodityInfo)
status: derived
date: 2026-11-18
---

# 0x03E6 RequestCommodityInfo (C2S)

Requests order-book prices and listings ([0x024C CommodityInfoResults](0x024C-CommodityInfoResults.md)) for a single `Item2.tbl` commodity ID (`MarketplaceLib.RequestCommodityInfo`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 12+ Commodities Exchange): sent by `MarketplaceLib.RequestCommodityInfo(nItemId)` (`FUN_14075f0d0`, `MarketplaceCommodity.lua`). Server replies with [0x024C CommodityInfoResults](0x024C-CommodityInfoResults.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `item_id` | `Item2.tbl` commodity item ID (`+0x00`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`18`-bit `item_id` via `FUN_140085410` / `FUN_140085420`) and `MarketplaceLib.RequestCommodityInfo` (`FUN_14075f0d0` via `FUN_1403f4900` selector `3`) are `[code][lua]`-proven.
