---
opcode: 0x05C4
name: AlternateMatchReady
direction: S2C
client_functions:
  read: FUN_140099700
  dispatcher: 0x1403ef997
  handler: FUN_1405c3af0
  uses: FUN_1407697f0, FUN_1405c4260
status: verified
date: 2026-11-18
---

# 0x05C4 AlternateMatchReady (S2C)

Opens an in-progress / replacement match ready check or updates ally pending/accepted counts.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `match_type` | `MatchMakingLib.MatchType` stored at `mgr+0xa8` (`+0x00`) |
| 1 | 32 | u32 | `waiting_allies` | Unconfirmed ally count stored at `mgr+0xac` (`+0x04`) |
| 2 | 32 | u32 | `accepted_allies` | Already-confirmed ally count stored at `mgr+0xb0` (`+0x08`) |

`FUN_140099700` is shared with [0x05CA](0x05CA-MatchReady.md), but `FUN_1405c3af0` stores the third field at `mgr+0xb0` (`nAcceptedAllies` in `MatchMakingLib.GetPendingInfo` `FUN_1407697f0`) and zeroes both enemy counters at `mgr+0xb4..+0xb8` (`0x1405c3b83–0x1405c3b9c`). It arms the ready timer at `mgr+0xc0` from `GameFormula.tbl` row `618` (`0x26a`, `60000` ms; fallback `30000` ms if missing, `0x1405c3b16–0x1405c3b3b`). When `mgr+0x150 == 0` (outside the instance) it fires `MatchingGameReady(true)`; when `mgr+0x150 != 0` (inside the instance) it fires `MatchingGamePendingUpdate(waiting_allies == 0)`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140075ccf`, `FUN_140099700`, `FUN_1405c3af0`, `FUN_1407697f0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
