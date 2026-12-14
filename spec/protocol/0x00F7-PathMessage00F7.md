---
opcode: 0x00F7
name: ExplorerPowerMapExited
direction: S2C
client_functions:
  read: FUN_14007a530
  dispatch_case: 0x1403ed1e2
  handler: FUN_140572670
  uses: FUN_1404804a0
status: verified
date: 2026-11-18
---

# 0x00F7 ExplorerPowerMapExited (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `power_map_id` | `PathExplorerPowerMap.tbl` ID (`PathMission.objectId` of an active type-`18` Explorer mission) |

`FUN_140572670` resolves the active type-`18` (`0x12`) mission via `FUN_1404804a0`, clears component in-start-area flag `+0x24 = 0`, and fires Apollo `PlayerPathExplorerPowerMapExited(mission)`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006caec`, `FUN_14007a530`, `0x1403ed1e2`, `FUN_140572670`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
