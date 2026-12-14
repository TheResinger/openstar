---
opcode: 0x041F
name: GroupInvited
direction: S2C
client_functions:
  read: FUN_140084390 (nested FUN_140082b00, FUN_140082420)
  dispatcher: 0x1403f04f2
  handler: FUN_1406021e0
  uses: FUN_140606d90 (invite storage), FUN_140606150 (`GroupLib.GetInvite`)
status: derived
date: 2026-11-19
---

# 0x041F GroupInvited (S2C)

Delivers an incoming group invite with a snapshot of the inviting group's roster for the invite prompt (`GroupLib.GetInvite()`, `GroupDisplay.lua`, [_GROUPS.md](_GROUPS.md)) `[code][lua]`.

**Where in the flow:** in world — sent to the invited player; answered with C2S [0x041A GroupInviteResponse](0x041A-GroupInviteResponse.md) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | inviting group ID (`+0x00`, stored at `mgr + 0x00` and echoed in `0x041A`) `[code]` |
| 1 | 32 | u32 | `leader_index` | 0-based index into `members` (`+0x08`, `FUN_140082b00`; marks that row `bIsLeader = true` in `GroupLib.GetInvite`) `[code]` |
| 2 | 32 | u32 | `inviter_index` | 0-based index into `members` (`+0x0C`, `FUN_140082b00`; selects `strInviterName` passed to `Group_Invited`) `[code]` |
| 3 | 32 | u32 | `member_count` | number of `GroupMemberInfo` records in `members` (`+0x10`, `FUN_140082b00`) `[code]` |
| 4 | member_count x struct | GroupMemberInfo[member_count] | `members` | inviting group roster snapshot (`*(+0x18)`, stride `0xA8`, read by `FUN_140082420`; see [GroupMemberInfo](_STRUCTS.md#groupmemberinfo)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- `FUN_1406021e0` replaces any stored invite (`FUN_140606d90`) and fires Apollo event `Group_Invited(strInviterName)` (`"S"`) `[code]`.
- `GroupDisplay.lua` queries `GroupLib.GetInvite()` (`FUN_140606150`: `strCharacterName`, `nFactionId`, `eRaceId`, `eClassId`, `ePathType`, `nLevel`, `bIsLeader`, `strClassName`), populates up to 4 preview rows, and runs a 30 s display countdown (actual expiration arrives as `0x041D` result `10`) `[code][lua]`.

## Evidence

- Registry entry: opcode 1055 (`struct_size = 32`, `read = FUN_140084390`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140084390`, `FUN_140082b00`, `FUN_140082420`, `FUN_1403ec6a0` at `0x1403f04f2`, `FUN_1406021e0`, `FUN_140606d90`, `FUN_140606150`) matched all 5 wire fields and `Group_Invited(strInviterName)` field-for-field and normalized the array type to `GroupMemberInfo[member_count]` with `evidence/0x041F/notes.md`. Kept `status: derived` because nested `GroupMemberInfo` retains `unknown_*` fields `[unproven]`.
