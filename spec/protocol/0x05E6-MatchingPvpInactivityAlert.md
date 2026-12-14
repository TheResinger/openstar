---
opcode: 0x05E6
name: MatchingPvpInactivityAlert
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403ef8ac)
  uses: FUN_1400ea3e0 (MatchingPvpInactivityAlert)
status: derived
date: 2026-11-18
---

# 0x05E6 MatchingPvpInactivityAlert (S2C)

Warns an AFK player in a PvP match that they will be removed for inactivity in `remaining_time_ms` milliseconds.

**Where in the flow:** in world (Level 6+ PvP Battleground / Arena / Warplot): fires `MatchingPvpInactivityAlert(nRemainingTimeMs)` (`MatchTracker.lua:321` divides by `1000` and posts `Matching_PvpInactivityAlert` to system chat).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `remaining_time_ms` | milliseconds remaining before AFK kick (`+0x00`, passed as format `"i"` to `MatchingPvpInactivityAlert`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32` via `FUN_14007ab50`), inline handler `0x1403ef8ac`, and `MatchTracker.lua:321` (`nRemainingTimeMs / 1000`) are `[code][lua]`-proven.
