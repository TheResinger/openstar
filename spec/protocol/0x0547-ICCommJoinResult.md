---
opcode: 0x0547
name: ICCommJoinResult
direction: S2C
client_functions:
  read: FUN_140087a10
  handler: FUN_140630cd0 (world dispatcher case 0x1403efe48)
status: derived
date: 2026-11-18
---

# 0x0547 ICCommJoinResult (S2C)

Reports the join outcome (`CodeEnumICCommJoinResult`) for a pending `ICComm` addon channel by `(channel_type, channel_name)`.

**Where in the flow:** in world (Level 1+): reply to [0x0546 ICCommJoinChannelRequest](0x0546-ICCommJoinChannelRequest.md); invokes the addon callback registered via `ICComm:SetJoinResultFunction` (`iccomm + 0x08`, signature `(iccomm, eResult)`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `channel_type` | `ICCommLib.CodeEnumICCommChannelType` (`+0x00`: `1` Global, `2` Group, `3` Guild) |
| 1 | 4 | bits | `join_result` | `ICCommLib.CodeEnumICCommJoinResult` (`+0x04`: `1` TooManyChannels, `2` NoGuild, `3` NoGroup, `4` BadName, `5` Join, `6` Left, `7` MissingEntitlement from `0x140c334c0`) |
| 2 | str | wstring | `channel_name` | addon channel name (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`3` bits, `4` bits, `wstring` via `FUN_140087a10`), handler `FUN_140630cd0` (`ready = (join_result == 5)`, callback format `"Li"` on `iccomm + 0x08`), and enum `0x140c334c0` are `[code][lua]`-proven.
