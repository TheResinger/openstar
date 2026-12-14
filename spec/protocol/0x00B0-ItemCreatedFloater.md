---
opcode: 0x00B0
name: ItemCreatedFloater
direction: S2C
client_functions:
  read: FUN_140080d30
  dispatcher: 0x1403ef063
  handler: FUN_1403c6a90
status: verified
date: 2026-11-19
---

# 0x00B0 ItemCreatedFloater (S2C)

Shows the combat/status floater `Created <item name>` for an `Item2.tbl` row ID `[code][table]`.

**Where in the flow:** in world — notification after an item is created `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `item_id` | `Item2.tbl` row ID (`+0x00`, looked up via `FUN_1400b5df0` on `DAT_140c658f0`; ignored if row not found) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1403c6a90` builds unlocalized text from literal `"Created "`, the resolved item name, and literal suffix at `0x140aec404`, and fires Apollo event `GenericFloater(unitPlayer, text)` `[code]`.

## Evidence

- Registry entry: opcode 176 (`struct_size = 4`, `read = FUN_140080d30`), from `FUN_14006c290` at `0x14006eb16` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006eb16`, `FUN_140080d30`, `FUN_1403ec6a0` at `0x1403ef063`, `FUN_1403c6a90`) matched the 18-bit `item_id` layout and `GenericFloater` behaviour field-for-field. Promoted `status` from `derived` to `verified`.
