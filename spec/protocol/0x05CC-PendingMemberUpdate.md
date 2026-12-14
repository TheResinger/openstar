---
opcode: 0x05CC
name: PendingMemberUpdate
direction: S2C
client_functions:
  read: FUN_1400807f0
  dispatcher: 0x1403ef9a6
  handler: FUN_1405c3c00
status: verified
date: 2026-11-18
---

# 0x05CC PendingMemberUpdate (S2C)

Records one participant's ready-check acceptance on the ally or enemy side.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `is_ally` | `1` = ally accepted (`+0xb0++`, `+0xac--` if `> 0`); `0` = enemy accepted (`+0xb8++`, `+0xb4--` if `> 0`) (`+0x00`) |

`FUN_1405c3c00` (`0x1403ef9a6`) updates the pending/accepted ally or enemy counters initialized by [0x05CA](0x05CA-MatchReady.md) or [0x05C4](0x05C4-AlternateMatchReady.md) and fires `MatchingGamePendingUpdate(waiting_allies == 0 && waiting_enemies == 0)`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140075d00`, `FUN_1400807f0`, `FUN_1405c3c00`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
