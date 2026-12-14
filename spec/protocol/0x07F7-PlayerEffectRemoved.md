---
opcode: 0x07F7
name: PlayerEffectRemoved
direction: S2C
client_functions:
  read: FUN_140080bf0
  handler: world dispatcher case 0x1403ee48c (FUN_14046a300(player, spell4_effect_id, casting_id, effect_instance_id))
status: verified
date: 2026-11-19
---

# 0x07F7 PlayerEffectRemoved (S2C)

Finds a `SpellEffect` in the local player's two effect lists (`player+0x15d0`, `player+0x15d8`) and deletes it; each of the three keys accepts `0` as a wildcard `[code]`.

**Where in the flow:** in world: an effect on the local player ends `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `spell4_effect_id` | matched against `effect` `vtable+0x30` (`Spell4Effects.tbl` ID, `FUN_1405da910`) when non-zero (`+0x00`) `[code][table]` |
| 1 | 32 | u32 | `casting_id` | matched against `*(u32 *)(effect->cast + 0x5c)` (`effect+0x50 -> +0x5c`) when non-zero (`+0x04`) `[code]` |
| 2 | 32 | u32 | `effect_instance_id` | matched against `effect+0x64` when non-zero (`+0x08`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Evidence

- Registry entry: opcode 2039 (`struct_size = 12`, `read = FUN_140080bf0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140080bf0`, world dispatcher case `0x1403ee48c`, `FUN_14046a300`, `FUN_1405da910`) matched all three 32-bit filter fields (`spell4_effect_id`, `casting_id`, `effect_instance_id`) and wildcard deletion rules field-for-field. Promoted to `status: verified`.
