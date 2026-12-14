---
opcode: 0x052C
name: RequestRandomCommunityList
direction: C2S
client_functions:
  size: FUN_140001b70
  write: FUN_140001ba0
  sender: FUN_140736500
status: verified
date: 2026-11-18
---

# 0x052C RequestRandomCommunityList (C2S)

Requests a random list of public housing communities (`HousingLib.RequestRandomCommunityList`). Sent through `FUN_1403f4740` (world `0x038C` selector `11`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | No payload bits (`FUN_140001ba0`) |

`FUN_140736500` enforces a client-side rate limit of at most `1` send per `1000` ms (`0x14073652e–0x1407365ad`), requires the local player to be in world state `0x14`, and sends `0x052C` at `0x1407365dc`. The server answers with [0x0526](0x0526-HousingCommunitySearchRecords.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007747e`, `FUN_140001b70`, `FUN_140001ba0`, `FUN_140736500`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
