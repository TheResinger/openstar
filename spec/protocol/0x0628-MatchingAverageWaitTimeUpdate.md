---
opcode: 0x0628
name: MatchingAverageWaitTimeUpdate
direction: S2C
client_functions:
  read: FUN_140081f00
  handler: FUN_1405c0e00 (world dispatcher case 0x1403efaae)
  uses: FUN_14073a9c0 (MatchMakingEntry:GetAverageWaitTime)
status: derived
date: 2026-11-18
---

# 0x0628 MatchingAverageWaitTimeUpdate (S2C)

Updates the estimated queue wait time (`wait_time_ms`) for one `MatchMakingLib.MatchType` (`0..15`) and fires `MatchingAverageWaitTimeUpdated()`.

**Where in the flow:** in world (Level 6+ Content Finder / Battlegrounds): sent while queued so UI can display estimated wait time via `MatchMakingEntry:GetAverageWaitTime()` (`FUN_14073a9c0`, in seconds).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `match_type` | `MatchMakingLib.MatchType` (`+0x00`, `0..15`; `FUN_1405c0e00` ignores `>= 16`) |
| 1 | 32 | u32 | `wait_time_ms` | average wait time in milliseconds (`+0x04`, stored at `DAT_140c65b98 + match_type * 4 + 0x20`; `FUN_14073a9c0` multiplies by `0.001` to return seconds) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`5` bits + `u32` via `FUN_140081f00`) and `FUN_1405c0e00` / `FUN_14073a9c0` (`MatchingAverageWaitTimeUpdated`) are `[code][lua]`-proven ( and [_CONTENT-FINDER.md](_CONTENT-FINDER.md)).
