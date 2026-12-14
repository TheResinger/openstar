---
opcode: 0x03B4
name: FriendshipAddByName
direction: C2S
client_functions:
  write: FUN_14009b2e0
  size: FUN_14009b210
  sender: FUN_1405de4d0 <- FriendshipLib.AddByName, FUN_1405e3030 (/friend, /ignore, /rival, /friendAccount)
status: derived
date: 2026-11-18
---

# 0x03B4 FriendshipAddByName (C2S)

Adds a character social relationship (`Friend`, `Ignore`, `Rival`, or `AccountInvite`) by character name and optional realm name. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+): sent by `FriendshipLib.AddByName(eType, strName, strRealm, strNote)` (`FUN_14070d7d0` -> `FUN_1405de4d0`) or named `/friend`, `/ignore`, `/rival`, `/friendAccount` (`FUN_1405e3030`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `character_name` | target character name (`+0x00`) |
| 1 | str | wstring | `realm_name` | target realm name, or empty string for local realm (`+0x08`) |
| 2 | 4 | bits | `friendship_type` | requested `CharacterFriendshipType` (`+0x10`: `0` = Friend, `1` = Ignore, `2` = AccountInvite, `3` = Rival) |
| 3 | str | wstring | `note` | optional note (`+0x18`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (two `wstring`s, `4`-bit `friendship_type`, `wstring note` via `FUN_14009b210` / `FUN_14009b2e0`) and sender `FUN_1405de4d0` (`FUN_1403f4740` selector `11`) are `[code][lua][table]`-proven.
