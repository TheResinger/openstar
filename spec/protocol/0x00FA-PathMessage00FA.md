---
opcode: 0x00FA
name: ExplorerPowerMapWaiting
direction: S2C
client_functions:
  read: FUN_14007a530
  dispatch_case: 0x1403ed16a
  handler: FUN_1405724b0
  uses: FUN_1404804a0
status: verified
date: 2026-11-18
---

# 0x00FA ExplorerPowerMapWaiting (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `power_map_id` | `PathExplorerPowerMap.tbl` ID (`PathMission.objectId` of an active type-`18` Explorer mission) |

`FUN_1405724b0` resolves the active type-`18` (`0x12`) mission via `FUN_1404804a0`, sets component waiting flag `+0x20 = 1`, and fires Apollo `PlayerPathExplorerPowerMapWaiting(mission, victoryPauseMS)`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006ca59`, `FUN_14007a530`, `0x1403ed16a`, `FUN_1405724b0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
