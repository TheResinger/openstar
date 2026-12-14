---
opcode: 0x00F4
name: ExplorerPowerMapAdvanced
direction: S2C
client_functions:
  read: FUN_14007a530
  dispatch_case: 0x1403ed142
  handler: FUN_140572430
  uses: FUN_1404804a0
status: verified
date: 2026-11-18
---

# 0x00F4 ExplorerPowerMapAdvanced (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `power_map_id` | `PathExplorerPowerMap.tbl` ID (`PathMission.objectId` of an active type-`18` Explorer mission) |

`FUN_140572430` resolves the active type-`18` (`0x12`) mission via `FUN_1404804a0`, increments the power-map component's collected node counter at `+0x1C` (exposed by `GetNumCompleted`), and fires Apollo `PlayerPathMissionAdvanced(mission)`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006ca28`, `FUN_14007a530`, `0x1403ed142`, `FUN_140572430`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
