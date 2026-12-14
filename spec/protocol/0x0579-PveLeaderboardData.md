---
opcode: 0x0579
name: PveLeaderboardData
direction: S2C
client_functions:
  read: FUN_1400a3480
  handler: FUN_1404d3cd0 (world dispatcher case 0x1403f12a4)
  uses: FUN_1400a32e0 (PveLeaderboardEntry), FUN_1404d4510, FUN_14076dc20 (LeaderboardLib.GetLeaderboard)
status: derived
date: 2026-11-18
---

# 0x0579 PveLeaderboardData (S2C)

Delivers a ranked Prime PvE leaderboard snapshot (`PveLeaderboardEntry[]`) for `(leaderboard_type, matching_map_id, prime_level)` into `DAT_140c65a40` and fires `LeaderboardUpdate(leaderboard_type)`.

**Where in the flow:** in world (Level 50 Prime Leaderboards, `Leaderboards.lua`): server response to [0x079A PveLeaderboardRequest](0x079A-PveLeaderboardRequest.md) for `CodeEnumLeaderboardType` `7..9` (`PveDungeon`, `PveExpeditionGroup`, `PveExpeditionSolo`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 | bits | `leaderboard_type` | `LeaderboardLib.CodeEnumLeaderboardType` (`7` `PveDungeon`, `8` `PveExpeditionGroup`, `9` `PveExpeditionSolo`; `+0x00`, `> 9` rejected with `0x80070057`) |
| 1 | 32 | u32 | `matching_map_id` | `MatchingGameMap.tbl` row ID (`+0x04`, passed to `vtable + 0x10` cache slot lookup) |
| 2 | 32 | u32 | `prime_level` | Prime difficulty tier (`+0x08`, or `0` for all-tiers query, passed to `vtable + 0x10`) |
| 3 | 64 | u64 | `generated_filetime` | UTC Windows `FILETIME` when the leaderboard snapshot was generated (`+0x10`; `GetNextUpdate` adds `36000000000` ticks = 1 hour) |
| 4 | 32 | u32 | `entry_count` | number of `PveLeaderboardEntry` rows (`+0x18`) |
| 5 | entry_count x struct | PveLeaderboardEntry[entry_count] | `entries` | ranked PvE leaderboard rows (`*(+0x20)`, copied by `FUN_1404d4510`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`FUN_1400a3480` -> `FUN_1400a32e0` -> `FUN_1400a3050`), internal struct copy (`FUN_1404d3630` / `FUN_1404d4510`), 1-hour `FILETIME` refresh window (`+ 36000000000` in `LeaderboardLib.GetNextUpdate` `FUN_14076edc0`), Lua keys (`nMgMapId`, `nPrimeLevel`, `nRewardedTier`, `nCompletionTimeMS`, `nRank`, `nLastRank`, `strName`, `eClass`, `tTeamMembers`, `tOwnEntry`), and `LeaderboardUpdate` (`"i"`) are `[code][table][lua]`-proven.
