---
opcode: 0x0879
name: UnitAware
direction: S2C
client_functions:
  read: FUN_14007a040
  handler: FUN_1403dc300 (world dispatcher case 0x1403edaa7)
status: derived
date: 2026-11-20
---

# 0x0879 UnitAware (S2C)

Plays `unit_id`'s pre-combat awareness sound (`Creature2.soundEventIdAware` at `*(unit+0x18)+0x10c`, falling back to `UnitRace.soundEventIdAware` at `*(unit+0xd0)+0x14`) on its audio emitter (`unit+0x1588`), and transitions a live creature's `Creature2ActionSet` to `Creature2Action.event = 4` (`OnAware`, falling back to `event = 6` `Any`/`Idle`) `[code][table]`.

**Where in the flow:** in world: a creature becomes alert / aware of a nearby target before or upon aggroing `[code][table]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | creature unit ID becoming aware (`+0x00`, resolved via `FUN_1403d90d0`) `[code]` |
| 1 | 32 | u32 | `unused_target_id` | second `u32` (`+0x04`) decoded by `FUN_14007a040` and ignored by `FUN_1403dc300` (`[unproven]`; likely triggering target unit ID by symmetry with `0x0876`) `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Handler behavior

1. **Awareness sound (`0x1403dc300..0x1403dc374`):** resolves `unit = FUN_1403d90d0(world, msg[0])`. If `unit + 0x1588` (3D audio emitter) is non-null, selects `soundEventId = *(int *)(*(unit + 0x18) + 0x10c)` (`Creature2.soundEventIdAware`, populated in `FUN_140483d20` from `Creature2 + 0x1b0`, e.g. `5660` `Play_Rat_Aware`), or if `0`, `*(int *)(*(unit + 0xd0) + 0x14)` (`UnitRace.soundEventIdAware`), and invokes `emitter->Play(soundEventId, 0, 0, 0, 0, 0)` `[code][table]`.
2. **`Creature2ActionSet` `OnAware` transition (`0x1403dc374..0x1403dc620`):** if `*(unit + 0xf8) + 0x150` (`Creature2ActionSet`) is non-null, its optional `prerequisiteId` (`+0x10`) passes on `DAT_140c659a0`, and the unit is alive (`*(int *)(unit + 0x250) == 0 && *(int *)(unit + 0x254) == 0`), queries `FUN_140482a00` in priority order `(state = unit_in_combat, event = 4)`, `(state = 2, event = 4)`, `(state = unit_in_combat, event = 6)`, `(state = 2, event = 6)` (where `Creature2Action.event == 4` rows are editor-labelled `OnAware`, e.g. `1060` `'Rider - OnAware'`, `1180` `'Scuba Tank - OnAware'`). If the selected action slice differs from `unit + 0x14c8..0x14e0`, resets `unit + 0x14f8` / `+0x1540` and executes `FUN_14047cab0(unit)` `[code][table]`.

## Confidence and open questions

- Wire layout (`2 x u32`), `soundEventIdAware` playback, and `Creature2Action.event = 4` (`OnAware`) execution are `[code][table]`-proven.
- Exact server value sent in field 1 (`unused_target_id`, `+0x04`) is `[unproven]` because `FUN_1403dc300` never reads `param_2[1]`.
