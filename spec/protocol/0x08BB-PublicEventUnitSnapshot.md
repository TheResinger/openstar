---
opcode: 0x08BB
name: PublicEventUnitSnapshot
direction: S2C
client_functions:
  read: FUN_14007bfb0
  handler: 0x1403edc6b (inline in FUN_1403ec6a0)
  uses: FUN_1403d90d0, FUN_14047e7e0, FUN_14047e920
status: derived
date: 2026-11-18
---

# 0x08BB PublicEventUnitSnapshot (S2C)

Attaches a list of `PublicEvent` (`ref_type == 0`) and `PublicEventObjective` (`ref_type == 2`) associations to a spawned world unit (`unit + 0x3760` / `+0x3770`), firing `PublicEventUnitUpdate(unit)`.

**Where in the flow:** in world (Level 1+): sent after unit creation when an NPC, boss, or interactable belongs to an active Public Event or objective.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target world unit ID (`+0x00`, resolved via `FUN_1403d90d0`) |
| 1 | 32 | u32 | `count` | number of `PublicEventUnitRef` entries (`+0x04`) |
| 2 | count x struct | PublicEventUnitRef[count] | `refs` | event (`ref_type == 0` -> `FUN_14047e7e0`) and objective (`ref_type == 2` -> `FUN_14047e920`) bindings (`*(+0x08)`, `35` bits each) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 unit_id`, `u32 count`, `PublicEventUnitRef[count]`) and `0x1403edc6b` calling `FUN_14047e7e0` / `FUN_14047e920` (`PublicEventUnitUpdate`) are `[code]`-proven.
