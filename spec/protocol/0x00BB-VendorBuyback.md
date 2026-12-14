---
opcode: 0x00BB
name: VendorBuyback
direction: C2S
client_functions:
  write: FUN_14007d010
  size: FUN_14007d000
  sender: FUN_1403c2850 (Lua BuybackItemFromVendor FUN_14050ce20)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x00BB VendorBuyback (C2S)

Buys back an item previously sold to a vendor `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — clicking an entry in the vendor window's Buyback tab (`BuybackItemFromVendor(idUnique)`) `[code][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `buyback_id` | entry `buyback_id` (`+0x00`, Lua `idUnique`) from [0x00BA BuybackItemAdded](0x00BA-BuybackItemAdded.md) or [0x00BC BuybackItemList](0x00BC-BuybackItemList.md) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Requires open vendor interaction (`0x31`), player alive (`player + 0x250 == 0`), and no CC state with flag `0x04` (`FUN_1403c2850`) `[code]`.
- Expected server replies: [0x00BD BuybackItemRemoved](0x00BD-BuybackItemRemoved.md) for `buyback_id`, [0x0111 ItemAdd](0x0111-ItemAdd.md) with `Item.CodeEnumItemUpdateReason.Buyback`, and currency update `[code][lua]`.

## Evidence

- Registry entry: opcode 187 (`struct_size = 4`, `size = FUN_14007d000`, `write = FUN_14007d010`), from `FUN_14006c290` at `0x140071fdb` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071fdb`, `FUN_14007d000`, `FUN_14007d010`, `FUN_1403c2850`, `FUN_14050ce20`) matched the 32-bit `u32` layout and vendor buyback preconditions field-for-field. Promoted `status` from `derived` to `verified`.
