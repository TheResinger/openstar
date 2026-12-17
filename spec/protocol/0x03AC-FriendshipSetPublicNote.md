---
opcode: 0x03AC
name: FriendshipSetPublicNote
direction: C2S
client_functions:
  write: FUN_14007ae80
  size: FUN_14007ae30
  sender: FUN_1405df1b0 <- FUN_14070eee0 (FriendshipLib.SetPublicNote)
status: derived
date: 2026-11-18
---

# 0x03AC FriendshipSetPublicNote (C2S)

Sets the local player's public account status note visible to account friends. Sent through `FUN_1400161d0`: `0x0244{0x038C{frame}}` with `0x038C` selector `19` (`0x13`).

**Where in the flow:** in world (Level 1+ Social panel): sent by `FriendshipLib.SetPublicNote(strPublicNote)` (`FUN_14070eee0` -> `FUN_1405df1b0`). Confirmed via [0x03AD FriendshipAccountPublicNoteUpdate](0x03AD-FriendshipAccountPublicNoteUpdate.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `public_note` | new public account status note (`+0x00`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Before sending, `FUN_1405df1b0` (all `[code]`): returns silently unless the account-friend throttle `FUN_1405df7c0` passes (manager `+0x308` null, and at least 800 ms on the client clock `DAT_140c636a8` since the last account request at manager `+0x00`, else `FriendshipResult` `30` `ThrottledRequest`); fires `FriendshipResult(nil, 33 InvalidPublicNote)` (**PROVISIONAL:** the client's own enum has `FriendshipResult_InvalidPublicNote` = 32 and 33 = `InvalidPublicDisplayName`, so either the code or its name here is misread; re-read the constant) when `FUN_1403e1170(note, 20)` (`CodeEnumUserText` 20) rejects the note and `FriendshipResult(nil, 31 ContainsProfanity)` when the word filter (`DAT_140c65890` vtable `+0x08`) does; sends nothing while the presence copy at manager `+0x290` is `4`.
- Wire layout (`wstring` via `FUN_14007ae30` / `FUN_14007ae80`) and sender `FUN_1405df1b0` (`FUN_1400161d0` selector `19`) are `[code][lua]`-proven.
