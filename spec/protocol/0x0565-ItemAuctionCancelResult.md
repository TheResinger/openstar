---
opcode: 0x0565
name: ItemAuctionCancelResult
direction: S2C
client_functions:
  read: FUN_14009b0f0
  handler: world dispatcher inline case 0x1403f0d1f (-> FUN_1400ea3e0)
status: derived
date: 2026-11-18
---

# 0x0565 ItemAuctionCancelResult (S2C)

Delivers the server outcome of [0x0094 CancelItemAuction](0x0094-CancelItemAuction.md), firing `ItemCancelResult(eAuctionPostResult, aucCurr)`.

**Where in the flow:** in world (Level 12+ Item Auction House): server reply to [0x0094 CancelItemAuction](0x0094-CancelItemAuction.md) (`MarketplaceAuction.lua` `ItemCancelResult`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemAuctionRecord | `auction` | target `ItemAuctionRecord` (`+0x00..+0x6f`, `FUN_140099c90`, passed 2nd as `aucCurr`; note `auction` precedes `result_code` on the wire, opposite `0x0560`/`0x06DD`) |
| 1 | 8 | u8 | `result_code` | `MarketplaceLib.AuctionPostResult` (`+0x70`, passed 1st as `eAuctionPostResult`: `0` `Ok`, `100` `AlreadyHasBid`, etc.) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`ItemAuctionRecord` followed by `8`-bit `result_code` via `FUN_14009b0f0`) and inline dispatcher `0x1403f0d1f` (`ItemCancelResult` `"iD"`, `0x140afc6a8`) are `[code][lua]`-proven.
