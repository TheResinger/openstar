---
opcode: 0x01AA
name: PathExperience
direction: S2C
client_functions:
  read: FUN_14007ab50
  dispatch_case: 0x1403eca20
  handler: FUN_14056e610
status: verified
date: 2026-11-18
---

# 0x01AA PathExperience (S2C)

Updates the active path's cumulative XP total (`FUN_14056e610` at `0x1403eca20`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `total_path_xp` | New cumulative XP total for the player's current path |

`FUN_14056e610` updates the current path's cumulative XP, computes gained XP / path level transitions, and fires Apollo `UpdatePathXp` (and `PathLevelUp` when crossing a path level threshold).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071b3a`, `FUN_14007ab50`, `0x1403eca20`, `FUN_14056e610`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `partial` to `verified`.
