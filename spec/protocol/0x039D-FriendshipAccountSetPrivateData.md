---
opcode: 0x039D
name: FriendshipAccountSetPrivateData
direction: C2S
client_functions:
  write: FUN_14009bc00
  size: FUN_14009bbb0
  sender: FUN_1405df990 <- FUN_14070ef80 (FriendshipLib.SetFriendPrivateData)
status: derived
date: 2026-11-18
---

# 0x039D FriendshipAccountSetPrivateData (C2S)

Sets the local player's private note (`data_type = 2`) on an account friend (`friend_uuid`). Sent through `FUN_1400161d0`: `0x0244{0x038C{frame}}` with `0x038C` selector `19` (`0x13`).

**Where in the flow:** in world (Level 1+ Social panel): sent by `FriendshipLib.SetFriendPrivateData(nFriendId, strPrivateNote)` (`FUN_14070ef80` -> `FUN_1405df990`). Confirmed by [0x03AE FriendshipAccountPrivateNoteUpdate](0x03AE-FriendshipAccountPrivateNoteUpdate.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `friend_uuid` | 64-bit account friendship ID (`+0x00`, `AccountFriendEntry.friend_uuid`) |
| 1 | 32 | u32 | `data_type` | private field selector (`+0x08`; `FUN_1405df990` always writes `2`) |
| 2 | str | wstring | `private_note` | private note text (`+0x10`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64 friend_uuid`, `u32 data_type`, `wstring private_note` via `FUN_14009bbb0` / `FUN_14009bc00`) and sender `FUN_1405df990` (`data_type = 2`, `FUN_1400161d0` selector `19`) are `[code][lua]`-proven.
- Sender checks (`FUN_1405df990`): the account friend by `nId` (none sends nothing); `data_type` 0 sends nothing; the note as text type 19 (else `FriendshipResult(nil, 10)`). No throttle. `FUN_14070ef80` sends nothing when argument 2 is an explicit nil.
