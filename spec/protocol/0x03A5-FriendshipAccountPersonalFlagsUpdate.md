---
opcode: 0x03A5
name: FriendshipAccountPersonalFlagsUpdate
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: inline in world dispatcher FUN_1403ec6a0 (case 0x1403f0ac5)
status: derived
date: 2026-11-18
---

# 0x03A5 FriendshipAccountPersonalFlagsUpdate (S2C)

Updates the local player's account-friendship option bitmask (specifically bit `1` `0x02` = `bIgnoreStrangerInvites` at `world + 0x6ae0`) and fires `FriendshipAccountPersonalStatusUpdate`.

**Where in the flow:** in world (Level 1+): sent after [0x039E FriendshipSetIgnoreStrangerInvites](0x039E-FriendshipSetIgnoreStrangerInvites.md) or on status change.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `flags` | account personal flags (`+0x00`; `(flags & 2) != 0` sets `bIgnoreStrangerInvites` at `world + 0x6ae0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32` via `FUN_14007ab50`) and inline handler `0x1403f0ac5` (`*(u32*)(world + 0x6ae0) = flags & 2`, firing `FriendshipAccountPersonalStatusUpdate`) are `[code][lua]`-proven.
- Other bits of `flags` outside bit `1` (`0x02`) are masked off by the client (`[code]`-proven).
