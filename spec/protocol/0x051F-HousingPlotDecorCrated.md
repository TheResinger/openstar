---
opcode: 0x051F
name: HousingPlotDecorCrated
direction: S2C
client_functions:
  read: FUN_140086e70
  sub_read: FUN_1400852f0
  dispatcher: 0x1403eff99
  handler: FUN_1404bbf60
  uses: FUN_1405add40, FUN_1404c7c30
status: verified
date: 2026-11-18
---

# 0x051F HousingPlotDecorCrated (S2C)

Moves all placed non-baked decor on a single plot of a loaded residence back into that residence's crate.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingResidenceIdentity | `residence` | Target residence `(realm_id, residence_id)` (`+0x00..+0x0f`, `FUN_1400852f0`) |
| 1 | 32 | u32 | `plot_index` | Zero-based plot index matched against placed decor plot slots (`+0x10`) |

`FUN_140086e70` reads `residence` (`14 + 64` bits) and `plot_index` (`32` bits) at `0x140086e95–0x140086ec4` without byte alignment. `FUN_1404bbf60` resolves the loaded residence by `(realm_id, residence_id)` and calls `FUN_1405add40` (`0x1404bbf64–0x1404bbfa5`). If the residence has no loaded plot data or scene entry, `FUN_1405add40` returns without changes (`0x1405add46–0x1405add98`).

Otherwise `FUN_1404c7c30` collects placed decor objects whose local plot index `+0x7c` equals `plot_index` (`0x1404c7c68`), skips local baked remodel types `1..4` (`0x1405ade03–0x1405ade33`), removes the remaining placed instances, inserts them into the residence's crate map (`0x1405adf0e–0x1405adf81`), and fires `HousingMyResidenceDecorChanged(0)`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007769f`, `FUN_140086e70`, `FUN_1404bbf60`, `FUN_1405add40`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
