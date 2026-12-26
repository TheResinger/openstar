---
opcode: 0x0261
name: UnitVisualEffects
direction: S2C
client_functions:
  read: FUN_140095a80
  handler: FUN_140577920 (world dispatcher case 0x1403ee54d)
  uses: FUN_1400959c0, FUN_140248f00, FUN_14023d400, FUN_1403d90d0, FUN_1405787d0, FUN_140579ac0, FUN_1400293c0, FUN_140575dd0
status: verified
date: 2026-12-25
---

# 0x0261 UnitVisualEffects (S2C)

Starts visual effects on units, or at places in the world, that last until the server ends them by their id
([0x0784](0x0784-VisualEffectEnd.md), [0x077E](0x077E-VisualEffectsEnd.md), [0x0785](0x0785-UnitVisualEffectsEnd.md)).

**Where in the flow:** in world, right after the [0x0262](0x0262-RegisterWorldUnit.md) of a unit that carries effects: one message a
unit, with all of its effects `[capture]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of entries (`+0x00`) `[code]` |
| 1 | count x struct | VisualEffectInstance[count] | `effects` | the effects (`*(+0x08)`, `0x24` bytes each, `FUN_1400959c0`) `[code]` |

Types: `u32` = N-bit unsigned integer (`FUN_14006c090`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Behaviour

`FUN_140577920` takes each entry in turn: `[code]`

1. An entry whose `visual_effect_id` has no `VisualEffect` row is passed over. The second row (`visual_effect_id_2`) may be missing.
2. `spell4_visual_id`, when it has a row, gives the offset of the effect's model: `modelOffsetX/Y/Z` (`Spell4Visual` `+0x6c`).
3. With `unit_id` 0 the effect starts at `position`, with no turn (`FUN_1405787d0`, unit 0).
4. A `unit_id` the client does not have: nothing.
5. A unit whose model is not loaded (`unit + 0x16e8`): the entry goes on the unit's list (`unit + 0x598`, `FUN_140579ac0`) and starts once it
   is.
6. The row's `prerequisiteId` is asked of the unit (`DAT_140c659a0`, vtable `+0x18`). When it fails the entry goes on the manager's waiting list
   (`DAT_140c65b78 + 8`, `0x58` bytes).
7. Otherwise the effect starts on the unit under `instance_id` ([spell-animation.md](../rules/spell-animation.md) §3.1).

**The prerequisites are asked again** (`FUN_140575dd0`) when quests, public events or the player's death change
([phasing.md](../rules/phasing.md)): `[code]`

- a running effect whose row has a prerequisite that now fails ends at once (its vtable `+0x28(0, 1)`) and goes on the waiting list;
- a waiting one whose prerequisite now passes starts; one whose unit is gone, or has no model, is dropped.

**After the unit's death** the effect ends although the server sends nothing for it: a Mystwing Shredder killed by 0x088C lost its red between
1.02 and 1.22 s later `[capture]`. **PROVISIONAL**: what ends it was not found (`FUN_14045ec90` does not).

## Confidence and open questions

- Verified against the real-client capture of 2026-12-25: 405 messages, 469 entries, each used up to its last byte. Every entry had
  a unit; `visual_effect_id_2`, `spell4_visual_id`, `unknown_14` and `position` were 0 in all of them.
- `unknown_14` is stored and carried along to the lists, but nothing traced reads it `[unproven]`.
- The rows seen: 25831 (326 times) and 26872, the red of the creatures of Everstar Grove, which colours their whole model
  ([spell-animation.md](../rules/spell-animation.md) §5.4); 14701 and 14702, sequences; 9473 to 9475 and 38329 to 38335, sequences 1209 to 1211 and
  their sounds; 14750 and 14775, petals round what a quest wants `[capture][table]`.
