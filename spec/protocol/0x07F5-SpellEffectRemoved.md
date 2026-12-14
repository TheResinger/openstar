---
opcode: 0x07F5
name: SpellEffectRemoved
direction: S2C
client_functions:
  read: FUN_140080bf0
  handler: world dispatcher case 0x1403ee277 (inline, cast = FUN_140561c30(mgr, casting_id))
status: verified
date: 2026-11-19
---

# 0x07F5 SpellEffectRemoved (S2C)

Removes one `SpellEffect` instance from a running cast's target node `[code]`.

**Where in the flow:** in world: one effect instance of a cast ends on one unit `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `casting_id` | active cast ID (`+0x00`, looked up via `FUN_140561c30`) `[code]` |
| 1 | 32 | u32 | `target_unit_id` | selects the target node (`+0x04`, matched against `node+0x40` in `cast+0x48`) `[code]` |
| 2 | 32 | u32 | `effect_instance_id` | selects the effect (`+0x08`, matched against `effect+0x64` from [SpellEffectInfo](_STRUCTS.md#spelleffectinfo)); invokes `effect` `vtable+0x10` (`FUN_1405d6b30`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Evidence

- Registry entry: opcode 2037 (`struct_size = 12`, `read = FUN_140080bf0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140080bf0`, world dispatcher case `0x1403ee277`, `FUN_140561c30`, `FUN_1405d6b30`) matched all three 32-bit fields (`casting_id`, `target_unit_id`, `effect_instance_id`) and inline removal behaviour field-for-field. Promoted to `status: verified`.
