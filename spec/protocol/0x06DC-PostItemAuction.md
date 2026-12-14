---
opcode: 0x06DC
name: PostItemAuction
direction: C2S
client_functions:
  write: FUN_140088e60
  size: FUN_14007cf70
  sender: FUN_140519a00 (ActionConfirmButton ItemAuctionSellOrderSubmitted, configured by FUN_140519ec0)
status: derived
date: 2026-11-18
---

# 0x06DC PostItemAuction (C2S)

Lists an inventory item (`item_guid`) for sale on the Item Auction House with `min_bid` and optional `buyout_price` (`ActionConfirmButton` `ItemAuctionSellOrderSubmitted`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 12+ Item Auction House): configured on `ActionConfirmButton` by `FUN_140519ec0` (`Game.ItemData`, `monBid`, `monBuyout`) and sent on click by `FUN_140519a00` (`MarketplaceAuction.lua`). Server replies with [0x06DD PostItemAuctionResult](0x06DD-PostItemAuctionResult.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | 64-bit inventory item instance GUID (`+0x00`, verified in `world + 0xa0` via `FUN_1403acbb0`) |
| 1 | 64 | u64 | `min_bid` | starting minimum bid in Credits (`+0x08`, `>= 1`) |
| 2 | 64 | u64 | `buyout_price` | optional buyout price in Credits (`+0x10`; `0` for bid-only, else `>= min_bid`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64 item_guid`, `u64 min_bid`, `u64 buyout_price`, fixed `192` bits = `0xc0` via `FUN_14007cf70` / `FUN_140088e60`) and `FUN_140519ec0` / `FUN_140519a00` (`ItemAuctionSellOrderSubmitted`) are `[code][lua]`-proven.
