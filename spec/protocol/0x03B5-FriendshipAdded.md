---
opcode: 0x03B5
name: FriendshipAdded
direction: S2C
client_functions:
  read: FUN_14009bf00
  handler: FUN_1405dfe00 (world dispatcher case 0x1403f08df)
status: derived
date: 2026-11-18
---

# 0x03B5 FriendshipAdded (S2C)

Inserts or updates a single `CharacterFriendEntry` in `world + 0x6aa0` and fires `FriendshipAdd`.

**Where in the flow:** in world (Level 1+): sent when a character friend, ignore, or rival entry is created.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | CharacterFriendEntry | `entry` | added character social entry (`+0x00..+0x27`, `FUN_14009bf00 -> FUN_14009bd70`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`CharacterFriendEntry` via thunk `FUN_14009bf00 -> FUN_14009bd70`) and handler `FUN_1405dfe00` (`FriendshipAdd(nId)`, plus `FriendshipSuggestedRemove` if present in suggested list) are `[code][lua]`-proven.
