---
opcode: 0x093D
name: UnitStatMax
direction: S2C
client_functions:
  read: FUN_140097690
  handler: world dispatcher case 0x1403ed56a
  uses: FUN_1403d90d0, FUN_1403d9a60, FUN_14045e720, FUN_140466510, FUN_14064fbe0, FUN_14064fd10, FUN_140653fc0, FUN_1406054d0
status: derived
date: 2026-11-19
---

# 0x093D UnitStatMax (S2C)

Updates one `{ base_value, value }` float pair in a unit's 27-slot stat-maximum / stat-modifier table (`unit + 0xbe8 + stat * 8`, `stat` `0..26`) `[code]`.

**Where in the flow:** in world: sets dynamic maximum capacity or bonus threshold for stats updated by [0x0938 UnitStatInteger](0x0938-UnitStatInteger.md) — specifically `AbsorptionMax` (`stat = 22`), `HealingAbsorptionMax` (`stat = 26`), and bonus `InterruptArmorMax` (`stat = 21`) `[code][table][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target world unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs are ignored `[code]` |
| 1 | 5 | bits | `stat` | 5-bit stat index `0..26` (`+0x04`; values `> 26` are ignored at `0x1403ed589`), matching the `stat` enum of [0x0938](0x0938-UnitStatInteger.md) / [0x0935](0x0935-UnitStatFloat.md) `[code]` |
| 2 | 32 | f32 | `base_value` | base value stored at `*(f32 *)(unit + 0xbe8 + stat * 8)` (`+0x08`) `[code]` |
| 3 | 32 | f32 | `value` | effective value stored at `*(f32 *)(unit + 0xbec + stat * 8)` (`+0x0c`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `f32` = 32-bit IEEE 754 float read via `FUN_14006c1c0`.

## Behaviour

- Inline world dispatcher case `0x1403ed56a..0x1403ed5aa` resolves `unit = FUN_1403d90d0(world, unit_id)`, rejects `stat > 0x1a` (`26`), and writes `base_value` to `unit + 0xbe8 + stat * 8` and `value` to `unit + 0xbec + stat * 8` `[code]`.
- **Proven `.text` consumers by `stat`:**
  - **`stat = 21` (`0x15`, Interrupt Armor -> `unit + 0xc94`):** bonus maximum Interrupt Armor granted by `Spell4Effects` `effectType 52` (`ModifyInterruptArmor`). Added to innate `UnitProperty2[44]` (`InterruptArmor_Threshold`, `unit + 0x724`) in `FUN_14045e720`, `Unit:GetInterruptArmorMax()` (`FUN_140653fc0`), `FUN_1406054d0` (group member table), and `0x0938` clamping (`FUN_1403d9a60` case `0x15`); ignored when `UnitProperty2[44] == -1` (infinite IA) `[code][table][lua]`.
  - **`stat = 22` (`0x16`, Damage Absorption -> `unit + 0xc9c`):** maximum damage-absorb shield capacity (`CUnit::vtable + 0x90` = `FUN_140466510`, `Unit:GetAbsorptionMax()` = `FUN_14064fbe0`, `FUN_1406054d0`), driven by `Spell4Effects` `effectType 29` (`Absorption`). **UI requirement:** `TargetFrame.lua`, `Nameplates.lua`, and `RaidFrameBase.lua` check `unit:GetAbsorptionMax() > 0` before reading `unit:GetAbsorptionValue()` (`0x0938` `stat = 22`); without `0x093D(stat=22, value > 0)`, the absorb bar is never drawn `[code][table][lua]`.
  - **`stat = 26` (`0x1a`, Healing Absorption -> `unit + 0xcbc`):** maximum healing-absorb clamp (`Unit:GetHealingAbsorptionMax()` = `FUN_14064fd10`, `FUN_1406054d0`), paired with `0x0938` `stat = 26` for `Spell4Effects` `effectType 144` (`HealingAbsorption`) `[code][table][lua]`.
- Other `stat` slots (`0..20`, `23..25`) are zero-initialized in `FUN_140454380` and written by `0x093D`, with no direct `.text` readers found `[code]`.

## Evidence

- Registry entry: opcode 2365 (`struct_size = 16`, `read = FUN_140097690`), from `FUN_14006c290` `[code]`.
