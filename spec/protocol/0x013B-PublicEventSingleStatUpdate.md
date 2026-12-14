---
opcode: 0x013B
name: PublicEventSingleStatUpdate
direction: S2C
client_functions:
  read: FUN_14007bb10
  handler: 0x1403ef575 -> vtable+0x128 (FUN_1405f3bd0)
  uses: FUN_140498a40, FUN_1405f8a80
status: derived
date: 2026-11-18
---

# 0x013B PublicEventSingleStatUpdate (S2C)

Updates a single personal scoreboard stat slot (`FUN_1405f8a80` on `event + 0xec`) for an active `PublicEvent.tbl` (`vtable + 0x128 = FUN_1405f3bd0`) and fires Apollo event `PublicEventStatsUpdate`.

**Where in the flow:** in world (Level 1+ Public Events): incremental single-stat counter update.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `public_event_id` | `PublicEvent.tbl` row ID (`+0x00`, resolved via `FUN_140498a40`) |
| 1 | 32 | u32 | `stat_enum` | scoreboard stat enum mapped by `FUN_1405f8a80` (`0..13`, `100..103`, `200..205`) (`+0x04`) |
| 2 | 32 | u32 | `value` | new 32-bit stat value (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 32 + 32 = 78` bits) and `FUN_1405f3bd0` -> `FUN_1405f8a80` (`PublicEventStatsUpdate`) are `[code]`-proven.
