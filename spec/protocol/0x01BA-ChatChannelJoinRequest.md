---
opcode: 0x01BA
name: ChatChannelJoinRequest
direction: C2S
client_functions:
  write: FUN_1400866f0
  size: FUN_140086660
  sender: FUN_140406040 (/chjoin), FUN_140730c30 (ChatSystemLib.JoinChannel)
status: derived
date: 2026-11-18
---

# 0x01BA ChatChannelJoinRequest (C2S)

Requests joining or creating a named custom chat channel (`ChatChannel.tbl` type `18` `Custom`). Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+): sent by `/chjoin <name> [password]` (`FUN_140406040`, `LocalizedText` `0x34b47`) or `ChatSystemLib.JoinChannel(strName, strPassword, bOption)` (`FUN_140730c30`). Server replies with [0x01BC ChatChannelJoined](0x01BC-ChatChannelJoined.md) on success or [0x01BB ChatChannelJoinResult](0x01BB-ChatChannelJoinResult.md) on failure.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `channel_type` | `ChatChannel.tbl` ID (`+0x00`; both `/chjoin` and `ChatSystemLib.JoinChannel` write `18` = `Custom`) |
| 1 | str | wstring | `channel_name` | target custom channel name (`+0x08`) |
| 2 | str | wstring | `password` | optional channel password, or empty string (`+0x10`) |
| 3 | 32 | u32 | `options` | optional boolean flag from Lua arg 3 (`FUN_140056d60`, `0` or `1`; `/chjoin` sends `0`) (`+0x18`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14`-bit `channel_type`, two `wstring`s, `u32 options` via `FUN_140086660` / `FUN_1400866f0`) and both senders (`FUN_140406040` `/chjoin`, `FUN_140730c30` `ChatSystemLib.JoinChannel`) are `[code][lua][table]`-proven.
- Exact server semantics of non-zero `options` (`0` vs `1` from optional Lua arg 3 in `FUN_140730c30`) are `[inferred]` (create-or-autojoin toggle); the client only forwards `0` or `1` without local branching.
