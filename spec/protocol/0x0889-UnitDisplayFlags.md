---
opcode: 0x0889
name: UnitDisplayFlags
direction: S2C
client_functions:
  read: FUN_140080bf0
  handler: FUN_1403dede0 (world dispatcher case 0x1403ede04)
status: derived
date: 2026-11-19
---

# 0x0889 UnitDisplayFlags (S2C)

Replaces the two 32-bit display/visibility flag words of a unit (`unit+0x24` and `unit+0x28`) `[code]`.

**Where in the flow:** in world: a unit's display or targetability flags change `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs are ignored `[code]` |
| 1 | 32 | u32 | `flags_24` | stored at `unit+0x24` (`+0x04`). Bit `0` (`0x01`): non-selectable by click/mouseover (`FUN_14055b0e0`); bit `3` (`0x08`): static con (`FUN_1404cd230` uses `GameFormula` `717`/`719` instead of level difference) and enables `raw_damage / raw_scaled_damage` display scaling on floaters/multi-hits (`FUN_140563ad0`, `FUN_140563dc0`); other bits `[unproven]` `[code][unproven]` |
| 2 | 32 | u32 | `flags_28` | stored at `unit+0x28` (`+0x08`, initialized on spawn from `Creature2.uiFlags`). Bit `0` (`0x01`): hides vitals (`GetHealth` / `GetShieldCapacity` / `GetAbsorptionValue` return `nil`); bit `1` (`0x02`): `GetFocus` returns `nil`; bit `2` (`0x04`): `GetLevel` returns `nil`; bit `3` (`0x08`): `Unit:GetBaseFaction()` (`FUN_140653480`) returns `nil`; bit `4` (`0x10`): mirrors `Creature2.uiFlags` Rare, but `Unit:IsRare()` (`FUN_1406568b0`) reads the creature record's copy, not this word; bit `5` (`0x20`): `HideNameplate` (`Unit:ShouldShowNamePlate()` `FUN_140649c40` returns `false` when `Creature2 != NULL`); bit `6` (`0x40`): mirrors Elite, but `Unit:IsElite()` (`FUN_1406567d0`) also reads the creature record's copy; bit `7` (`0x80`): conditional interactability gate (`FUN_14046c6a0`); bit `8` (`0x100`): fake-dead / corpse state (turning on sets `unit+0x1348 = 1`, `unit+0x40 = 0`, and zeroes resource floats); bit `12` (`0x1000`): `NoGib` (suppresses critical-kill `UnitGibbed` in `FUN_1405d79f0`); bit `14` (`0x4000`): untargetable (clears controlled unit's target if currently targeting this unit); bit `15` (`0x8000`): collectible world-transform flag (`FUN_140458a40`); bit `17` (`0x20000`): activates `Activation 0x41` (`Mannequin`, `FUN_140479560`); bit `18` (`0x40000`): enables `Creature2ActionSet` state evaluation (`FUN_14047c750`, `FUN_1403dbb70`); other bits `[unproven]` `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Evidence

- Registry entry: opcode 2185 (`struct_size = 12`, `read = FUN_140080bf0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140080bf0`, `FUN_1403dede0`, `FUN_140563ad0`) matched all three 32-bit fields (`unit_id`, `flags_24`, `flags_28`) field-for-field and documented `flags_24` bit `0x08` (floater damage scaling). Kept `status: derived` because the remaining bit positions of `flags_24` and `flags_28` remain `[unproven]`.
