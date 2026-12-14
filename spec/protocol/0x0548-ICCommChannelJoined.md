---
opcode: 0x0548
name: ICCommChannelJoined
direction: S2C
client_functions:
  read: FUN_140087990
  handler: FUN_140630930 (world dispatcher case 0x1403efe2a)
status: derived
date: 2026-11-18
---

# 0x0548 ICCommChannelJoined (S2C)

Assigns the server `channel_id` for a joined `ICComm` addon channel, marks it ready (`IsReady() == true`), and invokes the join callback with `ICCommJoinResult_Join` (`5`).

**Where in the flow:** in world (Level 1+): sent after [0x0546 ICCommJoinChannelRequest](0x0546-ICCommJoinChannelRequest.md) succeeds; subsequent sends (`0x054B`) and leaves (`0x0549`) reference `channel_id`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `channel_type` | `ICCommLib.CodeEnumICCommChannelType` (`+0x00`: `1` Global, `2` Group, `3` Guild) |
| 1 | 64 | u64 | `channel_id` | server-assigned 64-bit `ICComm` channel instance ID (`+0x08`) |
| 2 | str | wstring | `channel_name` | addon channel name (`+0x10`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`3` bits, `u64 channel_id`, `wstring channel_name` via `FUN_140087990`) and handler `FUN_140630930` (`ready = 1`, `SetJoinResultFunction(iccomm, 5)`) are `[code][lua]`-proven.
