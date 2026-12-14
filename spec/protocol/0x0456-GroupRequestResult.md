---
opcode: 0x0456
name: GroupRequestResult
direction: S2C
client_functions:
  read: FUN_140084640
  handler: FUN_140602240 (world dispatcher case 0x1403f0508)
status: derived
date: 2026-11-18
---

# 0x0456 GroupRequestResult (S2C)

Reports the `GroupLib.Result` outcome of a join request (`0x0422`) or member referral (`0x044F`).

**Where in the flow:** in world (Level 2+ Party / Raid): fires `Group_Request_Result(strName, eResult, bIsJoin)` (`GroupDisplay.lua`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | group ID (`+0x00`; unread by `FUN_140602240`) |
| 1 | str | wstring | `name` | subject character name (`+0x08`, Lua `strName`) |
| 2 | 5 | bits | `result` | `GroupLib.Result` enum (`+0x10`, Lua `eResult`; value `10` clears `world + 0x6c30..+0x6c48`) |
| 3 | 1 | bool | `is_join` | `1` for join request, `0` for referral (`+0x14`, Lua `bIsJoin`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64`, `wstring`, `5`-bit `result`, `1`-bit `is_join` via `FUN_140084640`) and `FUN_140602240` (`Group_Request_Result`, format `"Sib"`) are `[code][lua]`-proven (consistent with [_GROUPS.md](_GROUPS.md)).
