---
opcode: 0x0936
name: UnitGroupChanged
direction: S2C
client_functions:
  read: FUN_140098280
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403ed9d4)
  uses: FUN_1403d90d0, FUN_1400ea3e0
status: derived
date: 2026-11-18
---

# 0x0936 UnitGroupChanged (S2C)

Updates a spawned unit's 64-bit party/group ID (`unit + 0x18a0`), marks `unit + 0x18a8 = 1`, and fires Apollo event `UnitGroupChanged(unit)`.

**Where in the flow:** in world (Level 1+): broadcast when a visible player unit joins or leaves a party/raid group (`0` = ungrouped).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target unit ID (`+0x00`) |
| 1 | 64 | u64 | `group_id` | 64-bit group ID stored at `unit + 0x18a0` (`+0x08`; `0` when leaving a group) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 unit_id` + `u64 group_id`) and inline `UnitGroupChanged` (`"U"`) event at `0x1403ed9d4` are `[code]`-proven.
