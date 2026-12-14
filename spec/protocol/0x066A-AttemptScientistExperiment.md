---
opcode: 0x066A
name: AttemptScientistExperiment
direction: C2S
client_functions:
  size: FUN_14007b020
  write: FUN_14007b030
  sub_write: FUN_1403360d0
  sender: FUN_140619220
  lua: FUN_14067e670
status: verified
date: 2026-11-18
---

# 0x066A AttemptScientistExperiment (C2S)

Reports a solved 4-pattern Scientist experimentation combination (`PathMission:AttemptScientistExperimentation`). Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 x 32 | u32[4] | `pattern_ids` | Four `PathScientistExperimentationPattern.tbl` row IDs in slot order (`+0x00..+0x0f`, raw 16 bytes via `FUN_1403360d0`) |

`PathScientistExperimentation.lua` packs `Choice1..Choice4` and calls `PathMission:AttemptScientistExperimentation(4, tCode)` (`FUN_14067e670` -> `FUN_140619220`). `FUN_140619220` evaluates exact and partial matches locally against the solution cached from [0x0667](0x0667-OpenScientistExperiment.md), fires `ScientistExperimentationResult(numAttempts, exact, partial)`, and sends `0x066A` (`0x140619510–0x140619531`) **only** when all four guessed `pattern_ids` match the solution in order (`exact == 4`).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c9c6`, `FUN_14007b020`, `FUN_14007b030`, `FUN_140619220`, `FUN_14067e670`) matched the existing specification field-for-field with all fields proven, and clarified that `FUN_140619220` sends `0x066A` only on an exact 4-of-4 match. Promoted `status` from `derived` to `verified`.
