---
opcode: 0x0094
name: CancelItemAuction
direction: C2S
client_functions:
  write: FUN_14009ab70
  size: FUN_140084d40
  sender: FUN_1406a20c0 (ItemAuction:Cancel)
status: derived
date: 2026-11-18
---

# 0x0094 CancelItemAuction (C2S)

Cancels an unbid Item Auction House listing owned by the local character (`ItemAuction:Cancel`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 12+ Item Auction House): sent by `ItemAuction:Cancel()` (`FUN_1406a20c0`, `MarketplaceAuction.lua`) after checking `owner_character_id == local_character_id` and `current_bid == 0`. Server replies with [0x0565 ItemAuctionCancelResult](0x0565-ItemAuctionCancelResult.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `item_id` | `Item2.tbl` item ID (`+0x00`, `auction->item_id`) |
| 1 | 64 | u64 | `auction_id` | `ItemAuctionRecord.auction_id` to cancel (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`18`-bit `item_id` + `u64 auction_id`, fixed `82` bits = `0x52` via `FUN_140084d40` / `FUN_14009ab70`) and `ItemAuction:Cancel` (`FUN_1406a20c0`) are `[code][lua]`-proven.
