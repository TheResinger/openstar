---
opcode: 0x010B
name: HazardRegionMarkersUpdate
direction: S2C
client_functions:
  read: FUN_1400ab6a0
  write: FUN_1400ab4d0 (uncalled)
  size: FUN_1400ab470
  handler: FUN_1404a67a0 (world dispatcher case 0x1403ef2d5)
status: derived
date: 2026-11-18
---

# 0x010B HazardRegionMarkersUpdate (S2C)

Replaces two arrays of 2D hazard marker points (`HazardMarkerPoint[]`, 65 bits per point) in `DAT_140c659a8 + 0x88` and `DAT_140c659a8 + 0x80`.

**Where in the flow:** in world (Level 1+): hazard zone map / boundary marker synchronization.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `primary_count` | number of points in the first list (`+0x00`) |
| 1 | primary_count x struct | HazardMarkerPoint[primary_count] | `primary_points` | copied into `DAT_140c659a8 + 0x88` (`*(+0x08)`, `65` bits each via `FUN_1400ab410`) |
| 2 | 32 | u32 | `secondary_count` | number of points in the second list (`+0x10`) |
| 3 | secondary_count x struct | HazardMarkerPoint[secondary_count] | `secondary_points` | copied into `DAT_140c659a8 + 0x80` (`*(+0x18)`, `65` bits each via `FUN_1400ab410`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32`, `HazardMarkerPoint[]`, `u32`, `HazardMarkerPoint[]`) and `FUN_1404a67a0` copying into `mgr + 0x88` and `mgr + 0x80` are `[code]`-proven; C2S writer `FUN_1400ab4d0` has zero xrefs.
- `FUN_1404a60e0` (the `fMaxValue` of `HazardsLib.GetHazardActiveList`, `FUN_140754600`) reads both lists as (scale, offset) pairs, not points: `mgr+0x88` indexed by hazard id, `mgr+0x80` by the active entry's `hazard_type` (`+0x04`), giving `id.x * type.x * entry.meter_max + id.z + type.z`. `[code]` (2026-12-14).
- Unproven: the lists' contents before the first 0x010B (the manager's constructor was not read).
