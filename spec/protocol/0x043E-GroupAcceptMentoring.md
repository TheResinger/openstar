---
opcode: 0x043E
name: GroupAcceptMentoring
direction: C2S
client_functions:
  write: FUN_140083320
  size: FUN_140083310
  sender: FUN_140742f20 (GroupLib.AcceptMentoring) -> FUN_1406050e0
status: derived
date: 2026-12-16
---

# 0x043E GroupAcceptMentoring (C2S)

Asks to mentor a group member (`ItemCharacterIdentity`) of the player's primary group. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world, grouped: sent by `GroupLib.AcceptMentoring(unit)` (`FUN_140742f20`): the unit argument (`FUN_1406622c0`) is found by id (`FUN_1403d90d0`) and its character identity (`unit + 0x1A0`) passed to `FUN_1406050e0`. That needs a primary group with members (`mgr + 0x40`, `group + 0x60`); with `world + 0x7258` set and its `+0x14` non-zero it fires `Group_Operation_Result` with result 23 (`MentoringNotAllowed`) for the player instead (`FUN_140604e20(mgr, mgr + 0x50, 0x17)`). Otherwise it sends when the player's own member is found (`FUN_14079ee60(group, mgr + 0x50, &idx)`) and the target is neither the player (`mgr + 0x50`) nor the member the player already mentors (own member `+0x110`), and the client's net object (`DAT_140c65808`) exists. The mentoring change comes back as [0x0441 GroupMentorChanged](_GROUPS.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | active primary group ID (`+0x00`, `group + 0x48`) |
| 1 | struct | ItemCharacterIdentity | `target` | the member to mentor `(realm_id, character_id)` (`+0x08..+0x17`, the unit's `+0x1A0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64 group_id` + `ItemCharacterIdentity`, the same `FUN_140083310` / `FUN_140083320` as [0x0428 GroupKick](0x0428-GroupKick.md)) and the sender (`FUN_140742f20 -> FUN_1406050e0`) are `[code]`.
- `[unproven]`: what `world + 0x7258` and its `+0x14` are (a state that forbids mentoring).
