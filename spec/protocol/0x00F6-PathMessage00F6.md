---
opcode: 0x00F6
name: ExplorerPowerMapEntered
direction: S2C
client_functions:
  read: FUN_14007a530
  dispatch_case: 0x1403ed1ba
  handler: FUN_1405725f0
  uses: FUN_1404804a0
status: verified
date: 2026-11-18
---

# 0x00F6 ExplorerPowerMapEntered (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `power_map_id` | `PathExplorerPowerMap.tbl` ID (`PathMission.objectId` of an active type-`18` Explorer mission) |

`FUN_1405725f0` resolves the active type-`18` (`0x12`) mission via `FUN_1404804a0`, sets component in-start-area flag `+0x24 = 1` (`IsExplorerPowerMapReady`), and fires Apollo `PlayerPathExplorerPowerMapEntered(mission)`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006cabb`, `FUN_14007a530`, `0x1403ed1ba`, `FUN_1405725f0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
