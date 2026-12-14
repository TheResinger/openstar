---
opcode: 0x041D
name: GroupInviteResult
direction: S2C
client_functions:
  read: FUN_1400845c0
  handler: FUN_140602180 (world dispatcher case 0x1403f04dc)
status: derived
date: 2026-11-18
---

# 0x041D GroupInviteResult (S2C)

Reports the `GroupLib.Result` outcome of a group invitation (`0x0416 GroupInvite` / `0x041A GroupInviteResponse`).

**Where in the flow:** in world (Level 2+ Party / Raid): sent to the inviter or invitee; fires `Group_Invite_Result(strName, eResult)` (`GroupDisplay.lua`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | group ID (`+0x00`; unread by `FUN_140602180`) |
| 1 | str | wstring | `name` | character name associated with the invite result (`+0x08`, Lua `strName`) |
| 2 | 5 | bits | `result` | `GroupLib.Result` enum (`+0x10`: `0` Sent, `1` NoPermissions, `2` PlayerNotFound, `3` RealmNotFound, `4` Grouped, `5` Pending, `6` ExpiredInvitee, `7` ExpiredInviter, `8` InvitedYou, `9` IsInvited, `10` NoInvitingSelf, `11` Full, `12` RoleFull, `13` Declined, `14` Accepted, `15` NotAcceptingRequests, `16` Busy, `17` SentToLeader, `18` LeaderOffline, `19` WrongFaction, `20` MenteeInvalid, `21` MentorInvalid) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64`, `wstring`, `5`-bit `result` via `FUN_1400845c0`) and `FUN_140602180` (`Group_Invite_Result`, format `"Si"`) are `[code][lua]`-proven (consistent with [_GROUPS.md](_GROUPS.md)).
