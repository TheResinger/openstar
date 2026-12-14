---
opcode: 0x0427
name: GroupJoined
direction: S2C
client_functions:
  read: FUN_1400844f0 (nested FUN_140082950, FUN_1400828a0, FUN_140082420, FUN_1400852f0, FUN_140080710)
  dispatcher: 0x1403f056a
  handler: FUN_140602320
  uses: FUN_140607120 (add member & member.flags), FUN_1406054d0 / FUN_1400fafe0 (GroupLib.GetGroupMember flag unpack @ 0x140c39100), FUN_140604c70 (mentor link), FUN_140607310 (target markers)
status: derived
date: 2026-11-20
---

# 0x0427 GroupJoined (S2C)

Delivers the full state of a group the local player has joined (`GroupInfo` — including every member's initial `GroupMember.flags` combat role and role-lock bits), installs it in the client's primary (`mgr + 0x40`) or secondary (`mgr + 0x48`) group slot, and fires `Group_Join()` when placed in the primary slot ([_GROUPS.md](_GROUPS.md), [../rules/group-finder.md](../rules/group-finder.md)) `[code]`.

**Where in the flow:** in world — sent after accepting an open-world group invite ([0x041A](0x041A-GroupInviteResponse.md)), forming a Content Finder matchmade group ([0x05CA](0x05CA-MatchReady.md) / [0x05C4](0x05C4-AlternateMatchReady.md) -> [0x05C8](0x05C8-MatchReadyResponse.md)), or entering world while grouped `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `self` | receiving player's `(realm_id, character_id)` (`+0x00..+0x0F`, inline 14 + 64 bits; stored at `mgr + 0x50` to identify the local player's roster row) `[code]` |
| 1 | struct | GroupInfo | `group` | full group state (`+0x10..+0x67`, read by `FUN_140082950`; see [GroupInfo](_STRUCTS.md#groupinfo) and [GroupMember](_STRUCTS.md#groupmember)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- `FUN_140602320` clears any pending invite, constructs the runtime group object (`FUN_14079eb90`), inserts each `GroupMember` (`FUN_140607120`), links mentor pairs (`FUN_140604c70`), applies target markers (`FUN_140607310`), and fires `Group_Join()` (no arguments) when placed in the primary slot `[code]`.
- **Primary vs secondary slot:** when `group.flags & 1` is `0` or no primary group (`mgr + 0x40`) exists, the new group becomes primary (demoting any existing primary to secondary `mgr + 0x48` with its existing `member.flags` intact); when `group.flags & 1` is `1` and a primary exists, the new group replaces `mgr + 0x48` ([0x042D](0x042D-GroupLeft.md) on the primary promotes `mgr + 0x48` back into `mgr + 0x40`). Resending `0x0427` for an already-held group without `0x042D` first would duplicate slots `[code]`.
- **Member combat roles & role lock (`group.members[i].flags` -> `CGroupMember + 0x08`):** `FUN_140607120` (`0x14060727d..0x140607285`) copies `GroupMember.flags` (`+0x10`) verbatim to `CGroupMember + 0x08`, which `GroupLib.GetGroupMember(idx)` (`FUN_1406054d0`) unpacks via `FUN_1400fafe0(..., 0x140c39100, 0x0f)` into `bTank` (`0x0020`), `bHealer` (`0x0040`), `bDPS` (`0x0080`), and `bRoleLocked` (`0x1000`) (even when the member's `CUnit` is in local AOI) `[code]`:
  - **Open-world party (`group.flags = 0x0001`):** stock `GroupDisplay.lua` sends `0x041A(role_mask = 0)`, so members join with `(flags & 0x00E0) == 0` and `bRoleLocked = 0` (`"$1n"` without a role suffix; if `0x041A.role_mask != 0`, `(role_mask & 0x07) << 5`) `[code][lua]`.
  - **Content Finder matchmade group (`group.flags = 0x0008`, `0x0001` clear):** `GroupDisplay.lua` renders the Content Finder group (`MatchMaker.lua` has no separate party frame), displaying `"$1n (Tank)"`, `"$1n (Healer)"`, or `"$1n (DPS)"` (`LocalizedText` `0x6e52e..0x6e530`, `bTank > bHealer > bDPS` precedence), while `RaidFrameBase.lua` / replacement unit frames render `sprRaid_Icon_Role*`. For role-checked matches (`Dungeon` / `Adventure`), each `group.members[i].flags` carries the matchmaker's single assigned role bit ORed with `bRoleLocked` (`0x1020` Tank, `0x1040` Healer, `0x1080` DPS). Including `0x1000` (`bRoleLocked`) directly in `0x0427` avoids firing `Group_MemberFlagsChanged` (`0x0437`), which would otherwise print `Group_RaidRoleLock` to chat on the local player (`GroupDisplay.lua:1254-1267`) `[code][lua][table]`.
- `FUN_140607120` does **not** copy the 12 half-float vitals or phase masks from `GroupMemberInfo`: off-world member vitals and mandatory `phases_i_see` / `phases_see_me` masks come from [0x0466 GroupMemberStats](0x0466-GroupMemberStats.md), while locally spawned units supply live unit vitals `[code]`.
- Registry entry `1063` has `read = FUN_1400844f0` and no writer (S2C only) `[code]`.

## Evidence

- Registry entry: opcode 1063 (`struct_size = 104`, `read = FUN_1400844f0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400844f0`, `FUN_140082950`, `FUN_1400828a0`, `FUN_140082420`, `FUN_1400852f0`, `FUN_140080710`, `FUN_1403ec6a0` at `0x1403f056a`, `FUN_140602320`, `FUN_140607120`, `FUN_1406054d0`, `FUN_1400fafe0`, `0x140c39100`) verified `self` + `GroupInfo`, primary/secondary slot rules, and `GroupMember.flags` (`0x0020`/`0x0040`/`0x0080` + `0x1000`) role propagation into `GroupLib.GetGroupMember`. Kept `status: derived` because `GroupInfo.unknown_40` and nested `GroupMemberInfo` fields remain `[unproven]`.
