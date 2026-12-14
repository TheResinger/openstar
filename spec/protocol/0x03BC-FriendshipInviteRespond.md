---
opcode: 0x03BC
name: FriendshipInviteRespond
direction: C2S
client_functions:
  write: FUN_14009b750
  size: FUN_1400943c0
  sender: FUN_1405de7a0 <- FriendshipLib.RespondToInvite, /friendAccept, /friendAcceptMutual, /friendDecline, /friendDeclineIgnore
status: derived
date: 2026-11-18
---

# 0x03BC FriendshipInviteRespond (C2S)

Responds to an incoming character friend invitation (`0` Mutual, `1` Accept, `2` Decline, `3` Ignore). Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+ Social panel): sent by `FriendshipLib.RespondToInvite(nInviteId, eResponse)` (`FUN_14070da80` -> `FUN_1405de7a0`) or slash commands `/friendAcceptMutual` (`0`, `0xbba68`), `/friendAccept` (`1`, `0xbba69`), `/friendDecline` (`2`, `0xbba6a`), `/friendDeclineIgnore` (`3`, `0xbba6b`) (`FUN_1405e3580..FUN_1405e3930`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `invite_uuid` | 64-bit character friend invite ID (`+0x00`) |
| 1 | 3 | bits | `response` | `FriendshipLib.CharacterFriendshipInviteResponse_*` (`+0x08`: `0` = Mutual, `1` = Accept, `2` = Decline, `3` = Ignore; `FUN_1405de7a0` rejects `>= 4`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64 invite_uuid` + `3`-bit `response` = `67` bits `0x43` via `FUN_1400943c0` / `FUN_14009b750`) and all response enum values (`0..3` from slash thunks `FUN_1405e3580..FUN_1405e3930` and `FUN_1405de7a0`) are `[code][lua][table]`-proven.
