---
opcode: 0x00F9
name: ExplorerPowerMapProgress
direction: C2S
client_functions:
  size: FUN_14007a600
  write: FUN_14007a610
  sender: FUN_14056fbe0
status: verified
date: 2026-11-18
---

# 0x00F9 ExplorerPowerMapProgress (C2S)

Starts an Explorer Power Map (`PathExplorerPowerMap`) mission when the player presses the Path Action while standing in its start area (`component + 0x24 != 0` from [0x00F6](0x00F6-PathMessage00F6.md)) and no node activation applies.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `power_map_id` | `PathExplorerPowerMap.tbl` ID copied from mission definition `+0x14` |

`FUN_14056fbe0` sends `0x00F9` with world selector `3` at `0x14056fefb`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006cb5a`, `FUN_14007a600`, `FUN_14007a610`, `FUN_14056fbe0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
