---
opcode: 0x03AE
name: FriendshipAccountPrivateNoteUpdate
direction: S2C
client_functions:
  read: FUN_14009bf70
  handler: FUN_1405e1940 (world dispatcher case 0x1403f0b0e)
status: derived
date: 2026-11-18
---

# 0x03AE FriendshipAccountPrivateNoteUpdate (S2C)

Updates the private note stored on an account friend (`friend_uuid`) and fires `FriendshipAccountDataUpdate`.

**Where in the flow:** in world (Level 1+): reply to [0x039D FriendshipAccountSetPrivateData](0x039D-FriendshipAccountSetPrivateData.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `friend_uuid` | 64-bit account friendship ID (`+0x00`) |
| 1 | str | wstring | `private_note` | updated private note (`+0x08`, Lua `strPrivateNote`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64 friend_uuid` + `wstring` via `FUN_14009bf70`) and handler `FUN_1405e1940` (`FriendshipAccountDataUpdate(nId)`) are `[code][lua]`-proven.
