---
opcode: 0x090B
name: VendorItems
direction: S2C
client_functions:
  read: FUN_140097ca0 (nested FUN_140097ae0)
  handler: FUN_1403db9a0 (world dispatcher case 0x1403ed76b)
  uses: FUN_14047aba0, FUN_14047b160, FUN_14047b500, Lua Unit:GetVendorItems FUN_14065a560, Unit:GetVendorGroups FUN_14065a310, FUN_140659eb0
status: derived
date: 2026-11-19
---

# 0x090B VendorItems (S2C)

Delivers a vendor's categories, stock entries, buy/sell price multipliers, and window-open / incremental-update flags. Answers C2S [0x07EA SetInteraction](0x07EA-SetInteraction.md) (`type = 0x31`) and pushes limited-stock updates after purchases `[code][lua]`.

**Where in the flow:** in world: opens the vendor window and updates stock while interacting with `world+0x6640` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | vendor unit ID (`+0x00`); ignored unless equal to the active interaction unit `world+0x6640` `[code]` |
| 1 | 32 | u32 | `category_count` | number of `VendorCategory` records (`+0x04`) `[code]` |
| 2 | category_count x struct | VendorCategory[category_count] | `categories` | replaces `unit+0x36c0` (`Unit:GetVendorGroups`) when non-empty (`+0x08`; see [VendorCategory](_STRUCTS.md#vendorcategory)) `[code][lua]` |
| 3 | 32 | u32 | `item_count` | number of `VendorItem` records (`+0x10`) `[code]` |
| 4 | item_count x struct | VendorItem[item_count] | `items` | vendor stock entries (`+0x18`, `Unit:GetVendorItems`; see [VendorItem](_STRUCTS.md#vendoritem)) `[code][lua]` |
| 5 | 32 | f32 | `buy_price_multiplier` | stored at `unit+0x36dc` (`+0x20`, default `1.0`), scaling currency-type-`1` buy prices (`Item:GetBuyPrice`) `[code][lua]` |
| 6 | 32 | f32 | `sell_price_multiplier` | stored at `unit+0x36e0` (`+0x24`, default `1.0`), scaling currency-type-`1` sell prices (`Item:GetSellPrice`) `[code][lua]` |
| 7 | 1 | bool | `open_window` | `1` fires `InvokeVendorWindow(unit)` (`+0x28`, unless `cancel_open == 1`) `[code][lua]` |
| 8 | 1 | bool | `full_list` | `1` replaces the full stock list (`+0x2c`); `0` with `open_window == 0` and `item_count == 1` updates/adds/removes that single item by `VendorItem.index` (`FUN_14047b160`) `[code]` |
| 9 | 1 | bool | `cancel_open` | checked when `open_window == 1` (`+0x30`): when `1`, aborts opening and closes the interaction via `FUN_1403a71f0(world, 0, 0x65, 1)` (`CloseVendorWindow` + C2S `0x07EA` `{0, 0x65}`) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit float primitive; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- Sequence: `InvokeVendorWindow` (when `open_window == 1 && cancel_open == 0`), multipliers stored, `items` applied (`FUN_14047aba0` / `FUN_14047b160`), `categories` applied (`FUN_14047b500`), then `VendorItemsUpdated()` `[code][lua]`.
- Single-item update (`full_list == 0 && open_window == 0 && item_count == 1`): removes the matching `index` entry when both `stock_count == 0` and `item_type == 0`, updates it in place if found, or appends it otherwise `[code]`.

## Evidence

- Registry entry: opcode 2315 (`struct_size = 56`, `read = FUN_140097ca0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140097ca0`, `FUN_140097ae0`, `FUN_1403db9a0`, `FUN_14047aba0`, `FUN_14047b160`, `FUN_14047b500`, `FUN_14065a560`, `FUN_14065a310`, `FUN_140659eb0`, `FUN_14056a430`) matched all ten top-level fields and nested `VendorCategory` / `VendorItem` / `VendorItemCost` layouts field-for-field, and documented `FUN_14056a430`'s bit unpacking of `VendorItem.unknown_28` and `unknown_30`. Kept `status: derived` because `VendorItem.unknown_28` / `unknown_30` subfields and `VendorItem.flags` bits `3..31` remain `[unproven]`.
