---
opcode: 0x0405
name: GroupMemberAdded
direction: S2C
client_functions:
  read: FUN_140083710 (nested FUN_1400828a0, FUN_140082420)
  dispatcher: 0x1403f05c2
  handler: FUN_1406026e0
  uses: FUN_140607120 (add member & member.flags), FUN_1406054d0 / FUN_1400fafe0 (GroupLib.GetGroupMember flag unpack @ 0x140c39100)
status: derived
date: 2026-11-20
---

# 0x0405 GroupMemberAdded (S2C)

Appends a newly joined `GroupMember` (including initial `member.flags` combat role and role-lock bits) to the client's active or stowed group (`group_id`) and fires Apollo event `Group_Add(strName)` ([_GROUPS.md](_GROUPS.md), [../rules/group-finder.md](../rules/group-finder.md)) `[code]`.

**Where in the flow:** in world — broadcast to existing group members when a new member accepts an open-world invite ([0x041A](0x041A-GroupInviteResponse.md)) or joins an in-progress Content Finder group as a backfill replacement ([0x05D5](0x05D5-LookForMatchReplacements.md) -> [0x05C4](0x05C4-AlternateMatchReady.md) -> [0x05C8](0x05C8-MatchReadyResponse.md)) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | active 64-bit group ID (`+0x00`, matched against `group + 0x48` on primary `mgr + 0x40` or secondary `mgr + 0x48`) `[code]` |
| 1 | 32 | u32 | `unknown_8` | 32-bit field (`+0x08`), read by `FUN_140083710` (`FUN_14006c090(..., 0x20)`) but unread by `FUN_1406026e0` `[code][unproven]` |
| 2 | struct | GroupMember | `member` | added member record (`+0x10..+0xD7`, read by `FUN_1400828a0`; `member.flags` at `GroupMember + 0x10` carries `0x0020 bTank`, `0x0040 bHealer`, `0x0080 bDPS`, `0x1000 bRoleLocked` — see [GroupMember](_STRUCTS.md#groupmember)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1406026e0` verifies `group_id` matches the primary (`mgr + 0x40`) or secondary (`mgr + 0x48`) group, ignores the message if `member.identity` is already in the roster or the group is at `max_size`, inserts the member via `FUN_140607120` (copying `member.flags` verbatim to `CGroupMember + 0x08`), and on the primary group fires Apollo event `Group_Add(strName)` (`"S"`) `[code]`.
- **Role bits on `member.flags`:**
  - **Open-world invite:** `0` role bits when `0x041A.role_mask == 0` (stock `GroupDisplay.lua` behavior), or `(role_mask & 0x07) << 5` if an addon passed roles to `GroupLib.AcceptInvite(tRoles)` `[code][lua]`.
  - **Content Finder backfill replacement:** `assigned_role_bit | 0x1000` (`0x1020` Tank, `0x1040` Healer, or `0x1080` DPS for `Dungeon` / `Adventure`) so existing members immediately see `"$1n (Tank/Healer/DPS)"` on `GroupDisplay.lua` with `bRoleLocked = true` `[code][lua]`.
- Follow `0x0405` immediately with [0x0466 GroupMemberStats](0x0466-GroupMemberStats.md) (`phases_i_see`, `phases_see_me`, vitals) because `FUN_140607120` leaves `member + 0xEC` / `+0xF0` zeroed `[code]`.

## Evidence

- Registry entry: opcode 1029 (`struct_size = 216`, `read = FUN_140083710`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140083710`, `FUN_1400828a0`, `FUN_140082420`, `FUN_1403ec6a0` at `0x1403f05c2`, `FUN_1406026e0`, `FUN_140607120`) matched `64 + 32 + GroupMember`, `member.flags` -> `CGroupMember + 0x08` role propagation, and `Group_Add(strName)` field-for-field. Kept `status: derived` because `unknown_8` (`+0x08`) is unread by `FUN_1406026e0` and nested `GroupMemberInfo` retains `unknown_*` fields `[unproven]`.
