---
opcode: 0x00AE
name: AchievementSnapshot
direction: S2C
client_functions:
  read: FUN_14008c4d0
  handler: 0x1403ecc20 (inline loop calling FUN_140643f00)
  uses: FUN_14008c450, FUN_140643f00
status: derived
date: 2026-11-18
---

# 0x00AE AchievementSnapshot (S2C)

Delivers the character's initial achievement progress and completion history (`AchievementRecord[]`) silently on login (`silent = 1`, `revoke = 0`), accumulating character (`world + 0x7f74`) and guild (`world + 0x7f78`) achievement points.

**Where in the flow:** world entry: initial achievement synchronization (live updates arrive via [0x00AF AchievementUpdate](0x00AF-AchievementUpdate.md)).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `AchievementRecord` entries (`+0x00`) |
| 1 | count x struct | AchievementRecord[count] | `records` | achievement checklist, progress, and `FILETIME` records (`*(+0x08)`, `143` bits each via `FUN_14008c450`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count` + `AchievementRecord[count]`) and `0x1403ecc20` calling `FUN_140643f00(..., silent=1, revoke=0)` are `[code][table]`-proven.
