---
opcode: 0x03B0
name: FriendshipAccountRemoved
direction: S2C
client_functions:
  read: FUN_1400806f0
  handler: FUN_1405e0f80 (world dispatcher case 0x1403f0a2b)
status: derived
date: 2026-11-18
---

# 0x03B0 FriendshipAccountRemoved (S2C)

Removes `friend_uuid` from the client's account-friend roster (`world + 0x6ac0`) and fires `FriendshipAccountFriendRemoved`.

**Where in the flow:** in world (Level 1+): sent after [0x03AF FriendshipAccountRemove](0x03AF-FriendshipAccountRemove.md) or when the other account removes the friendship.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `friend_uuid` | 64-bit account friendship ID removed (`+0x00`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`64`-bit `u64` via `FUN_1400806f0`) and handler `FUN_1405e0f80` (`FriendshipAccountFriendRemoved(nId)`) are `[code][lua]`-proven.
