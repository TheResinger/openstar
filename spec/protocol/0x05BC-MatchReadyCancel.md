---
opcode: 0x05BC
name: MatchReadyCancel
direction: S2C
client_functions:
  read: FUN_14007d8e0
  dispatcher: 0x1403ef9b5
  handler: FUN_1405c3c90
status: derived
date: 2026-11-18
---

# 0x05BC MatchReadyCancel (S2C)

Cancels a pending match ready check.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | No payload bits (`FUN_14007d8e0`) |

`FUN_1405c3c90` (`0x1403ef9b5`) clears the active role-check flag at `mgr+0xa4`, sets `mgr+0xa8 = 16` (`pending_match_type = none`) and zeroes `mgr+0xac` (`waiting_allies = 0`) via `MOV qword ptr [RCX + 0xa8], 0x10` (`0x1405c3cb6`), zeroes `mgr+0xb0..+0xb8`, stops the ready timer at `mgr+0xc0` (`0x1405c3cd5`), fires `MatchingCancelPendingGame`, and displays LocalizedText `0x57e59`. Queue memberships and `mgr+0x108` are left intact.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140075d31`, `FUN_14007d8e0`, `FUN_1405c3c90`) confirmed the empty wire layout and corrected a handler state note in place: `MOV qword ptr [RCX + 0xa8], 0x10` at `0x1405c3cb6` writes 64-bit `0x00000000_00000010`, setting `+0xA8` (`pending_match_type`) to `16` and `+0xAC` (`waiting_allies`) to `0` (not `16`). Kept `status: derived`.
