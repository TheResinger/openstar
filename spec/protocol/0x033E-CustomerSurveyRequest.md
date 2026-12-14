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

Enqueues a pending customer survey `(survey_type, survey_id)` in `DAT_140c659e0` (deduplicated, capped at 50 entries) and fires Apollo event `NewCustomerSurveyRequest(nPendingCount)`.

**Where in the flow:** in world (Level 1+): server-pushed quest/zone/support feedback survey.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `survey_type` | 14-bit `CustomerSurvey.tbl` / category ID (`+0x00`) |
| 1 | 32 | u32 | `survey_id` | 32-bit survey instance/context ID (`+0x04`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14`b + `32`b = 46 bits) and queue + `NewCustomerSurveyRequest` event in `FUN_1404b40b0` are `[code]`-proven.
