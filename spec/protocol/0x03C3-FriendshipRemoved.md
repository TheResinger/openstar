---
opcode: 0x03C3
name: FriendshipRemoved
direction: S2C
client_functions:
  read: FUN_1400806f0
  handler: FUN_1405e04b0 (world dispatcher case 0x1403f08f5)
status: derived
date: 2026-11-18
---

# 0x03C3 FriendshipRemoved (S2C)

Removes `friendship_uuid` from `world + 0x6aa0` and fires `FriendshipRemove` followed by `FriendshipPostRemove`.

**Where in the flow:** in world (Level 1+): sent after [0x03C1 FriendshipRemoveByIdentity](0x03C1-FriendshipRemoveByIdentity.md) or [0x03C2 FriendshipRemoveByName](0x03C2-FriendshipRemoveByName.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `friendship_uuid` | 64-bit character social entry ID removed (`+0x00`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`64`-bit `u64` via `FUN_1400806f0`) and handler `FUN_1405e04b0` (`FriendshipRemove(nId)` + `FriendshipPostRemove`) are `[code][lua]`-proven.
