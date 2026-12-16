---
opcode: 0x01B2
name: PlayerPrimeLevels
direction: S2C
client_functions:
  read: FUN_14008ffb0
  dispatcher: 0x1403f122c
  uses: FUN_1403705b0, FUN_1403fa980, FUN_140708d50 (GameLib.GetPrimeLevelAchieved), FUN_1407089c0
status: derived
date: 2026-12-15
---

# 0x01B2 PlayerPrimeLevels (S2C)

Replaces the local player's unlocked Prime levels per `World.tbl` world (`world + 0x8010`, count `world + 0x8018`), read by `GameLib.GetPrimeLevelAchieved(nWorldId)` `[code]`.

**Where in the flow:** in world. The group's copy of the same records is [0x0468 GroupMemberPrimeLevels](0x0468-GroupMemberPrimeLevels.md) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of entries (`+0x00`; `FUN_1403374e0(arena, count * 8)` returns `NULL` for `count == 0`, so the read fails with `-0x7fffbffb`: send at least one entry) `[code]` |
| 1 | count x struct | GroupMemberPrimeLevel[count] | `entries` | `count` [GroupMemberPrimeLevel](_STRUCTS.md#groupmemberprimelevel) records (`*(+0x08)`, read inline by `FUN_14008ffb0` with the same layout as `FUN_1400ad150`): `15`-bit `world_id` (`World.tbl` ID) then `16`-bit `prime_level` `[code]` |

## Behaviour

- The world dispatcher's case at `0x1403f122c` (jump table entry `0x1403f1888`) sets the count at `world + 0x8018` to `0` and appends the message's entries with `FUN_1403705b0`, so the message **replaces** the list. It raises no Lua event `[code]`.
- `GameLib.GetPrimeLevelAchieved(nWorldId)` (`FUN_140708d50` -> `FUN_1403fa980`) takes the first entry whose `world_id` matches (default `1` when none does). It caps that at the world's highest Prime level: `0` when the `World.tbl` row is missing, else `min(maxPrime[veteranTierScalingType] - primeLevelOffset, primeLevelMax)`, an unsigned subtraction (`maxPrime` as in [group-finder.md](../rules/group-finder.md), `FUN_1406454b0`) `[code][table]`.
- `GameLib.GetPrimeLevelsAchieved()` (`FUN_1407089c0`) returns a 1-based list of `{ strWorldName, nLevel }`, one per entry in list order whose `World.tbl` row has `flags & 0x40` and whose `prime_level` is not `0`. `strWorldName` is the row's `localizedTextIdName` text and `nLevel` the uncapped `prime_level` `[code]`.

## Confidence and open questions

- Wire layout (`32 + count * (15 + 16)` bits), the replace in the dispatcher case and the `GetPrimeLevelAchieved` reader are `[code]`-proven. Not yet seen in a capture.
