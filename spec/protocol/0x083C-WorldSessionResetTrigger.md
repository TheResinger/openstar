---
opcode: 0x083C
name: WorldSessionResetTrigger
direction: S2C
client_functions:
  read: FUN_14007d8e0
  handler: FUN_14043e580 (world dispatcher case 0x1403efdc0)
status: derived
date: 2026-11-18
---

# 0x083C WorldSessionResetTrigger (S2C)

Empty S2C signal that triggers `FUN_14043e580` (`FUN_140033e00` / `FUN_140048100`) to reset/reinitialize client session state.

**Where in the flow:** in world: server-initiated session transition trigger.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`read FUN_14007d8e0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits) and handler `FUN_14043e580` are `[code]`-proven.
- Unproven: exact retail scenario where the server sends `0x083C` instead of `0x0594`.
