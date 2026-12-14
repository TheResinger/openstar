---
opcode: 0x0561
name: ItemAuctionExpired
direction: S2C
client_functions:
  read: FUN_14009b0e0
  handler: world dispatcher inline case 0x1403f0cf3 (-> FUN_1400ea3e0)
status: derived
date: 2026-11-18
---

# 0x0561 ItemAuctionExpired (S2C)

Notifies the seller that an `ItemAuctionRecord` expired without a winning buyer, firing `ItemAuctionExpired(aucCurr)`.

**Where in the flow:** in world (Level 12+ Item Auction House): live server push when an owned item auction reaches expiration.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemAuctionRecord | `auction` | expired `ItemAuctionRecord` (`+0x00..+0x6f`, `FUN_14009b0e0` -> `FUN_140099c90`, wrapped as `Game.ItemAuction`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`FUN_14009b0e0` -> `FUN_140099c90`) and inline dispatcher `0x1403f0cf3` (`ItemAuctionExpired` `"D"`, `0x140afc5e0`) are `[code][lua]`-proven.
