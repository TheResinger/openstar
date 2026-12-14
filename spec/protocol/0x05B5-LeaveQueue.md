---
opcode: 0x05B5
name: LeaveQueue
direction: C2S
client_functions:
  size: FUN_14008a140
  write: FUN_14008a150
  sender: FUN_1405c35d0
  lua: FUN_14073bf80
status: verified
date: 2026-11-18
---

# 0x05B5 LeaveQueue (C2S)

Requests removal from a single solo matchmaking queue (`MatchMakingEntry:LeaveQueue`). Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `match_type` | `MatchMakingLib.MatchType` (`0..15`) (`+0x00`) |

`MatchMakingEntry:LeaveQueue` (`FUN_14073bf80` -> `FUN_1405c35d0`) verifies that the category is currently queued, not the active distinguished match (`entry+0x3c == 0`), not group-queued (`FUN_1405bed30 == 0`), and no ready check is pending.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140075700`, `FUN_14008a140`, `FUN_14008a150`, `FUN_1405c35d0`, `FUN_14073bf80`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
