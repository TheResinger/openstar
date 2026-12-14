---
opcode: 0x0935
name: UnitStatFloat
direction: S2C
client_functions:
  read: FUN_1400975b0
  handler: world dispatcher case 0x1403ed517 -> FUN_1403d9a60(world, unit, stat, 0, value)
  uses: FUN_140466490 (CUnit::vtable+0x68 BreathChanged)
status: verified
date: 2026-11-20
---

# 0x0935 UnitStatFloat (S2C)

Sets one indexed floating-point stat/vital of a unit through the shared stat dispatcher `FUN_1403d9a60` (counterpart to [0x0938 UnitStatInteger](0x0938-UnitStatInteger.md)) `[code]`.

**Where in the flow:** in world: a unit's float vital changes (focus, class resources `0..10`, or underwater breath `stat = 19`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs are ignored `[code]` |
| 1 | 5 | bits | `stat` | 5-bit stat selector switched by `FUN_1403d9a60` (`+0x04`): `1` = `unit:GetFocus()` (`unit+0x218`, float); `2..9` = `unit:GetResource(0..7)` (`unit+0x21c..+0x238`, float); `23..25` = `unit:GetResource(8..10)` (`unit+0x23c..+0x244`, float); **`19` = `Breath`** (`unit` `vtable+0x68` = `FUN_140466490`, `*(f32 *)(unit+0x44) = value`); integer stats (`10, 11, 15, 17, 20, 21, 22, 26`) receive `0` here (use [0x0938](0x0938-UnitStatInteger.md)); other indices (`0`, etc.) are no-ops `[code][lua]` |
| 2 | 32 | f32 | `value` | new floating-point stat value (`+0x08`, `FUN_14006c1c0`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `f32` = 32 bits read with the 32-bit float primitive; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- For the local player, updating focus (`1`) or resources (`2..9`, `23..25`) invokes the ability-book change hooks (`world+0x6d90` `vtable+0xb0` / `vtable+0xa8`), refreshing class-resource bars and ability usability `[code]`.
- **Underwater Breath (`stat = 19`, `FUN_140466490`):** stores `value` (`0.0f..100.0f`) at `unit + 0x44` and, **iff `*(int *)(unit + 0xD50) != 0` (the unit is currently controlled by the local client)**, reads max breath via `vtable + 0x60` (`100.0f`) and emits Apollo `"BreathChanged"(nBreath, nBreathMax, 0, 0)`. In `UI\Hazards\hazards.lua`, `nBreath == 100` destroys/hides the Breath meter; on a same-world teleport out of water, send `0x0935(player_id, stat = 19, value = 100.0f)` **after** [0x0636 SetControlledUnit](0x0636-SetControlledUnit.md) so `unit + 0xD50 == 1` when `FUN_140466490` runs (see [map-transfers.md](../rules/map-transfers.md#43-breath-meter-0x0935-unitstatfloat-stat--19--water-hazards-0x01090x010b-codetablelua)) `[code][lua]`.

## Evidence

- Registry entry: opcode 2357 (`struct_size = 12`, `read = FUN_1400975b0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400975b0`, world dispatcher case `0x1403ed517`, `FUN_1403d9a60`) matched all three fields (`unit_id`, `5b stat`, `f32 value`) and `FUN_1403d9a60` switch arms field-for-field. Promoted to `status: verified`.
