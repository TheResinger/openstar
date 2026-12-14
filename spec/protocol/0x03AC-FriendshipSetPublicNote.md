---
opcode: 0x03AC
name: FriendshipSetPublicNote
direction: C2S
client_functions:
  write: FUN_14007ae80
  size: FUN_14007ae30
  sender: FUN_1405df1b0 <- FUN_14070e530 (FriendshipLib.SetPublicNote)
status: derived
date: 2026-11-18
---

# 0x03AC FriendshipSetPublicNote (C2S)

Sets the local player's public account status note visible to account friends. Sent through `FUN_1400161d0`: `0x0244{0x038C{frame}}` with `0x038C` selector `19` (`0x13`).

**Where in the flow:** in world (Level 1+ Social panel): sent by `FriendshipLib.SetPublicNote(strPublicNote)` (`FUN_14070e530` -> `FUN_1405df1b0`). Confirmed via [0x03AD FriendshipAccountPublicNoteUpdate](0x03AD-FriendshipAccountPublicNoteUpdate.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `public_note` | new public account status note (`+0x00`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`wstring` via `FUN_14007ae30` / `FUN_14007ae80`) and sender `FUN_1405df1b0` (`FUN_1400161d0` selector `19`) are `[code][lua]`-proven.
