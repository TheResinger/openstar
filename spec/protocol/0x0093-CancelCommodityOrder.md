---
opcode: 0x0093
name: CancelCommodityOrder
direction: C2S
client_functions:
  write: FUN_14009a020
  size: FUN_14009a010
  sender: FUN_1406a1270 (CommodityOrder:Cancel)
status: derived
date: 2026-11-18
---

# 0x0093 CancelCommodityOrder (C2S)

Cancels an active posted buy or sell order on the Commodities Exchange (`CommodityOrder:Cancel`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 12+ Commodities Exchange): sent by `CommodityOrder:Cancel()` (`FUN_1406a1270`, `MarketplaceCommodity.lua`) when `order_id != 0`. Server replies with [0x024B CommodityOrderRemoved](0x024B-CommodityOrderRemoved.md) (`AuctionEventType.Cancel = 4`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `order_id` | active `CommodityOrderRecord.order_id` (`+0x00`, must be nonzero) |
| 1 | 18 | bits | `item_id` | `Item2.tbl` commodity item ID (`+0x08`) |
| 2 | 1 | bool | `is_buy` | `1` for buy order, `0` for sell order (`+0x0c`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64 order_id`, `18`-bit `item_id`, `bool is_buy`, fixed `83` bits = `0x53` via `FUN_14009a010` / `FUN_14009a020`) and `CommodityOrder:Cancel` (`FUN_1406a1270`) are `[code][lua]`-proven.
