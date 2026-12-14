---
opcode: 0x0523
name: HousingMessage0523
direction: C2S
client_functions:
  size: FUN_140085160
  write: FUN_1400867f0
  sender: none (unsent in Build 16042)
status: derived
date: 2026-11-20
---

# 0x0523 HousingMessage0523 (C2S)

Registered C2S message in the housing block (`FUN_14006c290` at `0x140077301`, fixed **78 bits**, struct size `0x10`) with **no send sites** in `WildStar64.exe` Build 16042.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingResidenceIdentity | `identity` | 78-bit `(realm_id, id)` pair (`+0x00..+0x0f`, `FUN_1400867f0` -> `FUN_140085170`; see [HousingResidenceIdentity](_STRUCTS.md#housingresidenceidentity)) `[code][unproven]` |

Set `status: derived` because the retail client never constructs or transmits `0x0523`, leaving its legacy server semantics unproven.
