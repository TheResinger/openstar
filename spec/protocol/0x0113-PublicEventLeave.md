---
opcode: 0x0113
name: PublicEventLeave
direction: S2C
client_functions:
  read: FUN_14007a220
  handler: 0x1403ef4e5 -> vtable+0xe0 (FUN_1405f2e90)
  uses: FUN_140498a40
status: derived
date: 2026-11-18
---

# 0x0113 PublicEventLeave (S2C)

Removes the local player from an active `PublicEvent.tbl` instance (`vtable + 0xe0 = FUN_1405f2e90`) without completing it, firing Apollo event `PublicEventLeave`.

**Where in the flow:** in world (Level 1+ Public Events): sent when walking out of a Public Event's area or abandoning/resetting it.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `public_event_id` | `PublicEvent.tbl` row ID (`+0x00`, resolved via `FUN_140498a40`) |
| 1 | 32 | u32 | `reason` | leave reason enum passed to `PublicEventLeave` (`+0x04`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 32 = 46` bits) and `vtable + 0xe0` (`FUN_1405f2e90` -> `PublicEventLeave`) are `[code][table]`-proven.
