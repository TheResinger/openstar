---
opcode: 0x00BC
name: BuybackItemList
direction: S2C
client_functions:
  read: FUN_14008e560 (nested FUN_14008e3e0)
  dispatcher: 0x1403ed256
  handler: FUN_1403b8630
status: derived
date: 2026-11-19
---

# 0x00BC BuybackItemList (S2C)

Replaces the player's entire vendor buyback list `[code]`.

**Where in the flow:** in world — full snapshot of buyback entries (`world + 0x6330`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `VendorBuybackItem` entries (`+0x00`) `[code]` |
| 1 | count x struct | VendorBuybackItem[count] | `items` | buyback entries (`+0x08`, each read via `FUN_14008e3e0`; see `VendorBuybackItem` in `_STRUCTS.md`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1403b8630` clears `world + 0x6330`, appends each entry with `FUN_1403b8a60` (stopping at the first unknown `Item2.tbl` ID), and fires Apollo event `BuybackItemsUpdated` once `[code]`.

## Evidence

- Registry entry: opcode 188 (`struct_size = 16`, `read = FUN_14008e560`), from `FUN_14006c290` at `0x140072049` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140072049`, `FUN_14008e560`, `FUN_14008e3e0`, `FUN_1403ec6a0` at `0x1403ed256`, `FUN_1403b8630`) matched the `32 + count * VendorBuybackItem` wire layout and `BuybackItemsUpdated` handling field-for-field. Kept `status: derived` because nested `VendorBuybackItem` (`_STRUCTS.md`) retains unresolved instance subfields `[unproven]`.
