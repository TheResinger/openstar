---
opcode: 0x08BC
name: PublicEventUnitDelta
direction: S2C
client_functions:
  read: FUN_14007bf40
  handler: 0x1403edd03 (inline in FUN_1403ec6a0)
  uses: FUN_1403d90d0, FUN_14047e7e0, FUN_14047e880, FUN_14047e920, FUN_14047e9c0
status: derived
date: 2026-11-18
---

# 0x08BC PublicEventUnitDelta (S2C)

Adds or removes a single `PublicEvent` (`op = 0, 1`) or `PublicEventObjective` (`op = 2, 3`) association on a world unit, firing `PublicEventUnitUpdate(unit)`.

**Where in the flow:** in world (Level 1+): live Public Event / objective nameplate badge add or remove on a unit.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target world unit ID (`+0x00`, resolved via `FUN_1403d90d0`) |
| 1 | 32 | u32 | `target_id` | `PublicEvent.tbl` ID (`op = 0, 1`) or `PublicEventObjective.tbl` ID (`op = 2, 3`) (`+0x04`) |
| 2 | 3 | bits | `op` | `0` = add `PublicEvent` (`FUN_14047e7e0`), `1` = remove `PublicEvent` (`FUN_14047e880`), `2` = add `PublicEventObjective` (`FUN_14047e920`), `3` = remove `PublicEventObjective` (`FUN_14047e9c0`) (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32 + 32 + 3 = 67` bits) and all four `op` branches (`0..3`) firing `PublicEventUnitUpdate` are `[code]`-proven.
