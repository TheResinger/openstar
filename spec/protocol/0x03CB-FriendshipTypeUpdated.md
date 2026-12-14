---
opcode: 0x03CB
name: FriendshipTypeUpdated
direction: S2C
client_functions:
  read: FUN_140084570
  handler: FUN_1405e0080 (world dispatcher case 0x1403f090b)
status: derived
date: 2026-11-18
---

# 0x03CB FriendshipTypeUpdated (S2C)

Updates `friendship_type` (`4` bits: `Friend`, `Ignore`, `Rival`, `Friend+Rival`) on an existing character social entry (`friendship_uuid`) and fires `FriendshipUpdate`.

**Where in the flow:** in world (Level 1+): sent when an existing entry transitions between `Friend` (`0`), `Rival` (`3`), and `Friend+Rival` (`4`) (e.g. via `0x03B3` or `0x03C1`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `friendship_uuid` | 64-bit character social entry ID (`+0x00`) |
| 1 | 4 | bits | `friendship_type` | updated `CharacterFriendshipType` (`+0x08`: `0` = Friend, `1` = Ignore, `3` = Rival, `4` = Friend+Rival) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64 friendship_uuid` + `4`-bit `friendship_type` = `68` bits `0x44` via `FUN_140084570`) and handler `FUN_1405e0080` (`FriendshipUpdate(nId)`) are `[code][lua]`-proven.
