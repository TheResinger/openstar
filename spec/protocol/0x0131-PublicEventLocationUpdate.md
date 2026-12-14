---
opcode: 0x0131
name: PublicEventLocationUpdate
direction: S2C
client_functions:
  read: FUN_14007b850
  handler: FUN_1405f5010 (world dispatcher case 0x1403ef484)
  uses: FUN_1405f3dc0, FUN_1405f3e60, FUN_1405f3f00, FUN_1405f3fa0
status: derived
date: 2026-11-18
---

# 0x0131 PublicEventLocationUpdate (S2C)

Adds or removes a 17-bit `WorldLocation2.tbl` map location on either a `PublicEvent.tbl` (`op = 0, 1`) or a `PublicEventObjective.tbl` (`op = 2, 3`), firing `PublicEventLocationAdded`, `PublicEventLocationRemoved`, `PublicEventObjectiveLocationAdded`, or `PublicEventObjectiveLocationRemoved`.

**Where in the flow:** in world (Level 1+ Public Events): dynamic event/objective map pin add or remove.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `target_id` | `PublicEvent.tbl` ID when `op` is `0` or `1`; `PublicEventObjective.tbl` ID when `op` is `2` or `3` (`+0x00`) |
| 1 | 3 | bits | `op` | `0` = add event location (`vtable + 0x138 = FUN_1405f3dc0`), `1` = remove event location (`vtable + 0x140 = FUN_1405f3e60`), `2` = add objective location (`vtable + 0x148 = FUN_1405f3f00`), `3` = remove objective location (`vtable + 0x150 = FUN_1405f3fa0`) (`+0x04`) |
| 2 | 17 | bits | `world_location_id` | `WorldLocation2.tbl` row ID (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32 + 3 + 17 = 52` bits) and all four `op` branches (`0..3`) in `FUN_1405f5010` are `[code][table]`-proven.
