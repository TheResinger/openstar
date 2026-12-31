---
opcode: 0x07F9
name: SpellFinishWithReason
direction: S2C
client_functions:
  read: FUN_140095020
  handler: FUN_1405a5550 (world dispatcher case 0x1403ee181)
  uses: FUN_14053e1b0
status: derived
date: 2026-11-19
---

# 0x07F9 SpellFinishWithReason (S2C)

Ends an active cast like [0x07FE](0x07FE-SpellFinish.md), supplying a `Spell4CastResult.tbl` reason, an optional unit ID, and a visual-teardown flag, without erasing the cast object from `DAT_140c65b70+0x7a0` (until [0x07FE](0x07FE-SpellFinish.md) arrives) `[code][table]`.

**Where in the flow:** in world: a running cast ends for a stated reason (interrupted, cancelled, countered, movement) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `casting_id` | active cast ID (`+0x00`, looked up via `FUN_140561c30`); unknown IDs are ignored `[code]` |
| 1 | 9 | bits | `reason` | `Spell4CastResult.tbl` row ID (`+0x04`, `< 0x14C` via `FUN_140237240`): `0` `Ok`, `6` `SpellCancelled`, `7` `SpellMaxChannel`, `8` `SpellRemoved`, `9` `SpellCountered`, `11` `SpellInterrupted`, `13` `SpellAlreadyCasting`, `14` `SpellGlobalCooldown`, `15` `SpellCooldown`, `34` `CasterMovement`, `317` `Queued`, ... `[code][table]` |
| 2 | 32 | u32 | `unit_id` | passed as 3rd argument of `FUN_14053e1b0` (`+0x08`): for cast method `6` charge-release spells, threshold bookkeeping is cleared only when `unit_id != 0 && unit_id != cast->caster_unit_id` (`[inferred]` interrupter unit ID) `[code][unproven]` |
| 3 | 1 | bool | `unknown_c` | passed on to `FUN_14053ff40` and `FUN_1405465f0` (`+0x0c`): set, the cast's timed telegraphs fade out with it as well, whatever the `reason` ([telegraphs.md](../rules/telegraphs.md) §1) `[code]`; when a server sets it is `[unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are the field's offset in the client's in-memory struct.

## Behaviour

- If the cast had not executed yet (`FUN_14053fca0`), removes the local player's predicted global cooldown (`FUN_14046aa00(player, 0, 0)`) `[code]`.
- `FUN_14053e1b0` stops cast visuals for every reason except `8`, clears the caster's cast bar, and removes target nodes; reason `34` (`CasterMovement`) immediately kills telegraph/area visuals, whereas reasons `0`, `7` (`SpellMaxChannel`), `8` and `185` let the timed telegraphs run on to their own end `[code]`.
- For the local player's threshold spells (cast methods `2, 6, 7`), clears threshold state via `FUN_1403bef30` / `ClearSpellThreshold` `[code][lua]`.
- Fires `CraftingInterrupted` when the cast spell matches `GameFormula.tbl` `0x1A1` for the local player `[code][table][lua]`.
- Displays no error floater itself; interrupt combat-log lines come from [0x0247](0x0247-CombatLog.md) `[code]`.

## Evidence

- Registry entry: opcode 2041 (`struct_size = 16`, `read = FUN_140095020`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140095020`, `FUN_1405a5550`, `FUN_14053e1b0`, `Spell4CastResult.tbl`) matched all four fields and handler side effects field-for-field. Kept `status: derived` because when `unknown_c` is set and server-side population of `unit_id` outside cast method `6` remain `[unproven]`.
