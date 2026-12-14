---
opcode: 0x039A
name: FriendshipAccountCharacterOffline
direction: S2C
client_functions:
  read: FUN_14009c920
  handler: FUN_1405e1140 (world dispatcher case 0x1403f0a57)
status: derived
date: 2026-11-18
---

# 0x039A FriendshipAccountCharacterOffline (S2C)

Removes a logged-out character (`ItemCharacterIdentity`) from an account friend's online character list and fires `FriendshipAccountDataUpdate`.

**Where in the flow:** in world (Level 1+): sent when an account friend's WildStar character goes offline.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `account_key` | 32-bit account friend key matching `AccountFriendEntry.account_key` (`+0x00`) |
| 1 | struct | ItemCharacterIdentity | `character` | offline character `(realm_id, character_id)` (`+0x08..+0x17`, `FUN_1400852f0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 account_key` + `ItemCharacterIdentity` = `110` bits `0x6e` via `FUN_14009c920`) and handler `FUN_1405e1140` (`FUN_1405dcd60`, `FriendshipAccountDataUpdate(nId)`) are `[code][lua]`-proven.
