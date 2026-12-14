---
opcode: 0x0182
name: ItemMoveRequest
direction: C2S
client_functions:
  write: FUN_140087b80
  size: FUN_140084d40
  sender: FUN_1403c17d0
  callers: FUN_1406d50f0 (`DDBagItem`), FUN_140399de0 (`AssignBag` / right-click equip or unequip), FUN_140705e30 (`GameLib.SwapBagItems`), FUN_140516320 (`EquipItemRequested`)
status: verified
date: 2026-11-19
---

# 0x0182 ItemMoveRequest (C2S)

Requests moving or swapping an item between two `ItemLocation` slots (bag-to-bag, bank, equip, unequip, or swap) `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — dragging an item between container slots, right-clicking gear to equip/unequip, or calling `GameLib.SwapBagItems`; server replies with [0x0569](0x0569-ItemMove.md) (empty destination) or [0x0568](0x0568-ItemSwap.md) (occupied destination) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemLocation | `source` | current `(location, slot)` of the item (`+0x00`, `FUN_1400a8c80`) `[code]` |
| 1 | struct | ItemLocation | `destination` | target `(location, slot)` (`+0x08`, `FUN_1400a8c80`; right-click equip picks the first free or first allowed equipment slot, unequip picks the first free inventory slot) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1403ad100` validates locally before sending (player alive, valid destination container/slot, bank slots allowed only while the bank is open), emitting a local `GenericError` without sending on failure `[code]`.
- Bind-on-equip items fire `ItemConfirmSoulboundOnEquip` and refundable items fire `ItemConfirmClearRestockOnEquip` first; confirming invokes `FUN_140516320` -> `FUN_1403c17d0` `[code]`.
- Sending starts a local 10 s cooldown entry (type `3`, id `0x309`) and, while in combat, triggers the global cooldown `[code]`.

## Evidence

- Registry entry: opcode 386 (`struct_size = 16`, `size = FUN_140084d40`, `write = FUN_140087b80`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140084d40`, `FUN_140087b80`, `FUN_1400a8c80`, `FUN_1403c17d0`, `FUN_1406d50f0`, `FUN_140705e30`, `FUN_1403f4900`) matched the 82-bit (`(9 + 32) + (9 + 32)`) layout and sender validation rules field-for-field. Promoted `status` from `derived` to `verified`.
