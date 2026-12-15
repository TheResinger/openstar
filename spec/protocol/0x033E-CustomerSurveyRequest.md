---
opcode: 0x033E
name: CustomerSurveyRequest
direction: S2C
client_functions:
  read: FUN_14007a220
  handler: FUN_1404b40b0 (world dispatcher case 0x1403f0e55)
  uses: FUN_1400ea3e0
status: derived
date: 2026-11-18
---

# 0x033E CustomerSurveyRequest (S2C)

Enqueues a pending customer survey `(survey_id, object_id)` in `DAT_140c659e0` (deduplicated, capped at 50 entries) and fires Apollo event `NewCustomerSurveyRequest(nPendingCount)`.

**Where in the flow:** in world (Level 1+): server-pushed quest/zone/support feedback survey.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `survey_id` | `CustomerSurvey.tbl` `ID` (`+0x00`): `Game.CustomerSurvey:GetSurveyId` (`FUN_14073d150`) returns it and `GetSurveyType` (`FUN_14073d1c0`) looks up its row's `customerSurveyTypeEnum` |
| 1 | 32 | u32 | `object_id` | the surveyed object's id (`+0x04`): `Game.CustomerSurvey:GetObjectId` (`FUN_14073d0e0`) returns it; what it names per survey type is `[unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14`b + `32`b = 46 bits) and queue + `NewCustomerSurveyRequest` event in `FUN_1404b40b0` are `[code]`-proven.
- The handler compares both fields against each queued entry and skips the append when one matches; at 50 entries
  it erases the first (oldest) before appending. The event fires in every case, with the count after the update.
- Field names follow the `Game.CustomerSurvey` getters (`CustomerSurveyTypeLib`, `FUN_14073c7d0`), which read
  `+0x00` as the survey id and `+0x04` as the object id; an earlier draft had them as `survey_type` / `survey_id`.
