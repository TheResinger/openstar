---
opcode: 0x04ED
name: HousingMessage04ED
direction: C2S
client_functions:
  size: FUN_14009de20
  write: FUN_14009de70
  sender: none (unsent in Build 16042)
status: derived
date: 2026-11-20
---

# 0x04ED HousingMessage04ED (C2S)

Registered C2S message in the housing block (`FUN_14006c290` at `0x1400770dc`, struct size `0x10`) with **no send sites** in `WildStar64.exe` Build 16042.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 2 | bits | `unknown_0` | Unresolved 2-bit field (`+0x00`, `FUN_140336470`) `[code][unproven]` |
| 1 | str | wstring | `text` | UTF-16 string (`+0x08`, `FUN_140336040`) `[code][unproven]` |

Set `status: derived` because the retail client never constructs or transmits `0x04ED`, leaving its legacy server semantics unproven.
