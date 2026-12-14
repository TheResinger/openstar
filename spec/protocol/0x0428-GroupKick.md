---
opcode: 0x0428
name: GroupKick
direction: C2S
client_functions:
  write: FUN_140083320
  size: FUN_140083310
  sender: FUN_140742b40 (GroupLib.Kick) -> FUN_140601ad0
status: derived
date: 2026-11-18
---

# 0x0428 GroupKick (C2S)

Requests kicking a member (`ItemCharacterIdentity`) from the player's group. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 2+ Party / Raid): sent by `GroupLib.Kick(nMemberIdx)` (`FUN_140742b40 -> FUN_140601ad0`, refused locally if targeting self). Kicked player receives `0x042D GroupLeft(Kicked = 1)` and remaining members receive `0x0450 GroupMemberRemoved(Kicked = 1)`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | active primary group ID (`+0x00`, `group + 0x48`) |
| 1 | struct | ItemCharacterIdentity | `target` | member `(realm_id, character_id)` to remove (`+0x08..+0x17`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64 group_id` + `ItemCharacterIdentity`, `142` bits via `FUN_140083310` / `FUN_140083320`) and `GroupLib.Kick` (`FUN_140742b40 -> FUN_140601ad0`) are `[code][lua]`-proven (consistent with [_GROUPS.md](_GROUPS.md)).
