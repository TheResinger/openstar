---
opcode: 0x0411
name: GroupGotoInstance
direction: C2S
client_functions:
  write: FUN_14007d840
  size: FUN_14007d830
  sender: FUN_140744610 (GroupLib.GotoGroupInstance)
  uses: FUN_140601fb0 (CanGotoGroupInstance)
status: derived
date: 2026-11-19
---

# 0x0411 GroupGotoInstance (C2S)

Requests transferring the local player into the active group's non-matchmade world instance `[code]`. Sent through `FUN_1403f4740` (`0x0244{0x038C{frame}}`, `0x038C` selector `11`) `[code]`.

**Where in the flow:** in world — sent by `GroupLib.GotoGroupInstance()` (`FUN_140744610`) when a group member clicks the "Teleport to Group Instance" control in `GroupDisplayOptions.lua` (contrast with [0x0606 TransferIntoMatch](0x0606-TransferIntoMatch.md), which transfers into a Content Finder matchmade instance via `MatchingGameLib.TransferIntoMatch`) `[code][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | active primary group ID (`+0x00`, loaded from `*(primary_group + 0x48)`) `[code]` |

Types: `u64` = 64-bit unsigned integer, LSB first in the bitstream.

## Behaviour

- `FUN_140744610` sends `0x0411` only when `primary_group` (`*(world + 0x6c50)`) is non-null and `FUN_140601fb0(world + 0x6c10)` (`GroupLib.CanGotoGroupInstance`, `FUN_1407445c0`) returns non-zero `[code]`.
- `FUN_140601fb0` requires all of the following on the local player's `GroupMember` record (`primary_group.members[self_idx]`) `[code]`:
  1. `member.in_group_instance == 0` (`*(int *)(member + 0xe8) == 0`, populated by [0x0467 GroupMemberLocation](0x0467-GroupMemberLocation.md)).
  2. `World.tbl` row for `member.world_id` (`*(u32 *)(member + 0xd4)`, also populated by `0x0467`) exists (`!= NULL`).
  3. `world_row.type` (`+0x14`) is either `> 8` or has bit `world_row.type` clear in `0x1a4` (i.e. `type` is **not** `2`, `5`, `7`, or `8`) `[code][table]`.
- Consequently, if the server has not sent [0x0467 GroupMemberLocation](0x0467-GroupMemberLocation.md) for the local player with a valid `world_id` and `in_group_instance = 0`, `CanGotoGroupInstance()` returns `false` and `GotoGroupInstance()` is a no-op `[code]`.

## Confidence and open questions

- Wire layout (`64`-bit `group_id` via `FUN_14007d840`), `FUN_140744610` sender, and `FUN_140601fb0` precondition gate are `[code]`-proven (consistent with [_GROUPS.md](_GROUPS.md)).
- Server-side validation of which group instance to transfer into when multiple members are in different instances is `[unproven]` on the client; successful transfer uses the standard [0x00AD WorldEntryPrepare](0x00AD-WorldEntryPrepare.md) world-change sequence followed by [0x0467](0x0467-GroupMemberLocation.md) (`in_group_instance = 1`) `[code]`.
