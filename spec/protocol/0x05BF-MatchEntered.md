---
opcode: 0x05BF
name: MatchEntered
direction: S2C
client_functions:
  read: FUN_14007ab50
  dispatcher: 0x1403ef8fc
  uses: FUN_14076a080, FUN_14073b9c0
status: verified
date: 2026-11-18
---

# 0x05BF MatchEntered (S2C)

Notifies the client that the player has entered the active match instance.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `matching_game_map_id` | `MatchingGameMap.tbl` row ID stored at `mgr+0x108` (`+0x00`) |

Inline dispatch branch `0x1403ef8fc` stores `matching_game_map_id` at `mgr+0x108` (resolved against `MatchingGameMap.tbl` by `MatchingGameLib.GetQueueEntry` `FUN_14076a080` and `MatchMakingEntry:IsCurrentGame` `FUN_14073b9c0`), sets `mgr+0x150 = 1` (`MatchingGameLib.IsInGameInstance`), and fires `MatchEntered`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007598e`, `FUN_14007ab50`, `0x1403ef8fc`, `FUN_14076a080`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
