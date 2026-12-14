---
opcode: 0x05DA
name: LeaveGame
direction: C2S
client_functions:
  size: FUN_140001b70
  write: FUN_140001ba0
  sender: FUN_14076a9f0
status: verified
date: 2026-11-18
---

# 0x05DA LeaveGame (C2S)

Leaves the player's current match (`MatchingGameLib.LeaveGame`). Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | No payload bits (`FUN_140001ba0`) |

`FUN_14076a9f0` sends `0x05DA` at `0x14076aa1b` whenever the active match category at `mgr+0x10c` is not `16` (`0x14076a9fb–0x14076aa02`), regardless of whether `mgr+0x150` (`IsInGameInstance`) is set. Membership is cleared when the server sends [0x05DC](0x05DC-MatchLeft.md) or [0x05E3](0x05E3-QueueState.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400757a5`, `FUN_140001b70`, `FUN_140001ba0`, `FUN_14076a9f0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
