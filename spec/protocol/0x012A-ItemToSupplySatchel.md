---
opcode: 0x012A
name: ItemToSupplySatchel
direction: C2S
client_functions:
  write: FUN_140082d90
  size: FUN_14007d0b0
  senders: FUN_140419ef0 (Item.MoveToSupplySatchel), FUN_1406d34c0 (bag window)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x012A ItemToSupplySatchel (C2S)

Requests moving `count` units of a tradeskill material stack from the inventory bag into the player's supply satchel `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — `Item:MoveToSupplySatchel` (`FUN_140419ef0`) or bag-window satchel action (`FUN_1406d34c0`) `[code][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | source material item instance GUID (`+0x00`) `[code]` |
| 1 | 32 | u32 | `count` | stack count to move (`+0x08`, full stack by default) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Expected server replies: [0x0148 ItemRemove](0x0148-ItemRemove.md) or [0x017F](0x017F-ItemStackCount.md) for the source stack, and [0x0199 SupplySatchelCount](0x0199-SupplySatchelCount.md) for the updated supply-satchel quantity `[code]`.

## Evidence

- Registry entry: opcode 298 (`struct_size = 16`, `size = FUN_14007d0b0`, `write = FUN_140082d90`), from `FUN_14006c290` at `0x1400701a6` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400701a6`, `FUN_14007d0b0`, `FUN_140082d90`, `FUN_140419ef0`, `FUN_1406d34c0`) matched the fixed 96-bit (`64 + 32`) layout and satchel move callers field-for-field. Promoted `status` from `derived` to `verified`.
