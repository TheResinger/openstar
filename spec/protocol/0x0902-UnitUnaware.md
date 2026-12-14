---
opcode: 0x0902
name: UnitUnaware
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: FUN_1403dc650 (world dispatcher case 0x1403edab9)
status: derived
date: 2026-11-20
---

# 0x0902 UnitUnaware (S2C)

Transitions a live creature's `Creature2ActionSet` to `Creature2Action.event = 5` (`OnUnaware`, falling back to `event = 6` `Any`/`Idle`) `[code][table]`.

**Where in the flow:** in world: a previously alert (`0x0879`) creature stands down without entering combat (or returns to its unaware idle visual state, such as re-burrowing or going back to sleep) `[code][table]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | creature unit ID returning to unaware state (`+0x00`, resolved via `FUN_1403d90d0`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Handler behavior

`FUN_1403dc650` resolves `unit = FUN_1403d90d0(world, msg[0])`. If `unit` is alive (`*(int *)(unit + 0x250) == 0 && *(int *)(unit + 0x254) == 0`), has a `Creature2ActionSet` at `*(unit + 0xf8) + 0x150`, and its optional `prerequisiteId` (`+0x10`) passes on `DAT_140c659a0`, it queries `FUN_140482a00` in priority order `(state = (*(int *)(unit + 0x2ac) != 0), event = 5)`, `(state = 2, event = 5)`, `(state = (*(int *)(unit + 0x2ac) != 0), event = 6)`, `(state = 2, event = 6)` (where `Creature2Action.event == 5` rows are editor-labelled `OnUnaware`, e.g. `1016` `'OnUnaware Sleepy'`, `1024` `'Grove Rootbrute burrowed - on unaware'`, `1061` `'Rider - OnUnaware'`). When the resulting action slice differs from `unit + 0x14c8..0x14e0`, it clears `unit + 0x14f8` / `+0x1540` and runs `FUN_14047cab0(unit)` `[code][table]`. Unlike `0x0879`, `0x0902` plays no `SoundEvent` directly `[code]`.

## Confidence and open questions

- Wire layout (`1 x u32`) and `Creature2Action.event = 5` (`OnUnaware`) transition in `FUN_1403dc650` are `[code][table]`-proven.
