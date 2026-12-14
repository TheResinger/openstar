---
opcode: 0x0432
name: GroupSetTargetMarker
direction: C2S
client_functions:
  write: FUN_14007ec70
  size: FUN_14007d830
  sender: FUN_1406020b0 (Unit:SetTargetMarker / GameLib.ClearAllTargetMarkers), FUN_140661770 (Unit:ClearTargetMarker)
status: derived
date: 2026-11-18
---

# 0x0432 GroupSetTargetMarker (C2S)

Assigns or clears a group target marker icon (`TargetMarker.tbl` ID `1..8`) on a world unit. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 2+ Party / Raid, requires member flag `CanMark = 0x2000`): sent by `Unit:SetTargetMarker(nMarkerId)`, `Unit:ClearTargetMarker()` (`FUN_140661770`), or `GameLib.ClearAllTargetMarkers()` (`FUN_140701950` -> `FUN_1406020b0`). Server broadcasts [0x045B GroupTargetMarkerSet](0x045B-GroupTargetMarkerSet.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `marker_id` | `TargetMarker.tbl` row ID `1..8` (`+0x00`) |
| 1 | 32 | u32 | `unit_id` | target world unit ID, or `0` to clear `marker_id` (`+0x04`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (two `u32`s = `64` bits via `FUN_14007d830` / `FUN_14007ec70`), `CanMark` (`0x2000`) permission check in `FUN_1406020b0` / `FUN_140661770`, and `TargetMarker.tbl` (`1..8`) are `[code][lua][table]`-proven.
