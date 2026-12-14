---
opcode: 0x06F6
name: PublicEventBombStatus
direction: S2C
client_functions:
  read: FUN_14007bb10
  handler: 0x1403ef5da (inline in FUN_1403ec6a0 -> 0x1403ef22a -> FUN_1400ea3e0)
status: derived
date: 2026-11-18
---

# 0x06F6 PublicEventBombStatus (S2C)

Notifies UI addons of a Public Event bomb/carry object's carrier and status, firing Apollo event `PublicEventBombStatus` (`"iUi"`).

**Where in the flow:** in world (Level 1+ Public Events / PvP): carry-objective status update.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `public_event_id` | 14-bit ID passed as arg 3 (`'i'`, `[RSP + 0x28]`) to `PublicEventBombStatus` (`+0x00`) |
| 1 | 32 | u32 | `carrier_unit_id` | unit ID passed as arg 2 (`'U'`, `[RSP + 0x20]`) to `PublicEventBombStatus` (`+0x04`) |
| 2 | 32 | u32 | `status` | status integer passed as arg 1 (`'i'`, `R9D`) to `PublicEventBombStatus` (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 32 + 32 = 78` bits) and exact argument order `(status, unit, public_event_id)` matching format `"iUi"` (`0x1409ed45c`) at `0x1403ef5da` -> `0x1403ef22a` are `[code]`-proven.
