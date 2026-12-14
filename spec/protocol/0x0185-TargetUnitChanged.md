---
opcode: 0x0185
name: TargetUnitChanged
direction: C2S
client_functions:
  size: FUN_14007d000
  write: FUN_14007d010
  sender: FUN_14055b0e0
status: verified
date: 2026-11-18
---

# 0x0185 TargetUnitChanged (C2S)

Reports the target chosen by the client (`FUN_14055b0e0`) via `FUN_1403f4900` inside `0x0244{0x038C{0x0185}}` (world selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `target_unit_id` | New target unit lookup key (`0` clears the target) |

## Evidence

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140070025`, `FUN_14007d000`, `FUN_14007d010`, `FUN_14055b0e0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
