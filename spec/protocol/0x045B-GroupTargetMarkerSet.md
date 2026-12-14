---
opcode: 0x045B
name: GroupTargetMarkerSet
direction: S2C
client_functions:
  read: FUN_1400846d0
  handler: FUN_1406014b0 (world dispatcher case 0x1403f082b)
status: derived
date: 2026-11-18
---

# 0x045B GroupTargetMarkerSet (S2C)

Broadcasts a single target marker assignment or removal (`TargetMarker.tbl` ID `1..8`) on a group's marker list.

**Where in the flow:** in world (Level 2+ Party / Raid): server broadcast after [0x0432 GroupSetTargetMarker](0x0432-GroupSetTargetMarker.md); updates overhead VFs (`TargetMarker.tbl` `visualEffectId`) and fires `Group_SetMark()`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | target group ID (`+0x00`, matched against primary `world + 0x6c50` or secondary `world + 0x6c58`) |
| 1 | 32 | u32 | `marker_id` | `TargetMarker.tbl` row ID `1..8` (`+0x08`, validated by `FUN_140240f80`) |
| 2 | 32 | u32 | `unit_id` | world unit ID receiving `marker_id`, or `0` to clear `marker_id` (`+0x0c`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64`, `u32`, `u32` via `FUN_1400846d0`), `TargetMarker.tbl` (`1..8`), and `FUN_1406014b0` (`Group_SetMark`) are `[code][lua][table]`-proven (consistent with [_GROUPS.md](_GROUPS.md)).
