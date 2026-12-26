---
opcode: 0x0785
name: UnitVisualEffectsEnd
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: FUN_140578350 (world dispatcher case 0x1403ee56b)
status: derived
date: 2026-12-25
---

# 0x0785 UnitVisualEffectsEnd (S2C)

Ends every visual effect on a unit.

**Where in the flow:** in world.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | the unit (`+0x00`) `[code]` |

Types: `u32` = N-bit unsigned integer (`FUN_14006c090`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Behaviour

`FUN_140578350` ends each running effect whose unit (its vtable `+0x38`) is this one, as [0x0784](0x0784-VisualEffectEnd.md) does, and drops those
of the unit that wait for a prerequisite. It asks nothing of where they came from: a spell's effects on the unit end too `[code]`.

## Confidence and open questions

- Layout and behaviour are `[code]`; not seen in the capture of 2026-12-25.
