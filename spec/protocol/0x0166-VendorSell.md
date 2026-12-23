---
opcode: 0x0166
name: VendorSell
direction: C2S
client_functions:
  write: FUN_140088d90 (nested FUN_1400a8c80)
  size: FUN_140088d80
  sender: FUN_1403c2630 (Lua SellItemToVendor FUN_14050cd50, SellItemToVendorById FUN_14050cdb0)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x0166 VendorSell (C2S)

Sells `count` items from a container slot to the currently open vendor `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — selling an item at a vendor (`SellItemToVendor(nSlot, nCount)` or `SellItemToVendorById(idLocation, nCount)`) `[code][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemLocation | `item_location` | container and slot (`+0x00`, written via `FUN_1400a8c80`; `SellItemToVendor` sets `location = 1` with `slot = nSlot`, `SellItemToVendorById` unpacks `location = (id >> 8) & 0xFF` and `slot = id & 0xFF`) `[code]` |
| 1 | 32 | u32 | `count` | stack count to sell (`+0x08`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Sent only while the active interaction type is `0x31` (`Vendor`), the vendor unit exists, an item occupies `item_location`, and the NPC is a plain vendor (`Creature2` `+0x74`, `+0x148`, `+0x78` all `0`); if the NPC has a `ResourceConversionGroup.tbl` ID (`+0x70 != 0`), `FUN_1403c2630` forks to [0x00D7 ConvertResource](0x00D7-ConvertResource.md) instead `[code][table]`.
- Local refusals (`FUN_1403d3a60`, and `FUN_1403d6a10` for the item) fire `GenericError` locally without sending; the codes in order are in [bag-window.md](../rules/bag-window.md) §12 `[code]`.
- Expected server replies: [0x0148 ItemRemove](0x0148-ItemRemove.md) / stack update, currency update, and [0x00BA BuybackItemAdded](0x00BA-BuybackItemAdded.md) `[code][lua]`.

## Evidence

- Registry entry: opcode 358 (`struct_size = 12`, `size = FUN_140088d80`, `write = FUN_140088d90`), from `FUN_14006c290` at `0x140071f27` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071f27`, `FUN_140088d80`, `FUN_140088d90`, `FUN_1400a8c80`, `FUN_1403c2630`, `FUN_14050cd50`, `FUN_14050cdb0`) matched the 73-bit (`41 + 32`) layout and vendor/conversion fork field-for-field. Promoted `status` from `derived` to `verified`.
