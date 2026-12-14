---
opcode: 0x0814
name: SpellThresholdClear
direction: S2C
client_functions:
  read: FUN_140096000
  handler: FUN_1403bee40 (world dispatcher case 0x1403ef384) -> FUN_1403bf4e0
  uses: FUN_14046b1e0 (starts predicted spell cooldown when start_cooldown != 0)
status: derived
date: 2026-11-19
---

# 0x0814 SpellThresholdClear (S2C)

Clears the active threshold state for `spell4_id` (`world+0x1580` / `world+0x15c0`), optionally starts the spell's predicted cooldown, and fires `ClearSpellThreshold(idSpell)` (`"i"`) `[code][lua]`.

**Where in the flow:** in world: a threshold ability's active threshold window ends `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `spell4_id` | threshold `Spell4.tbl` row ID (`+0x00`; `0` is ignored) `[code][table]` |
| 1 | 1 | bool | `start_cooldown` | when `1`, `FUN_1403bf4e0` resolves `threshold_entry+0x14` (`cooldown_spell4_id` from [0x0816](0x0816-SpellThresholdStart.md), or `spell4_id` when `0`) and calls `FUN_14046b1e0(player, spell, 0)` to start the local player's spell cooldown (`+0x04`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- Cancels running threshold timers on the `world+0x1588` entry, refreshes the matching action-bar shortcut (`FUN_1403c1f50`), optionally starts the spell cooldown (`start_cooldown == 1`), erases the `world+0x1580` / `world+0x15c0` map entries, and fires `ClearSpellThreshold(spell4_id)` unless `(spell_info+0x10c) & 0x40` is set `[code][lua]`.

## Evidence

- Registry entry: opcode 2068 (`struct_size = 8`, `read = FUN_140096000`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140096000`, `FUN_1403bee40`, `FUN_1403bf4e0`, `FUN_14046b1e0`) matched the `18b` + `1b` wire layout and newly resolved `unknown_4` as `start_cooldown` (`FUN_1403bf4e0` -> `FUN_14046b1e0`). Kept `status: derived` because `start_cooldown` was newly resolved on this pass.
