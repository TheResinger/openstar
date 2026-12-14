---
opcode: 0x0830
name: ReportBug
direction: C2S
client_functions:
  write: FUN_14007c990
  size: FUN_14007c940
  sender: FUN_140700340 (GameLib.ReportBug)
status: derived
date: 2026-11-18
---

# 0x0830 ReportBug (C2S)

Submits an in-game bug report from `ErrorDialog` / `/bug` (`GameLib.ReportBug`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+): sent when Lua calls `GameLib.ReportBug(nCategory, unitTarget, nSubcategoryOrQuestId, strDescription)` (`FUN_140700340`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 16 | u16 | `category_id` | 16-bit bug category ID (`+0x00`, Lua arg 1 integer; sign-extended via `MOVSX` in `FUN_14007c990`) |
| 1 | 32 | u32 | `target_unit_id` | target `Game.Unit` ID (`+0x04`, Lua arg 2 `*puVar4`, or `0` if `nil`) |
| 2 | 32 | u32 | `context_id` | 32-bit quest/subcategory ID (`+0x08`, Lua arg 3 integer, or `0` if `nil`) |
| 3 | str | wstring | `description` | bug description text (`+0x10`, Lua arg 4 string via `FUN_140336040`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`16 + 32 + 32 = 80` bits `0x50` + `wstring`) and all 4 Lua arguments in `GameLib.ReportBug` (`FUN_140700340`) are `[code][lua]`-proven.
