---
opcode: 0x0263
name: UnitVisualEffect
direction: S2C
client_functions:
  read: FUN_1400959c0
  handler: FUN_140577660 (world dispatcher case 0x1403ee51f)
  uses: FUN_140248f00, FUN_14023d400, FUN_1403d90d0, FUN_1405787d0, FUN_140579ac0
status: derived
date: 2026-12-25
---

# 0x0263 UnitVisualEffect (S2C)

Starts one visual effect on a unit or at a place: one entry of [0x0261](0x0261-UnitVisualEffects.md) by itself.

**Where in the flow:** in world.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | VisualEffectInstance | `effect` | the effect (`+0x00..+0x24`, `FUN_1400959c0`) `[code]` |

Types: `u32` = N-bit unsigned integer (`FUN_14006c090`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Behaviour

`FUN_140577660` does with it what the handler of 0x0261 does with each of its entries `[code]`. The scripted cinematics start their effects through it
too ([0x021C](0x021C-CinematicVisualEffect.md)).

## Confidence and open questions

- Layout and behaviour are `[code]`; not seen in the capture of 2026-12-25.
