---
opcode: 0x00AA
name: ChallengeShareTimedOut
direction: S2C
client_functions:
  read: FUN_14007a530
  handler: 0x1403ef279 (inline in FUN_1403ec6a0 -> FUN_1400ea3e0)
status: derived
date: 2026-11-18
---

# 0x00AA ChallengeShareTimedOut (S2C)

Notifies the client that a pending shared challenge offer ([0x00A9 ChallengeSharedPrompt](0x00A9-ChallengeSharedPrompt.md)) has expired, firing Apollo event `ChallengeShareTimedOut(challengeId)`.

**Where in the flow:** in world (Level 1+): server expiration of a shared challenge prompt.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `challenge_id` | `Challenge.tbl` row ID (`+0x00`, passed as `'i'` to `ChallengeShareTimedOut`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14` bits) and `ChallengeShareTimedOut` (`"i"`) emission at `0x1403ef279` are `[code]`-proven.
