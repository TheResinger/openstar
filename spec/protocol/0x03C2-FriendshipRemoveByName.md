---
opcode: 0x03C2
name: FriendshipRemoveByName
direction: C2S
client_functions:
  write: FUN_14009b500
  size: FUN_14009b470
  sender: FUN_1405e3190 (/unfriend, /unignore, /unrival <name>)
status: derived
date: 2026-11-18
---

# 0x03C2 FriendshipRemoveByName (C2S)

Removes a character social relationship (`Friend`, `Ignore`, or `Rival`) by character name and optional realm name. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+): sent by `/unfriend <name>` (`0x5b649`), `/unignore <name>` (`0x5b64d`), or `/unrival <name>` (`0x5d113`) via the named-argument branch of `FUN_1405e3190`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `character_name` | target character name (`+0x00`) |
| 1 | str | wstring | `realm_name` | target realm name, or empty string for local realm (`+0x08`) |
| 2 | 4 | bits | `friendship_type` | `CharacterFriendshipType` to remove (`+0x10`: `0` = Friend, `1` = Ignore, `3` = Rival) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (two `wstring`s + `4`-bit `friendship_type` via `FUN_14009b470` / `FUN_14009b500`) and named-argument slash sender `FUN_1405e3190` (`MOV EDX, 0x3c2` -> `FUN_1403f4740` selector `11`) are `[code][table]`-proven.
