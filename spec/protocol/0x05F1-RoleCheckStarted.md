---
opcode: 0x05F1
name: RoleCheckStarted
direction: S2C
client_functions:
  read: FUN_1400807f0
  dispatcher: 0x1403efac4
  handler: FUN_1405c0e90
status: verified
date: 2026-11-18
---

# 0x05F1 RoleCheckStarted (S2C)

Opens the matchmaking role-confirmation prompt.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `roles_required` | `1` = prompt with Tank/Healer/DPS role buttons; `0` = roleless confirmation prompt (`+0x00`) |

`FUN_1405c0e90` (`0x1403efac4`) sets `mgr+0xa4 = 1` (`role_check_active`), posts LocalizedText `0x4b85c`, and fires `MatchingRoleCheckStarted(roles_required)` (`0x1405c0ed4–0x1405c0eec`). Because [0x05B2](0x05B2-MatchingRoleCheckResponse.md) reads `match_type` from `mgr+0x110`, the server sends [0x05E3](0x05E3-QueueState.md) with `role_check_type` populated before `0x05F1`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140075dc4`, `FUN_1400807f0`, `FUN_1405c0e90`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
