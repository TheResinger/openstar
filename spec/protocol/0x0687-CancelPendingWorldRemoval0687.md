---
opcode: 0x0687
name: CancelPendingWorldRemoval0687
direction: S2C
client_functions:
  read: FUN_14007d8e0
  dispatcher: 0x1403f0bdd
  handler: FUN_1403c8690
status: verified
date: 2026-11-18
---

# 0x0687 CancelPendingWorldRemoval0687 (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 0 | - | (empty) | Empty 0-bit message body (`FUN_14007d8e0`) `[code]` |

Empty body. Shares the cancellation handler with [0x0688](0x0688-CancelPendingWorldRemoval0688.md) `[code]`. It clears `world+0x6768` (`FUN_140195d70`) and fires Lua `PendingWorldRemovalCancel` via `0x1403c86b3` `[code]`.

The warning and cancellation are independent of the manual client
[leave request](0x057C-LeavePendingRemovalInstance.md) `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140078af3`, `FUN_14007d8e0`, `0x1403f0bdd`, `FUN_1403c8690`) matched the 0-bit body and handler behavior field-for-field. Promoted `status` from `derived` to `verified`.
