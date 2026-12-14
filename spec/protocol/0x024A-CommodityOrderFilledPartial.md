---
opcode: 0x024A
name: CommodityOrderFilledPartial
direction: S2C
client_functions:
  read: FUN_14009aee0
  handler: world dispatcher inline case 0x1403f0c74 (-> FUN_1400ea3e0)
status: derived
date: 2026-11-18
---

# 0x024A CommodityOrderFilledPartial (S2C)

Notifies the owner that a posted `CommodityOrderRecord` has been partially filled, firing `CommodityAuctionFilledPartial(order, nFilledCount)`.

**Where in the flow:** in world (Level 12+ Commodities Exchange): server push when a matching counter-order partially fills an open limit order.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | CommodityOrderRecord | `order` | updated `CommodityOrderRecord` (`+0x00..+0x37`, `FUN_140099bb0`, wrapped as `Game.CommodityOrder`) |
| 1 | 32 | u32 | `filled_count` | quantity filled in this match (`+0x38`, 2nd arg `nFilledCount` to `CommodityAuctionFilledPartial`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`CommodityOrderRecord` + `u32` via `FUN_14009aee0`) and inline dispatcher `0x1403f0c74` (`CommodityAuctionFilledPartial` `"di"`, `0x140afc6c8`) are `[code][lua]`-proven.
