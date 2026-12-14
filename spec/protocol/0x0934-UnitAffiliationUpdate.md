---
opcode: 0x0934
name: UnitAffiliationUpdate
direction: S2C
client_functions:
  read: FUN_14007ad00
  handler: FUN_14045ab70 (world dispatcher case 0x1403ed9bf)
status: derived
date: 2026-11-18
---

# 0x0934 UnitAffiliationUpdate (S2C)

Updates a spawned unit's 14-bit table reference at `unit + 0x118` and marks nameplate/UI state dirty (`unit + 0x18a8 = 1`).

**Where in the flow:** in world (Level 1+): dynamic faction/title/affiliation row update on a unit.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target unit ID (`+0x00`) |
| 1 | 14 | bits | `entry_id` | 14-bit table ID resolved and stored at `unit + 0x118` (`+0x04`; `0` clears `unit + 0x118`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32`b `unit_id`, `14`b `entry_id`) and `unit + 0x118` update in `FUN_14045ab70` are `[code]`-proven.
