---
opcode: 0x00CA
name: ItemCharges
direction: S2C
client_functions:
  read: FUN_14008de20
  handler: FUN_1403c0f90 (world dispatcher case 0x1403ef099)
status: derived
date: 2026-11-18
---

# 0x00CA ItemCharges (S2C)

Updates the remaining charge count (`item + 0x7c`, returned by `Item:GetCharges()` and checked before `0x0943` item casts in `FUN_140398cc0`) on an item instance already in the player's item containers (`world + 0xa0`).

**Where in the flow:** in world: a multi-charge item (`Item2.maxCharges > 1`, such as a multi-use quest tool or gadget/consumable) expends or regains charges without being destroyed. When the final charge destroys the item, [0x0148 ItemRemove](0x0148-ItemRemove.md) (`reason = 1 ConsumeCharge`) removes the instance instead.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | unique server instance ID of the item (`FUN_1403acbb0(world + 0xa0, item_guid)`) |
| 1 | 32 | u32 | `charges` | new remaining charge count written to `item + 0x7c` (`ItemRecord.charges`) |

Total payload: 96 bits (12 bytes).

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- Looks up the item across the player's containers (`world + 0xa0`) by `item_guid` (`FUN_1403acbb0`).
- If found, overwrites `*(u32 *)(item + 0x7c) = charges` silently without firing an Apollo event (tooltips and `FUN_140398cc0`'s `charges == 0` check read `item + 0x7c` directly on next access).
- If `item_guid` is unknown, logs a client error and returns `0`.

## Evidence

- Registry entry: opcode 202 (`0x00CA`).
- Capture verification is pending.
