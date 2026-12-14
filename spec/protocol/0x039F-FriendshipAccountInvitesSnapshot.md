---
opcode: 0x039F
name: FriendshipAccountInvitesSnapshot
direction: S2C
client_functions:
  read: FUN_14009c390
  handler: FUN_1405e1c10 (world dispatcher case 0x1403f09e9)
status: derived
date: 2026-11-18
---

# 0x039F FriendshipAccountInvitesSnapshot (S2C)

Delivers one or more incoming account-friend invitations (`AccountFriendInvite[]`), storing them in `world + 0x6b28` and firing `FriendshipAccountInvitesRecieved`.

**Where in the flow:** world entry and in world: sent at login and whenever new account-friend invitations arrive.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unknown_0` | 32-bit header word (`+0x00`, not read by `FUN_1405e1c10`) |
| 1 | 32 | u32 | `count` | number of `AccountFriendInvite` entries (`+0x04`) |
| 2 | count x struct | AccountFriendInvite[count] | `invites` | incoming account friend invitations (`*(+0x08)`, `FUN_14009c2e0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 unknown_0`, `u32 count`, `AccountFriendInvite[count]` via `FUN_14009c390`) and handler `FUN_1405e1c10` (`FriendshipAccountInvitesRecieved` — client spelling `'Recieved'`) are `[code][lua]`-proven.
- Meaning of `unknown_0` is `[inferred]` (unused status/total count; ignored by `FUN_1405e1c10`).
