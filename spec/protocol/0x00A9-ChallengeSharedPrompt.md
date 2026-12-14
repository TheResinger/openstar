---
opcode: 0x00A9
name: ChallengeSharedPrompt
direction: S2C
client_functions:
  read: FUN_14007a220
  handler: FUN_14048f960 (world dispatcher case 0x1403ef26a)
status: derived
date: 2026-11-18
---

# 0x00A9 ChallengeSharedPrompt (S2C)

Prompts the player to accept or decline a `Challenge.tbl` shared by a nearby group/party member, firing Apollo event `ChallengeShared(challengeId, sharerUnitId, timeoutSeconds)`.

**Where in the flow:** in world (Level 1+): answered by C2S [0x00C5 ChallengeActionRequest](0x00C5-ChallengeActionRequest.md) (`action = 14` accept or `15` reject) or S2C [0x00AA ChallengeShareTimedOut](0x00AA-ChallengeShareTimedOut.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `challenge_id` | `Challenge.tbl` row ID (`+0x00`, `maxid = 834`) |
| 1 | 32 | u32 | `sharer_unit_id` | world unit ID of the sharing player (`+0x04`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 32 = 46` bits), `GameFormula` `0x416` timeout lookup (default `30000` ms -> `30` s), and `ChallengeShared` emission in `FUN_14048f960` are `[code][table]`-proven.
