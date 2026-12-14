---
opcode: 0x00F5
name: ExplorerPowerMapStarted
direction: S2C
client_functions:
  read: FUN_14007a220
  dispatch_case: 0x1403ed11a
  handler: FUN_140572360
  uses: FUN_1404804a0
status: verified
date: 2026-11-18
---

# 0x00F5 ExplorerPowerMapStarted (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `power_map_id` | `PathExplorerPowerMap.tbl` ID (`+0x00`, `PathMission.objectId` of an active type-`18` mission) |
| 1 | 32 | u32 | `target_unit_id` | Tracked power-map target `unit_id` (`+0x04` -> component `+0x18`, `IsExplorerPowerMapActive`) |

`FUN_140572360` resolves the active type-`18` (`0x12`) mission via `FUN_1404804a0`, stores `target_unit_id` at component `+0x18`, clears the entered flag at `+0x24`, and fires Apollo `PlayerPathExplorerPowerMapStarted(mission, unit)`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c9f7`, `FUN_14007a220`, `0x1403ed11a`, `FUN_140572360`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
