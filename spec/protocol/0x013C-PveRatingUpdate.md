---
opcode: 0x013C
name: PveRatingUpdate
direction: S2C
client_functions:
  read: FUN_14008fa60
  handler: FUN_1405c0040 (world dispatcher case 0x1403edf73)
  uses: FUN_14008f9b0 (PveRatingEntry), FUN_1405bfd00 (LeaderboardLib.GetLeaderboard tOwnBestEntry)
status: derived
date: 2026-11-18
---

# 0x013C PveRatingUpdate (S2C)

Populates or updates the local player's personal best Prime PvE dungeon/expedition records (`PveRatingEntry[]` in `DAT_140c65b98`), firing `PveRatingUpdated(matching_map_id, is_solo, prime_level)` on live updates.

**Where in the flow:** in world (Level 50 Prime Dungeons & Expeditions, `Leaderboards.lua`): sent silently as an initial login snapshot when `DAT_140c65b98 + 0x10 == 0`, and sent again after completing a rated Prime run to update `tOwnBestEntry` and fire `PveRatingUpdated`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `PveRatingEntry` records (`+0x00`) |
| 1 | count x struct | PveRatingEntry[count] | `entries` | personal best Prime PvE run records (`*(+0x08)`, inserted into `DAT_140c65b98`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count` + `count x PveRatingEntry` via `FUN_14008fa60` / `FUN_14008f9b0`), composite key `(is_solo & 3) << 24 | (prime_level & 0xff) << 16 | (matching_map_id & 0xffff)` in `FUN_1405c0040` / `FUN_1405bfd00`, `GameFormula.tbl` ID `2394` (`dataint0 = 2`) active PvE season lookup, silent initial snapshot vs `PveRatingUpdated` (`"iii"`) on subsequent updates, and `tOwnBestEntry` Lua fields (`FUN_14076dc20`) are `[code][table][lua]`-proven.
