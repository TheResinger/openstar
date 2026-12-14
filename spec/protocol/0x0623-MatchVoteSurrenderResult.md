---
opcode: 0x0623
name: MatchVoteSurrenderResult
direction: S2C
client_functions:
  read: FUN_14007fcf0
  handler: FUN_1405c1fc0 (world dispatcher case 0x1403efbcf)
  uses: FUN_1405c42c0 (MatchQueueResult -> LocalizedText)
status: derived
date: 2026-11-18
---

# 0x0623 MatchVoteSurrenderResult (S2C)

Reports an error or cooldown (`result_code`, `cooldown_ms`) when [0x05D3 MatchVoteSurrenderInitiate](0x05D3-MatchVoteSurrenderInitiate.md) is rejected, caching the surrender cooldown locally.

**Where in the flow:** in world (Level 6+ matched instance): caches cooldown at `DAT_140c65b98 + 0x128..+0x130` (`match + 0x20..+0x28`) and posts a localized error/cooldown line to system chat (`channel 2`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 6 | bits | `result_code` | `MatchMakingLib.MatchQueueResult` (`+0x00`; codes `30`/`31` store cooldown at `match + 0x20..+0x28` and format `cooldown_ms`, other codes map via `FUN_1405c42c0`) |
| 1 | 32 | u32 | `cooldown_ms` | remaining surrender-vote cooldown in milliseconds (`+0x04`, stored at `match + 0x28`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`6` bits + `u32` via `FUN_14007fcf0`) and `FUN_1405c1fc0` / `FUN_1405c42c0` are `[code][table]`-proven.
