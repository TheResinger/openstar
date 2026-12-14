---
opcode: 0x033F
name: CustomerSurveySendResult
direction: C2S
client_functions:
  write: FUN_1400a6830
  size: FUN_1400a67d0
  sender: FUN_1404b41c0 (CustomerSurvey:SendResult)
status: derived
date: 2026-11-18
---

# 0x033F CustomerSurveySendResult (C2S)

Submits the player's ratings and comment for a [0x033E CustomerSurveyRequest](0x033E-CustomerSurveyRequest.md) and removes it from `DAT_140c659e0`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+): sent when Lua calls `CustomerSurvey:SendResult(...)` (`FUN_1404b41c0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `survey_type` | 14-bit survey type (`+0x00`, matched against `DAT_140c659e0`) |
| 1 | 32 | u32 | `survey_id` | 32-bit survey ID (`+0x04`, matched against `DAT_140c659e0`) |
| 2 | 4 bytes | u8[4] | `ratings` | four 1-byte rating scores (`+0x08..+0x0b`, written via `FUN_1403360d0`) |
| 3 | str | wstring | `comment` | player's free-text survey comment (`+0x10`, `FUN_140336040`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14`b + `32`b + `u8[4]` + `wstring`) and `FUN_1404b41c0` (`SendResult`) are `[code][lua]`-proven.
