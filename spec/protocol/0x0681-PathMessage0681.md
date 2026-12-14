---
opcode: 0x0681
name: PathMessage0681
direction: S2C
client_functions:
  read: FUN_14007a4d0
  dispatcher: 0x1403ecf1e
status: verified
date: 2026-11-18
---

# 0x0681 PathMessage0681 (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `event_id` | `PathSoldierEvent.tbl` holdout event ID (`+0x00`) `[code][table]` |
| 1 | 14 | bits | `tower_defense_id` | Built `PathSoldierTowerDefense.tbl` row ID (`+0x04` -> `status+0x48`) `[code][table]` |

The dispatcher requires a local player and an existing event
in mode 1 `[code]`. It inserts the second value into the event's `+0x48`
built-tower collection (`SoldierImprovement:IsBuilt`, matching the 14-bit `PathSoldierTowerDefense.tbl` row ID sent by `SoldierImprovement:Build()` in [0x067D](0x067D-RequestHoldoutBuild.md)) at `0x1403ecf57` and emits `UpdateSoldierBuild` `[code][table]`.
This collection is reset when the full status snapshot arrives
([0x067B](0x067B-PathMessage067B.md), `0x1406163ee`) `[code]`.

[0x0676](0x0676-PathMessage0676.md) bulk-inserts the same `PathSoldierTowerDefense.tbl` keys
when invoking the build UI `[code][table]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c504`, `FUN_14007a4d0`, `0x1403ecf1e`, `FUN_140682a10`) matched the fixed 28-bit (`14 + 14`) layout field-for-field and resolved `tower_defense_id` (`status+0x48`) as a `PathSoldierTowerDefense.tbl` row ID. Promoted `status` from `partial` to `verified`.
