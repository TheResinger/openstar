---
opcode: 0x0848
name: MapTrackedUnitDisable
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: FUN_1403f4200 (world dispatcher case 0x1403f0bb9)
  uses: FUN_1400b6120, FUN_140496e20, FUN_1400ea3e0
status: derived
date: 2026-11-18
---

# 0x0848 MapTrackedUnitDisable (S2C)

Stops map-wide tracking of a unit previously registered by [0x0849 MapTrackedUnitUpdate](0x0849-MapTrackedUnitUpdate.md), removing it from `world + 0x7f30` and firing Apollo event `MapTrackedUnitDisable`.

**Where in the flow:** in world (Level 1+): removes long-range zone-map unit blip.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | world unit ID to stop tracking (`+0x00`, erased from `world + 0x7f30` and passed to `MapTrackedUnitDisable`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 unit_id`) and `FUN_1403f4200` (`MapTrackedUnitDisable`) are `[code]`-proven.
