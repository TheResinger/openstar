---
opcode: 0x03B1
name: FriendshipAccountLastOnlineUpdate
direction: S2C
client_functions:
  read: FUN_14009c990
  handler: FUN_1405e1860 (world dispatcher case 0x1403f0af8)
status: derived
date: 2026-11-18
---

# 0x03B1 FriendshipAccountLastOnlineUpdate (S2C)

Updates `last_online_days` (`f32`) for an account friend (`account_key`) and fires `FriendshipAccountDataUpdate`.

**Where in the flow:** in world (Level 1+): sent when an account friend's last-online timestamp updates.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `account_key` | 32-bit account friend key matching `AccountFriendEntry.account_key` (`+0x00`) |
| 1 | 32 | f32 | `last_online_days` | elapsed days since last online (`+0x04`, `FUN_14006c1c0`, Lua `fLastOnline`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 account_key` + `f32 last_online_days` = `64` bits `0x40` via `FUN_14009c990`) and handler `FUN_1405e1860` (`FriendshipAccountDataUpdate(nId)`) are `[code][lua]`-proven.
