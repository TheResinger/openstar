---
opcode: 0x08F5
name: UnitStealth
direction: S2C
client_functions:
  read: FUN_14007c340
  handler: world dispatcher case 0x1403edea5 -> FUN_14047dcf0 (CUnit vtable+0xb0)
  uses: FUN_1403d90d0, FUN_140459330, FUN_14045e9e0, FUN_14055b0e0, FUN_14060fcc0, FUN_1400ea3e0
status: derived
date: 2026-11-19
---

# 0x08F5 UnitStealth (S2C)

Transitions a world unit into or out of stealth (`CUnit::vtable + 0xb0` = `FUN_14047dcf0`) `[code]`.

**Where in the flow:** in world: sent when `Spell4Effects` `effectType 83` (`Stealth`) or `84` (`RemoveStealth`) applies or ends on a unit, or when Stalker/creature stealth state changes `[code][table]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target world unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs are ignored `[code]` |
| 1 | 1 | bool | `stealthed` | `1` = enter stealth, `0` = exit stealth (`+0x04`, passed to `FUN_14047dcf0(unit, stealthed)`) `[code]` |

Types: `bool` = 1 bit, LSB first in the stream.

## Behaviour

- `Spell4Effects` `effectType 83` (`Stealth`) and `84` (`RemoveStealth`) instantiate the no-op base `CSpellEffect` (`vtable 0x140b6e240`), so all client stealth state is driven by `0x08F5` (plus [0x019F StanceChanged](0x019F-StanceChanged.md) when Stalker innate stance changes) `[code][table]`.
- **Entering stealth (`stealthed == 1` while `*(s32 *)(unit + 0x54) <= 1`):**
  - Sets `unit + 0x54 = 2` (fading into stealth over `GameFormula[468].i0 = 1000` ms -> state `3` in `FUN_140459330`), stamps `unit + 0x210 = client_tick`, and updates weapon-sheathe visual state (`unit + 0xcc0`) `[code][table]`.
  - If `unit` is the local player (`*(world + 0x78)`), emits internal `CombatLogStealth` (`0x18`, `bExiting = false`) via `FUN_14060fcc0` `[code][lua]`.
  - For remote units: if `GameFormula[771].i0 == 0` and the local controlled unit is targeting a hostile `unit`, clears target via `FUN_14055b0e0(world, 0)` (sending C2S [0x0185](0x0185-TargetUnitChanged.md)); if hostile (`FUN_14045a950 == 0` / `iVar4 != 0`), fires Apollo event `UnitDestroyed(unit)` (`"U"`) `[code][table][lua]`.
- **Exiting stealth (`stealthed == 0` while `*(s32 *)(unit + 0x54) >= 2`):**
  - Sets `unit + 0x54 = 1` (fading out of stealth over `1000` ms -> state `0`), stamps `unit + 0x210 = client_tick`, emits `CombatLogStealth` (`0x18`, `bExiting = true`) on the local player, and fires `UnitCreated(unit)` (`"U"`) for remote units `[code][table][lua]`.
- **Opacity & shimmer (`FUN_140459330`, `FUN_14045e9e0`):** friendly/self stealthed units render at alpha `GameFormula[748].f0 = 0.30` (refraction `GF[753].f0 = 0.50`); hostile stealthed units known to the client render at `GF[467].f0 = 0.30` when fading/detected, modulated by movement speed (`clamp((speed - GF[752].f0[2.0]) * GF[470].f0[0.10], GF[471].f1[0.30], GF[471].f0[0.99])`) and damage shimmer (`GF[954]`, `GF[956]`) `[code][table]`.

## Evidence

- Registry entry: opcode 2293 (`struct_size = 8`, `read = FUN_14007c340`), from `FUN_14006c290` `[code]`.
