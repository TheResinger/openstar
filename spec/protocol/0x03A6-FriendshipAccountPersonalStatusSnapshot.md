---
opcode: 0x03A6
name: FriendshipAccountPersonalStatusSnapshot
direction: S2C
client_functions:
  read: FUN_14009c7a0
  handler: FUN_1405e16c0 (world dispatcher case 0x1403f0aaf)
status: derived
date: 2026-11-18
---

# 0x03A6 FriendshipAccountPersonalStatusSnapshot (S2C)

Delivers the full snapshot of the local player's account-friendship personal status (`public_note`, `display_name`, `presence_state`, `ignore_stranger_invites`) and fires `FriendshipAccountPersonalStatusUpdate`.

**Where in the flow:** world entry and in world: initializes the table returned by `FriendshipLib.GetPersonalStatus` (`FUN_14070e2a0` -> `FUN_1405e2d90`). `FUN_1405e16c0` stores `public_note` at friendship manager (`world + 0x6838`) `+0x298`, `display_name` at `+0x2a0`, `presence_state` at `+0x290` and `+0x2f0` and `ignore_stranger_invites` at `+0x2a8`; `GetPersonalStatus` reads `+0x2f0`, `+0x2a0`, `+0x298`, `+0x2a8` and the away / busy messages at `+0x2b8` / `+0x2d8`, leaving out a string that is unset.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `public_note` | local player's public account note (`+0x00`, Lua `strPublicNote`) |
| 1 | str | wstring | `display_name` | local player's public account display name (`+0x08`, Lua `strDisplayName`) |
| 2 | 3 | bits | `presence_state` | `FriendshipLib.AccountPresenceState_*` (`+0x10`, `0..3`, Lua `nPresenceState`) |
| 3 | 1 | bool | `ignore_stranger_invites` | `1` if ignoring stranger account invites (`+0x14`, Lua `bIgnoreStrangerInvites`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (two `wstring`s, `3`-bit `presence_state`, `1`-bit `bool` via `FUN_14009c7a0`) and handler `FUN_1405e16c0` (`FriendshipLib.GetPersonalStatus` `FUN_1405dc7f0`) are `[code][lua]`-proven.
