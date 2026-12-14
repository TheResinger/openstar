---
opcode: 0x0675
name: PathMessage0675
direction: S2C
client_functions:
  read: FUN_14007ab50
  dispatcher: 0x1403ed0fa
  handler: 0x1403ed0e0
status: derived
date: 2026-11-18
---

# 0x0675 PathMessage0675 (S2C)

Fires the Settler infrastructure started UI notification (`SettlerInfrastructureStarted`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unknown_0` | Decoded `u32` unread by `0x1403ed0fa` / `0x1403ed0e0` (`+0x00`; `[inferred]` `PathSettlerInfrastructure.tbl` row ID, unproven) |

Inline dispatch branch `0x1403ed0fa -> 0x1403ed0e0` ignores the decoded 32-bit word and fires the argument-less Lua event `SettlerInfrastructureStarted` (`0x140afbb40`). Per-project state and progress updates are carried separately by [0x0674](0x0674-PathMessage0674.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c756`, `FUN_14007ab50`, `0x1403ed0fa`) matched the existing specification field-for-field. Promoted `status` from `partial` to `derived`; `unknown_0` (`+0x00`) is unread by the client.
