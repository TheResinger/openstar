---
opcode: 0x03C6
name: FriendshipCharacterLevelUpdate
direction: S2C
client_functions:
  read: FUN_140086e70
  handler: FUN_1405e02a0 (world dispatcher case 0x1403f094d)
status: derived
date: 2026-11-18
---

# 0x03C6 FriendshipCharacterLevelUpdate (S2C)

Updates the cached character level (`u32`) of a character friend (`ItemCharacterIdentity`) and fires `FriendshipUpdate`.

**Where in the flow:** in world (Level 1+): sent when an online character friend levels up.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `character` | friend `(realm_id, character_id)` (`+0x00..+0x0f`, `FUN_1400852f0`) |
| 1 | 32 | u32 | `level` | updated character level (`+0x10`, stored at `entry + 0xe8`, Lua `nLevel`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`ItemCharacterIdentity` + `u32 level` = `110` bits `0x6e` via `FUN_140086e70`) and handler `FUN_1405e02a0` (`FriendshipUpdate(nId)`) are `[code][lua]`-proven.
