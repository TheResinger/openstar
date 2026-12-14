---
opcode: 0x054C
name: ICCommSendMessageResult
direction: S2C
client_functions:
  read: FUN_140087a90
  handler: FUN_140630e50 (world dispatcher case 0x1403efe57)
status: derived
date: 2026-11-18
---

# 0x054C ICCommSendMessageResult (S2C)

Reports the send outcome (`CodeEnumICCommMessageResult`) for an outbound `ICComm` `message_id`.

**Where in the flow:** in world (Level 1+): reply to [0x054B ICCommSendMessage](0x054B-ICCommSendMessage.md); invokes the addon callback registered via `ICComm:SetSendMessageResultFunction` (`iccomm + 0x38`, signature `(iccomm, eResult, idMessage)`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `channel_id` | 64-bit `ICComm` channel instance ID (`+0x00`; if unknown, client sends `0x0549`) |
| 1 | 32 | u32 | `message_id` | echoed client `message_id` from `0x054B` (`+0x08`) |
| 2 | 4 | bits | `message_result` | `ICCommLib.CodeEnumICCommMessageResult` (`+0x0c`: `1` Sent, `2` Throttled, `3` NotInChannel, `7` InvalidText, `8` MissingEntitlement from `0x140c2d510`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64`, `u32`, `4` bits via `FUN_140087a90`), handler `FUN_140630e50` (format `"Lii"` on `iccomm + 0x38`), and `CodeEnumICCommMessageResult` (`0x140c2d510`) are `[code][lua]`-proven.
