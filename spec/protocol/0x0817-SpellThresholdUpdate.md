---
opcode: 0x0817
name: SpellThresholdUpdate
direction: S2C
client_functions:
  read: FUN_140095fb0
  handler: FUN_1403bea90 (world dispatcher case 0x1403ef360)
status: verified
date: 2026-11-19
---

# 0x0817 SpellThresholdUpdate (S2C)

Updates the reached 0-based threshold stage index for `spell4_id` in `world+0x1588` and fires `UpdateSpellThreshold(idSpell, threshold_index + 1)` (`"ii"`) `[code][lua]`.

**Where in the flow:** in world: an active threshold ability advances to its next stage `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `spell4_id` | threshold `Spell4.tbl` row ID (`+0x00`; `0` is ignored) `[code][table]` |
| 1 | 8 | u8 | `threshold_index` | 0-based threshold stage index (`+0x04`, read via `FUN_14006bec0` and sign-extended as `s8` in `FUN_1403bea90`; passed to Lua as `threshold_index + 1`) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- When `threshold_index` is below the spell's threshold count (`FUN_140564fb0`, minus `1` for cast method `7`) on cast method `7`, starts the next stage timer (`FUN_1403c0210`) and fires `StartSpellThreshold(spell4_id, count, 7)` `[code][lua]`.
- When the final threshold is reached on a cast method `6` spell, starts the local player's predicted cooldown (`FUN_14046b1e0`, using `entry+0x14` `cooldown_spell4_id` if non-zero) `[code]`.

## Evidence

- Registry entry: opcode 2071 (`struct_size = 8`, `read = FUN_140095fb0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140095fb0`, `FUN_1403bea90`, `FUN_140564fb0`, `FUN_14046b1e0`) matched both fields (`18b spell4_id`, `8b threshold_index`) and cast-method `6`/`7` progression behaviour field-for-field. Promoted to `status: verified`.
