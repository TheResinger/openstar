---
opcode: 0x0136
name: PublicEventTimerUpdate
direction: S2C
client_functions:
  read: FUN_14007b7e0
  handler: 0x1403ef454 -> vtable+0x110 (FUN_1405f3750)
  uses: FUN_140498a40
status: derived
date: 2026-11-18
---

# 0x0136 PublicEventTimerUpdate (S2C)

Updates the pause state (`event + 0x1c`) and elapsed timer (`event + 0x20 = now_ms - elapsed_time_ms`) of an active `PublicEvent.tbl` instance (`vtable + 0x110 = FUN_1405f3750`), firing Apollo event `PublicEventUpdate`.

**Where in the flow:** in world (Level 1+ Public Events): timer synchronization or pause/resume.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `public_event_id` | `PublicEvent.tbl` row ID (`+0x00`, resolved via `FUN_140498a40`) |
| 1 | 1 | bool | `timer_paused` | stored at `event + 0x1c` (`+0x04`; when `1`, records `now_ms` at `event + 0x24`) |
| 2 | 32 | u32 | `elapsed_time_ms` | elapsed milliseconds (`+0x08`; sets `event + 0x20 = now_ms - elapsed_time_ms`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 1 + 32 = 47` bits) and timer fields + `PublicEventUpdate` emission in `FUN_1405f3750` are `[code]`-proven.
