---
opcode: 0x0670
name: RequestSettlerBuildTier
direction: C2S
client_functions:
  size: FUN_14007ab70
  write: FUN_14007ab80
  sender: FUN_140682320
status: verified
date: 2026-11-18
---

# 0x0670 RequestSettlerBuildTier (C2S)

Requests construction or contribution toward a specific tier of a Settler improvement group (`SettlerImprovement:BuildTier`). Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `group_id` | `PathSettlerImprovementGroup.tbl` row ID (`+0x00`) |
| 1 | 32 | u32 | `tier_index` | Zero-based tier index (`+0x04`) |

`BuildMap.lua` calls `SettlerImprovement:BuildTier(tier)` (`FUN_140682320`) with a 1-based tier number. `FUN_140682320` subtracts `1` at `0x1406823d7`, verifies `0 <= tier_index < tier_count` (`*(group + 0x10)`), reads `group_id` from `**(u32 **)(group + 0x18)` (`PathSettlerImprovementGroup.tbl` ID), and sends `0x0670` (`0x1406823ff`).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c7be`, `FUN_14007ab70`, `FUN_14007ab80`, `FUN_140682320`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
