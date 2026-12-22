---
opcode: 0x0880
name: UnitCCStateRemove
direction: S2C
client_functions:
  read: FUN_140097fe0
  handler: world dispatcher case 0x1403ed83d (FUN_14045d9c0(unit, msg, cc_state))
status: derived
date: 2026-11-19
---

# 0x0880 UnitCCStateRemove (S2C)

Removes a crowd-control state (or one causing effect instance) from a unit and fires `RemoveCCState(eState, unit)` (`"iU"`) `[code][lua]`.

**Where in the flow:** in world: a crowd-control state ends on a unit `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs are ignored `[code]` |
| 1 | 5 | bits | `cc_state` | `CCStates.tbl` row ID (`+0x04`, `0..27` accepted; see [0x087F](0x087F-UnitCCStateSet.md)) `[code][table]` |
| 2 | 32 | u32 | `casting_id` | `0` = any cast; non-zero removes only state entries belonging to that cast (`+0x08`) `[code]` |
| 3 | 32 | u32 | `effect_instance_id` | `0` = clear every cause of `cc_state`; non-zero removes only that `effect+0x64` instance (`+0x0c`) `[code]` |
| 4 | 1 | bool | `unknown_10` | when `1`, skips entries whose active `CCStateSet` (`effectType == 4`) `SpellEffect` has `(effect+0x154) & 0x04` (`Spell4Effects.dataBits02 & 0x04`) set (`+0x10`; server-side trigger `[unproven]`) `[code][table][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are the field's offset in the client's in-memory struct.

## Behaviour

- Each record removed takes the visual effects it holds (`record + 0x30..0x40`, started by `FUN_14045d440`, see [0x087F](0x087F-UnitCCStateSet.md)) with it; those of the state's other causes play on. **PROVISIONAL**: neither `FUN_14045d9c0` nor the record's destructor (vtable `0x140b66fc8`) was read for this. The effects are taken to end as a cast's do (a sequence effect goes on to its death, an effect model is released or plays its death), the ones with a duration of their own as well, since the record holds the handle of each.

## Evidence

- Registry entry: opcode 2176 (`struct_size = 20`, `read = FUN_140097fe0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140097fe0`, world dispatcher case `0x1403ed83d`, `FUN_14045d9c0`, `CCStates.tbl`) matched all five fields (`unit_id`, `5b cc_state`, `casting_id`, `effect_instance_id`, `1b unknown_10`) and removal logic field-for-field. Kept `status: derived` because server-side conditions setting `unknown_10` remain `[unproven]`.
