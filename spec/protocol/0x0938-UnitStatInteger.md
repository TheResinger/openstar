---
opcode: 0x0938
name: UnitStatInteger
direction: S2C
client_functions:
  read: FUN_140097620
  handler: world dispatcher case 0x1403ed54e -> 0x1403ed532 -> FUN_1403d9a60(world, unit, stat, value, 0.0)
status: verified
date: 2026-11-19
---

# 0x0938 UnitStatInteger (S2C)

Sets one indexed integer stat/vital of a unit through the shared stat dispatcher `FUN_1403d9a60` (counterpart to [0x0935 UnitStatFloat](0x0935-UnitStatFloat.md)) `[code]`.

**Where in the flow:** in world: a unit's integer vital or stat changes (level, effective level, shield, interrupt armor, absorption, healing absorption) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs are ignored `[code]` |
| 1 | 5 | bits | `stat` | 5-bit stat selector switched by `FUN_1403d9a60` (`+0x04`): `10` = base level (`unit` `vtable+0x30` -> `unit+0x38`); `11` = effective/rallied level (`vtable+0x38` -> `unit+0x3c`, preferred by `unit:GetLevel()` when non-zero); `15` = `FUN_140470650`; `17` = `FUN_14045ad90` (`unit+0x138`); `20` = shield (`vtable+0x80`, read by `GetShieldCapacity` via `vtable+0x70`); `21` = interrupt armor (`unit+0x4b0`, clamped to max property, `GetInterruptArmorValue`); `22` = absorption (`vtable+0x98`, `GetAbsorptionValue` via `vtable+0x88`); `26` = healing absorption (`unit+0x50`, `GetHealingAbsorptionValue`); float stats (`1..9`, `19`, `23..25`) receive `0.0` here (use [0x0935](0x0935-UnitStatFloat.md)) `[code][lua]` |
| 2 | 32 | u32 | `value` | new integer stat value (`+0x08`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- For the local player, notifies `FUN_140429cb0(stat, value)` `[code]`.
- **Level (`10`):** an increase arms a 2-second timer (`FUN_14045edd0` -> `PlayerLevelChange`) and runs level-up unlock checks (`FUN_14043b4a0`); a decrease fires `PlayerLevelChange` immediately `[code][lua]`.
- **Shield (`20`):** fires `RefreshHealthShieldBar` on the local player `[code][lua]`.
- **Interrupt armor (`21`), absorption (`22`), and healing absorption (`26`):** pair with [0x093D UnitStatMax](0x093D-UnitStatMax.md) (`unit + 0xc94` bonus max IA added to `UnitProperty2[44]`, `unit + 0xc9c` `Unit:GetAbsorptionMax()` — **must be `> 0` for UI frames to draw the absorb bar**, and `unit + 0xcbc` `Unit:GetHealingAbsorptionMax()`) `[code][lua]`.

## Evidence

- Registry entry: opcode 2360 (`struct_size = 12`, `read = FUN_140097620`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140097620`, world dispatcher backward jump `0x1403ed54e -> 0x1403ed532`, `FUN_1403d9a60`) matched all three fields (`unit_id`, `5b stat`, `u32 value`) and per-stat side effects field-for-field. Promoted to `status: verified`.
