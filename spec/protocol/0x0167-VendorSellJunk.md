---
opcode: 0x0167
name: VendorSellJunk
direction: C2S
client_functions:
  write: FUN_140001ba0 (no fields)
  size: FUN_140001b70
  sender: FUN_14050ce40 (Lua SellJunkToVendor)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x0167 VendorSellJunk (C2S)

Requests selling all junk-category inventory items (`Item.CodeEnumItem2Category.Junk`) to the currently open vendor `[code][lua]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — the `Vendor` addon's Sell Junk button or auto-sell-junk option (`SellJunkToVendor()`) `[code][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | no payload; `FUN_140001ba0` only checks that the message pointer is non-null `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Sent only while the active interaction type is `0x31` (`Vendor`) and the vendor unit exists (`FUN_14050ce40`) `[code]`.
- Expected server replies: [0x0148 ItemRemove](0x0148-ItemRemove.md) per junk item sold, currency update, and buyback updates ([0x00BA](0x00BA-BuybackItemAdded.md) / [0x00BC](0x00BC-BuybackItemList.md)) `[code][lua]`.

## Evidence

- Registry entry: opcode 359 (`struct_size = 1`, `size = FUN_140001b70`, `write = FUN_140001ba0`), from `FUN_14006c290` at `0x140071f89` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071f89`, `FUN_140001b70`, `FUN_140001ba0`, `FUN_14050ce40`) matched the 0-bit empty layout and `SellJunkToVendor` vendor-interaction guard field-for-field. Promoted `status` from `derived` to `verified`.
