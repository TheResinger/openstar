---
opcode: 0x03AD
name: FriendshipAccountPublicNoteUpdate
direction: S2C
client_functions:
  read: FUN_1400980f0
  handler: FUN_1405e1200 (world dispatcher case 0x1403f0a6d)
status: derived
date: 2026-11-18
---

# 0x03AD FriendshipAccountPublicNoteUpdate (S2C)

Updates the public account status note for either the local player (`account_key == 0`) or an account friend.

**Where in the flow:** in world (Level 1+): fires `FriendshipAccountPersonalStatusUpdate` (self) or `FriendshipAccountDataUpdate(nId)` (friend).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `account_key` | `0` for local player personal note, else `AccountFriendEntry.account_key` (`+0x00`) |
| 1 | str | wstring | `public_note` | updated public account note (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 account_key` + `wstring` via `FUN_1400980f0`) and handler `FUN_1405e1200` are `[code][lua]`-proven.
