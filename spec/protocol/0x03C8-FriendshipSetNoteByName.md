---
opcode: 0x03C8
name: FriendshipSetNoteByName
direction: C2S
client_functions:
  write: FUN_14009b700
  size: FUN_14009b630
  sender: FUN_1405de650 <- FUN_1405e3940 (/friendNote)
status: derived
date: 2026-11-18
---

# 0x03C8 FriendshipSetNoteByName (C2S)

Sets the note on a character friend by character name and optional realm name. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+): sent by `/friendNote <name> <note>` (`FUN_1405e3940`, `LocalizedText` `0xbc071` -> `FUN_1405de650`). Confirmed by [0x03C9 FriendshipNoteUpdated](0x03C9-FriendshipNoteUpdated.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `character_name` | target character name (`+0x00`) |
| 1 | str | wstring | `realm_name` | target realm name, or empty string for local realm (`+0x08`) |
| 2 | str | wstring | `note` | new note text (`+0x10`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (three `wstring`s via `FUN_14009b630` / `FUN_14009b700`) and `/friendNote` sender `FUN_1405e3940 -> FUN_1405de650` (`FUN_1403f4740` selector `11`) are `[code][table]`-proven.
