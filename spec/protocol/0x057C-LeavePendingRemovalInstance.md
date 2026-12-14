---
opcode: 0x057C
name: LeavePendingRemovalInstance
direction: C2S
client_functions:
  size: FUN_140001b70
  write: FUN_140001ba0
  sender: FUN_1406f56f0
status: verified
date: 2026-11-18
---

# 0x057C LeavePendingRemovalInstance (C2S)

Requests immediate departure from an instance with an active pending-removal countdown (`GameLib.LeavePendingRemovalInstance`). Sent through `FUN_1403f4740` (world `0x038C` selector `11`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | No payload bits (`FUN_140001ba0`) |

`FUN_1406f56f0` requires an active pending-removal timer (`*(world + 0x6778) != 0`, started by [0x0689](0x0689-PendingWorldRemovalWarning.md)) and sends `0x057C` at `0x1406f5715`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140078959`, `FUN_140001b70`, `FUN_140001ba0`, `FUN_1406f56f0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
