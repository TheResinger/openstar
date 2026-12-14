---
opcode: 0x05CA
name: MatchReady
direction: S2C
client_functions:
  read: FUN_140099700
  dispatcher: 0x1403ef988
  handler: FUN_1405c39f0
  uses: FUN_1407697f0, FUN_1405c4260
status: verified
date: 2026-11-18
---

# 0x05CA MatchReady (S2C)

Opens a match ready prompt with initial waiting ally and enemy counts.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `match_type` | `MatchMakingLib.MatchType` stored at `mgr+0xa8` (`+0x00`) |
| 1 | 32 | u32 | `waiting_allies` | Unconfirmed ally count stored at `mgr+0xac` (`+0x04`) |
| 2 | 32 | u32 | `waiting_enemies` | Unconfirmed enemy count stored at `mgr+0xb4` (`+0x08`) |

`FUN_1405c39f0` (`0x1403ef988`) arms the ready timer at `mgr+0xc0` from `GameFormula.tbl` row `618` (`0x26a`, `60000` ms, or `0` if absent; expiry callback `FUN_1405c4260`), stores `match_type` at `mgr+0xa8` and the waiting counts at `mgr+0xac` and `mgr+0xb4`, zeroes accepted counts `mgr+0xb0` and `mgr+0xb8`, and fires `MatchingGameReady(false)`. `MatchMakingLib.GetPendingInfo()` (`FUN_1407697f0`) computes `nTotalAllies = waiting_allies + accepted_allies` and `nTotalEnemies = waiting_enemies + accepted_enemies` as [0x05CC](0x05CC-PendingMemberUpdate.md) updates arrive.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140075c9e`, `FUN_140099700`, `FUN_1405c39f0`, `FUN_1407697f0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
