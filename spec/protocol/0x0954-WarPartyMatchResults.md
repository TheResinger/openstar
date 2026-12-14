---
opcode: 0x0954
name: WarPartyMatchResults
direction: S2C
client_functions:
  read: FUN_140093290
  handler: FUN_14042ff50 (world dispatcher case 0x1403f01e6)
status: derived
date: 2026-11-18
---

# 0x0954 WarPartyMatchResults (S2C)

Delivers post-match Warplot summary statistics (`nRating`, `nRepairCost`, `nDestroyedPlugs`, `nWarCoinsEarned`) for both competing Warparties and fires `WarPartyMatchResults(tWarplotResults)`.

**Where in the flow:** in world (Level 50 Warplot match end, `PublicEventStats.lua` L810): sent alongside the end-of-match scoreboard ([0x00D6 PublicEventEnd](0x00D6-PublicEventEnd.md) / [0x0958 WarplotBattleStateUpdate](0x0958-WarplotBattleStateUpdate.md)).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 2 x struct | WarPartyTeamMatchResult[2] | `team_results` | two 16-byte team result records (`+0x00..+0x1f`, pushed as 1-indexed Lua table `tWarplotResults[1..2]` in `WarPartyMatchResults`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Fixed 256-bit wire layout (`2 x 4 x u32` via `FUN_140093290`), Lua field names (`nRating`, `nRepairCost`, `nDestroyedPlugs`, `nWarCoinsEarned`), and `WarPartyMatchResults` (`"T"`, `PublicEventStats.lua:810`) in `FUN_14042ff50` are `[code][lua]`-proven.
- Team ordering (`team_results[0]` vs `team_results[1]`: friendly vs enemy or team index `0`/`1`) is `[inferred]` from `PublicEventStats.lua` scoreboard indexing.
