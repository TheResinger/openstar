---
opcode: 0x093A
name: UnitProperties
direction: S2C
client_functions:
  read: FUN_140097710 (nested FUN_1400961d0)
  handler: FUN_1403da360 (world dispatcher case 0x1403ed63a) -> FUN_140466a90
  uses: FUN_1403d9000, Lua Unit:GetUnitProperty FUN_140651400
status: verified
date: 2026-11-19
---

# 0x093A UnitProperties (S2C)

Applies a list of `(property, base_value, value)` `UnitProperty2.tbl` updates to a unit (`unit + 0x5c0 + property * 8` and `unit + 0x5c4 + property * 8`), feeding `Unit:GetUnitProperty`, `GetMaxHealth`, `GetShieldCapacityMax`, and derived stat getters `[code][table][lua]`.

**Where in the flow:** in world: derived attributes, ratings, or maximum vitals of a unit change `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs are ignored `[code]` |
| 1 | 8 | u8 | `property_count` | number of `UnitPropertyValue` entries (`+0x04`) `[code]` |
| 2 | property_count x struct | UnitPropertyValue[property_count] | `properties` | `(8b property, f32 base_value, f32 value)` entries (`+0x08`, `UnitProperty2.tbl` IDs `0..196`; see [UnitPropertyValue](_STRUCTS.md#unitpropertyvalue)) `[code][table][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- `FUN_140466a90(unit, entry)` validates `property < 0xC5` (`197`) and writes `base_value` (`fBase`) at `unit + 0x5c0 + property * 8` and `value` (`fValue`) at `unit + 0x5c4 + property * 8` `[code][lua]`.
- For the local player, `FUN_1403da360` verifies/recomputes the client-side anti-tamper memory hash (`world+0x7db0` over `0xC5` qwords via `FUN_1403d9000`, constant `0xAA7F8EA9`), stamps `world+0x7db8`, and signals UI `world->ui+0x1240` (`FUN_1400a8020`) `[code]`.

## Evidence

- Registry entry: opcode 2362 (`struct_size = 16`, `read = FUN_140097710`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140097710`, `FUN_1400961d0`, `FUN_1403da360`, `FUN_140466a90`, `FUN_1403d9000`, `FUN_140651400`, `UnitProperty2.tbl`) matched all top-level and `UnitPropertyValue` fields field-for-field and confirmed `base_value` = `fBase` (`+0x5c0`) and `value` = `fValue` (`+0x5c4`). Promoted to `status: verified`.
