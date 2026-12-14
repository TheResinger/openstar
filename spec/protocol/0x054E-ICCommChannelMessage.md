---
opcode: 0x054E
name: ICCommChannelMessage
direction: S2C
client_functions:
  read: FUN_140087920
  handler: FUN_140630850 (world dispatcher case 0x1403efe1b)
status: derived
date: 2026-11-18
---

# 0x054E ICCommChannelMessage (S2C)

Delivers an inbound addon message (`AsciiString`) and sender name on a joined `ICComm` channel.

**Where in the flow:** in world (Level 1+): relayed from another client's [0x054B ICCommSendMessage](0x054B-ICCommSendMessage.md); invokes `ICComm:SetReceivedMessageFunction` (`iccomm + 0x20`, signature `(iccomm, strMessage, strSender)`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `channel_id` | 64-bit `ICComm` channel instance ID (`+0x00`; if unknown, client sends `0x0549`) |
| 1 | struct | AsciiString | `message_text` | narrow 8-bit addon payload (`+0x08`, `FUN_140336980`) |
| 2 | str | wstring | `sender_name` | sending character's name (`+0x10`, `FUN_140336a40`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64 channel_id`, `AsciiString message_text`, `wstring sender_name` via `FUN_140087920`) and handler `FUN_140630850` (format `"LsS"` on `iccomm + 0x20`) are `[code][lua]`-proven.
