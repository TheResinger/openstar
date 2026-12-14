---
opcode: 0x042B
name: GroupLeave
direction: C2S
client_functions:
  write: FUN_140082c10
  size: FUN_140082c00
  sender: FUN_140743070 (GroupLib.LeaveGroup), FUN_140742af0 (GroupLib.DisbandGroup), FUN_14063d250 (/leave), FUN_14063bb90 (/disband)
status: derived
date: 2026-11-18
---

# 0x042B GroupLeave (C2S)

Requests leaving (`disband = 0`) or disbanding (`disband = 1`) the player's current primary group. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 2+ Party / Raid): sent by `GroupLib.LeaveGroup()` (`FUN_140743070`), `/leave` (`FUN_14063d250`, `0x26c48`), `GroupLib.DisbandGroup()` (`FUN_140742af0`), or `/disband` (`FUN_14063bb90`, `0x80b3f`). Server replies with `0x042D GroupLeft` (`Left = 3` or `Disband = 4`) and `0x0450 GroupMemberRemoved`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | active primary group ID (`+0x00`, `group + 0x48`) |
| 1 | 1 | bool | `disband` | `0` to leave the group, `1` to disband the entire group (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64 group_id` + `1`-bit `disband`, `65` bits via `FUN_140082c00` / `FUN_140082c10`), `LeaveGroup`/`DisbandGroup`, and `/leave`/`/disband` are `[code][lua][table]`-proven (consistent with [_GROUPS.md](_GROUPS.md)).
