---
opcode: 0x0399
name: FriendshipAccountCharacterOnlineUpdate
direction: S2C
client_functions:
  read: FUN_14009c830
  handler: FUN_1405e1080 (world dispatcher case 0x1403f0a41)
status: derived
date: 2026-11-18
---

# 0x0399 FriendshipAccountCharacterOnlineUpdate (S2C)

Updates an account friend's presence state and list of currently online WildStar characters (`AccountFriendCharacter[]`), firing `FriendshipAccountDataUpdate`.

**Where in the flow:** in world (Level 1+): sent when an account friend logs into a character or changes online character state.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `account_key` | 32-bit account friend key matching `AccountFriendEntry.account_key` (`+0x00`) |
| 1 | 3 | bits | `presence_state` | `FriendshipLib.AccountPresenceState_*` (`+0x04`, `0..3`) |
| 2 | 32 | u32 | `character_count` | number of `AccountFriendCharacter` records (`+0x08`) |
| 3 | character_count x struct | AccountFriendCharacter[character_count] | `characters` | online character records (`*(+0x10)`, `FUN_14009c460`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 account_key`, `3`-bit `presence_state`, `u32 character_count`, `AccountFriendCharacter[character_count]` via `FUN_14009c830`) and handler `FUN_1405e1080` (`FriendshipAccountDataUpdate(nId)`) are `[code][lua]`-proven.
