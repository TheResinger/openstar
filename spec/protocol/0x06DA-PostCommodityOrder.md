---
opcode: 0x06DA
name: PostCommodityOrder
direction: C2S
client_functions:
  write: FUN_140099e70
  size: FUN_140099e60
  sender: FUN_1406a0570 (ActionConfirmButton SubmitCommodityOrder)
status: derived
date: 2026-11-18
---

# 0x06DA PostCommodityOrder (C2S)

Submits a new buy or sell `CommodityOrderRecord` (Buy Now, Sell Now, Buy Order, or Sell Order) to the Commodities Exchange. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 12+ Commodities Exchange): sent by `ActionConfirmButton` callback `FUN_1406a0570` (`MarketplaceCommodity.lua`), which sends `0x06DA` (`order_id = 0`, `list_time_filetime = 0`, `expiration_filetime = 0`) and fires UI event `MarketplaceCommoditiesSubmitted`. Server replies with [0x06DB PostCommodityOrderResult](0x06DB-PostCommodityOrderResult.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | CommodityOrderRecord | `order` | new commodity order (`+0x00..+0x37`, `FUN_140099e70` -> `FUN_140099940`; `order_id = 0` on submit) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`CommodityOrderRecord`, fixed `372` bits = `0x174` via `FUN_140099e60` / `FUN_140099e70` -> `FUN_140099940`) and `FUN_1406a0570` (`MarketplaceCommoditiesSubmitted`) are `[code][lua]`-proven.
