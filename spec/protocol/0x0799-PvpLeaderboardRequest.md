---
opcode: 0x0799
name: PvpLeaderboardRequest
direction: C2S
client_functions:
  write: FUN_1400a2be0
  size: FUN_14008bc50
  sender: FUN_1404d3b40 (via FUN_140016010, LeaderboardLib.GetLeaderboard FUN_14076dc20)
status: derived
date: 2026-11-18
---

# 0x0799 PvpLeaderboardRequest (C2S)

Requests a PvP leaderboard snapshot (`CodeEnumLeaderboardType` `0..6`) when the client's cached leaderboard is missing or stale. Sent through `FUN_1403f4740` (via `FUN_140016010`): `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 50 PvP Leaderboards, `Leaderboards.lua`): sent by `LeaderboardLib.GetLeaderboard(eType)` (`FUN_14076dc20` -> `FUN_1404d3b40`, gated by a 5-second `50,000,000`-tick `FILETIME` request cooldown per leaderboard) when `vtable + 0x18` returns `0` (`0..6`). Answered by [0x057A PvpLeaderboardData](0x057A-PvpLeaderboardData.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 | bits | `leaderboard_type` | `LeaderboardLib.CodeEnumLeaderboardType` (`0` `Arena3v3`, `1..6` `BattlegroundWarrior..Spellslinger`; `+0x00`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Fixed 4-bit wire layout (`FUN_14008bc50` / `FUN_1400a2be0`), PvP dispatch branch (`vtable + 0x18 == 0`) and 5-second request throttle in `FUN_1404d3b40`, and selector `11` (`FUN_140016010` -> `FUN_1403f4740`) are `[code][lua]`-proven.
