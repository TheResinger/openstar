---
opcode: 0x01A7
name: ItemDurability
direction: S2C
client_functions:
  read: FUN_14008ef80
  dispatcher: 0x1403ef77a
  handler: FUN_1403b9690
status: verified
date: 2026-11-19
---

# 0x01A7 ItemDurability (S2C)

Updates an item instance's normalized durability fraction (`item + 0x84`) and fires `ItemDurabilityUpdate` `[code]`.

**Where in the flow:** in world — when equipped/inventory gear loses durability (e.g. on death) or is repaired `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | target item instance GUID (`+0x00`, looked up via `FUN_1403acbb0`) `[code]` |
| 1 | 32 | f32 | `durability` | normalized durability fraction stored at `item + 0x84` (`+0x08`, `0.0..1.0`, multiplied by max durability in `Item:GetDurability()` `FUN_1403b5360`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Converts the previous durability fraction to integer points and fires Apollo event `ItemDurabilityUpdate(item, nPreviousDurability)` (`"Oi"`) `[code]`.

## Evidence

- Registry entry: opcode 423 (`struct_size = 16`, `read = FUN_14008ef80`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14008ef80`, `FUN_1403ec6a0` at `0x1403ef77a`, `FUN_1403b9690`) matched the 96-bit (`64 + f32`) layout and `ItemDurabilityUpdate` handling field-for-field. Promoted `status` from `derived` to `verified`.
