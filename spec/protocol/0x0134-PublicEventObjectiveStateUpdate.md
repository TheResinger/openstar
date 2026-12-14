---
opcode: 0x0134
name: PublicEventObjectiveStateUpdate
direction: S2C
client_functions:
  read: FUN_14007b3c0
  handler: FUN_1405f4f70 (world dispatcher case 0x1403ef405) -> vtable+0x100 (FUN_1405f3680)
  uses: FUN_14007b2d0
status: derived
date: 2026-11-18
---

# 0x0134 PublicEventObjectiveStateUpdate (S2C)

Updates the `PublicEventObjectiveState` (status, current/required counts, rate, elapsed time, and tagged union extra) of an active `PublicEventObjective.tbl` row, firing `PublicEventObjectiveUpdate`.

**Where in the flow:** in world (Level 1+ Public Events): live objective progress/count/status tick.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `objective_id` | `PublicEventObjective.tbl` row ID (`+0x00`, `maxid = 5150`) |
| 1 | struct | PublicEventObjectiveState | `state` | updated status, counts, timer, and union extra (`+0x08..+0x2f`, `FUN_14007b2d0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`15` bits + `PublicEventObjectiveState`) and `FUN_1405f4f70` -> `FUN_1405f3680` (`PublicEventObjectiveUpdate`) are `[code][table]`-proven.
