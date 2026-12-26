---
opcode: 0x0784
name: VisualEffectEnd
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: FUN_140578050 (world dispatcher case 0x1403ee535)
  uses: FUN_1403d90d0, FUN_140579bf0
status: derived
date: 2026-12-25
---

# 0x0784 VisualEffectEnd (S2C)

Ends a visual effect by its id.

**Where in the flow:** in world, for an effect of [0x0261](0x0261-UnitVisualEffects.md), 0x0263 or 0x0264.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `instance_id` | the effect's id (`+0x00`) `[code]` |

Types: `u32` = N-bit unsigned integer (`FUN_14006c090`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Behaviour

`FUN_140578050(manager, instance_id, 0)`: the running effect with that id (`+0xd8`) ends as a cast's does (its vtable `+0x20`), with its death if it has
one. One that waits is taken off the list of its unit (`unit + 0x598`), or, when it is in neither, off that of the prerequisites
(`manager + 8`) `[code]`. The cinematics' [0x0225](0x0225-CinematicVisualEffectEnd.md) ends theirs through the same function.

## Confidence and open questions

- Layout and behaviour are `[code]`; not seen in the capture of 2026-12-25.
