---
opcode: 0x05B6
name: LeaveQueueAsGroup
direction: C2S
client_functions:
  size: FUN_14008a140
  write: FUN_14008a150
  sender: FUN_1405c3660
  lua: FUN_14073c040
status: verified
date: 2026-11-18
---

# 0x05B6 LeaveQueueAsGroup (C2S)

Requests removal of the party from a single group matchmaking queue (`MatchMakingEntry:LeaveQueueAsGroup`). Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `match_type` | `MatchMakingLib.MatchType` (`0..15`) (`+0x00`) |

`MatchMakingEntry:LeaveQueueAsGroup` (`FUN_14073c040` -> `FUN_1405c3660`) verifies that the category is group-queued (`FUN_1405bed30 != 0`), no ready check is pending, and the local player is the party leader (`FUN_1405c3660`).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140075737`, `FUN_14008a140`, `FUN_14008a150`, `FUN_1405c3660`, `FUN_14073c040`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
