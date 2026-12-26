---
opcode: 0x077E
name: VisualEffectsEnd
direction: S2C
client_functions:
  read: FUN_14008eaa0
  handler: FUN_1405781d0 (world dispatcher case 0x1403ee55c)
  uses: FUN_1403d90d0, FUN_140579bf0
status: derived
date: 2026-12-25
---

# 0x077E VisualEffectsEnd (S2C)

Ends visual effects by their ids.

**Where in the flow:** in world, for effects of [0x0261](0x0261-UnitVisualEffects.md), 0x0263 and 0x0264.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of ids (`+0x00`) `[code]` |
| 1 | count x 32 | u32[count] | `instance_ids` | the effects' ids (`*(+0x08)`, `FUN_140337160`) `[code]` |

Types: `u32` = N-bit unsigned integer (`FUN_14006c090`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Behaviour

`FUN_1405781d0` does with each id what [0x0784](0x0784-VisualEffectEnd.md) does `[code]`.

## Confidence and open questions

- Layout and behaviour are `[code]`; not seen in the capture of 2026-12-25.
