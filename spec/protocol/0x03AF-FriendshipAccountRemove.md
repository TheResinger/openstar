---
opcode: 0x03AF
name: FriendshipAccountRemove
direction: C2S
client_functions:
  write: FUN_14007d840
  size: FUN_14007d830
  sender: FUN_1405def50 (FriendshipLib.AccountRemove), FUN_1405e3db0 (/unfriendAccount)
status: derived
date: 2026-11-18
---

# 0x03AF FriendshipAccountRemove (C2S)

Removes an account friend by `friend_uuid`. Sent through `FUN_1400161d0`: `0x0244{0x038C{frame}}` with `0x038C` selector `19` (`0x13`).

**Where in the flow:** in world (Level 1+ Social panel): sent by `FriendshipLib.AccountRemove(nFriendId)` (`FUN_14070dff0` -> `FUN_1405def50`) or `/unfriendAccount` (`FUN_1405e3db0`, `LocalizedText` `0xbba6d`). Confirmed by [0x03B0 FriendshipAccountRemoved](0x03B0-FriendshipAccountRemoved.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `friend_uuid` | 64-bit account friendship ID to remove (`+0x00`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`64`-bit `u64` via `FUN_14007d830` / `FUN_14007d840`) and both senders (`FUN_1405def50`, `FUN_1405e3db0` via `FUN_1400161d0` selector `19`) are `[code][lua][table]`-proven.
