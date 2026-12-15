---
opcode: 0x03BA
name: FriendshipInvitesSnapshot
direction: S2C
client_functions:
  read: FUN_14009c100
  handler: FUN_1405e05d0 (world dispatcher case 0x1403f0963)
status: derived
date: 2026-11-18
---

# 0x03BA FriendshipInvitesSnapshot (S2C)

Delivers incoming character-level friend invitations (`CharacterFriendInvite[]`), adding each invite whose `invite_uuid` is new to the friendship manager (`world + 0x6838`) and firing `FriendshipInvitesRecieved(tNewInvites)` with a table of the new invites (`FUN_1405db6b0` each).

**Where in the flow:** world entry and in world: sent at login and whenever a new character friend request arrives.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 16 | u16 | `count` | number of `CharacterFriendInvite` records (`+0x00`, `FUN_14006bf60`) |
| 1 | count x struct | CharacterFriendInvite[count] | `invites` | incoming character friend invitations (`*(+0x08)`, `FUN_14009bfd0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u16 count`, `CharacterFriendInvite[count]` via `FUN_14009c100`) and handler `FUN_1405e05d0` (`FriendshipInvitesRecieved` — client spelling `'Recieved'`) are `[code][lua]`-proven.
- Corrected 2026-12-14 from `FUN_1405e05d0` / `FUN_1405db4d0` / `FUN_14070d6e0`: each new invite (`0x80` bytes) gets `nId` = `++mgr[+0x288]` (the counter the character entries share) and is pushed at the head of the list at `mgr + 0x260` (`world + 0x6a98`, next at `+0x68`) that `FriendshipLib.GetInviteList` walks (newest first); it is hashed by `nId` (`+0xc8`) and uuid (`+0xf0`). The earlier `world + 0x6b08` was wrong.
