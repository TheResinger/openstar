---
opcode: 0x052D
name: RequestRandomResidenceList
direction: C2S
client_functions:
  size: FUN_140001b70
  write: FUN_140001ba0
  sender: FUN_140736410
status: verified
date: 2026-11-18
---

# 0x052D RequestRandomResidenceList (C2S)

Requests a random list of public personal residences (`HousingLib.RequestRandomResidenceList`). Sent through `FUN_1403f4740` (world `0x038C` selector `11`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | No payload bits (`FUN_140001ba0`) |

`FUN_140736410` enforces a client-side rate limit of at most `1` send per `1000` ms (`0x14073643e–0x1407364bd`), requires the local player to be in world state `0x14`, and sends `0x052D` at `0x1407364ec`. The server answers with [0x0527](0x0527-HousingResidenceSearchRecords.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400773d9`, `FUN_140001b70`, `FUN_140001ba0`, `FUN_140736410`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
