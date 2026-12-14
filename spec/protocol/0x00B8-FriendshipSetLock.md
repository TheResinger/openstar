---
opcode: 0x00B8
name: FriendshipSetLock
direction: C2S
client_functions:
  write: FUN_14007e610
  size: FUN_14007e600
  sender: FUN_1405e39e0 (/friendBlock), FUN_14070e010 (FriendshipLib.SetLock)
status: derived
date: 2026-11-18
---

# 0x00B8 FriendshipSetLock (C2S)

Sets or toggles the player's incoming friend-request block/lock state (`locked = 1` blocks incoming friend requests). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+): sent by `/friendBlock [on|off]` (`FUN_1405e39e0`, `LocalizedText` `0x5b67a`) or `FriendshipLib.SetLock(bLocked)` (`FUN_14070e010`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `locked` | `1` to block/lock friend requests (`"on"`), `0` to unlock (`"off"`); omitting argument toggles `~(world+0x6328 >> 1) & 1` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (1-bit `bool`), `/friendBlock` (`0x5b67a`, `"on"` `0x4fc7e`), and `FriendshipLib.SetLock` (`FUN_14070e010`) are `[code][lua][table]`-proven.
