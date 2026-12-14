---
opcode: 0x0567
name: ItemFlags
direction: S2C
client_functions:
  read: FUN_1400a48d0
  handler: world dispatcher case 0x1403eeeac (inline)
status: derived
date: 2026-11-19
---

# 0x0567 ItemFlags (S2C)

Rewrites an item's flag byte (`ItemRecord.flags` at `item + 0x80`) `[code]`.

**Where in the flow:** in world: an item's state changes without moving (for example becoming soulbound when equipped) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | target item instance GUID (`+0x00`, looked up in `world + 0xA0` via `FUN_1403acbb0`) `[code]` |
| 1 | 8 | u8 | `flags` | `item + 0x80` (`+0x08`, `FUN_14006be30`): bit `0` (`0x01`) = soulbound (`Item:IsSoulbound`), bit `3` (`0x08`) = no vendor refund window (`Item:GetReturnTimeRemaining` returns `0`); other bits unread `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Stores `(u32)flags` at `item + 0x80` inline at `0x1403eeeac` when `item_guid` resolves; fires no Apollo event (tooltips read `item + 0x80` on redraw) `[code]`.

## Evidence

- Registry entry: opcode 1383 (`struct_size = 16`, `read = FUN_1400a48d0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400a48d0`, `FUN_1403ec6a0` at `0x1403eeeac`, `FUN_1403acbb0`) matched `64 + 8` bits (`item_guid`, `flags`) and `item + 0x80` storage field-for-field. Kept `status: derived` because the remaining 6 bits of `flags` beyond bits `0` and `3` are `[unproven]`.
