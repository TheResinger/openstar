---
opcode: 0x053A
name: BindHousingDecorUnit
direction: S2C
client_functions:
  read: FUN_140092660
  dispatcher: 0x1403eff8a
  handler: FUN_1404bbf00
  uses: FUN_1405ae900, FUN_1404c0700
status: verified
date: 2026-11-18
---

# 0x053A BindHousingDecorUnit (S2C)

Binds a placed housing decor instance to its spawned active-prop world unit.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingResidenceIdentity | `residence` | Target residence `(realm_id, residence_id)` (`+0x00..+0x0f`, inline `14 + 64` bits in `FUN_140092660`) |
| 1 | 64 | u64 | `decor_id` | Placed decor instance handle (`+0x10`) |
| 2 | 32 | u32 | `unit_id` | Spawned world unit ID (`+0x18`) |

`FUN_1404bbf00` (`0x1403eff8a`) looks up the loaded residence by `(realm_id, residence_id)` and calls `FUN_1405ae900(mgr, decor_id, unit_id)`. `FUN_1405ae900` resolves the placed decor object (`0x1405ae913–0x1405ae921`), updates its local unit binding at `+0x68` via `FUN_1404c0700` (resolving `unit_id` through `FUN_1403d90d0`), and refreshes local prop state via `FUN_1404c3b50` / `FUN_1405aea60`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007766e`, `FUN_140092660`, `FUN_1404bbf00`, `FUN_1405ae900`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
