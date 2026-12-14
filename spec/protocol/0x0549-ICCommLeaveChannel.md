---
opcode: 0x0549
name: ICCommLeaveChannel
direction: C2S
client_functions:
  write: FUN_14007d840
  size: FUN_14007d830
  sender: FUN_140630340 (ICComm teardown), FUN_140630850 / FUN_140630e50 / FUN_140630f30 (unknown channel auto-leave)
status: derived
date: 2026-11-18
---

# 0x0549 ICCommLeaveChannel (C2S)

Leaves a server `ICComm` addon channel by `channel_id`. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+): sent when an `ICComm` Lua userdata is garbage-collected/closed (`FUN_140630340`) or automatically when the client receives `0x054C`, `0x054D`, or `0x054E` for an unrecognized `channel_id`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `channel_id` | 64-bit `ICComm` channel instance ID to leave (`+0x00`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`64`-bit `u64` via `FUN_14007d830` / `FUN_14007d840`) and all four send sites (`FUN_140630340`, `FUN_140630850`, `FUN_140630e50`, `FUN_140630f30` via `FUN_1403f4740` selector `11`) are `[code]`-proven.
