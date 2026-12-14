---
opcode: 0x05EE
name: PvpMatchTeamInfo
direction: S2C
client_functions:
  read: FUN_140099290
  handler: FUN_1405c1950 (world dispatcher case 0x1403efa74)
  uses: FUN_140769a00 (MatchingGameLib.GetPvpMatchState)
status: derived
date: 2026-11-18
---

# 0x05EE PvpMatchTeamInfo (S2C)

Provides the two PvP teams' names and pre-match ratings (`tTeams[1..2]` in `MatchingGameLib.GetPvpMatchState`) and fires `PVPMatchTeamInfoUpdated()`.

**Where in the flow:** in world (Rated Arena / Warplot / Battleground): sent on match start so scoreboards can display team names and ratings.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 2 x str | wstring[2] | `team_names` | `Team1` and `Team2` names (`+0x00..+0x0f`, loop of 2 `FUN_140336a40` calls; stored at `team[0..1] + 0x00`) |
| 1 | 2 x 32 | u32[2] | `team_ratings` | `Team1` and `Team2` ratings (`+0x10..+0x17`, read via `FUN_140337160` 8 bytes; stored at `team[0..1] + 0x20`, Lua `tTeams[1..2].nRating`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (two `wstring`s + `8` raw bytes = two `u32`s via `FUN_140099290`) and `FUN_1405c1950` / `FUN_140769a00` (`PVPMatchTeamInfoUpdated`, `tTeams`) are `[code][lua]`-proven.
