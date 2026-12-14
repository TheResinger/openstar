---
opcode: 0x044A
name: GroupReadyCheckStart
direction: C2S
client_functions:
  write: FUN_14007e540
  size: FUN_14007e4f0
  sender: FUN_140743c20 (GroupLib.ReadyCheck) -> FUN_140602020
status: derived
date: 2026-11-18
---

# 0x044A GroupReadyCheckStart (C2S)

Initiates a group/raid ready check with an optional message string. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 2+ Party / Raid): sent by `GroupLib.ReadyCheck(strMessage)` (`FUN_140743c20 -> FUN_140602020`, validated with text-type `11` via `FUN_1403e1170` while ready-check timer `manager + 0x70 == 0`). Server broadcasts `0x044B GroupReadyCheck` (`Group_ReadyCheck(nMemberIdx, strMessage)`, see [_GROUPS.md](_GROUPS.md)); members answer via [0x0408 GroupSetMemberFlags](0x0408-GroupSetMemberFlags.md) (`GroupLib.SetReady`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | active primary group ID (`+0x00`, `group + 0x48`) |
| 1 | str | wstring | `message` | optional ready-check prompt message (`+0x08`, `FUN_140336040`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64` + `wstring` via `FUN_14007e4f0` / `FUN_14007e540`) and `GroupLib.ReadyCheck` (`FUN_140743c20 -> FUN_140602020`) are `[code][lua]`-proven (consistent with [_GROUPS.md](_GROUPS.md)).
