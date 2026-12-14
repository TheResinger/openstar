---
opcode: 0x0137
name: PublicEventSelfStatsUpdate
direction: S2C
client_functions:
  read: FUN_14007b9e0
  handler: 0x1403ef5a9 -> vtable+0x120 (FUN_1405f3b60)
  uses: FUN_140498a40, FUN_1405f8c40
status: derived
date: 2026-11-18
---

# 0x0137 PublicEventSelfStatsUpdate (S2C)

Updates the local player's personal scoreboard stat block (`event + 0xec`) for an active `PublicEvent.tbl` (`vtable + 0x120 = FUN_1405f3b60`), firing Apollo event `PublicEventStatsUpdate`.

**Where in the flow:** in world (Level 1+ Public Events): personal contribution/stat block refresh.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `public_event_id` | `PublicEvent.tbl` row ID (`+0x00`, resolved via `FUN_140498a40`) |
| 1 | struct | PublicEventStatSet | `stats` | local player's stat bitmask and values (`+0x08..+0x17`, `FUN_14007b930` -> `FUN_1405f8c40`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14` bits + `PublicEventStatSet`) and `FUN_1405f3b60` (`PublicEventStatsUpdate`) are `[code]`-proven.
