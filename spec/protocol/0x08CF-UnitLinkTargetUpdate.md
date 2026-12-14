---
opcode: 0x08CF
name: UnitLinkTargetUpdate
direction: S2C
client_functions:
  read: FUN_14007ea30
  handler: FUN_1403dc1e0 (world dispatcher case 0x1403edbf0)
  uses: FUN_14047fc40, FUN_1403a1090
status: derived
date: 2026-11-18
---

# 0x08CF UnitLinkTargetUpdate (S2C)

Updates a unit's linked/tethered target unit (`FUN_14047fc40`) and clears local auto-interact state (`FUN_1403a1090`) if affected.

**Where in the flow:** in world (Level 1+): dynamic unit tether, vehicle/attachment, or target link update.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | subject unit ID (`+0x00`, resolved via `FUN_1403d90d0`) |
| 1 | 32 | u32 | `target_unit_id` | linked target unit ID (`+0x04`, `0` to unlink) |
| 2 | 1 | bool | `flag` | 1-bit mode flag passed to `FUN_14047fc40` (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32, 32, 1` bits) and `FUN_1403dc1e0` -> `FUN_14047fc40` are `[code]`-proven.
