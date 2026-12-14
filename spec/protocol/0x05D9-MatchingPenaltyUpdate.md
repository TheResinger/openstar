---
opcode: 0x05D9
name: MatchingPenaltyUpdate
direction: S2C
client_functions:
  read: FUN_140099920
  handler: FUN_1405c0ad0 (world dispatcher case 0x1403ef8d0)
status: derived
date: 2026-11-18
---

# 0x05D9 MatchingPenaltyUpdate (S2C)

Updates the local player's 16-entry matchmaking deserter / queue-decline penalty array (`16 x u32` durations in ms, one per `MatchMakingLib.MatchType`) and fires `MatchingPenaltyUpdated()`.

**Where in the flow:** in world (Level 6+ Content Finder / Battlegrounds): sent on world entry and whenever deserter or ready-check decline penalties start or clear (`MatchMaker.lua` `CheckQueuePenalties`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 16 x 32 | u32[16] | `penalty_durations_ms` | remaining penalty duration in ms per `MatchMakingLib.MatchType` slot `0..15` (`+0x00..+0x3f`, read via `FUN_140337160` 64 bytes; copied verbatim by `FUN_1405c0ad0` into `DAT_140c65b98 + 0x60..+0x9c` and scaled `* 0.001f` in `MatchMakingLib.GetPenalizedPartyMembers` `FUN_14076bd30`—no client tick subtraction, so the server must send `0` when the penalty expires) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`64` raw unaligned bytes = `16 x u32` via `FUN_140099920` -> `FUN_140337160(..., 0x40)`) and `FUN_1405c0ad0` storing `DAT_140c65b98 + 0x60..+0x9c` and firing `MatchingPenaltyUpdated` are `[code][lua]`-proven ( and [_CONTENT-FINDER.md](_CONTENT-FINDER.md)).
