---
opcode: 0x0467
name: GroupMemberLocation
direction: S2C
client_functions:
  read: FUN_1400841d0 (nested FUN_1400852f0, FUN_1400a8bf0)
  dispatcher: 0x1403f0691
  handler: FUN_140603450
status: derived
date: 2026-11-19
---

# 0x0467 GroupMemberLocation (S2C)

Updates a group member's realm, world, and instance keys (`GroupMemberLocationInfo` + `in_group_instance`) and schedules a throttled `Group_Updated()` event ([_GROUPS.md](_GROUPS.md)) `[code]`.

**Where in the flow:** in world — sent when a group member changes world or instance `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | target 64-bit group ID (`+0x00`, matched against primary `mgr + 0x40` or secondary `mgr + 0x48`) `[code]` |
| 1 | struct | ItemCharacterIdentity | `member` | target member `(realm_id, character_id)` (`+0x08..+0x17`, `FUN_1400852f0`; **must** already be in the group roster, see Behaviour) `[code]` |
| 2 | struct | GroupMemberLocationInfo | `location` | `(realm_id, world_id, instance_key_a, instance_key_b)` (`+0x18..+0x37`, read by `FUN_1400a8bf0` -> `member + 0xD0/+0xD4/+0xD8/+0xE0`; see [GroupMemberLocationInfo](_STRUCTS.md#groupmemberlocationinfo)) `[code]` |
| 3 | 1 | bool | `in_group_instance` | `GroupLib.IsMemberInGroupInstance(idx)` (`+0x38` -> `member + 0xE8`; `GroupLib.CanGotoGroupInstance` requires `0` on the local player) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- Queried by `GroupLib.InInstanceWithMember`, `GroupLib.IsMemberInGroupInstance`, and `GroupLib.CanGotoGroupInstance` `[code]`.
- **Client null-dereference hazard:** like [0x0466](0x0466-GroupMemberStats.md), `FUN_140603450` dereferences the looked-up member pointer without a `NULL` check when `group_id` matches an active group — only send `0x0467` for already-added members `[code]`.

## Evidence

- Registry entry: opcode 1127 (`struct_size = 64`, `read = FUN_1400841d0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400841d0`, `FUN_1400852f0`, `FUN_1400a8bf0`, `FUN_1403ec6a0` at `0x1403f0691`, `FUN_140603450`) matched `group_id` + `member` + `GroupMemberLocationInfo` + `in_group_instance` field-for-field, documented the null-deref hazard in `FUN_140603450`, and expanded the compact stub into the standard table format with `evidence/0x0467/notes.md`. Kept `status: derived` because the exact server meaning of the two 32-bit instance keys (`instance_key_a`, `instance_key_b`) beyond equality comparison in `InInstanceWithMember` remains `[unproven]`.
