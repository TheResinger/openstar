---
opcode: 0x04EC
name: CrateAllDecor
direction: C2S
client_functions:
  size: FUN_140085160
  write: FUN_1400867f0
  sub_write: FUN_140085170
  sender: FUN_140732450
  uses: FUN_1404b9a20
status: verified
date: 2026-11-18
---

# 0x04EC CrateAllDecor (C2S)

Requests returning all placed decor on the active residence to its crate (`HousingLib.CrateAllDecor()` -> `FUN_140732450`, world selector `3`), guarded by `CanCrateAllDecor` (`FUN_1404b9a20`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingResidenceIdentity | `residence` | Active residence `(realm_id, residence_id)` (`FUN_140085170`) |

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140076fc4`, `FUN_140085160`, `FUN_1400867f0`, `FUN_140085170`, `FUN_140732450`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
