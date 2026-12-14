---
opcode: 0x06F5
name: PublicEventBombDropped
direction: S2C
client_functions:
  read: FUN_14007c340
  handler: 0x1403ef5f6 (inline in FUN_1403ec6a0 -> FUN_1400ea3e0)
status: derived
date: 2026-11-18
---

# 0x06F5 PublicEventBombDropped (S2C)

Notifies UI addons that a Public Event bomb/carry object was dropped, firing Apollo event `PublicEventBombDropped` (`"ib"`).

**Where in the flow:** in world (Level 1+ Public Events / PvP): carry-objective drop notification.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `bomb_or_unit_id` | 32-bit ID passed as arg 1 (`'i'`) to `PublicEventBombDropped` (`+0x00`) |
| 1 | 1 | bool | `flag` | 1-bit boolean passed as arg 2 (`'b'`) to `PublicEventBombDropped` (`+0x04`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32 + 1 = 33` bits) and `PublicEventBombDropped` (`"ib"` at `0x1409ed424`) emission at `0x1403ef5f6` are `[code]`-proven.
- Unproven: exact server meaning of `bomb_or_unit_id` and `flag`; marked `[inferred]`.
