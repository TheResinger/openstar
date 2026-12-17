---
opcode: 0x0408
name: GroupSetMemberFlags
direction: C2S
client_functions:
  write: FUN_140082f10
  size: FUN_140082f00
  sender: FUN_140601d20 (GroupLib.Set* FUN_1407430c0..FUN_140743b20 & /pset* FUN_14063c060..FUN_14063cb20), FUN_1407432c0 (GroupLib.SetReady), FUN_14063c240 (/psetready)
status: derived
date: 2026-11-20
---

# 0x0408 GroupSetMemberFlags (C2S)

Requests updating a group member's 32-bit role/permission/ready flag word along with the XOR mask of changed bits. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11` `[code]`.

**Where in the flow:** in world (Level 2+ Party / Raid): sent by `GroupLib` member-flag setters (`FUN_1407430c0..FUN_140743b20` -> `FUN_140601d20`), `/pset*` slash commands (`FUN_14063c060..FUN_14063cb20` -> `FUN_140601d20`), `GroupLib.SetReady(bReady)` (`FUN_1407432c0`), and `/psetready` (`FUN_14063c240`, `LocalizedText` `0x560b6`). Server validates permissions/lock and broadcasts [0x0437 GroupMemberFlagsChanged](0x0437-GroupMemberFlagsChanged.md) (see [_GROUPS.md](_GROUPS.md) and [../rules/group-finder.md](../rules/group-finder.md)) `[code][table][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | active primary group ID (`+0x00`, `group + 0x48`) `[code]` |
| 1 | struct | ItemCharacterIdentity | `target` | member `(realm_id, character_id)` (`+0x08..+0x17`, `member + 0x10/+0x18`) `[code]` |
| 2 | 32 | u32 | `flags` | full requested member flag bitmask (`+0x18`, computed from `*(uint32_t *)(member + 0x08)` with the target bit set/cleared; `SetReady` also sets `bHasSetReady = 0x4000`) `[code]` |
| 3 | 32 | u32 | `changed_mask` | `old_flags ^ flags` bitmask of modified bits (`+0x1c`; `FUN_140601d20` has no check on it and sends even when `changed_mask == 0`, returning 1 whenever the group and member exist) `[code]` |

### Client senders & flag bits (`0x140c39100`) `[code][table][lua]`

| mask | Lua key | `GroupLib` Lua wrapper | Slash command (`LocalizedText` ID -> handler) |
|---|---|---|---|
| `0x0002` | `bCanInvite` | `SetInvitePermission(nIdx, bSet)` (`FUN_1407431c0`) | `/psetinvite` (`0x31347` -> `FUN_14063c060`) |
| `0x0004` | `bCanKick` | `SetKickPermission(nIdx, bSet)` (`FUN_1407430c0`) | `/psetkick` (`0x31346` -> `FUN_14063c150`) |
| `0x0020` | `bTank` | `SetRoleTank(nIdx, bSet)` (`FUN_140743620`) | `/psetRoleTank` (`0x560bd` -> `FUN_14063c670`) |
| `0x0040` | `bHealer` | `SetRoleHealer(nIdx, bSet)` (`FUN_140743520`) | `/psetRoleHealer` (`0x560bc` -> `FUN_14063c580`) |
| `0x0080` | `bDPS` | `SetRoleDPS(nIdx, bSet)` (`FUN_140743420`) | `/psetRoleDps` (`0x560bb` -> `FUN_14063c490`) |
| `0x0100` | `bMainTank` | `SetMainTank(nIdx, bSet)` (`FUN_140743820`) | `/psetMainTank` (`0x560c2` -> `FUN_14063c850`) |
| `0x0200` | `bMainAssist` | `SetMainAssist(nIdx, bSet)` (`FUN_140743920`) | `/psetMainAssist` (`0x560c5` -> `FUN_14063c940`) |
| `0x0400` | `bRaidAssistant` | `SetRaidAssistant(nIdx, bSet)` (`FUN_140743720`) | `/psetRaidAssistant` (`0x560c0` -> `FUN_14063c760`) |
| `0x0800 \| 0x4000` | `bReady` + `bHasSetReady` | `SetReady(bReady)` (`FUN_1407432c0`) | `/psetready` (`0x560b6` -> `FUN_14063c240`) |
| `0x1000` | `bRoleLocked` | `SetRoleLocked(nIdx, bSet)` (`FUN_140743a20`) | `/psetRoleLocked` (`0x560c6` -> `FUN_14063ca30`) |
| `0x2000` | `bCanMark` | `SetCanMark(nIdx, bSet)` (`FUN_140743b20`) | `/psetCanMark` (`0x561b9` -> `FUN_14063cb20`) |

- **UI caller notes:** Stock 5-player party UI (`GroupDisplay.lua`, `GroupDisplayOptions.lua`, `ContextMenuPlayer.lua`) has **no** button calling `GroupLib.SetRole*`; manual role buttons exist in stock UI only on `RaidFrameBase.lua` (`SelfConfigSetAs*`, hidden when `bRoleLocked` is true) and `RaidFrameLeaderOptions.lua` (`SetTankBtn`, `SetHealBtn`, `SetDPSBtn`, `LockAllRolesBtn`), which call `SetRole*(idx, false)` and `SetRole*(idx, true)` as separate single-bit `0x0408` messages when switching roles `[code][lua]`.

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64`, `ItemCharacterIdentity`, `u32 flags`, `u32 changed_mask`, `206` bits via `FUN_140082f00` / `FUN_140082f10`) and all `GroupLib.Set*` + `/pset*` senders are `[code][lua][table]`-proven (consistent with [_GROUPS.md](_GROUPS.md)).
- Server-side permission enforcement (e.g. non-leader/non-assistant members blocked from changing `0x0020`/`0x0040`/`0x0080` when `bRoleLocked` `0x1000` is set, and non-leaders blocked from setting permissions on others) is server-authoritative (`[unproven]` exact failure `GroupLib.ActionResult = 12` `MemberFlagsFailed` cases).
