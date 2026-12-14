---
opcode: 0x052E
name: RequestReturnHome
direction: C2S
client_functions:
  size: FUN_140001b70
  write: FUN_140001ba0
  sender: FUN_140736370
status: verified
date: 2026-11-18
---

# 0x052E RequestReturnHome (C2S)

Requests travel to the player's own housing residence (`HousingLib.RequestTakeMeHome`). Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | No payload bits (`FUN_140001ba0`) |

`FUN_140736370` checks that the local player exists and is in world state `0x14`, then sends `0x052E`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007770d`, `FUN_140001b70`, `FUN_140001ba0`, `FUN_140736370`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
