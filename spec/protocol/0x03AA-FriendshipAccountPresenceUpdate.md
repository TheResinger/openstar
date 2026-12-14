---
opcode: 0x03AA
name: FriendshipAccountPresenceUpdate
direction: S2C
client_functions:
  read: FUN_140098220
  handler: FUN_1405e1540 (world dispatcher case 0x1403f0a99)
status: derived
date: 2026-11-18
---

# 0x03AA FriendshipAccountPresenceUpdate (S2C)

Updates the `3`-bit `presence_state` for either the local player (`account_key == 0`) or an account friend.

**Where in the flow:** in world (Level 1+): fires `FriendshipAccountPersonalStatusUpdate` (self) or `FriendshipAccountDataUpdate(nId)` (friend).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `account_key` | `0` for local player personal presence, else `AccountFriendEntry.account_key` (`+0x00`) |
| 1 | 3 | bits | `presence_state` | `FriendshipLib.AccountPresenceState_*` (`+0x04`, `0..3`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 account_key` + `3`-bit `presence_state` = `35` bits `0x23` via `FUN_140098220`) and handler `FUN_1405e1540` are `[code][lua]`-proven.
