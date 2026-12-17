---
opcode: 0x039E
name: FriendshipSetIgnoreStrangerInvites
direction: C2S
client_functions:
  write: FUN_14007e610
  size: FUN_14007e600
  sender: FUN_14070e5d0 (FriendshipLib.SetPersonalIgnoreStrangersState)
status: derived
date: 2026-11-18
---

# 0x039E FriendshipSetIgnoreStrangerInvites (C2S)

Sets the account-level preference to auto-ignore incoming account friend invites from strangers. Sent through `FUN_1400161d0`: `0x0244{0x038C{frame}}` with `0x038C` selector `19` (`0x13`).

**Where in the flow:** in world (Level 1+ Social options): sent by `FriendshipLib.SetPersonalIgnoreStrangersState(bIgnore)` (`FUN_14070e5d0`). Server reflects the updated flag via [0x03A5 FriendshipAccountPersonalFlagsUpdate](0x03A5-FriendshipAccountPersonalFlagsUpdate.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `ignore_strangers` | `1` to block/ignore stranger account invites, `0` to allow (`+0x00`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`1`-bit `bool` via `FUN_14007e600` / `FUN_14007e610`) and sender `FUN_14070e5d0` (`FUN_1400161d0` selector `19`) are `[code][lua]`-proven.
- `FUN_14070e5d0` reads argument 1 as a Lua truth value, sends only when it differs from the stored flag (`mgr + 0x2a8`) and the account throttle `FUN_1405df7c0` lets it through, stores it then, and returns the flag in force as a boolean.
