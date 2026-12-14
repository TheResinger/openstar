---
opcode: 0x0602
name: StopLookingForMatchReplacements
direction: C2S
client_functions:
  size: FUN_140001b70
  write: FUN_140001ba0
  sender: FUN_14076abb0
status: verified
date: 2026-11-18
---

# 0x0602 StopLookingForMatchReplacements (C2S)

Cancels an active replacement search in the current match (`MatchingGameLib.StopLookingForReplacements`). Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | No payload bits (`FUN_140001ba0`) |

`FUN_14076abb0` requires `mgr+0x14c != 0` (`IsLookingForReplacements`) and local group leadership (`0x14076abbb–0x14076ac00`), then sends `0x0602` at `0x14076ac15`. The server clears the client search state with [0x0604](0x0604-MatchStoppedLookingForReplacements.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007595d`, `FUN_140001b70`, `FUN_140001ba0`, `FUN_14076abb0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
