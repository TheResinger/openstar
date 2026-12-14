---
opcode: 0x0504
name: HousingMessage0504
direction: C2S
client_functions:
  size: FUN_140083310
  write: FUN_140083320
  sender: none (unsent in Build 16042)
status: derived
date: 2026-11-20
---

# 0x0504 HousingMessage0504 (C2S)

Registered C2S message at the head of the housing block (`FUN_14006c290` at `0x1400770a5`, fixed **142 bits**, struct size `0x18`) with **no send sites** in `WildStar64.exe` Build 16042.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `unknown_0` | Unresolved 64-bit word (`+0x00`, `FUN_140336470`) `[code][unproven]` |
| 1 | struct | HousingResidenceIdentity | `identity` | 78-bit `(realm_id, id)` pair (`+0x08..+0x17`, `FUN_140085170`; see [HousingResidenceIdentity](_STRUCTS.md#housingresidenceidentity)) `[code][unproven]` |

Set `status: derived` because the retail client never constructs or transmits `0x0504`, leaving its legacy server semantics unproven.
