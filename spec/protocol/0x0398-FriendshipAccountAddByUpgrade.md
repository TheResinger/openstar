---
opcode: 0x0398
name: FriendshipAccountAddByUpgrade
direction: C2S
client_functions:
  write: FUN_140086850
  size: FUN_140086800
  sender: FUN_1405dee20 <- FUN_14070dfd0 (FriendshipLib.AccountAddByUpgrade)
status: derived
date: 2026-11-18
---

# 0x0398 FriendshipAccountAddByUpgrade (C2S)

Upgrades an existing character friend (`ItemCharacterIdentity`) to an account-level friend invitation with an optional note. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+ Social panel): sent by `FriendshipLib.AccountAddByUpgrade(nFriendId, strNote)` (`FUN_14070dfd0` -> `FUN_1405dee20`), looking up the character friend's `(realm_id, character_id)` in `world + 0x6aa0`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `target` | existing character friend's `(realm_id, character_id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | str | wstring | `note` | optional account-friend invite note (`+0x10`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`ItemCharacterIdentity` + `wstring` via `FUN_140086800` / `FUN_140086850`) and sender `FUN_1405dee20` (`FUN_1403f4740` selector `11`) are `[code][lua]`-proven.
