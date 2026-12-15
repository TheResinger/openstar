---
opcode: 0x039C
name: FriendshipAccountDisplayNameUpdate
direction: S2C
client_functions:
  read: FUN_1400980f0
  handler: FUN_1405e13a0 (world dispatcher case 0x1403f0a83)
status: derived
date: 2026-11-18
---

# 0x039C FriendshipAccountDisplayNameUpdate (S2C)

Updates the public account display name for either the local player (`account_key == 0` / self) or an account friend.

**Where in the flow:** in world (Level 1+): fires `FriendshipAccountPersonalStatusUpdate` when updating the local player's display name (`world + 0x6ad8`, friendship manager `+0x2a0`, which `GetPersonalStatus` reads as `strDisplayName`; the self case is `account_key` equal to `DAT_140c635f0 + 0x1668`, `FUN_1405e13a0`) or `FriendshipAccountDataUpdate(nId)` when updating an account friend.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `account_key` | `0` (or local account key) for personal status, else `AccountFriendEntry.account_key` (`+0x00`) |
| 1 | str | wstring | `display_name` | updated public account display name (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 account_key` + `wstring` via `FUN_1400980f0`) and handler `FUN_1405e13a0` are `[code][lua]`-proven.
