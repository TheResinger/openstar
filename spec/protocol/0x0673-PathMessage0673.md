---
opcode: 0x0673
name: PathMessage0673
direction: S2C
client_functions:
  read: FUN_14007ab50
  dispatcher: 0x1403ed10a
  handler: 0x1403ed0e0
status: derived
date: 2026-11-18
---

# 0x0673 PathMessage0673 (S2C)

Fires the Settler infrastructure completion UI notification (`SettlerInfrastructureComplete`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unknown_0` | Decoded `u32` unread by `0x1403ed10a` / `0x1403ed0e0` (`+0x00`; `[inferred]` `PathSettlerInfrastructure.tbl` row ID, unproven) |

Inline dispatch branch `0x1403ed10a -> 0x1403ed0e0` ignores the decoded 32-bit word and fires the argument-less Lua event `SettlerInfrastructureComplete` (`0x140afbb18`). Per-project state and progress updates are carried separately by [0x0674](0x0674-PathMessage0674.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c787`, `FUN_14007ab50`, `0x1403ed10a`) matched the existing specification field-for-field. Promoted `status` from `partial` to `derived`; `unknown_0` (`+0x00`) is unread by the client.
