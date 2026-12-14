---
opcode: 0x05BE
name: MatchFinished
direction: S2C
client_functions:
  read: FUN_14007d8e0
  dispatcher: 0x1403ef928
  uses: FUN_14076a7c0
status: verified
date: 2026-11-18
---

# 0x05BE MatchFinished (S2C)

Marks the current match instance finished.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | No payload bits (`FUN_14007d8e0`) |

Inline dispatch branch `0x1403ef928` sets `mgr+0x154 = 1` (returned by `MatchingGameLib.IsFinished` `FUN_14076a7c0`) and fires `MatchFinished`, leaving `mgr+0x108` (`matching_game_map_id`) and `mgr+0x150` (`in_instance`) unchanged until [0x05C0](0x05C0-MatchExited.md) or [0x05DC](0x05DC-MatchLeft.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140075fdf`, `FUN_14007d8e0`, `0x1403ef928`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
