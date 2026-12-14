---
opcode: 0x054D
name: ICCommThrottledNotify
direction: S2C
client_functions:
  read: FUN_140087b00
  handler: FUN_140630f30 (world dispatcher case 0x1403efe66)
status: derived
date: 2026-11-18
---

# 0x054D ICCommThrottledNotify (S2C)

Notifies an `ICComm` channel of a sender rate-limit / throttle condition (`{channel_id, value, sender_name}`).

**Where in the flow:** in world (Level 1+): server-to-client notification on an active `ICComm` channel; if `channel_id` is unknown, the client sends [0x0549 ICCommLeaveChannel](0x0549-ICCommLeaveChannel.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `channel_id` | 64-bit `ICComm` channel instance ID (`+0x00`) |
| 1 | 32 | u32 | `throttle_or_message_id` | 32-bit integer passed as 3rd callback arg (`+0x08`) |
| 2 | str | wstring | `sender_name` | character name passed as 2nd callback arg (`+0x10`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64`, `u32`, `wstring` via `FUN_140087b00`) and handler `FUN_140630f30` invoking callback slot `iccomm + 0x20` (`SetReceivedMessageFunction`) with format `"LSi"` (`iccomm, sender_name, throttle_or_message_id`) are `[code]`-proven.
- Note client quirk (`[code][inferred]`): `ICComm:SetThrottledFunction` (`FUN_1406a4b80`) stores its callback at `iccomm + 0x50`, which has **zero** readers anywhere in `WildStar64.exe`, whereas `FUN_140630f30` reads `iccomm + 0x20` (`SetReceivedMessageFunction`). A server should avoid sending `0x054D` unless explicitly reproducing retail throttle callbacks, because addons expecting `(iccomm, strMessage, strSender)` on `SetReceivedMessageFunction` would receive `(iccomm, strSender, nValue)` instead.
