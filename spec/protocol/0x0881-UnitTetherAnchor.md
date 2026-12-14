---
opcode: 0x0881
name: UnitTetherAnchor
direction: S2C
client_functions:
  read: 0x14007ab50
  handler: world dispatcher case 0x1403ed870
  uses: FUN_1403a25c0, FUN_1403d90d0, FUN_14045d440, FUN_14045e1d0, FUN_1403968b0
status: derived
date: 2026-11-19
---

# 0x0881 UnitTetherAnchor (S2C)

Sets the tether-anchor world unit ID (`unit + 0x50c`) on the locally controlled unit for `CCStates` row `20` (`Tether`) `[code][table]`.

**Where in the flow:** in world: sent alongside [0x087F UnitCCStateSet](0x087F-UnitCCStateSet.md) (`cc_state = 20`) and [0x07F4 SpellGo](0x07F4-SpellGo.md) (`effectType = 4`, `dataBits00 = 20`) when a tether mine or leash attaches to the player, or `0` when cleared `[code][table]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `anchor_unit_id` | world `unit_id` of the tether anchor (`+0x00`), stored at `*(u32 *)(*(u64 *)(world + 0x6490) + 0x50c)`; `0` clears the anchor `[code]` |

Types: `u32` = 32-bit unsigned integer read LSB-first via `FUN_14006c090`.

## Behaviour

- Inline world dispatcher case `0x1403ed870` checks `local_unit = *(u64 *)(world + 0x6490)` and, when non-null, writes `*(u32 *)(local_unit + 0x50c) = anchor_unit_id` `[code]`.
- When `CCState` `20` (`Tether`) is applied via `FUN_14045d440`, `local_unit + 0x508` stores the leash radius (`CCStateAdditionalData.dataFloat00`, e.g. `5.0..25.0` m, or fallback `GameFormula[988].f0 = 10.0` m) `[code][table]`.
- Every local physics tick in `FUN_1403a25c0` (`0x1403a55f3`), if `CCState` `20` is active and `local_unit + 0x50c != 0`, the client resolves `anchor = FUN_1403d90d0(world, *(u32 *)(local_unit + 0x50c))` and clamps the controlled unit's position to within `local_unit + 0x508` meters of `anchor + 0x11e0` `[code]`.
- `FUN_1403968b0` propagates a non-zero `unit + 0x50c` across local controlled-unit swaps; `FUN_14045e1d0` (`0x14045e379`) zeros `unit + 0x508` when `CCState` `20` is removed `[code]`.

## Evidence

- Registry entry: opcode 2177 (`struct_size = 4`, `read = 0x14007ab50`), from `FUN_14006c290` `[code]`.
