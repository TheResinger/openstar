---
opcode: 0x0424
name: GroupJoinRequested
direction: S2C
client_functions:
  read: FUN_1400843f0
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403f051e)
  uses: FUN_1400ea3e0 (Group_JoinRequest)
status: derived
date: 2026-11-18
---

# 0x0424 GroupJoinRequested (S2C)

Notifies the group leader (or permitted member) that a player has requested to join their group.

**Where in the flow:** in world (Level 2+ Party / Raid): delivered after [0x0422 GroupJoinRequest](0x0422-GroupJoinRequest.md); stores pending request at `world + 0x6c30..+0x6c48` (`is_join_request = 1`) and fires `Group_JoinRequest(strName)`. Leader answers with [0x0453 GroupRequestResponse](0x0453-GroupRequestResponse.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | group ID stored at `world + 0x6c30` (`+0x00`) |
| 1 | struct | GroupMember | `requester` | requester profile (`+0x08..+0xcf`, `FUN_1400828a0`; `requester.info.name` at `+0x20` is stored at `world + 0x6c40` and passed to `Group_JoinRequest`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64 group_id` + `GroupMember` via `FUN_1400843f0` -> `FUN_1400828a0`) and inline handler `0x1403f051e` (`Group_JoinRequest`, format `"S"`) are `[code][lua]`-proven (consistent with [_GROUPS.md](_GROUPS.md)).
