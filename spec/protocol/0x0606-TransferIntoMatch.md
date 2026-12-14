---
opcode: 0x0606
name: TransferIntoMatch
direction: C2S
client_functions:
  size: FUN_140001b70
  write: FUN_140001ba0
  sender: FUN_14076ac30
status: verified
date: 2026-11-18
---

# 0x0606 TransferIntoMatch (C2S)

Requests teleportation into the player's currently assigned match instance (`MatchingGameLib.TransferIntoMatch`). Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | No payload bits (`FUN_140001ba0`) |

`FUN_14076ac30` resolves `mgr+0x108` (`MatchingGameMap.tbl` row ID) and its parent `MatchingGameType.tbl` row (`FUN_140214e00`), checks bit `0` of `DAT_140b51560[match_type].+0x0c` (enabled for PvE types `1`, `2`, and `8..15`), and sends `0x0606` at `0x14076ac95`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140075813`, `FUN_140001b70`, `FUN_140001ba0`, `FUN_14076ac30`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
