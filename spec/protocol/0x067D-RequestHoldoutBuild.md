---
opcode: 0x067D
name: RequestHoldoutBuild
direction: C2S
client_functions:
  write: FUN_14007a610
  size: FUN_14007a600
  sender: FUN_140682a10
  send: FUN_1403f4900
status: verified
date: 2026-11-18
---

# 0x067D RequestHoldoutBuild (C2S)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `improvement_id` | `PathSoldierTowerDefense.tbl` Soldier improvement row ID (`+0x00`) `[code][table]` |

The sender is bound as `SoldierImprovement:Build()` `[code]`. Its receiver's
static row supplies the `PathSoldierTowerDefense.tbl` improvement ID at `+0` and the owning
holdout event ID at `+4` `[code][table]`. The event ID is used for local validation;
only the improvement ID is sent `[code]`. At `0x140682a54–0x140682a92` the
client requires an existing event of type 4 (tower defense) in
mode 1 (setup), then sends through selector 3 (`FUN_1403f4900`) `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c59d`, `FUN_14007a610`, `FUN_14007a600`, `FUN_140682a10`) matched the fixed 14-bit layout and `SoldierImprovement:Build` sender field-for-field. Promoted `status` from `derived` to `verified`.
