---
opcode: 0x03CA
name: FriendshipOnlineStatusUpdate
direction: S2C
client_functions:
  read: FUN_14009bf10
  handler: FUN_1405e01d0 (world dispatcher case 0x1403f0937)
status: derived
date: 2026-11-18
---

# 0x03CA FriendshipOnlineStatusUpdate (S2C)

Updates the online/offline state and `last_online_days` (`f32`) for a character friend (`ItemCharacterIdentity`), firing `FriendshipUpdate` and `FriendshipUpdateOnline`.

**Where in the flow:** world entry and in world: sent after `0x03BE` login snapshot and whenever a character friend logs in (`0.0`) or logs out (`> 0.0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `character` | friend `(realm_id, character_id)` (`+0x00..+0x0f`, `FUN_1400852f0`) |
| 1 | 32 | f32 | `last_online_days` | `0.0` when currently online (`fLastOnline = 0`), else elapsed days offline (`+0x10`, `FUN_14006c1c0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`ItemCharacterIdentity` + `f32` = `110` bits `0x6e` via `FUN_14009bf10`) and handler `FUN_1405e01d0` -> `FUN_1405df4e0` -> `FUN_1405e2a30` (`FriendshipUpdate` + `FriendshipUpdateOnline`) are `[code][lua]`-proven.
