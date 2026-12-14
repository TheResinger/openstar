---
opcode: 0x05C0
name: MatchExited
direction: S2C
client_functions:
  read: FUN_14007d8e0
  dispatcher: 0x1403ef94c
status: verified
date: 2026-11-18
---

# 0x05C0 MatchExited (S2C)

Notifies the client that the player has stepped out of the match instance while remaining a member of the match.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | No payload bits (`FUN_14007d8e0`) |

Inline dispatch branch `0x1403ef94c` clears `mgr+0x150` (`IsInGameInstance`) at `0x1403ef95c` and fires `MatchExited`, keeping `mgr+0x108` (`matching_game_map_id`) intact so `MatchMaker.lua` can offer [0x0606](0x0606-TransferIntoMatch.md). Full membership removal uses [0x05DC](0x05DC-MatchLeft.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400759bf`, `FUN_14007d8e0`, `0x1403ef94c`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
