---
opcode: 0x044F
name: GroupReferral
direction: S2C
client_functions:
  read: FUN_140084450
  handler: FUN_1406022c0 (world dispatcher case 0x1403f0554)
status: derived
date: 2026-11-18
---

# 0x044F GroupReferral (S2C)

Notifies the group leader that a group member (`referrer`) referred another character (`name`) for invitation.

**Where in the flow:** in world (Level 2+ Party / Raid): delivered when a member without direct invite permission invites `name` under open/neutral referral settings; stores pending request at `world + 0x6c30..+0x6c48` (`is_join_request = 0`) and fires `Group_Referral(nMemberIdx, strName)`. Leader answers via [0x0453 GroupRequestResponse](0x0453-GroupRequestResponse.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | target group ID (`+0x00`, matched against `group + 0x48` and stored at `world + 0x6c30`) |
| 1 | struct | ItemCharacterIdentity | `referrer` | referring group member `(realm_id, character_id)` (`+0x08..+0x17`), resolved by `FUN_140605420` to the 0-based `nMemberIdx` |
| 2 | str | wstring | `name` | referred character name (`+0x18`, stored at `world + 0x6c40`, Lua `strName`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64`, `ItemCharacterIdentity`, `wstring` via `FUN_140084450`) and `FUN_1406022c0` (`Group_Referral`, format `"iS"`) are `[code][lua]`-proven (consistent with [_GROUPS.md](_GROUPS.md)).
- `nMemberIdx` is `FUN_140605420(mgr, &referrer)`'s result passed straight through (`MOV R9, RAX` at `0x1406022f6`, no `+1`): the 0-based position of the member whose `(+0x10 realm, +0x18 character id)` matches the referrer in the primary group (`mgr + 0x40`), in display order (position 0 is the player's slot `group + 0x68`, then the other slots skipping it, as `GetGroupMember` orders them), or -1 when there is no primary group or no match. Neither the handler nor `FUN_140605420` compares `group_id` with the primary group's id: `group_id` is only stored for the 0x0453 answer.
