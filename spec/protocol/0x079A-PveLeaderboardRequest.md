---
opcode: 0x079A
name: PveLeaderboardRequest
direction: C2S
client_functions:
  write: FUN_1400a2ca0
  size: FUN_1400a2c90
  sender: FUN_1404d3b40 (via FUN_140016010, LeaderboardLib.GetLeaderboard FUN_14076dc20)
status: derived
date: 2026-11-18
---

# 0x079A PveLeaderboardRequest (C2S)

Requests a Prime PvE leaderboard snapshot (`CodeEnumLeaderboardType` `7..9`) for a specific `MatchingGameMap.tbl` ID and Prime tier. Sent through `FUN_1403f4740` (via `FUN_140016010`): `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 50 Prime Leaderboards, `Leaderboards.lua`): sent by `LeaderboardLib.GetLeaderboard(eType, nMatchingMapId, nPrimeLevel)` (`FUN_14076dc20` -> `FUN_1404d3b40`, 5-second cooldown) when `vtable + 0x18` returns `1` (`7..9`). Answered by [0x0579 PveLeaderboardData](0x0579-PveLeaderboardData.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 | bits | `leaderboard_type` | `LeaderboardLib.CodeEnumLeaderboardType` (`7` `PveDungeon`, `8` `PveExpeditionGroup`, `9` `PveExpeditionSolo`; `+0x00`) |
| 1 | 32 | u32 | `matching_map_id` | `MatchingGameMap.tbl` row ID (`+0x04`) |
| 2 | 32 | u32 | `prime_level` | Prime difficulty tier, or `0` when omitted/all-tiers (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Fixed 68-bit (`0x44`) wire layout (`FUN_1400a2c90` / `FUN_1400a2ca0`), PvE dispatch branch (`vtable + 0x18 != 0`) and 5-second request throttle in `FUN_1404d3b40`, and selector `11` (`FUN_140016010` -> `FUN_1403f4740`) are `[code][table][lua]`-proven.
