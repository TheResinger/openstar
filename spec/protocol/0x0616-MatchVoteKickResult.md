---
opcode: 0x0616
name: MatchVoteKickResult
direction: S2C
client_functions:
  read: FUN_14007fcf0
  handler: FUN_1405c1ab0 (world dispatcher case 0x1403efb47)
  uses: FUN_1405c42c0 (MatchQueueResult -> LocalizedText)
status: derived
date: 2026-11-18
---

# 0x0616 MatchVoteKickResult (S2C)

Reports an error or cooldown (`result_code`, `cooldown_ms`) when [0x05D1 MatchVoteKickInitiate](0x05D1-MatchVoteKickInitiate.md) or [0x0617 MatchCastVoteKick](0x0617-MatchCastVoteKick.md) is rejected.

**Where in the flow:** in world (Level 6+ matched instance): posts a localized error or remaining cooldown timer (`0x634f9` / `0x66d3a`) to system chat (`channel 2`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 6 | bits | `result_code` | `MatchMakingLib.MatchQueueResult` (`+0x00`; codes `20`/`21` format `cooldown_ms` via `0x634f9` `'You must wait $1t until you can initiate another vote kick.'` / `0x66d3a` `'You must wait $1t before you can kick that player.'`, other codes map via `FUN_1405c42c0`) |
| 1 | 32 | u32 | `cooldown_ms` | remaining vote-kick cooldown in milliseconds when `result_code` is a cooldown code (`+0x04`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`6` bits + `u32` via `FUN_14007fcf0`) and `FUN_1405c1ab0` / `FUN_1405c42c0` (`0x634f9`, `0x66d3a`) are `[code][table]`-proven.
