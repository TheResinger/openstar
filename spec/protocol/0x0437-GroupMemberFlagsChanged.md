---
opcode: 0x0437
name: GroupMemberFlagsChanged
direction: S2C
client_functions:
  read: FUN_1400838c0 (nested FUN_1400852f0)
  dispatcher: 0x1403f0604
  handler: FUN_140602d20
  uses: FUN_1400fafe0 (unpacks changed bits via PTR_DAT_140c39100), FUN_140605420 (1-based member index)
status: derived
date: 2026-11-20
---

# 0x0437 GroupMemberFlagsChanged (S2C)

Replaces the 32-bit member flag word (`CGroupMember + 0x08`) for `member` in `group_id` — carrying online/offline state (`bDisconnected`), combat roles (`bTank`, `bHealer`, `bDPS`), role lock (`bRoleLocked`), raid designations/permissions, and ready-check answers (`bReady`, `bHasSetReady`) — and fires `Group_MemberFlagsChanged` on the primary group ([_GROUPS.md](_GROUPS.md), [../rules/group-finder.md](../rules/group-finder.md)) `[code][lua]`.

**Where in the flow:** in world — broadcast after C2S [0x0408 GroupSetMemberFlags](0x0408-GroupSetMemberFlags.md), leadership promotion (`from_promotion = 1`), ready-check initiation/responses ([0x044A](0x044A-GroupReadyCheckStart.md) / [0x044C](0x044C-GroupReadyCheckStarted.md)), member connect/disconnect, or in-place role reassignment during Content Finder backfill `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | target 64-bit group ID (`+0x00`, matched against `group + 0x48` on primary `mgr + 0x40` or secondary `mgr + 0x48`) `[code]` |
| 1 | 32 | u32 | `unknown_8` | 32-bit field (`+0x08`), read by `FUN_1400838c0` (`FUN_14006c090(..., 0x20)`) but unread by `FUN_140602d20` `[code][unproven]` |
| 2 | struct | ItemCharacterIdentity | `member` | target member `(realm_id, character_id)` (`+0x10..+0x1F`, `FUN_1400852f0`) `[code]` |
| 3 | 32 | u32 | `flags` | member's **complete** updated flag bitmask (`+0x20` -> `member + 0x08`; bit table below) `[code]` |
| 4 | 1 | bool | `from_promotion` | Lua `bIsFromPromotion` (`+0x24`; when `1`, `GroupDisplay.lua` suppresses separate kick/invite/mark/main-tank/main-assist/raid-assist chat lines) `[code][lua]` |

### `flags` bitmask (`0x140c39100`, 15 entries `0..14`) `[code]`

| bit | mask | Lua key | meaning |
|---|---|---|---|
| 0 | `0x0001` | `""` (`0x1409f3c54`) | empty key string; unused on client `[code][unproven]` |
| 1 | `0x0002` | `bCanInvite` | invite permission `[code]` |
| 2 | `0x0004` | `bCanKick` | kick permission `[code]` |
| 3 | `0x0008` | `bDisconnected` | offline (`GroupLib.GetGroupMember` also sets `bIsOnline = (flags & 0x0008) == 0`) `[code]` |
| 4 | `0x0010` | `bPending` | pending member state `[code]` |
| 5 | `0x0020` | `bTank` | Tank combat role (`GroupDisplay.lua` `"$1n (Tank)"`, `RaidFrameBase.lua` `sprRaid_Icon_RoleTank`) `[code][lua][table]` |
| 6 | `0x0040` | `bHealer` | Healer combat role (`GroupDisplay.lua` `"$1n (Healer)"`, `RaidFrameBase.lua` `sprRaid_Icon_RoleHealer`) `[code][lua][table]` |
| 7 | `0x0080` | `bDPS` | DPS combat role (`GroupDisplay.lua` `"$1n (DPS)"`, `RaidFrameBase.lua` `sprRaid_Icon_RoleDPS`) `[code][lua][table]` |
| 8 | `0x0100` | `bMainTank` | raid Main Tank `[code]` |
| 9 | `0x0200` | `bMainAssist` | raid Main Assist `[code]` |
| 10 | `0x0400` | `bRaidAssistant` | raid assistant `[code]` |
| 11 | `0x0800` | `bReady` | ready-check affirmative `[code]` |
| 12 | `0x1000` | `bRoleLocked` | locks self role changes (`GroupDisplay.lua` posts `Group_RaidRoleLock` / `Group_RaidRoleUnlock` when this bit flips on `nMemberIdx == 1`) `[code][lua]` |
| 13 | `0x2000` | `bCanMark` | target-marker permission `[code]` |
| 14 | `0x4000` | `bHasSetReady` | ready-check answered `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are the field's offset in the client's in-memory struct.

## Behaviour

- **Primary group (`mgr + 0x40`):** `FUN_140602d20` (`0x140602d82..0x140602e68`) computes `changed = flags ^ *(uint32_t *)(member + 0x08)`, overwrites `*(uint32_t *)(member + 0x08) = flags`, and when `changed != 0` calls `FUN_1400fafe0(&tChangedFlags, changed, 0x140c39100, 0x0f)` and fires `Group_MemberFlagsChanged(nMemberIdx, bIsFromPromotion, tChangedFlags)` (`"ibT"`, 1-based `nMemberIdx = FUN_140605420 + 1`). Note that `tChangedFlags` carries **boolean delta bits** (`true` = bit flipped, `false` = bit unchanged), whereas Lua handlers read the **new** flag values by calling `GroupLib.GetGroupMember(nMemberIdx)` `[code][lua]`.
- **Secondary (stowed) group (`mgr + 0x48`):** `FUN_140602d20` (`0x140602e74..0x140602eb0`) updates `*(uint32_t *)(member + 0x08) = flags` silently without firing `Group_MemberFlagsChanged` `[code]`.
- **UI effect on role changes:** `GroupDisplay:OnGroupMemberFlags` (`GroupDisplay.lua:1150-1283`) logs chat messages for `bCanKick`, `bCanInvite`, `bDisconnected`, `bMainTank`, `bMainAssist`, `bRaidAssistant`, `bRoleLocked` (on self), and `bCanMark`, while `bTank` / `bHealer` / `bDPS` updates take effect silently on the next 50 ms `GroupUpdateTimer` portrait redraw (`"$1n (Tank/Healer/DPS)"`) and trigger `BuildMembers()` in `RaidFrameBase.lua` `[lua]`.

## Evidence

- Registry entry: opcode 1079 (`struct_size = 40`, `read = FUN_1400838c0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400838c0`, `FUN_1400852f0`, `FUN_1403ec6a0` at `0x1403f0604`, `FUN_140602d20`, `FUN_1400fafe0`, `0x140c39100`) matched all 5 wire fields, all 15 `0x140c39100` flag keys, delta-table construction (`changed = flags ^ old`), and `Group_MemberFlagsChanged` field-for-field. Kept `status: derived` because `unknown_8` (`+0x08`) is unread and member flag bit `0` (`0x01`) has an empty key string `[unproven]`.
