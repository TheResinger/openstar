---
opcode: 0x03A2
name: FriendshipAccountInviteMarkSeen
direction: C2S
client_functions:
  write: FUN_14007d840
  size: FUN_14007d830
  sender: FUN_1405df020 <- FUN_14070ec10 (FriendshipLib.AccountInviteMarkSeen)
status: derived
date: 2026-11-18
---

# 0x03A2 FriendshipAccountInviteMarkSeen (C2S)

Marks an incoming account-friend invitation (`invite_uuid`) as seen (`flags |= 1`). Sent through `FUN_1400161d0`: `0x0244{0x038C{frame}}` with `0x038C` selector `19` (`0x13`).

**Where in the flow:** in world (Level 1+ Social panel): sent by `FriendshipLib.AccountInviteMarkSeen(nInviteId)` (`FUN_14070ec10` -> `FUN_1405df020`) when `(invite->flags & 1) == 0`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `invite_uuid` | 64-bit account invite ID (`+0x00`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`64`-bit `u64` via `FUN_14007d830` / `FUN_14007d840`) and sender `FUN_1405df020` (`FUN_1400161d0` selector `19`, setting bit `0` of `flags` locally) are `[code][lua]`-proven.
- `FUN_1405df020` looks the account invite up by `nId` (hash at `mgr + 0x208`); an unknown one, or one already seen, sends nothing. No throttle.
