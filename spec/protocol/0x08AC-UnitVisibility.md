---
opcode: 0x08AC
name: UnitVisibility
direction: S2C
client_functions:
  read: FUN_14007c340
  handler: world dispatcher case 0x1403edece
  uses: FUN_1403d90d0, FUN_140459330, FUN_1400ea3e0
status: derived
date: 2026-11-22
---

# 0x08AC UnitVisibility (S2C)

Sets or clears a unit's forced-hidden flag (`unit + 0x214`), forcing its rendered model opacity to `0.0` while keeping the `CUnit` registered in the world `[code]`.

**Where in the flow:** in world: toggles full model invisibility on an existing world unit (distinct from translucent stealth transitions in [0x08F5 UnitStealth](0x08F5-UnitStealth.md)) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target world unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs are ignored `[code]` |
| 1 | 1 | bool | `hidden` | stored at `*(u32 *)(unit + 0x214)` (`+0x04`): `1` = hidden (`opacity = 0.0f` in `FUN_140459330`); `0` = normal visibility `[code]` |

Types: `bool` = 1 bit, LSB first in the stream.

## Behaviour

- Inline world dispatcher case `0x1403edece..0x1403edf15` resolves `unit = FUN_1403d90d0(world, unit_id)` and writes `*(u32 *)(unit + 0x214) = hidden` `[code]`.
- In per-frame render-alpha update `FUN_140459330`, `*(int *)(unit + 0x214) != 0` forces model alpha `0.0f` immediately without stealth refraction or fade timers `[code]`.
- **No effect on `0x0262` `variant_f0`-bound static `.area` / `.dgn` props (`unit + 0x16f8`)**: `FUN_140459330` returns early (`if (*(u64 *)(unit + 0x16f0) == 0) return 0;`) before evaluating `unit + 0x214`. Units bound to a `CWorldProp` via [0x0262](0x0262-RegisterWorldUnit.md) `variant_f0` tag `1` leave `unit + 0x16f0 == NULL`, so `0x08AC` neither hides their mesh nor disables their collision — use [0x093C UnitPostureStateUpdate](0x093C-UnitPostureStateUpdate.md) (`state_enum = 4`) instead; see [doors-and-barriers.md](../rules/doors-and-barriers.md) `[code]`.
- If `unit + 0x18 != 0` and `*(u32 *)(*(u64 *)(unit + 0x18) + 0xa8) != 0` (`Creature2.tradeskillHarvestingInfoId`: a harvest node, whose minimap marker `FUN_14047a890` drops while `unit + 0x214` is set, see [minimap-markers.md](../rules/minimap-markers.md) §2), jumps to `0x1403f1200` to fire Apollo event `UnitMiniMapMarkerChanged(unit)` (`"U"`) `[code][lua]`.
- Server-side spell/script conditions that toggle `0x08AC` (versus despawning the unit) are server-driven `[unproven]`.

## Evidence

- Registry entry: opcode 2220 (`struct_size = 8`, `read = FUN_14007c340`), from `FUN_14006c290` `[code]`.
