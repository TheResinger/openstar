---
opcode: 0x08B4
name: PathMessage08B4
direction: S2C
client_functions:
  read: FUN_14007ad60
  dispatcher: 0x1403edc12
  handler: FUN_140484420
  uses: FUN_140221180, FUN_140574160, FUN_14056c320
status: verified
date: 2026-11-18
---

# 0x08B4 PathMessage08B4 (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | World unit ID (`+0x00`, resolved via `FUN_1403d90d0`) `[code]` |
| 1 | 14 | bits | `specimen_survey_id` | `PathScientistSpecimenSurvey.tbl` row ID (`+0x04`) `[code][table]` |
| 2 | 32 | u32 | `objective_slot` | Zero-based survey objective slot `0..9` (`+0x08` -> survey map entry `+0x28`) `[code][table]` |

The dispatcher resolves the world unit, requires its creature
record, then reads that record's ID to pass to the handler at
`0x1403edc3c` `[code]`. The message targets a unit on the wire, while the
update is keyed by its **creature type** inside the client `[code]`.
`FUN_140221180` resolves the row using the binary table descriptor
named `PathScientistSpecimenSurvey`. A missing row is ignored.
The last word replaces the matched survey map entry at +0x28
(`0x140484515`).
The reward-info code looks up the incomplete type-23 mission by
survey row ID, then passes the stored word unchanged as a fifth
argument to `FUN_140574160` (`0x1405710a2–0x1405710e1`).
That predicate calls the mission's virtual slot +0x50 with the
word as its argument (`0x1405741c6–0x1405741d7`); it only allows
the icon if that call returns zero. This ties the value to objective
eligibility rather than to a progress total. The survey tracker target enumeration calls the same slot +0x50
for the same mission type, with a zero-based counter over ten
positions (`0x14056c36b`, `0x14056c555–0x14056c569`,
`0x14056c5cb–0x14056c5d6`). The matching target cell is at survey
row `+0x2C + 4 * slot` `[code][table]`. These are raw table slots: the separate
display count skips missing names (`0x14056d4fc–0x14056d524`),
so do not number by visible checklist row `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c851`, `FUN_14007ad60`, `0x1403edc12`, `FUN_140484420`) matched the fixed 78-bit (`32 + 14 + 32`) layout and zero-based `0..9` objective-slot indexing field-for-field. Promoted `status` from `partial` to `verified`.
