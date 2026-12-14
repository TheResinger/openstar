---
opcode: 0x07F6
name: SpellReflectedDamage
direction: S2C
client_functions:
  read: FUN_140095910 (nested FUN_1400946c0)
  handler: FUN_1405a5800 (world dispatcher case 0x1403ee268) -> FUN_14053f3f0
status: derived
date: 2026-11-19
---

# 0x07F6 SpellReflectedDamage (S2C)

Reports one reflected damage result between two units, tied to an active cast. The client synthesizes a local combat-log entry (`0x0247` kind `5`, `CombatLogReflect`, `FUN_14060c810`, `eCombatResult = 2` `Hit`) and displays a damage floater (`DamageOrHealingDone`) when the local player, controlled unit, or player pet is involved `[code][lua]`.

**Where in the flow:** in world: reflected damage caused by a cast outside its own target list `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `casting_id` | active cast ID (`+0x00`, looked up via `FUN_140561c30`); unknown IDs are ignored `[code]` |
| 1 | 19 | bits | `spell4_effect_id` | `Spell4Effects.tbl` row ID (`+0x04`, copied into the floater hit record) `[code][table]` |
| 2 | 32 | u32 | `target_unit_id` | unit taking the reflected damage (`+0x08`, floater record `+0x00`, `CombatLogReflect` `unitTarget`) `[code][lua]` |
| 3 | 32 | u32 | `caster_unit_id` | unit credited with reflecting the damage (`+0x0c`, floater record `+0x04`, `CombatLogReflect` `unitCaster`) `[code][lua]` |
| 4 | struct | DamageDescription | `damage` | reflected damage numbers (`+0x10..+0x47`, `FUN_1400946c0`; see [DamageDescription](_STRUCTS.md#damagedescription)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- **Floater:** `FUN_14053f3f0` clones `damage` via `FUN_140567380` with effect type `8` and calls `FUN_140563ad0`, firing `DamageOrHealingDone` (`FUN_140429630`) `[code][lua]`.
- **Combat log:** `FUN_14053f3f0` populates a `CombatLogReflect` record (`vtable 0x140b6f370`, Lua serializer `FUN_14060c810`) with `nDamageAmount = adjusted_damage - overkill_amount`, `nRawDamage`, `nShield`, `nOverKill` (`+0x2c`), `nGlanceAmount` (`+0x30`), `nAbsorption` (`+0x34`), `bTargetKilled`, `eDamageType`, `eEffectType = 8`, `eCombatResult = 2`, and `splCallingSpell`, dispatching to `FUN_14060b2b0` `[code][lua]`.

## Evidence

- Registry entry: opcode 2038 (`struct_size = 72`, `read = FUN_140095910`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140095910`, `FUN_1400946c0`, `FUN_1400945e0`, `FUN_1405a5800`, `FUN_14053f3f0`, `FUN_14060c810`, `FUN_140567380`, `FUN_140563dc0`) matched all top-level fields and `DamageDescription` field-for-field, and newly resolved the nested `DamageComponent` fields (`_STRUCTS.md`). Kept `status: derived` because `DamageComponent` was newly resolved on this pass.
