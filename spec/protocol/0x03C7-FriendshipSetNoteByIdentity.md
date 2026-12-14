---
opcode: 0x03C7
name: FriendshipSetNoteByIdentity
direction: C2S
client_functions:
  write: FUN_140086850
  size: FUN_140086800
  sender: FUN_1405de700 <- FUN_14070dad0 (FriendshipLib.SetNote)
status: derived
date: 2026-11-18
---

# 0x03C7 FriendshipSetNoteByIdentity (C2S)

Sets the note on a character social entry by `ItemCharacterIdentity`. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+ Social panel): sent by `FriendshipLib.SetNote(nId, strNote)` (`FUN_14070dad0` -> `FUN_1405de700`). Confirmed by [0x03C9 FriendshipNoteUpdated](0x03C9-FriendshipNoteUpdated.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `target` | target character `(realm_id, character_id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | str | wstring | `note` | new note text (`+0x10`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`ItemCharacterIdentity` + `wstring` via `FUN_140086800` / `FUN_140086850`) and sender `FUN_1405de700` (`FUN_1403f4740` selector `11`) are `[code][lua]`-proven.
