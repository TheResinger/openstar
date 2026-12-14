---
opcode: 0x03C0
name: FriendshipLocationsResponse
direction: S2C
client_functions:
  read: FUN_14009c1d0
  handler: FUN_1405e09e0 (world dispatcher case 0x1403f09d3)
status: derived
date: 2026-11-18
---

# 0x03C0 FriendshipLocationsResponse (S2C)

Returns parallel arrays of `friendship_uuids` (`u64[]`) and `world_zone_ids` (`u32[]`), updating `entry + 0xec` and firing `FriendshipLocation`.

**Where in the flow:** in world (Level 1+ Social panel): server response to [0x03BF FriendshipGetLocationsRequest](0x03BF-FriendshipGetLocationsRequest.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `count` | number of character-friend location results (`+0x00`, `FUN_14006be30`) |
| 1 | 64 × count | u64[] | `friendship_uuids` | character-friend `friendship_uuid` values (`*(+0x08)`, `FUN_140337160` over `count * 8` bytes) |
| 2 | count x 32 | u32[count] | `world_zone_ids` | parallel `WorldZone.tbl` IDs (`*(+0x10)`, `FUN_140337160` over `count * 4` bytes) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u8 count`, `u64[count]`, `u32[count]` via `FUN_14009c1d0`) and handler `FUN_1405e09e0` (`FUN_140427960` firing `FriendshipLocation(tLocations)`) are `[code][lua]`-proven.
