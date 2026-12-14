---
opcode: 0x03A4
name: FriendshipAccountLocationUpdate
direction: S2C
client_functions:
  read: FUN_14009cb30
  handler: FUN_1405e1b40 (world dispatcher case 0x1403f0b3a)
status: derived
date: 2026-11-18
---

# 0x03A4 FriendshipAccountLocationUpdate (S2C)

Updates `world_zone_id` for one or more online account-friend characters (`AccountFriendLocationEntry[]`) and fires `FriendshipAccountDataUpdate`.

**Where in the flow:** in world (Level 1+): pushed on zone change or in reply to [0x03BF FriendshipGetLocationsRequest](0x03BF-FriendshipGetLocationsRequest.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 16 | u16 | `count` | number of `AccountFriendLocationEntry` records (`+0x00`, `FUN_14006bf60`) |
| 1 | count x struct | AccountFriendLocationEntry[count] | `locations` | updated account-friend character zones (`*(+0x08)`, `FUN_14009ca90`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u16 count`, `AccountFriendLocationEntry[count]` via `FUN_14009cb30`) and handler `FUN_1405e1b40` (`FUN_1405dce30`, `FriendshipAccountDataUpdate(nId)`) are `[code][lua]`-proven.
