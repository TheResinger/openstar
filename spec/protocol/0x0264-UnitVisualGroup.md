---
opcode: 0x0264
name: UnitVisualGroup
direction: S2C
client_functions:
  read: FUN_140095b40
  handler: FUN_140577d20 (world dispatcher case 0x1403ee57a)
  uses: FUN_14023d840, FUN_14023d400, FUN_140248f00, FUN_1403d90d0, FUN_1405787d0, FUN_140579ac0
status: derived
date: 2026-12-25
---

# 0x0264 UnitVisualGroup (S2C)

Starts the visual effects of a `Spell4VisualGroup` on a unit, each under an id of its own.

**Where in the flow:** in world.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | the unit (`+0x00`) `[code]` |
| 1 | 16 | u16 | `spell4_visual_group_id` | `Spell4VisualGroup.tbl` row (`+0x04`, `FUN_14023d840`) `[code][table]` |
| 2 | 32 | u32 | `unknown_08` | goes where an entry of 0x0261 has its `unknown_14` (`+0x08`) `[unproven]` |
| 3 | 32 | u32 | `count` | number of ids (`+0x0c`) `[code]` |
| 4 | count x 32 | u32[count] | `instance_ids` | the effects' ids, in the order of the group's visuals (`*(+0x10)`, `FUN_140337160`) `[code]` |

Types: `u32` = N-bit unsigned integer (`FUN_14006c090`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Behaviour

`FUN_140577d20` goes through `spell4VisualIdVisual00..35` while there are ids left. A `Spell4Visual` whose `visualEffectId` has a row takes the next id
and becomes an entry as 0x0261 has them: that effect, `visualEffectIdSound` for the second one, and the visual itself for the offset. One without
a row takes no id. Each then waits for the unit's model or its prerequisite, or starts, as there `[code]`.

## Confidence and open questions

- Layout and behaviour are `[code]`; not seen in the capture of 2026-12-25.
