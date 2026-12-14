---
opcode: 0x052A
name: RequestHousingPlacedResidences
direction: C2S
client_functions:
  size: FUN_140001b70
  write: FUN_140001ba0
  sender: FUN_1407365f0
status: verified
date: 2026-11-18
---

# 0x052A RequestHousingPlacedResidences (C2S)

Requests the occupancy list of placed member residences in the player's community (`HousingLib.RequestCommunityPlacedResidencesList`). Sent through `FUN_1403f4740` (world `0x038C` selector `11`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | No payload bits (`FUN_140001ba0`) |

`FUN_1407365f0` sends `0x052A` at `0x14073661d` when the local player is in world state `0x14`. The request carries neither a community identity nor a plot index; the server replies with [0x04DD](0x04DD-HousingPlacedResidences.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140077410`, `FUN_140001b70`, `FUN_140001ba0`, `FUN_1407365f0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
