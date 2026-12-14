---
opcode: 0x024C
name: CommodityInfoResults
direction: S2C
client_functions:
  read: FUN_14009ada0
  handler: FUN_14042a7b0 (world dispatcher case 0x1403f0bec)
status: derived
date: 2026-11-18
---

# 0x024C CommodityInfoResults (S2C)

Delivers commodity order-book summary statistics (`nBuyOrderCount`, `nSellOrderCount`, Top `1`/`10`/`50` buy & sell unit prices) and matching `CommodityOrderRecord[]` entries for an `Item2.tbl` ID, firing `CommodityInfoResults(nItemId, tStats, arOrders)`.

**Where in the flow:** in world (Level 12+ Commodities Exchange): server response to [0x03E6 RequestCommodityInfo](0x03E6-RequestCommodityInfo.md) (`MarketplaceCommodity.lua` `OnCommodityInfoResults`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `item_id` | `Item2.tbl` commodity item ID (`+0x00`, 1st arg `nItemId`) |
| 1 | 32 | u32 | `buy_order_count` | total open buy-order unit volume (`+0x04`, Lua `tStats.nBuyOrderCount`) |
| 2 | 24 bytes | u8[24] | `top_buy_prices_raw` | 24 raw bytes (`+0x08..+0x1f`, `FUN_140337160`) = `u64[3]` average/best buy prices in Credits for tier counts `{1, 10, 50}` (`0x140afc8c0`, Lua `tStats.arBuyOrderPrices[1..3].monPrice`) |
| 3 | 32 | u32 | `sell_order_count` | total open sell-order unit volume (`+0x20`, Lua `tStats.nSellOrderCount`) |
| 4 | 24 bytes | u8[24] | `top_sell_prices_raw` | 24 raw bytes (`+0x28..+0x3f`, `FUN_140337160`) = `u64[3]` average/best sell prices in Credits for tier counts `{1, 10, 50}` (`0x140afc8c0`, Lua `tStats.arSellOrderPrices[1..3].monPrice`) |
| 5 | 32 | u32 | `order_count` | number of `CommodityOrderRecord` entries (`+0x40`) |
| 6 | order_count x struct | CommodityOrderRecord[order_count] | `orders` | order-book / player orders (`*(+0x48)`, `FUN_140099bb0`, 3rd arg `arOrders`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`FUN_14009ada0`), tier constants `{1, 10, 50}` at `0x140afc8c0`, and `FUN_14042a7b0` (`CommodityInfoResults` `"iTT"`) are `[code][lua]`-proven.
