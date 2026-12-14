---
opcode: 0x0462
name: GroupMaxSizeChanged
direction: S2C
client_functions:
  read: FUN_140083850
  handler: FUN_140602c30 (world dispatcher case 0x1403f05d8)
status: derived
date: 2026-11-18
---

# 0x0462 GroupMaxSizeChanged (S2C)

Updates a group's maximum member capacity (`group + 0x50`, `GroupLib.GetGroupMaxSize()`) and reallocates its member slot array.

**Where in the flow:** in world (Level 2+ Party / Raid): sent when a 5-player party converts to a 20/40-player raid (`0x0406`) or enters a sized match.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | target group ID (`+0x00`, matched against `group + 0x48`) |
| 1 | 32 | u32 | `unknown_8` | unread by `FUN_140602c30` (`+0x08`, shared Group notification header slot) |
| 2 | 32 | u32 | `max_size` | new maximum member count (`+0x0c`, stored at `group + 0x50` via `FUN_14079ef10`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64`, `u32`, `u32` via `FUN_140083850`) and `FUN_140602c30` -> `FUN_14079ef10` (`group + 0x50`) are `[code][lua]`-proven (consistent with [_GROUPS.md](_GROUPS.md)).
- `unknown_8` (`+0x08`) is unread by the client (`[inferred]` sequence/change serial).
