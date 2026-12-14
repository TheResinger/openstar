---
opcode: 0x0816
name: SpellThresholdStart
direction: S2C
client_functions:
  read: FUN_140095f30
  handler: FUN_1403be940 (world dispatcher case 0x1403ef34e) -> FUN_1403be620
  uses: FUN_1403bf4e0, FUN_1403bea90, FUN_1403bef30, FUN_1403be120
status: derived
date: 2026-11-19
---

# 0x0816 SpellThresholdStart (S2C)

Initializes a `0xb0`-byte threshold state entry in `world+0x1580` for `spell4_id` (when not already present in `world+0x1588`) and fires `StartSpellThreshold(idSpell, nMaxThresholds, eCastMethod)` (`"iii"`) `[code][lua]`.

**Where in the flow:** in world: one of the local player's threshold abilities (cast methods `2`, `6`, `7`: tap/multi-tap, charge-and-release, hold) begins its first threshold `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `spell4_id` | threshold `Spell4.tbl` row ID (`+0x00`, map key in `world+0x1580`; `0` is ignored) `[code][table]` |
| 1 | 18 | bits | `spell4_base_id` | `Spell4Base.tbl` ability ID stored at `entry+0x10` (`+0x04`); passed to `FUN_1403c1f50` in `FUN_1403bf4e0` to locate and refresh the action-bar shortcut `[code][table]` |
| 2 | 18 | bits | `cooldown_spell4_id` | override `Spell4.tbl` row ID stored at `entry+0x14` (`+0x08`); when non-zero, `FUN_1403bf4e0` ([0x0814](0x0814-SpellThresholdClear.md)) and `FUN_1403bea90` ([0x0817](0x0817-SpellThresholdUpdate.md) cast method `6`) start the cooldown on this spell instead of `spell4_id` (`0` = use `spell4_id`) `[code][table]` |
| 3 | 32 | u32 | `casting_id` | server cast ID stored at `entry+0x18` (`+0x0c`); passed to `FUN_14039cc30` to send C2S [0x0801 CancelCast](0x0801-CancelCast.md) on threshold release (`FUN_1403bef30`, reason `0`) or threshold cancel (`FUN_1403be120`, reason `6`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- `FUN_1403be620` arms the overall threshold window timer (`spell_info+0x184` ms, callback `FUN_1403bf2c0`) and, for cast methods `2` and `7`, the per-stage `Spell4Thresholds.tbl` timer (`FUN_140564f40`), then fires `StartSpellThreshold(spell4_id, max_thresholds, cast_method)` `[code][table][lua]`.

## Evidence

- Registry entry: opcode 2070 (`struct_size = 16`, `read = FUN_140095f30`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140095f30`, `FUN_1403be940`, `FUN_1403be620`, `FUN_1403bf4e0`, `FUN_1403bea90`, `FUN_1403bef30`, `FUN_1403be120`) matched the `18b, 18b, 18b, u32` wire layout and newly resolved all three previously candidate fields (`unknown_4` -> `spell4_base_id`, `unknown_8` -> `cooldown_spell4_id`, and `unknown_c` -> `casting_id` rather than a millisecond duration). Kept `status: derived` because those three field meanings were newly derived on this pass.
