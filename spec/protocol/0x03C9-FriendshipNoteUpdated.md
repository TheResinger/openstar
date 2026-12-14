---
opcode: 0x03C9
name: FriendshipNoteUpdated
direction: S2C
client_functions:
  read: FUN_14009bf70
  handler: FUN_1405e0360 (world dispatcher case 0x1403f0921)
status: derived
date: 2026-11-18
---

# 0x03C9 FriendshipNoteUpdated (S2C)

Updates `strNote` on a character social entry (`friendship_uuid`) and fires `FriendshipUpdate`.

**Where in the flow:** in world (Level 1+): reply to [0x03C7 FriendshipSetNoteByIdentity](0x03C7-FriendshipSetNoteByIdentity.md) or [0x03C8 FriendshipSetNoteByName](0x03C8-FriendshipSetNoteByName.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `friendship_uuid` | 64-bit character social entry ID (`+0x00`) |
| 1 | str | wstring | `note` | updated note text (`+0x08`, stored at `entry + 0xd8`, Lua `strNote`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64 friendship_uuid` + `wstring` via `FUN_14009bf70`) and handler `FUN_1405e0360` (`FriendshipUpdate(nId)`) are `[code][lua]`-proven.
