---
opcode: 0x0604
name: MatchStoppedLookingForReplacements
direction: S2C
client_functions:
  read: FUN_14007d8e0
  dispatcher: 0x1403efc3a
  handler: FUN_1405c24a0
status: verified
date: 2026-11-18
---

# 0x0604 MatchStoppedLookingForReplacements (S2C)

Clears the active replacement-search state on the current match.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | No payload bits (`FUN_14007d8e0`) |

`FUN_1405c24a0` (`0x1403efc3a`) clears `mgr+0xa4` (`role_check_active`) and `mgr+0x14c` (`looking_for_replacements`), fires `MatchStoppedLookingForReplacements` (`0x1405c24d4`), and posts localized chat text without altering queue memberships ([0x05E3](0x05E3-QueueState.md)).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140075f7d`, `FUN_14007d8e0`, `FUN_1405c24a0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
