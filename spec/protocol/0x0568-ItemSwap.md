---
opcode: 0x0568
name: ItemSwap
direction: S2C
client_functions:
  read: FUN_1400a4840
  handler: FUN_1403b74e0 (world dispatcher case 0x1403eee9a)
status: verified
date: 2026-11-19
---

# 0x0568 ItemSwap (S2C)

Two items exchange places. The answer to a move request ([0x0182 ItemMoveRequest](0x0182-ItemMoveRequest.md)) whose destination slot was occupied `[code]`.

**Where in the flow:** in world: after the client asked to move an item onto another one (bag to bag, or equipping over worn gear) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 2 x struct | ItemPlacement[2] | `placements` | two `{u64 item_guid, u64 inventory_id}` records (`+0x00..+0x1F`, inline 2-iteration loop in `FUN_1400a4840`; see [ItemPlacement](_STRUCTS.md#itemplacement)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1403b74e0` accepts the swap only when both `item_guid`s exist and at least one item's new `(location, slot)` (`(inventory_id >> 8) & 0xFF`, `inventory_id & 0xFF`) equals the other's current `(location, slot)`; otherwise it ignores the message `[code]`.
- Cancels any pending item spell action `(type == 3, id == 0x309)` on the controlled player (`FUN_1407a0390`) `[code]`.
- For each placement whose location is `0` (equipped), fires `PlayerEquippedItemChanged(eSlot, itemNew, itemOld)` (`"iOO"`) and rebuilds the local player's appearance (`world + 0x558`), followed by the inventory-changed signal `[code]`.

## Evidence

- Registry entry: opcode 1384 (`struct_size = 32`, `read = FUN_1400a4840`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400a4840`, `FUN_1403ec6a0` at `0x1403eee9a`, `FUN_1403b74e0`) matched `ItemPlacement[2]` (`2 x {u64 item_guid, u64 inventory_id}`) and `PlayerEquippedItemChanged` swap semantics field-for-field. Promoted to `status: verified`.
