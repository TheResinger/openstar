---
opcode: 0x057A
name: PvpLeaderboardData
direction: S2C
client_functions:
  read: FUN_1400a31f0
  handler: FUN_1404d3c50 (world dispatcher case 0x1403f1298)
  uses: FUN_1400a30a0 (PvpLeaderboardEntry), FUN_1404d4400, FUN_14076dc20 (LeaderboardLib.GetLeaderboard)
status: derived
date: 2026-11-18
---

# 0x057A PvpLeaderboardData (S2C)

Delivers a ranked PvP leaderboard snapshot (`PvpLeaderboardEntry[]`) for `leaderboard_type` into `DAT_140c65a40` and fires `LeaderboardUpdate(leaderboard_type)`.

**Where in the flow:** in world (Level 50 PvP Leaderboards, `Leaderboards.lua`): server response to [0x0799 PvpLeaderboardRequest](0x0799-PvpLeaderboardRequest.md) for `CodeEnumLeaderboardType` `0..6` (`Arena3v3` and per-class `Battleground*`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 | bits | `leaderboard_type` | `LeaderboardLib.CodeEnumLeaderboardType` (`0` `Arena3v3`, `1` `BattlegroundWarrior`, `2` `BattlegroundEngineer`, `3` `BattlegroundEsper`, `4` `BattlegroundMedic`, `5` `BattlegroundStalker`, `6` `BattlegroundSpellslinger`; `+0x00`, `> 9` rejected with `0x80070057`) |
| 1 | 64 | u64 | `generated_filetime` | UTC Windows `FILETIME` when the leaderboard snapshot was generated (`+0x08`; `GetNextUpdate` adds `36000000000` ticks = 1 hour) |
| 2 | 32 | u32 | `entry_count` | number of `PvpLeaderboardEntry` rows (`+0x10`) |
| 3 | entry_count x struct | PvpLeaderboardEntry[entry_count] | `entries` | ranked PvP leaderboard rows (`*(+0x18)`, copied by `FUN_1404d4400`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`FUN_1400a31f0` -> `FUN_1400a30a0` -> `FUN_1400a3050`), exact wire field order (`+0x0c` `nRating`, `+0x10` `nRank`, `+0x14` `nLastRank`) verified in `FUN_1404d3470` and `FUN_14076dc20` (`0x14076e96c..0x14076ec80`), and `LeaderboardUpdate` (`"i"`) in `FUN_1404d3c50` are `[code][table][lua]`-proven.
