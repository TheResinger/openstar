---
opcode: 0x0397
name: FriendshipAccountAddByEmail
direction: C2S
client_functions:
  write: FUN_14007e4b0
  size: FUN_14007e420
  sender: FUN_1405ded30 <- FUN_14070ea70 (FriendshipLib.AccountAddByEmail)
status: derived
date: 2026-11-18
---

# 0x0397 FriendshipAccountAddByEmail (C2S)

Sends an account-level friend invitation by target account email address and optional note. Sent through `FUN_1400161d0`: `0x0244{0x038C{frame}}` with `0x038C` selector `19` (`0x13`).

**Where in the flow:** in world (Level 1+ Social panel): sent by `FriendshipLib.AccountAddByEmail(strEmail, strNote)` (`FUN_14070ea70` -> `FUN_1405ded30`) when `email` contains `'@'`. Server replies with [0x03C4 FriendshipResult](0x03C4-FriendshipResult.md) and delivers [0x039F FriendshipAccountInvitesSnapshot](0x039F-FriendshipAccountInvitesSnapshot.md) to the recipient.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `email` | target account email address (`+0x00`, validated to contain `'@'` in `FUN_1405ded30`) |
| 1 | str | wstring | `note` | optional invitation message/note (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (two `wstring`s via `FUN_14007e420` / `FUN_14007e4b0`) and sender `FUN_1405ded30` (`FUN_1400161d0` selector `19`) are `[code][lua]`-proven.
- Sender checks (`FUN_1405ded30`, in order): the account throttle `FUN_1405df7c0` (800 ms; a refusal fires `FriendshipResult(nil, 30)`); the email as `CodeEnumUserText` 21 (`FUN_1403e1170`, else `FriendshipResult(nil, 34)`); the note as text type 22 (else `FriendshipResult(nil, 10)`); the note through the word filter (`DAT_140c65890` method `+8`, mode 1; a hit fires `FriendshipResult(nil, 31)`). `FUN_14070ea70` passes the note as `""` when argument 2 is nil or absent.
