---
opcode: 0x0676
name: PathMessage0676
direction: S2C
client_functions:
  read: FUN_14007a400
  dispatcher: 0x1403ecf0c
  handler: FUN_1403cb7f0
status: verified
date: 2026-11-18
---

# 0x0676 PathMessage0676 (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | Build interaction unit ID (`+0x00`, resolved via `FUN_1403d90d0`) `[code]` |
| 1 | 14 | bits | `event_id` | `PathSoldierEvent.tbl` holdout event ID (`+0x04`) `[code][table]` |
| 2 | 32 | u32 | `count` | Build entry count (`+0x08`) `[code]` |
| 3 | count x 32 | u32[count] | `tower_defense_ids` | Raw `count * 4` bytes (`FUN_140337160`) of built `PathSoldierTowerDefense.tbl` row IDs (`+0x10`) `[code][table]` |

The reader multiplies the count by four for allocation and
for the block read (`0x14007a47b`, `0x14007a4a2`) `[code]`.
The handler requires a local player, open SoldierBuild interaction
(type 0x21), a known unit and an existing event in setup mode 1 `[code]`.
It inserts the supplied `PathSoldierTowerDefense.tbl` row IDs into the built set at status `+0x48` (`SoldierImprovement:IsBuilt`, matching the 14-bit ID sent by `SoldierImprovement:Build()` in [0x067D](0x067D-RequestHoldoutBuild.md) and added by [0x0681](0x0681-PathMessage0681.md)), then emits
`InvokeSoldierBuild(unit, event)` at `0x1403cb8c6` `[code][table]`.
The insertion loop does not clear the set `[code]`. The stock BuildMap.lua has this event registration
commented out, and the corresponding handler is a stub `[lua]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c4d3`, `FUN_14007a400`, `FUN_1403cb7f0`, `FUN_140682a10`) matched the `32 + 14 + 32 + count * 32` bit layout field-for-field and resolved `tower_defense_ids` (`status+0x48`) as `PathSoldierTowerDefense.tbl` row IDs. Promoted `status` from `partial` to `verified`.
