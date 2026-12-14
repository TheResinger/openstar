---
opcode: 0x00EE
name: ElderPointsLimitReached
direction: S2C
client_functions:
  read: FUN_14007d8e0
  handler: FUN_1403c9180 (world dispatcher case 0x1403eca4f)
  uses: FUN_14060afe0 (CombatLogElderPointsLimitReached)
status: derived
date: 2026-11-18
---

# 0x00EE ElderPointsLimitReached (S2C)

Notifies the client that the local Level 50 character has reached the periodic Elder Points cap, firing `ElderPointsLimitReached()` and emitting combat-log event type `0x22` (`CombatLogElderPointsLimitReached`).

**Where in the flow:** in world (Level 50 endgame progression): sent when an Elder Points award is suppressed or capped at the weekly periodic Elder Points limit (`CombatLog.lua` L1750).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | - | - | (empty) | 0-bit payload (`FUN_14007d8e0`, `struct_size = 1`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Empty 0-bit reader `FUN_14007d8e0`, world dispatcher case `0x1403eca4f` -> `FUN_1403c9180`, Lua event `ElderPointsLimitReached` (`""`), and combat-log event `0x22` (`CombatLogElderPointsLimitReached` via `FUN_14060afe0` on `*(world + 0x78) + 8` when `(world + 0x7ba8 & 0x2000000) == 0`) are `[code][lua]`-proven.
- Unproven from client binary alone: exact weekly periodic Elder Points cap constant enforced server-side.
