---
opcode: 0x06F9
name: PublicEventObjectiveStartNotify
direction: S2C
client_functions:
  read: FUN_14007c3a0
  handler: FUN_1405f5610 (world dispatcher case 0x1403ef613)
status: derived
date: 2026-11-18
---

# 0x06F9 PublicEventObjectiveStartNotify (S2C)

Fires Apollo event `PublicEventObjectiveStartMessage` (`"n"`) for an active `PublicEventObjective.tbl` row when that row defines a start notification string (`*(row + 0x54) != 0`).

**Where in the flow:** in world (Level 1+ Public Events): objective start banner announcement.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `objective_id` | `PublicEventObjective.tbl` row ID (`+0x00`, `maxid = 5150`, looked up via `mgr->vtable + 0x30`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`15` bits) and `FUN_1405f5610` firing `PublicEventObjectiveStartMessage` when `*(row + 0x54) != 0` are `[code][table]`-proven.
