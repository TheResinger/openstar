---
opcode: 0x05C8
name: MatchReadyResponse
direction: C2S
client_functions:
  size: FUN_14007e600
  write: FUN_14007e610
  sender: FUN_1405c3500
  lua: FUN_140769770
status: verified
date: 2026-11-18
---

# 0x05C8 MatchReadyResponse (C2S)

Accepts or declines an active match ready check (`MatchMakingLib.RespondToPendingGame`). Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `accept` | `1` = accept ready check, `0` = decline ready check (`+0x00`) |

`FUN_1405c3500` requires an active ready timer at `mgr+0xd0`, stops the timer (`mgr+0xc0`), and sends `accept`. On `accept == 0` it clears the pending ready state and fires `MatchingCancelPendingGame` locally (`0x1405c3596`); on `accept == 1` it keeps the pending state while `mgr+0xac != 0` and clears it silently if `mgr+0xac == 0`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007576e`, `FUN_14007e600`, `FUN_14007e610`, `FUN_1405c3500`, `FUN_140769770`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
