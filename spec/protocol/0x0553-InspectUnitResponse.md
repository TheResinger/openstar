---
opcode: 0x0553
name: InspectUnitResponse
direction: S2C
client_functions:
  read: FUN_14008f8d0
  handler: FUN_1403deff0 (world dispatcher case 0x1403f0ff3)
  uses: FUN_14008c0d0, FUN_140411b60, FUN_140415bb0
status: derived
date: 2026-11-18
---

# 0x0553 InspectUnitResponse (S2C)

Delivers an inspected unit's equipped `ItemRecord` list (`0..31` items), updates the unit's weighted average item level (`unit + 0xd4c`), and fires Apollo event `Inspect(unit_id, arItems)`.

**Where in the flow:** in world (Level 1+ Gear Inspect): server reply to [0x0552 InspectUnitRequest](0x0552-InspectUnitRequest.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | world unit ID of the inspected player (`+0x00`, passed as arg 1 of `Inspect`) |
| 1 | 5 | bits | `item_count` | number of `ItemRecord` entries (`+0x04`, `0..31`) |
| 2 | item_count x struct | ItemRecord[item_count] | `items` | equipped item records (`*(+0x08)`, `0xa8` bytes in-memory each via `FUN_14008c0d0`; converted to `Game.ItemData` array `arItems`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 unit_id` + `5`-bit `item_count` + `ItemRecord[item_count]` via `FUN_14008f8d0` -> `FUN_14008c0d0`), weighted `ItemSlot.tbl` average item level calculation stored at `unit + 0xd4c`, and `Inspect` event emission in `FUN_1403deff0` are `[code][table]`-proven.
