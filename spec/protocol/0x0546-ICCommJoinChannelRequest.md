---
opcode: 0x0546
name: ICCommJoinChannelRequest
direction: C2S
client_functions:
  write: FUN_1400877a0
  size: FUN_140087750
  sender: FUN_140631010 <- FUN_140764050 (ICCommLib.JoinChannel)
status: derived
date: 2026-11-18
---

# 0x0546 ICCommJoinChannelRequest (C2S)

Requests joining an inter-client addon communication (`ICComm`) channel (`Global`, `Group`, or `Guild`). Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+): sent by `ICCommLib.JoinChannel(strChannelName, eChannelType)` (`FUN_140764050` -> `FUN_140631010`). Server replies with [0x0548 ICCommChannelJoined](0x0548-ICCommChannelJoined.md) on join or [0x0547 ICCommJoinResult](0x0547-ICCommJoinResult.md) on failure/status.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `channel_type` | `ICCommLib.CodeEnumICCommChannelType` (`+0x00`: `1` = `Global`, `2` = `Group`, `3` = `Guild` from `0x140c33c80`) |
| 1 | 64 | u64 | `guild_id` | 64-bit guild ID when `channel_type == 3` (`Guild`), else `0` (`+0x08`) |
| 2 | str | wstring | `channel_name` | addon channel name (`+0x10`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`3`-bit `channel_type`, `u64 guild_id`, `wstring channel_name` via `FUN_140087750` / `FUN_1400877a0`), `ICCommLib.JoinChannel` (`FUN_140764050` -> `FUN_140631010`), and `CodeEnumICCommChannelType` (`0x140c33c80`) are `[code][lua]`-proven.
