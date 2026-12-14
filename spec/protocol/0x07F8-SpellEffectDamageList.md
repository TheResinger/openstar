---
opcode: 0x07F8
name: SpellEffectDamageList
direction: S2C
client_functions:
  read: FUN_140095810 (nested FUN_1400946c0)
  handler: FUN_14053f340 (world dispatcher case 0x1403ee233: cast = FUN_140561c30(mgr, casting_id))
status: derived
date: 2026-11-19
---

# 0x07F8 SpellEffectDamageList (S2C)

Delivers one or more `DamageDescription` tick results for an existing `SpellEffect` on one target node. Each entry invokes `effect` `vtable+0x08` (`FUN_1405d79f0` / `FUN_1405d8350`), displaying floaters and hit reactions identically to an initial [0x07F4](0x07F4-SpellGo.md) hit `[code]`.

**Where in the flow:** in world: periodic ticks of a damage-over-time or heal-over-time effect already present on a unit `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `casting_id` | active cast ID (`+0x00`, looked up via `FUN_140561c30`) `[code]` |
| 1 | 19 | bits | `spell4_effect_id` | `Spell4Effects.tbl` ID matched against `effect` `vtable+0x30` (`FUN_1405da910`) on the target node (`+0x04`) `[code][table]` |
| 2 | 32 | u32 | `target_unit_id` | selects the cast's target node (`+0x08`, matched against `node+0x40`) `[code]` |
| 3 | 8 | u8 | `damage_count` | number of `DamageDescription` records (`+0x0c`) `[code]` |
| 4 | damage_count x struct | DamageDescription[damage_count] | `damages` | tick damage/heal payloads (`+0x10`; see [DamageDescription](_STRUCTS.md#damagedescription)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- Ignored when the cast, target node, or matching `SpellEffect` (`node+0x08` list) is not found, so the effect must have been created first by [0x07F4](0x07F4-SpellGo.md) or [0x0818](0x0818-SpellTargetAdded.md) `[code]`.

## Evidence

- Registry entry: opcode 2040 (`struct_size = 24`, `read = FUN_140095810`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140095810`, `FUN_1400946c0`, `FUN_1400945e0`, `FUN_14053f340`, `FUN_1405da910`) matched all five top-level fields and `DamageDescription` field-for-field, and newly resolved the nested `DamageComponent` fields (`_STRUCTS.md`). Kept `status: derived` because `DamageComponent` was newly resolved on this pass.
