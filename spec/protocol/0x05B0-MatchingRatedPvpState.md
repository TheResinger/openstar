---
opcode: 0x05B0
name: MatchingRatedPvpState
direction: S2C
client_functions:
  read: FUN_1400807f0
  handler: world dispatcher case 0x1403f12bf
  uses: FUN_1405c4690, FUN_1405c47e0, FUN_1405c2fd0
status: derived
date: 2026-11-19
---

# 0x05B0 MatchingRatedPvpState (S2C)

Sets the 1-bit flag at `DAT_140c65b98 + 0x1b0` on `CMatchingManager` (`unknown_1b0` in [group-finder.md](../rules/group-finder.md) §1.1), which gates queueing for the `MatchType`s whose `behavior_flags` have `0x200`: `10` `PrimeLevelDungeon` and `12` `PrimeLevelAdventure` `[code]`. The message's name and the PvP reading came from a wrong copy of the capability table; what the flag means is `[unproven]`.

**Where in the flow:** in world — sent at login/world entry or when a rated PvP season/window opens or closes `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `enabled` | stored at `DAT_140c65b98 + 0x1b0`; `1` lets `MatchType` `10` / `12` be queued solo or by a short group, `0` blocks that `[code]` |

Types: `bool` = 1 bit, LSB first in the bitstream (`FUN_1400807f0`).

## Behaviour

- Inline dispatcher block `0x1403f12bf..0x1403f12d0` stores `msg.enabled` (`[RDI]`) into `*(u32 *)(DAT_140c65b98 + 0x1b0)` `[code]`.
- `FUN_1405c4690` (solo map eligibility), `FUN_1405c47e0` (solo game-type eligibility), and `FUN_1405c2fd0` (`DoesGroupMeetRequirements` / party eligibility) inspect `DAT_140b51560[matchType].behavior_flags & 0x200`, which the binary's table (`.rdata`, file offset `0xb50560`) sets only on `MatchType` `10` and `12` (corrected 2026-12-17; this spec said `3..7` from the wrong table):
  - Solo queue fails with `MatchMakingLib.Result` `7` when `(behavior_flags & 0x200) != 0` and `*(DAT_140c65b98 + 0x1b0) == 0` `[code]`.
  - Group queue fails with `MatchMakingLib.Result` `0x33` (`51`) when `(behavior_flags & 0x200) != 0`, `*(DAT_140c65b98 + 0x1b0) == 0`, and `member_count != gameType.teamSize` `[code]`.
- Does not emit a Lua event `[code]`.

## Confidence and open questions

- Wire layout (`1`-bit `bool` via `FUN_1400807f0`), `DAT_140c65b98 + 0x1b0` storage, and the checks (`behavior_flags & 0x200`) are `[code]`-proven; that they concern rated PvP is not (the `0x200` types are the prime-level dungeon and adventure).
