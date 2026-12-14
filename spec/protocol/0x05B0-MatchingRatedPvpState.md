---
opcode: 0x05B0
name: MatchingRatedPvpState
direction: S2C
client_functions:
  read: FUN_1400807f0
  dispatcher: 0x1403f12bf
  uses: FUN_1405c4690, FUN_1405c47e0, FUN_1405c2fd0
status: derived
date: 2026-11-19
---

# 0x05B0 MatchingRatedPvpState (S2C)

Sets the 1-bit `rated_pvp_enabled` flag (`DAT_140c65b98 + 0x1b0`) on `CMatchingManager`, gating client queue eligibility for rated PvP `MatchType`s (`Warplot = 3`, `RatedArena = 4/5/6`, `RatedBattleground = 7`) `[code]`.

**Where in the flow:** in world — sent at login/world entry or when a rated PvP season/window opens or closes `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `enabled` | `1` to allow rated PvP queueing (`DAT_140c65b98 + 0x1b0 = 1`), `0` to block it `[code]` |

Types: `bool` = 1 bit, LSB first in the bitstream (`FUN_1400807f0`).

## Behaviour

- Inline dispatcher block `0x1403f12bf..0x1403f12d0` stores `msg.enabled` (`[RDI]`) into `*(u32 *)(DAT_140c65b98 + 0x1b0)` `[code]`.
- `FUN_1405c4690` (solo map eligibility), `FUN_1405c47e0` (solo game-type eligibility), and `FUN_1405c2fd0` (`DoesGroupMeetRequirements` / party eligibility) inspect `DAT_140b51560[matchType].behavior_flags & 0x200` (set on `MatchType` `3, 4, 5, 6, 7`, clear on PvE `MatchType` `1, 2, 8, 10, 11, 12, 14, 15` and practice `Battleground = 0`, `OpenArena = 9`):
  - Solo queue fails with `MatchMakingLib.Result` `7` when `(behavior_flags & 0x200) != 0` and `*(DAT_140c65b98 + 0x1b0) == 0` `[code]`.
  - Group queue fails with `MatchMakingLib.Result` `0x33` (`51`) when `(behavior_flags & 0x200) != 0`, `*(DAT_140c65b98 + 0x1b0) == 0`, and `member_count != gameType.teamSize` `[code]`.
- Does not emit a Lua event `[code]`.

## Confidence and open questions

- Wire layout (`1`-bit `bool` via `FUN_1400807f0`), `DAT_140c65b98 + 0x1b0` storage, and rated-PvP eligibility checks (`behavior_flags & 0x200`) are `[code]`-proven.
