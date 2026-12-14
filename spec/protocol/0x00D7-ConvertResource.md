---
opcode: 0x00D7
name: ConvertResource
direction: C2S
client_functions:
  write: FUN_1400890c0
  size: FUN_1400890b0
  sender: FUN_1404ab040 (item conversion via FUN_1403c2630 SellItemToVendor and FUN_14065eec0 Unit.ConvertResource), FUN_1404ab3b0 (Lua ConvertResource)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x00D7 ConvertResource (C2S)

Exchanges items or currencies/reputation at a resource-conversion NPC (`ActivationType` `0x28` `ConvertItem` / `0x29` `ConvertRep`) `[code][table]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — the `ResourceConversion` window (`ConvertResource` / `Unit:ConvertResource`), or selling an item at a vendor whose `Creature2` record has a `ResourceConversionGroup.tbl` ID (`+0x70`) `[code][table]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `conversion_id` | `ResourceConversion.tbl` row ID (`+0x00`, validated against the NPC's `ResourceConversionGroup.tbl` entry at `creature_row + 0x70` by `FUN_1404ab430`) `[code][table]` |
| 1 | 32 | u32 | `count` | number of conversions requested (`+0x04`, validated by `FUN_1404ab150`) `[code]` |
| 2 | 64 | u64 | `item_guid` | source item instance GUID (`+0x08`) for `FUN_1404ab040` item conversion; `0` for `FUN_1404ab3b0` non-item `ConvertResource` `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1404ab040` and `FUN_1404ab3b0` verify that the NPC's `Creature2` row has a non-zero `ResourceConversionGroup.tbl` ID at `+0x70`, `conversion_id` belongs to that group (`FUN_1404ab430`), and the player satisfies the source requirement for `count` (`FUN_1404ab150`) before sending `0x00D7` `[code][table]`.

## Evidence

- Registry entry: opcode 215 (`struct_size = 16`, `size = FUN_1400890b0`, `write = FUN_1400890c0`), from `FUN_14006c290` at `0x14007096c` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007096c`, `FUN_1400890b0`, `FUN_1400890c0`, `FUN_1404ab040`, `FUN_1404ab3b0`, `FUN_14065eec0`, `ResourceConversion.tbl`, `ResourceConversionGroup.tbl`) matched the fixed 110-bit (`14 + 32 + 64`) layout field-for-field and resolved `conversion_id` as a `ResourceConversion.tbl` row ID. Promoted `status` from `derived` to `verified`.
