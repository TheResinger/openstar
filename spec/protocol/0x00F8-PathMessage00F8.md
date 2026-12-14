---
opcode: 0x00F8
name: ExplorerPowerMapFailed
direction: S2C
client_functions:
  read: FUN_14007a530
  dispatch_case: 0x1403ed192
  handler: FUN_140572550
  uses: FUN_1404804a0, FUN_14056b870
status: verified
date: 2026-11-18
---

# 0x00F8 ExplorerPowerMapFailed (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `power_map_id` | `PathExplorerPowerMap.tbl` ID (`PathMission.objectId` of an active type-`18` Explorer mission) |

`FUN_140572550` resolves the active type-`18` (`0x12`) mission via `FUN_1404804a0`, resets tracked unit/count (`+0x18 = 0`, `+0x1c = 0`) and waiting flag (`+0x20 = 0`), refreshes via `FUN_14056b870`, and fires Apollo `PlayerPathExplorerPowerMapFailed(mission)`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006ca8a`, `FUN_14007a530`, `0x1403ed192`, `FUN_140572550`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
