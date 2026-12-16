---
opcode: 0x03A7
name: FriendshipSetAccountPresenceState
direction: C2S
client_functions:
  write: FUN_14007edf0
  size: FUN_14007ede0
  sender: FUN_1405df720 <- FUN_1405df560 <- FUN_14070e4a0 (FriendshipLib.SetPersonalPresenceState), /afk, /dnd
status: derived
date: 2026-11-18
---

# 0x03A7 FriendshipSetAccountPresenceState (C2S)

Updates the local player's account-friend presence state (`0` Available, `1` Away, `2` Busy, `3` Invisible). Sent through `FUN_1400161d0`: `0x0244{0x038C{frame}}` with `0x038C` selector `19` (`0x13`).

**Where in the flow:** in world (Level 1+): sent by `FriendshipLib.SetPersonalPresenceState` (`FUN_14070e4a0` -> `FUN_1405df560` -> `FUN_1405df720`), `/afk` (`FUN_1405e3dd0`), `/dnd` (`FUN_1405e3ed0`), or on `FriendshipResult` `30` (`0x1e`). Reflected back via [0x03AA FriendshipAccountPresenceUpdate](0x03AA-FriendshipAccountPresenceUpdate.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `presence_state` | `FriendshipLib.AccountPresenceState_*` (`+0x00`: `0` = `Available`, `1` = `Away`, `2` = `Busy`, `3` = `Invisible`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`3` bits via `FUN_14007ede0` / `FUN_14007edf0`) and sender `FUN_1405df720` (`FUN_1400161d0` selector `19`) are `[code][lua]`-proven.
