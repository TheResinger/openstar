---
opcode: 0x0466
name: GroupMemberStats
direction: S2C
client_functions:
  read: FUN_140083d30 (nested FUN_1400852f0, FUN_1400823c0)
  dispatcher: 0x1403f067b
  handler: FUN_140603380
  uses: FUN_140607490 (apply member stats), FUN_1406054d0 (`GroupLib.GetGroupMember`), FUN_1401c9770 (half-to-float)
status: derived
date: 2026-11-19
---

# 0x0466 GroupMemberStats (S2C)

Updates cached level, binary16 vitals, phase visibility masks, and path on an existing member of `group_id` and schedules a throttled `Group_Updated()` event ([_GROUPS.md](_GROUPS.md)) `[code]`.

**Where in the flow:** in world — sent periodically or on stat changes for group members `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | target 64-bit group ID (`+0x00`, matched against primary `mgr + 0x40` or secondary `mgr + 0x48`) `[code]` |
| 1 | struct | ItemCharacterIdentity | `member` | target member `(realm_id, character_id)` (`+0x08..+0x17`, `FUN_1400852f0`; **must** already be in the group roster, see Behaviour) `[code]` |
| 2 | 7 | u8 | `level` | character level (`+0x18`, `FUN_14006be30` -> `member + 0x78`, Lua `nLevel`) `[code]` |
| 3 | 7 | u8 | `effective_level` | mentored/rallied level (`+0x19`, `FUN_14006be30` -> `member + 0x7C`, Lua `nEffectiveLevel`) `[code]` |
| 4 | 17 | bits | `matching_eligibility` | 17-bit `MatchingMapPrerequisite.tbl` (`matchingEligibilityFlagEnum`) bitmask (`+0x1C` -> `member + 0x98`, same slot as `GroupMemberInfo.matching_eligibility` and [0x05B8](0x05B8-MatchingEligibilityUpdate.md); checked per party member by `FUN_1405c2fd0` `DoesGroupMeetRequirements`, returning `Result = 45` `GroupMemberPrivilegeRestricted` on mismatch; `MatchingMapPrerequisite.tbl` has `0` rows in Build 16042) `[code][table]` |
| 5 | 16 | u16 | `unknown_20` | half float: `+0x20` unpacked via `FUN_1401c9770` into `member + 0x9C`, unread by `GroupLib` `[code][unproven]` |
| 6 | 5 x struct | GroupMemberStatPair[5] | `unknown_22` | five `{u16, u8}` pairs (`+0x22..+0x35`, `FUN_1400823c0` -> `member + 0x84`, unread by `GroupLib`) `[code][unproven]` |
| 7 | 16 | u16 | `health` | half float: `+0x36` unpacked via `FUN_1401c9770` and truncated to integer Lua `nHealth` `[code]` |
| 8 | 16 | u16 | `health_max` | half float: `+0x38` -> Lua `nHealthMax` `[code]` |
| 9 | 16 | u16 | `shield` | half float: `+0x3A` -> Lua `nShield` `[code]` |
| 10 | 16 | u16 | `shield_max` | half float: `+0x3C` -> Lua `nShieldMax` `[code]` |
| 11 | 16 | u16 | `interrupt_armor` | half float: `+0x3E` -> Lua `nInterruptArmor` `[code]` |
| 12 | 16 | u16 | `interrupt_armor_max` | half float: `+0x40` -> Lua `nInterruptArmorMax` `[code]` |
| 13 | 16 | u16 | `absorption` | half float: `+0x42` -> Lua `nAbsorption` `[code]` |
| 14 | 16 | u16 | `absorption_max` | half float: `+0x44` -> Lua `nAbsorptionMax` `[code]` |
| 15 | 16 | u16 | `mana` | half float: `+0x46` -> float Lua `nMana` `[code]` |
| 16 | 16 | u16 | `mana_max` | half float: `+0x48` -> float Lua `nManaMax` `[code]` |
| 17 | 16 | u16 | `healing_absorb` | half float: `+0x4A` -> Lua `nHealingAbsorb` `[code]` |
| 18 | 16 | u16 | `healing_absorb_max` | half float: `+0x4C` -> Lua `nHealingAbsorbMax` `[code]` |
| 19 | 32 | u32 | `phases_i_see` | member's **occupied** phase mask (`player_phase_mask`, `+0x50` -> `member + 0xEC`; `GroupLib.GetMemberVisibility(idx).bCanISee` tests `(member_occupied & *(world + 0x6750)) != 0`, see [0x0171](0x0171-PlayerPhaseMasks.md) & [../rules/phasing.md](../rules/phasing.md) `§5`) `[code]` |
| 20 | 32 | u32 | `phases_see_me` | member's **visible** phase mask (`visible_phase_mask`, `+0x54` -> `member + 0xF0`; `bCanSeeMe` tests `(member_visible & *(world + 0x674C)) != 0`) `[code]` |
| 21 | 3 | bits | `path` | `PlayerPathLib.PlayerPathType` (`+0x58`, `0..3` -> `member + 0x70`, Lua `ePathType`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `u16` rows marked `half float:` are IEEE 754 binary16 values widened by `FUN_1401c9770`; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are the field's offset in the client's in-memory struct.

## Behaviour

- `GroupLib.GetGroupMember(idx)` (`FUN_1406054d0`) returns these cached vitals **only when the member's unit is not spawned locally in `world`**; when the member's unit is in range, live unit properties override the `0x0466` cache `[code]`.
- **Mandatory initial send for phase masks (`member + 0xEC` / `member + 0xF0`):** `GroupMember` construction (`FUN_14079e980`) and the `0x0427`/`0x0405` join/add copy helper (`FUN_140607120`) **never write `member + 0xEC` or `member + 0xF0`**, and `GroupLib.GetMemberVisibility(idx)` (`FUN_140744860`) **always** reads `member + 0xEC`/`+0xF0` even when the member's unit is in local AOI. The server **must** send `0x0466` immediately after `0x0427` / `0x0405` (with `{1, 1}` in base phase) and re-broadcast `0x0466` whenever a member's phase masks change, or `GroupDisplay.lua:842` will show a false `Group_WrongPhaseMember` icon `[code][lua]`.
- **Client null-dereference hazard:** when `group_id` matches an active group, `FUN_140603380` looks `member` up in the group roster and passes the returned pointer straight into `FUN_140607490` without a `NULL` check — the server **must** only send `0x0466` for members already added via `0x0427` or `0x0405` `[code]`.

## Evidence

- Registry entry: opcode 1126 (`struct_size = 96`, `read = FUN_140083d30`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140083d30`, `FUN_1400852f0`, `FUN_1400823c0`, `FUN_1403ec6a0` at `0x1403f067b`, `FUN_140603380`, `FUN_140607490`, `FUN_1406054d0`) matched all 22 wire fields field-for-field, normalized `half` / `GroupMemberStatPair[5]` / `ItemCharacterIdentity` for schema generation, documented the null-deref hazard in `FUN_140603380`, and created `evidence/0x0466/notes.md`. Kept `status: derived` because `unknown_1c`, `unknown_20`, and `unknown_22` are unread by `GroupLib` `[unproven]`.
