---
opcode: 0x0522
name: HousingMessage0522
direction: C2S
client_functions:
  size: FUN_14007a600
  write: FUN_14007a610
  sender: none (unsent in Build 16042)
status: derived
date: 2026-11-20
---

# 0x0522 HousingMessage0522 (C2S)

Registered C2S message in the housing block (`FUN_14006c290` at `0x1400772ca`, fixed **14 bits**, struct size `0x04`) with **no send sites** in `WildStar64.exe` Build 16042.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `unknown_0` | Unresolved 14-bit unsigned integer (`+0x00`, `FUN_140336470`) `[code][unproven]` |

Set `status: derived` because the retail client never constructs or transmits `0x0522`, leaving its legacy server semantics unproven.
