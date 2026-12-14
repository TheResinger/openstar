---
opcode: 0x05C6
name: MatchJoined
direction: S2C
client_functions:
  read: FUN_14007a530
  dispatcher: 0x1403efc54
  handler: FUN_1405c4140
  uses: FUN_14076a080
status: verified
date: 2026-11-18
---

# 0x05C6 MatchJoined (S2C)

Assigns the player to a formed match and clears the pending ready prompt.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `matching_game_map_id` | `MatchingGameMap.tbl` row ID stored at `mgr+0x108` (`+0x00`) |

`FUN_1405c4140` (`0x1403efc54`) stores `matching_game_map_id` at `mgr+0x108`, fires `MatchJoined`, clears `mgr+0xa4` and `mgr+0xb0..+0xb8`, sets `mgr+0xa8 = 16` (`MOV qword ptr [RBX + 0xa8], 0x10`, zeroing `mgr+0xac`), and stops the ready timer at `mgr+0xc0`. `MatchingGameLib.GetQueueEntry()` (`FUN_14076a080`) resolves `mgr+0x108` through `FUN_140215240` (`MatchingGameMap.tbl`), returning `nil` if the row ID does not exist.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140075fae`, `FUN_14007a530`, `FUN_1405c4140`, `FUN_14076a080`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
