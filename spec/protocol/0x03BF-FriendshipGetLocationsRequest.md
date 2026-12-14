---
opcode: 0x03BF
name: FriendshipGetLocationsRequest
direction: C2S
client_functions:
  write: FUN_14009ba00
  size: FUN_14009b9c0
  sender: FUN_1405de9c0 <- FUN_14070d8c0 (FriendshipLib.GetLocations)
status: derived
date: 2026-11-18
---

# 0x03BF FriendshipGetLocationsRequest (C2S)

Polls current `WorldZone.tbl` locations for online character friends (`ItemCharacterIdentity[]`) and online account friends (`u64[]`). Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+ Social panel): sent by `FriendshipLib.GetLocations()` (`FUN_14070d8c0` -> `FUN_1405de9c0`). Answered by [0x03C0 FriendshipLocationsResponse](0x03C0-FriendshipLocationsResponse.md) and/or [0x03A4 FriendshipAccountLocationUpdate](0x03A4-FriendshipAccountLocationUpdate.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `character_count` | number of online character friends queried (`+0x00`) |
| 1 | character_count x struct | ItemCharacterIdentity[character_count] | `characters` | online character friend `(realm_id, character_id)` pairs (`*(+0x08)`, `FUN_140085170`) |
| 2 | 8 | u8 | `account_count` | number of online account friends queried (`+0x10`) |
| 3 | 64 × account_count | u64[] | `account_friend_uuids` | online account friend UUIDs (`*(+0x18)`, `FUN_1403360d0` over `account_count * 8` bytes) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u8 character_count`, `ItemCharacterIdentity[character_count]`, `u8 account_count`, `u64[account_count]` via `FUN_14009b9c0` / `FUN_14009ba00`) and sender `FUN_1405de9c0` (`FUN_1403f4740` selector `11`) are `[code][lua]`-proven.
