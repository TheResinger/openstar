---
opcode: 0x03D0
name: FortunesErrorOrStatus
direction: S2C
client_functions:
  read: FUN_14007fdc0
  handler: 0x1403f0d86 -> vtable 0x140b690f0+0x58 (FUN_1404d60f0) -> FUN_1407291f0
status: derived
date: 2026-11-18
---

# 0x03D0 FortunesErrorOrStatus (S2C)

Notifies Madam Fay's Fortunes of a session reset, unavailable status, or cancelled coin spend (`3`-bit status code).

**Where in the flow:** in world (Level 1+ Madam Fay's Fortunes): aborts session open in state `1` (moving to closed/error state `11`) or reverts a pending coin spend in state `5` (`status == 3` -> back to state `4`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `status` | 3-bit Fortunes status/reset code (`+0x00`; in state `5`, `3` reverts coin spend back to ready state `4`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`3` bits via `FUN_14007fdc0`) and state-machine transitions in `FUN_1407291f0` (`state 1 -> 11`; `state 5` with `status == 3 -> state 4`) are `[code]`-proven.
- Unproven: exact server-side meaning of status codes other than `0` and `3`.
