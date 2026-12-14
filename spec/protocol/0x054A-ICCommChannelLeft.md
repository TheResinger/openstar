---
opcode: 0x054A
name: ICCommChannelLeft
direction: S2C
client_functions:
  read: FUN_1400806f0
  handler: FUN_140630b70 (world dispatcher case 0x1403efe39)
status: derived
date: 2026-11-18
---

# 0x054A ICCommChannelLeft (S2C)

Notifies the client that it is no longer a member of `ICComm` channel `channel_id`, clearing its ready state and invoking `SetJoinResultFunction` with `ICCommJoinResult_Left` (`6`).

**Where in the flow:** in world (Level 1+): sent when the server removes the client from an `ICComm` channel (e.g. leaving group/guild or channel close).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `channel_id` | 64-bit `ICComm` channel instance ID (`+0x00`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`64`-bit `u64` via `FUN_1400806f0`) and handler `FUN_140630b70` (`ready = 0`, `SetJoinResultFunction(iccomm, 6)`) are `[code][lua]`-proven.
