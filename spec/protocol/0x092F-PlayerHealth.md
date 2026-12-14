---
opcode: 0x092F
name: PlayerHealth
direction: S2C
client_functions:
  read: FUN_1400974d0
  handler: FUN_1403da0b0 (world dispatcher case 0x1403ed44a)
status: derived
date: 2026-11-19
---

# 0x092F PlayerHealth (S2C)

Updates current health of the **local player's own unit only** (`FUN_1403da0b0` ignores any `unit_id != local_player.unit_id`); non-local units use [0x0937 UnitHealth](0x0937-UnitHealth.md) `[code]`.

**Where in the flow:** in world: the local player's current health changes `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | must equal `local_player` (`world+0x78` -> `+0x08`) (`+0x00`) `[code]` |
| 1 | 32 | u32 | `health` | new current health (`+0x04`, written via `unit` `vtable+0x50`; read by `unit:GetHealth()` via `vtable+0x40`) `[code][lua]` |
| 2 | 18 | bits | `flags` | health-change flags (`+0x08`, `FUN_14006c090(..., 0x12)`): bit `6` (`0x40`) displays positive health loss as a Fall damage floater (`DamageOrHealingDone`, `eDamageType = 6`); bit `9` (`0x200`) displays Suffocate damage (`eDamageType = 7`) and fires `Breath_FlashEvent(health / max)`; remaining 16 bits are unread by `FUN_1403da0b0` (`[unproven]`) `[code][lua][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- Fires `UI_HealthChanged(health, max_health)` (`"ii"`) before writing `health`, and `RefreshHealthShieldBar` after `[code][lua]`.
- Environmental fall/suffocate floaters (`flags` bits `0x40` / `0x200`) are the only damage floaters emitted by a vitals message; spell damage floaters come from [0x07F4](0x07F4-SpellGo.md), [0x07F6](0x07F6-SpellReflectedDamage.md), and [0x07F8](0x07F8-SpellEffectDamageList.md) (`DamageDescription`), while combat-log lines come from [0x0247](0x0247-CombatLog.md) `[code]`.
- Maximum health comes from unit properties ([0x093A](0x093A-UnitProperties.md)) / integer stats ([0x0938](0x0938-UnitStatInteger.md)) `[code]`.

## Evidence

- Registry entry: opcode 2351 (`struct_size = 12`, `read = FUN_1400974d0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400974d0`, `FUN_1403da0b0`) matched all three fields (`unit_id`, `health`, `18b flags` bits `0x40` and `0x200`) field-for-field and clarified the prose note attributing spell damage floaters to `0x07F4`/`0x07F6`/`0x07F8` rather than `0x0247`. Kept `status: derived` because 16 of the 18 bits in `flags` are unread by the client (`[unproven]`).
