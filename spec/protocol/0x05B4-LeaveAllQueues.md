---
opcode: 0x05B4
name: LeaveAllQueues
direction: C2S
client_functions:
  size: FUN_140001b70
  write: FUN_140001ba0
  sender: FUN_14076c730
status: verified
date: 2026-11-18
---

# 0x05B4 LeaveAllQueues (C2S)

Requests removal from all solo matchmaking queues (`MatchMakingLib.LeaveAllQueues`). Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | No payload bits (`FUN_140001ba0`) |

`FUN_14076c730` suppresses the send while a match ready check is pending (`*(mgr + 0xd0) != 0 || *(mgr + 0xac) != 0 || *(mgr + 0xb4) != 0`), then sends `0x05B4`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400756c9`, `FUN_140001b70`, `FUN_140001ba0`, `FUN_14076c730`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
