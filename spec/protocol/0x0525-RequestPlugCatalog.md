---
opcode: 0x0525
name: RequestPlugCatalog
direction: C2S
client_functions:
  size: FUN_140087260
  write: FUN_14009dae0
  sub_write: FUN_140085170
  sender: FUN_1407363b0, FUN_1404b6b30
status: verified
date: 2026-11-18
---

# 0x0525 RequestPlugCatalog (C2S)

Requests a residence's vendor plug catalog or type-2 residence plot upkeep/contribution data. Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingResidenceIdentity | `residence` | Target residence `(realm_id, residence_id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | 2 | bits | `request_kind` | `0` = `HousingLib.RequestVendorList()` (`FUN_1407363b0`); `1` = contribution/upkeep interaction on a loaded type-`2` residence (`FUN_1404b6b30`) (`+0x10`) |

For `request_kind == 0`, `HousingLib.RequestVendorList()` (`FUN_1407363b0`) queries the landscape plug vendor list for the current residence, which the server answers with [0x0508](0x0508-HousingPlugCatalog.md) (`selector == 0`).

For `request_kind == 1`, the two callers at `0x14039d6f2` and `0x14039d802` locate a loaded type-`2` residence and a plot matching the active interaction key (`player+0x17ec` vs local `plot+0x04`), send `0x0525` via `FUN_1404b6b30` (carrying `residence` with no plot index), and fire `HousingContributionsOpen` or `HousingPropertyUpkeepOpen` with the local plot index. Because [0x0508](0x0508-HousingPlugCatalog.md) ignores nonzero selectors, any server reply to `request_kind == 1` uses another path.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140077032`, `FUN_140087260`, `FUN_14009dae0`, `FUN_1407363b0`, `FUN_1404b6b30`) matched the existing specification field-for-field with all C2S fields and sender values proven. Promoted `status` from `derived` to `verified`.
