---
opcode: 0x00BD
name: BuybackItemRemoved
direction: S2C
client_functions:
  read: FUN_14007ab50
  dispatcher: 0x1403ed27a
  handler: FUN_1403b88d0
status: verified
date: 2026-11-19
---

# 0x00BD BuybackItemRemoved (S2C)

Removes a single entry from the player's vendor buyback list `[code]`.

**Where in the flow:** in world — after [0x00BB VendorBuyback](0x00BB-VendorBuyback.md), or when an old buyback entry expires/is evicted `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `buyback_id` | buyback entry ID (`+0x00`, matched against `entry + 0x00` in `world + 0x6330`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1403b88d0` removes the matching entry from `world + 0x6330` and fires Apollo event `BuybackItemsUpdated`; an unknown `buyback_id` returns an error without firing the event `[code]`.

## Evidence

- Registry entry: opcode 189 (`struct_size = 4`, `read = FUN_14007ab50`), from `FUN_14006c290` at `0x140072125` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140072125`, `FUN_14007ab50`, `FUN_1403ec6a0` at `0x1403ed27a`, `FUN_1403b88d0`) matched the 32-bit `u32` layout and `BuybackItemsUpdated` removal handling field-for-field. Promoted `status` from `derived` to `verified`.
