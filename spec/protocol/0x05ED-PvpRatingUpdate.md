---
opcode: 0x05ED
name: PvpRatingUpdate
direction: S2C
client_functions:
  read: FUN_140099330
  handler: FUN_1405c11c0 (world dispatcher case 0x1403efaf8)
  uses: FUN_1403e00e0 (active PvP season), FUN_14076b1c0 (MatchMakingLib.GetPvpRatingByType)
status: derived
date: 2026-11-18
---

# 0x05ED PvpRatingUpdate (S2C)

Updates the local player's active-season personal PvP rating and W/L/D record for a single `MatchMakingLib.RatingType` in `DAT_140c65b98 + 0x20` and fires `PvpRatingUpdated(rating_type)`.

**Where in the flow:** in world (Level 50 Rated PvP, `MatchMaker.lua`): live post-match update counterpart to login snapshot [0x0140 PvpRatingSnapshot](0x0140-PvpRatingSnapshot.md) (and personal counterpart to guild/team [0x04C1 GuildPvpStatsUpdate](0x04C1-GuildPvpStatsUpdate.md)).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `rating` | updated personal PvP rating (`+0x00`, node `+0x28`, Lua `nRating`) |
| 1 | 32 | u32 | `wins` | updated wins count (`+0x04`, node `+0x2c`, Lua `nWins`) |
| 2 | 32 | u32 | `losses` | updated losses count (`+0x08`, node `+0x30`, Lua `nLosses`) |
| 3 | 32 | u32 | `draws` | updated draws count (`+0x0c`, node `+0x34`, Lua `nDraws`) |
| 4 | 3 | bits | `rating_type` | `MatchMakingLib.RatingType` (`0` `Arena2v2`, `1` `Arena3v3`, `2` `Arena5v5`, `3` `RatedBattleground`, `4` `Warplot`; `+0x10`, passed to `PvpRatingUpdated`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Fixed 131-bit wire layout (`4 x u32` + `3`-bit `rating_type` via `FUN_140099330`), active season lookup via `FUN_1403e00e0(rating_type)` (`GameFormula.tbl` ID `815`: `dataint0` (`5`) for types 0..3, `dataint01` (`1`) for type 4 Warplot, `1` without the row, `0` for a type past 4; ID `816` is not a season but the default rating `MatchMakingLib.GetPvpRatingByType` gives a type with no record), storage in `DAT_140c65b98 + 0x20`, and `PvpRatingUpdated` (`"i"`) in `FUN_1405c11c0` are `[code][table][lua]`-proven.
- `FUN_1405c11c0` (re-read 2026-12-17): the season map entry is created when missing (`FUN_1405c4b10`), the rating type's record inserted when missing (`FUN_1405c5410`) or its rating, wins, losses and draws overwritten, and `PvpRatingUpdated(rating_type)` fires in both cases. Implemented in `crates/lua/src/pvp_rating.rs`.
