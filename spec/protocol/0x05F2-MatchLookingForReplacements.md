---
opcode: 0x05F2
name: MatchLookingForReplacements
direction: S2C
client_functions:
  read: FUN_14007d8e0
  dispatcher: 0x1403efc20
  handler: FUN_1405c2440
  uses: FUN_14076a840
status: verified
date: 2026-11-18
---

# 0x05F2 MatchLookingForReplacements (S2C)

Marks the current match as actively searching for replacement members.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | No payload bits (`FUN_14007d8e0`) |

`FUN_1405c2440` (`0x1403efc20`) sets `mgr+0x14c = 1` (`MatchingGameLib.IsLookingForReplacements` `FUN_14076a840`), fires `MatchLookingForReplacements`, and posts LocalizedText `0x4b85b`. Stopped by [0x0604](0x0604-MatchStoppedLookingForReplacements.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140075f4c`, `FUN_14007d8e0`, `FUN_1405c2440`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
