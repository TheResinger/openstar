---
opcode: 0x05B2
name: MatchingRoleCheckResponse
direction: C2S
client_functions:
  size: FUN_140088370
  write: FUN_140098e10
  sender: FUN_1405c36e0, FUN_1407697a0
status: verified
date: 2026-11-18
---

# 0x05B2 MatchingRoleCheckResponse (C2S)

Submits the player's role selection or decline for an active matchmaking role check (`MatchMakingLib.ConfirmRole` / `DeclineRoleCheck`). Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `match_type` | Active role-check `MatchMakingLib.MatchType` from `mgr+0x110` (`+0x00`, set by [0x05E3](0x05E3-QueueState.md)) |
| 1 | 32 | u32 | `roles` | Role bitmask (`+0x04`: `0x01` `Tank`, `0x02` `Healer`, `0x04` `DPS`) |
| 2 | 1 | bool | `accept` | `1` = confirm role, `0` = decline role check (`+0x08`) |

Both senders require an active role check (`*(mgr + 0xa4) != 0`). `ConfirmRole` (`FUN_1405c36e0`) intersects the chosen roles with the local class's eligible role mask (`FUN_14076b770`) and sends `accept = 1`. `DeclineRoleCheck` (`FUN_1407697a0`) sends `match_type` from `mgr+0x110`, `roles = 0`, and `accept = 0`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400757dc`, `FUN_140088370`, `FUN_140098e10`, `FUN_1405c36e0`, `FUN_1407697a0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
