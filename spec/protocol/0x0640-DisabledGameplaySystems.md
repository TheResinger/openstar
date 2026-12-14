---
opcode: 0x0640
name: DisabledGameplaySystems
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: FUN_1403cd760 (world dispatcher case 0x1403f0d74)
  uses: FUN_140619730, FUN_140479560
status: derived
date: 2026-11-19
---

# 0x0640 DisabledGameplaySystems (S2C)

Updates the bitmask of realm-disabled gameplay systems at `world + 0x7F68` (Item Auction House and Commodity Exchange) `[code]`.

**Where in the flow:** in world: realm-wide switches for the Item Auction House and Commodity Exchange `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `flags` | stored at `world + 0x7F68` (`+0x00`): bit `0` (`0x01`) = Item Auctions disabled, bit `1` (`0x02`) = Commodity Exchange disabled; upper 30 bits are stored but unread `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- On change of bit `0` (`0x01`), `FUN_140619730` fires `ItemAuctionsDisabled(bDisabled)` (`"b"`) and closes any open Auction House interaction (`0x4C`); on change of bit `1` (`0x02`), fires `CommodityAuctionsDisabled(bDisabled)` (`"b"`) and closes any open Commodity Exchange interaction (`0x4B`); `FUN_140479560` also blocks NPC flags `0x40000` / `0x20000` when the corresponding bit is set `[code]`.

## Evidence

- Registry entry: opcode 1600 (`struct_size = 4`, `read = FUN_14007ab50`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007ab50`, `FUN_1403ec6a0` at `0x1403f0d74`, `FUN_1403cd760`, `FUN_140619730`, `FUN_140479560`) matched the 32-bit `flags` mask and bits `0`/`1` auction/commodity gating field-for-field. Kept `status: derived` because the upper 30 bits of `flags` are `[unproven]`.
