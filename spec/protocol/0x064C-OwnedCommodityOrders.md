---
opcode: 0x064C
name: OwnedCommodityOrders
direction: S2C
client_functions:
  read: FUN_14009acf0
  handler: FUN_14042b610 (world dispatcher case 0x1403f0c09)
status: derived
date: 2026-11-18
---

# 0x064C OwnedCommodityOrders (S2C)

Delivers all active `CommodityOrderRecord` buy and sell orders owned by the local player, firing `OwnedCommodityOrders(arOrders)`.

**Where in the flow:** in world (Level 12+ Commodities Exchange): server response to [0x03EC RequestOwnedCommodityOrders](0x03EC-RequestOwnedCommodityOrders.md) (`MarketplaceCommodity.lua` `OnCommodityDataReceived`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of owned `CommodityOrderRecord` entries (`+0x00`, base cap `GameFormula` `1081` = `25`) |
| 1 | count x struct | CommodityOrderRecord[count] | `orders` | owned commodity buy/sell orders (`*(+0x08)`, `FUN_140099bb0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count` + `CommodityOrderRecord[count]` via `FUN_14009acf0`) and `FUN_14042b610` (`OwnedCommodityOrders` `"T"`) are `[code][lua][table]`-proven.
