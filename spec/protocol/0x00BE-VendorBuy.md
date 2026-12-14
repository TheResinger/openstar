---
opcode: 0x00BE
name: VendorBuy
direction: C2S
client_functions:
  write: FUN_14007ec70
  size: FUN_14007d830
  sender: FUN_1403c2580 (Lua BuyItemFromVendor FUN_14050cd10)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x00BE VendorBuy (C2S)

Buys `count` purchase units of a stock entry from the currently open vendor `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — purchasing an item in the `Vendor` addon (`BuyItemFromVendor(idUnique, nCount)`) `[code][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `item_index` | vendor stock entry `index` (`+0x00`, Lua `idUnique`) from [0x090B VendorItemList](0x090B-VendorItems.md) `[code][lua]` |
| 1 | 32 | u32 | `count` | number of purchase units requested (`+0x04`, Lua `nCount`) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Sent only while the active interaction type is `0x31` (`Vendor`), the player is alive (`player + 0x250 == 0`), and no CC state has flag `0x04` set (`FUN_1403c2580`) `[code]`. The vendor unit is implicit from the active [0x07EA SetInteraction](0x07EA-SetInteraction.md) `[code]`.
- Expected server replies: [0x0111 ItemAdd](0x0111-ItemAdd.md) with `Item.CodeEnumItemUpdateReason.Vendor`, currency update, optional [0x090B VendorItemList](0x090B-VendorItems.md) stock update, or [0x0106 GenericError](0x0106-GenericError.md) / [0x0110 GenericErrorForUnit](0x0110-GenericErrorForUnit.md) on failure `[code][lua]`.

## Evidence

- Registry entry: opcode 190 (`struct_size = 8`, `size = FUN_14007d830`, `write = FUN_14007ec70`), from `FUN_14006c290` at `0x140071eb9` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071eb9`, `FUN_14007d830`, `FUN_14007ec70`, `FUN_1403c2580`, `FUN_14050cd10`) matched the fixed 64-bit (`32 + 32`) layout and vendor purchase preconditions field-for-field. Promoted `status` from `derived` to `verified`.
