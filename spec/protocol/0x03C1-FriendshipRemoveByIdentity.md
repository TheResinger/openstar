---
opcode: 0x03C1
name: FriendshipRemoveByIdentity
direction: C2S
client_functions:
  write: FUN_14009b550
  size: FUN_140084d40
  sender: FUN_14070da00 (FriendshipLib.Remove), FUN_1405e3190 (/unfriend, /unignore, /unrival on target unit)
status: derived
date: 2026-11-18
---

# 0x03C1 FriendshipRemoveByIdentity (C2S)

Removes a character social relationship (`Friend`, `Ignore`, or `Rival`) by `ItemCharacterIdentity`. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+): sent by `FriendshipLib.Remove(nId, eType)` (`FUN_14070da00`) or target-unit `/unfriend` (`0x5b649`), `/unignore` (`0x5b64d`), `/unrival` (`0x5d113`) via `FUN_1405e3190`. Confirmed by [0x03C3 FriendshipRemoved](0x03C3-FriendshipRemoved.md) or [0x03CB FriendshipTypeUpdated](0x03CB-FriendshipTypeUpdated.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `target` | target character `(realm_id, character_id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | 4 | bits | `friendship_type` | `CharacterFriendshipType` to remove (`+0x10`: `0` = Friend, `1` = Ignore, `3` = Rival) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`ItemCharacterIdentity` + `4` bits = `82` bits `0x52` via `FUN_140084d40` / `FUN_14009b550`) and senders (`FUN_14070da00`, `FUN_1405e3190`) are `[code][lua][table]`-proven.
