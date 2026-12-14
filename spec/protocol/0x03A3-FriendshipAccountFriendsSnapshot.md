---
opcode: 0x03A3
name: FriendshipAccountFriendsSnapshot
direction: S2C
client_functions:
  read: FUN_14009c6e0
  handler: FUN_1405e0bd0 (world dispatcher case 0x1403f0a15)
status: derived
date: 2026-11-18
---

# 0x03A3 FriendshipAccountFriendsSnapshot (S2C)

Delivers one or more account-friend records (`AccountFriendEntry[]`), populating `world + 0x6ac0` and firing `FriendshipAccountFriendsRecieved`.

**Where in the flow:** world entry and in world: sent at login for the account friend roster and when a new account friendship is established.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `AccountFriendEntry` records (`+0x00`) |
| 1 | count x struct | AccountFriendEntry[count] | `friends` | account friend entries (`*(+0x08)`, `FUN_14009c580`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count`, `AccountFriendEntry[count]` via `FUN_14009c6e0`) and handler `FUN_1405e0bd0` (`FriendshipAccountFriendsRecieved` — client spelling `'Recieved'`) are `[code][lua]`-proven.
