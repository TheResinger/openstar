---
opcode: 0x00BA
name: BuybackItemAdded
direction: S2C
client_functions:
  read: FUN_14008e3e0
  dispatcher: 0x1403ed268
  handler: FUN_1403b8790
  uses: FUN_1403b8a60 (builds 0x100-byte entry in world+0x6330), FUN_14065b2b0 (Lua Unit.GetBuybackItems)
status: derived
date: 2026-11-19
---

# 0x00BA BuybackItemAdded (S2C)

Adds one sold item entry to the local player's vendor buyback list `[code]`.

**Where in the flow:** in world — sent after the player sells an item to a vendor ([0x0166 VendorSell](0x0166-VendorSell.md) / [0x0167 VendorSellJunk](0x0167-VendorSellJunk.md)) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | VendorBuybackItem | `item` | buyback item entry (`FUN_14008e3e0`; see `VendorBuybackItem` in `_STRUCTS.md`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1403b8790` appends a `0x100`-byte entry to `world + 0x6330` via `FUN_1403b8a60` and fires Apollo event `BuybackItemsUpdated` (`0x1403b88a9`, no arguments); the `Vendor` addon re-reads `unit:GetBuybackItems()` (`FUN_14065b2b0`) `[code][lua]`.
- Fails silently (no event) when `item.item_id` is not found in `Item2.tbl` `[code]`.

## Evidence

- Registry entry: opcode 186 (`struct_size = 136`, `read = FUN_14008e3e0`), from `FUN_14006c290` at `0x1400720b7` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400720b7`, `FUN_14008e3e0`, `FUN_1403ec6a0` at `0x1403ed268`, `FUN_1403b8790`, `FUN_1403b8a60`) matched `VendorBuybackItem` wire bit widths and `BuybackItemsUpdated` handling field-for-field. Kept `status: derived` because nested `VendorBuybackItem` (`_STRUCTS.md`) retains unresolved instance subfields (`unknown_*`) `[unproven]`.
