---
opcode: 0x03A0
name: FriendshipAccountInviteRemoved
direction: S2C
client_functions:
  read: FUN_140098280
  handler: FUN_1405e1f20 (world dispatcher case 0x1403f09ff)
status: derived
date: 2026-11-18
---

# 0x03A0 FriendshipAccountInviteRemoved (S2C)

Removes an account-friend invitation (`invite_uuid`) from `world + 0x6b28` and fires `FriendshipAccountInviteRemoved`.

**Where in the flow:** in world (Level 1+): sent after accepting/declining an account invite (`0x03A1`) or when an invite expires/is revoked.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `reason_or_unused` | 32-bit word (`+0x00`, not read by `FUN_1405e1f20`) |
| 1 | 64 | u64 | `invite_uuid` | 64-bit account invite ID to remove (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32` + `u64` = `96` bits `0x60` via `FUN_140098280`) and handler `FUN_1405e1f20` (`FriendshipAccountInviteRemoved(nId)`) are `[code][lua]`-proven.
- Server value of `reason_or_unused` (`+0x00`) is not read by `FUN_1405e1f20` (`[code]`-proven).
