---
opcode: 0x0453
name: GroupRequestResponse
direction: C2S
client_functions:
  write: FUN_140084a10
  size: FUN_1400849c0
  sender: FUN_140742e10 (GroupLib.AcceptRequest), FUN_140742ea0 (GroupLib.DenyRequest)
status: derived
date: 2026-11-18
---

# 0x0453 GroupRequestResponse (C2S)

Accepts or denies the stored pending group join request (`0x0424`) or member referral (`0x044F`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 2+ Party / Raid): sent by `GroupLib.AcceptRequest()` (`FUN_140742e10`, `accept = 1`) or `GroupLib.DenyRequest()` (`FUN_140742ea0`, `accept = 0`) from `world + 0x6c30..+0x6c48`, then clears the stored request.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | pending request's group ID (`+0x00`, from `0x0424` or `0x044F`) |
| 1 | 1 | bool | `accept` | `1` to accept, `0` to deny (`+0x08`) |
| 2 | str | wstring | `name` | requester or referred player name (`+0x10`) |
| 3 | 1 | bool | `is_join_request` | `1` when answering [0x0424 GroupJoinRequested](0x0424-GroupJoinRequested.md), `0` when answering [0x044F GroupReferral](0x044F-GroupReferral.md) (`+0x18`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64`, `bool`, `wstring`, `bool` via `FUN_1400849c0` / `FUN_140084a10`) and `AcceptRequest`/`DenyRequest` (`FUN_140742e10` / `FUN_140742ea0`) are `[code][lua]`-proven (consistent with [_GROUPS.md](_GROUPS.md)).
