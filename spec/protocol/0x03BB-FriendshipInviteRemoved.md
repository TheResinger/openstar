---
opcode: 0x03BB
name: FriendshipInviteRemoved
direction: S2C
client_functions:
  read: FUN_1400806f0
  handler: FUN_1405e08f0 (world dispatcher case 0x1403f0979)
status: derived
date: 2026-11-18
---

# 0x03BB FriendshipInviteRemoved (S2C)

Removes a character friend invitation (`invite_uuid`) from `world + 0x6b08` and fires `FriendshipInviteRemoved`.

**Where in the flow:** in world (Level 1+): sent after responding to a character invite (`0x03BC`) or when an invite expires.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `invite_uuid` | 64-bit character friend invite ID removed (`+0x00`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`64`-bit `u64` via `FUN_1400806f0`) and handler `FUN_1405e08f0` (`FriendshipInviteRemoved(nId)`) are `[code][lua]`-proven.
