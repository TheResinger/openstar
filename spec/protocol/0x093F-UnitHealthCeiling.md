---
opcode: 0x093F
name: UnitHealthCeiling
direction: S2C
client_functions:
  read: FUN_14007a040
  handler: world dispatcher case 0x1403ed46e
  uses: FUN_1403d90d0, FUN_1400ea3e0, FUN_14064a620
status: derived
date: 2026-11-19
---

# 0x093F UnitHealthCeiling (S2C)

Sets or clears a unit's clamped maximum health ceiling (`unit + 0x248`) and fires `RefreshHealthCeiling` `[code][lua]`.

**Where in the flow:** in world: sent when `Spell4Effects` `effectType 143` (`ClampVital`) clamps a unit's upper health bound, or `0` when the clamp ends `[code][table]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target world unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs are ignored `[code]` |
| 1 | 32 | u32 | `health_ceiling` | clamped maximum health stored at `*(u32 *)(unit + 0x248)` (`+0x04`); `0` clears the ceiling `[code]` |

Types: `u32` = 32-bit unsigned integer read LSB-first via `FUN_14006c090`.

## Behaviour

- Inline world dispatcher case `0x1403ed46e..0x1403ed4a9` resolves `unit = FUN_1403d90d0(world, unit_id)`, stores `*(u32 *)(unit + 0x248) = health_ceiling`, and calls `FUN_1400ea3e0(*(world + 0x7340), "RefreshHealthCeiling", "")` (0 arguments) `[code][lua]`.
- `Unit:GetHealthCeiling()` (`FUN_14064a620`) returns `*(s32 *)(unit + 0x248)` when `>= 1`, and falls back to `unit:GetMaxHealth()` (`vtable + 0x48`) when `<= 0` `[code][lua]`.

## Evidence

- Registry entry: opcode 2367 (`struct_size = 8`, `read = FUN_14007a040`), from `FUN_14006c290` `[code]`.
