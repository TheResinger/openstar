---
opcode: 0x08B8
name: UnitPath
direction: S2C
client_functions:
  read: FUN_140098220
  dispatcher: 0x1403edc48
  uses: FUN_1403d90d0, FUN_140573130
status: verified
date: 2026-11-18
---

# 0x08B8 UnitPath (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | World unit ID (`+0x00`, resolved via `FUN_1403d90d0`) `[code]` |
| 1 | 3 | bits | `path_id` | `PlayerPathType` `0..3` (`0` `Soldier`, `1` `Settler`, `2` `Scientist`, `3` `Explorer`, `+0x04` -> `unit+0x3700`) `[code]` |

The dispatcher resolves the unit and stores the path at unit
`+0x3700` (`0x1403edc48–0x1403edc60`) `[code]`. This field is separate
from the local path manager initialized by
[0x06BC](0x06BC-PathInitialization.md) `[code]`.

Send the local unit's path once that unit exists, before mission
completion updates `[code]`. On the reward-notification path,
`FUN_14056ded0` calls `FUN_140573130` with the local unit;
that predicate compares unit `+0x3700` to the episode's path
at `0x14057316b–0x140573175` `[code]`. A mismatch prevents that
`PlayerPathRewardAvailable` branch even when the mission state
has been updated `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007542e`, `FUN_140098220`, `0x1403edc48`) matched the fixed 35-bit (`32 + 3`) layout and `unit+0x3700` path storage field-for-field. Promoted `status` from `partial` to `verified`.
