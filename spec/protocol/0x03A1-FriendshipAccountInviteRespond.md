---
opcode: 0x03A1
name: FriendshipAccountInviteRespond
direction: C2S
client_functions:
  write: FUN_140082c10
  size: FUN_140082c00
  sender: FUN_1405df0e0 (FriendshipLib.AccountInviteRespond), FUN_1405e3a70 (/friendAccountInviteAccept), FUN_1405e3c10 (/friendAccountInviteDecline)
status: derived
date: 2026-11-18
---

# 0x03A1 FriendshipAccountInviteRespond (C2S)

Accepts or declines an incoming account-friend invitation (`invite_uuid`). Sent through `FUN_1400161d0`: `0x0244{0x038C{frame}}` with `0x038C` selector `19` (`0x13`).

**Where in the flow:** in world (Level 1+ Social panel): sent by `FriendshipLib.AccountInviteRespond(nInviteId, bAccept)` (`FUN_14070ec40` -> `FUN_1405df0e0`; `bAccept` is false only for none/nil and boolean `false` (Lua type 0, or type 1 with value 0); any other value, number `0` included, accepts), `/friendAccountInviteAccept` (`FUN_1405e3a70`, `0xbba6e`), or `/friendAccountInviteDecline` (`FUN_1405e3c10`, `0xbba6f`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `invite_uuid` | 64-bit account invite ID (`+0x00`) |
| 1 | 1 | bool | `accept` | `1` to accept the account-friend invite, `0` to decline/reject (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64 invite_uuid` + `1`-bit `bool accept` = `65` bits `0x41` via `FUN_140082c00` / `FUN_140082c10`) and all three senders (`FUN_1405df0e0`, `FUN_1405e3a70`, `FUN_1405e3c10` via `FUN_1400161d0` selector `19`) are `[code][lua][table]`-proven.
