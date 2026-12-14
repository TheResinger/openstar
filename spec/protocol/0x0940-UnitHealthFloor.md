---
opcode: 0x0940
name: UnitHealthFloor
direction: S2C
client_functions:
  read: FUN_14007a040
  handler: world dispatcher case 0x1403ed4ae
  uses: FUN_1403d90d0, FUN_1400ea3e0, FUN_14064a580
status: derived
date: 2026-11-19
---

# 0x0940 UnitHealthFloor (S2C)

Sets or clears a unit's clamped minimum health floor (`unit + 0x24c`) and fires `RefreshHealthFloor` `[code][lua]`.

**Where in the flow:** in world: sent when `Spell4Effects` `effectType 143` (`ClampVital`) or a death-prevention / phase-gate mechanic clamps a unit's minimum health bound, or `0` when cleared `[code][table]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target world unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs are ignored `[code]` |
| 1 | 32 | u32 | `health_floor` | clamped minimum health stored at `*(u32 *)(unit + 0x24c)` (`+0x04`); `0` clears the floor `[code]` |

Types: `u32` = 32-bit unsigned integer read LSB-first via `FUN_14006c090`.

## Behaviour

- Inline world dispatcher case `0x1403ed4ae..0x1403ed4e9` resolves `unit = FUN_1403d90d0(world, unit_id)`, stores `*(u32 *)(unit + 0x24c) = health_floor`, and calls `FUN_1400ea3e0(*(world + 0x7340), "RefreshHealthFloor", "")` (0 arguments) `[code][lua]`.
- `Unit:GetHealthFloor()` (`FUN_14064a580`) returns `*(s32 *)(unit + 0x24c)` when `> 0`, else `0` `[code][lua]`.

## Evidence

- Registry entry: opcode 2368 (`struct_size = 8`, `read = FUN_14007a040`), from `FUN_14006c290` `[code]`.
