---
opcode: 0x0446
name: GroupPromote
direction: C2S
client_functions:
  write: FUN_140083320
  size: FUN_140083310
  sender: FUN_140742bd0 (GroupLib.Promote) -> FUN_140601b80
status: derived
date: 2026-11-18
---

# 0x0446 GroupPromote (C2S)

Requests promoting another group member (`ItemCharacterIdentity`) to group/raid leader. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 2+ Party / Raid): sent by `GroupLib.Promote(nMemberIdx)` (`FUN_140742bd0 -> FUN_140601b80`). Server broadcasts `0x0447 GroupLeaderChanged` (and `0x0437 GroupMemberFlagsChanged` with `from_promotion = 1`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | active primary group ID (`+0x00`, `group + 0x48`) |
| 1 | struct | ItemCharacterIdentity | `target` | new leader `(realm_id, character_id)` (`+0x08..+0x17`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64` + `ItemCharacterIdentity`, `142` bits via `FUN_140083310` / `FUN_140083320`, shared with `0x0428 GroupKick`) and `GroupLib.Promote` (`FUN_140742bd0 -> FUN_140601b80`) are `[code][lua]`-proven (consistent with [_GROUPS.md](_GROUPS.md)).
