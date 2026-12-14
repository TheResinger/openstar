---
opcode: 0x017D
name: ItemSplitRequest
direction: C2S
client_functions:
  write: FUN_140087d50
  size: FUN_140087d40
  sender: FUN_1406d50f0 (bag window drop `DDItemSplitStack`)
status: verified
date: 2026-11-19
---

# 0x017D ItemSplitRequest (C2S)

Requests splitting `count` items off an existing stack into `destination` (an empty container slot or another stack of the same `Item2.tbl` row) `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — the player shift-drags a stack (`SplitItemStack` opens the quantity picker) and drops it on a bag/bank slot `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | source item instance GUID (`+0x00`, `vtable + 0x30`) `[code]` |
| 1 | struct | ItemLocation | `destination` | target `(location, slot)` dropped on (`+0x08`, written via `FUN_1400a8c80`) `[code]` |
| 2 | 32 | u32 | `count` | number of items to split onto `destination` (`+0x10`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- When `count` equals the entire source stack and `destination` is empty, `FUN_1406d50f0` sends [0x0182 ItemMoveRequest](0x0182-ItemMoveRequest.md) instead `[code]`.
- Dropping onto an occupied slot is sent only when both items share the same `Item2.tbl` row ID `[code]`.
- Expected server responses: [0x017F ItemStackCount](0x017F-ItemStackCount.md) for the source stack and [0x0111 ItemAdd](0x0111-ItemAdd.md) (`reason = 0` `StackSplit`) or [0x017F ItemStackCount](0x017F-ItemStackCount.md) for the destination `[inferred]`.

## Evidence

- Registry entry: opcode 381 (`struct_size = 24`, `size = FUN_140087d40`, `write = FUN_140087d50`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140087d40`, `FUN_140087d50`, `FUN_1400a8c80`, `FUN_1406d50f0`, `FUN_1403f4900`) matched the 137-bit (`64 + (9 + 32) + 32`) layout and `DDItemSplitStack` sender rules field-for-field. Promoted `status` from `derived` to `verified`.
