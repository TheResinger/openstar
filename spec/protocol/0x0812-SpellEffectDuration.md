---
opcode: 0x0812
name: SpellEffectDuration
direction: S2C
client_functions:
  read: FUN_14007fef0
  handler: FUN_14053f620 (world dispatcher case 0x1403ee2f6: cast = FUN_140561c30(mgr, casting_id))
status: verified
date: 2026-11-19
---

# 0x0812 SpellEffectDuration (S2C)

Sets a new remaining duration on one `SpellEffect` instance of one target node and updates the node's and buff entry's timers `[code]`.

**Where in the flow:** in world: an active effect instance's remaining duration is extended or modified `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `casting_id` | active cast ID (`+0x00`, looked up via `FUN_140561c30`) `[code]` |
| 1 | 32 | u32 | `effect_instance_id` | effect instance ID (`+0x04`, matched against `effect+0x64`) `[code]` |
| 2 | 32 | u32 | `duration_ms` | new remaining duration in milliseconds from now (`+0x08` -> `effect+0xbc`, `FUN_1405d6b80`) `[code]` |
| 3 | 32 | u32 | `target_unit_id` | target node unit ID (`+0x0c`, matched against `node+0x40`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- Raises `node+0x48` to `duration_ms` when `duration_ms` exceeds the current remaining duration, resets buff start (`+0x20 = now`), and sets buff duration (`+0x24 = node+0x48`, or `max(node+0x48, cast_start + Spell4.spellDuration - now)` for cast method `10`) `[code]`.

## Evidence

- Registry entry: opcode 2066 (`struct_size = 16`, `read = FUN_14007fef0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007fef0`, world dispatcher case `0x1403ee2f6`, `FUN_14053f620`, `FUN_1405d6b80`) matched all four 32-bit fields (`casting_id`, `effect_instance_id`, `duration_ms`, `target_unit_id`) and timer update logic field-for-field. Promoted to `status: verified`.
