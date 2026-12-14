---
opcode: 0x00C5
name: ChallengeActionRequest
direction: C2S
client_functions:
  write: FUN_14008a210
  size: FUN_14008a200
  sender: FUN_140710c10 (ActivateChallenge), FUN_140710d60 (AbandonChallenge), FUN_140711ea0 (AcceptSharedChallenge), FUN_140711f10 (RejectSharedChallenge)
status: derived
date: 2026-11-18
---

# 0x00C5 ChallengeActionRequest (C2S)

Performs a client-initiated `ChallengesLib` action (activate, abandon, accept shared, or reject shared) on a `Challenge.tbl` row. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+ Challenges UI): sent by `ChallengesLib.ActivateChallenge`, `AbandonChallenge`, `AcceptSharedChallenge`, and `RejectSharedChallenge`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `challenge_id` | `Challenge.tbl` row ID (`+0x00`) |
| 1 | 5 | bits | `action` | `1` = `ActivateChallenge` (`FUN_140710c10`, requires player alive), `2` = `AbandonChallenge` (`FUN_140710d60`), `14` (`0x0e`) = `AcceptSharedChallenge` (`FUN_140711ea0`), `15` (`0x0f`) = `RejectSharedChallenge` (`FUN_140711f10`) (`+0x04`) |
| 2 | 32 | u32 | `aux_param` | zero (`0`) across all four client senders (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 5 + 32 = 51` bits `0x33`) and all four `ChallengesLib` Lua senders (`1, 2, 14, 15`) are `[code][lua]`-proven.
