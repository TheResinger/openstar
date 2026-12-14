---
opcode: 0x03B3
name: FriendshipAddByIdentity
direction: C2S
client_functions:
  write: FUN_14009b390
  size: FUN_14009b340
  sender: FUN_1405de590 <- AddByUnit / AddByGroupIndex / AddBySuggested / SetType / target slash (/friend, /ignore, /rival, /friendAccount)
status: derived
date: 2026-11-18
---

# 0x03B3 FriendshipAddByIdentity (C2S)

Adds or updates a character social relationship (`Friend`, `Ignore`, `Rival`, or `AccountUpgrade` request) by `ItemCharacterIdentity`. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+): sent by `FriendshipLib.AddByUnit`, `AddByGroupIndex`, `AddBySuggested`, `SetType`, or no-argument target-unit `/friend` (`0x5b5d8`), `/ignore` (`0x5b64c`), `/rival` (`0x5b679`), `/friendAccount` (`0xbba6c`) via `FUN_1405e3030 -> FUN_1405de590`. Answered by [0x03B5 FriendshipAdded](0x03B5-FriendshipAdded.md), [0x03CB FriendshipTypeUpdated](0x03CB-FriendshipTypeUpdated.md), or [0x03C4 FriendshipResult](0x03C4-FriendshipResult.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `target` | target character `(realm_id, character_id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | 4 | bits | `friendship_type` | requested `CharacterFriendshipType` (`+0x10`: `0` = Friend, `1` = Ignore, `2` = AccountInvite, `3` = Rival, `4` = Friend+Rival) |
| 2 | str | wstring | `note` | optional note (`+0x18`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`ItemCharacterIdentity`, `4`-bit `friendship_type`, `wstring note` via `FUN_14009b340` / `FUN_14009b390`) and sender `FUN_1405de590` (`FUN_1403f4740` selector `11`) are `[code][lua][table]`-proven.
