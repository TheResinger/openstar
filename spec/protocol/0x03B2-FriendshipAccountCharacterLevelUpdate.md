---
opcode: 0x03B2
name: FriendshipAccountCharacterLevelUpdate
direction: S2C
client_functions:
  read: FUN_14009c9e0
  handler: FUN_1405e1a00 (world dispatcher case 0x1403f0b24)
status: derived
date: 2026-11-18
---

# 0x03B2 FriendshipAccountCharacterLevelUpdate (S2C)

Updates the character level (`u8`) of an online character belonging to an account friend and fires `FriendshipAccountCharacterLevelUpdate`.

**Where in the flow:** in world (Level 1+): sent when an online account-friend character levels up.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `account_key` | 32-bit account friend key matching `AccountFriendEntry.account_key` (`+0x00`) |
| 1 | struct | ItemCharacterIdentity | `character` | online character `(realm_id, character_id)` (`+0x08..+0x17`, `FUN_1400852f0`) |
| 2 | 8 | u8 | `level` | updated character level (`+0x18`, `FUN_14006be30`, Lua `nLevel`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 account_key`, `ItemCharacterIdentity`, `u8 level` = `118` bits `0x76` via `FUN_14009c9e0`) and handler `FUN_1405e1a00` (`FriendshipAccountCharacterLevelUpdate(nId)`) are `[code][lua]`-proven.
