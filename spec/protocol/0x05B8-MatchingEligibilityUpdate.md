---
opcode: 0x05B8
name: MatchingEligibilityUpdate
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: FUN_1405c41c0 (world dispatcher case 0x1403efc63)
  uses: FUN_14042ff10 (MatchingEligibilityChanged)
status: derived
date: 2026-11-18
---

# 0x05B8 MatchingEligibilityUpdate (S2C)

Updates the local player's matchmaking eligibility / prerequisite bitmask (`DAT_140c65b98 + 0xa0` and own `GroupMember` `+0x98`) and fires throttled `MatchingEligibilityChanged()`.

**Where in the flow:** in world (Level 6+ Content Finder / Battlegrounds): sent whenever gear, level, or unlock state changes `MatchingMapPrerequisite.tbl` (`matchingEligibilityFlagEnum`) bitmasks (same slot initialized at world entry by [0x025E CharacterInitialize](0x025E-CharacterInitialize.md) `FUN_1403b5f80` at `+0x4f8`, and checked by `FUN_1405c3960` / `FUN_1405c2fd0`; note `MatchingMapPrerequisite.tbl` has `0` rows in Build 16042); `MatchMaker.lua` `RecalculateContents` refreshes queueable entries on `MatchingEligibilityChanged` `[code][table][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `eligibility_flags` | `MatchingMapPrerequisite.tbl` `matchingEligibilityFlagEnum` bitmask (`+0x00`, stored at `DAT_140c65b98 + 0xa0` and on the local player's `GroupMember` row at `+0x98`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32` via `FUN_14007ab50`), storage into `DAT_140c65b98 + 0xa0` and `own_member + 0x98` in `FUN_1405c41c0`, initialization from [0x025E CharacterInitialize](0x025E-CharacterInitialize.md) (`param_2[0x13e]` at `+0x4f8` in `FUN_1403b5f80`), `MatchingMapPrerequisite.tbl` checks in `FUN_1405c3960` / `FUN_1405c2fd0`, and throttled callback `FUN_14042ff10` (`MatchingEligibilityChanged`, `MatchMaker.lua:367`) are `[code][table][lua]`-proven.
