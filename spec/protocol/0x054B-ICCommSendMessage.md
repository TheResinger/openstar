---
opcode: 0x054B
name: ICCommSendMessage
direction: C2S
client_functions:
  write: FUN_1400875e0
  size: FUN_140087550
  sender: FUN_140630580 <- FUN_140631240 <- FUN_1406a47d0 (ICComm:SendMessage) / FUN_1406a48d0 (ICComm:SendPrivateMessage)
status: derived
date: 2026-11-18
---

# 0x054B ICCommSendMessage (C2S)

Sends a broadcast or private addon payload on a joined `ICComm` channel. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+): queued/sent by `ICComm:SendMessage(strMessage)` (`FUN_1406a47d0`, empty `recipient_name`) or `ICComm:SendPrivateMessage(arTargets/strTarget, strMessage)` (`FUN_1406a48d0`) via outbound throttle queue `FUN_140630580`. Server acknowledges delivery/status with [0x054C ICCommSendMessageResult](0x054C-ICCommSendMessageResult.md) and relays to recipients via [0x054E ICCommChannelMessage](0x054E-ICCommChannelMessage.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `channel_id` | 64-bit `ICComm` channel instance ID (`+0x00`) |
| 1 | 32 | u32 | `message_id` | client-allocated monotonic message tracking ID returned to Lua by `SendMessage`/`SendPrivateMessage` (`+0x08`) |
| 2 | struct | AsciiString | `message_text` | narrow 8-bit addon message payload (`+0x10`) |
| 3 | str | wstring | `recipient_name` | target character name for `SendPrivateMessage`, or empty string for channel broadcast (`+0x18`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64 channel_id`, `u32 message_id`, `AsciiString message_text`, `wstring recipient_name` via `FUN_140087550` / `FUN_1400875e0`) and senders (`FUN_1406a47d0`, `FUN_1406a48d0` -> `FUN_140631240` -> `FUN_140630580`) are `[code][lua]`-proven.
