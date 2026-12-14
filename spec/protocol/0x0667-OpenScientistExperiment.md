---
opcode: 0x0667
name: OpenScientistExperiment
direction: S2C
client_functions:
  read: FUN_14007add0
  sub_read: FUN_140337160
  dispatcher: 0x1403ed20a
  handler: FUN_140618ed0
status: verified
date: 2026-11-18
---

# 0x0667 OpenScientistExperiment (S2C)

Opens the Scientist experimentation puzzle UI with its 4-pattern ordered solution.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | Experimentation console world unit ID (`+0x00`) |
| 1 | 4 x 32 | u32[4] | `solution_pattern_ids` | Ordered 4-element `PathScientistExperimentationPattern.tbl` solution (`+0x04..+0x13`, raw 16 bytes via `FUN_140337160`) |

`FUN_140618ed0` (`0x1403ed20a`) requires a local player, an initialized experimentation manager at `DAT_140c65950`, an active `0x1D` (`ScientistActivate`) interaction at `world+0x6644`, and a resolvable unit matching an active type-`0x16` (`22`) Scientist experimentation mission (`creature2+0x78`). It stores the four `solution_pattern_ids` in slot order at `DAT_140c65950+0x08` (`0x140618fa0–0x140618ff8`) for client-side Mastermind evaluation and fires `InvokeScientistExperimentation(mission)`. Completion is reported via [0x066A](0x066A-AttemptScientistExperiment.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c8b3`, `FUN_14007add0`, `FUN_140618ed0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
