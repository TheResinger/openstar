---
opcode: 0x0569
name: ItemMove
direction: S2C
client_functions:
  read: FUN_1400a47f0
  handler: FUN_1403b7300 (world dispatcher case 0x1403eee88)
status: verified
date: 2026-11-19
---

# 0x0569 ItemMove (S2C)

One item moves to an empty place. The answer to a move request ([0x0182 ItemMoveRequest](0x0182-ItemMoveRequest.md)) into a free slot, including equipping and unequipping `[code]`.

**Where in the flow:** in world: after the client asked to move, equip, or unequip an item `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | moving item instance GUID (`+0x00`) `[code]` |
| 1 | 64 | u64 | `inventory_id` | destination packed as the Lua inventory ID `(location << 8) + slot` (`+0x08`; `FUN_14041a1d0` `GetInventoryId` builds the same number, and `FUN_1403b7300` splits `(inventory_id >> 8) & 0xFF` and `inventory_id & 0xFF`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Cancels any pending item spell action `(type == 3, id == 0x309)` on the controlled player (`FUN_1407a0390`) `[code]`.
- When the new location is `0` (equipped) or the old location was `0`, fires `PlayerEquippedItemChanged(eSlot, itemNew, itemOld)` (`"iOO"`) and rebuilds the local player's appearance (`world + 0x558`), followed by the inventory-changed signal `[code]`.

## Evidence

- Registry entry: opcode 1385 (`struct_size = 16`, `read = FUN_1400a47f0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400a47f0`, `FUN_1403ec6a0` at `0x1403eee88`, `FUN_1403b7300`, `FUN_14041a1d0`) matched `u64 item_guid` + `u64 inventory_id` (`128` bits) and `PlayerEquippedItemChanged` semantics field-for-field. Promoted to `status: verified`.
