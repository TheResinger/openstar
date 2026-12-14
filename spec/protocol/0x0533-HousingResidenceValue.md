---
opcode: 0x0533
name: HousingResidenceValue
direction: S2C
client_functions:
  read: FUN_140086e70
  dispatcher: 0x1403efea2
  handler: FUN_1405b1800
  uses: FUN_14006c090, FUN_14006c120, FUN_1402070a0, FUN_140205fa0, FUN_1405b1510, FUN_14053adc0, FUN_1400ea3e0, FUN_1405a9f40, FUN_1405b0f50, FUN_1404bb790, FUN_1404b59b0, FUN_140780350, FUN_140780500, FUN_1406a9430, FUN_1406a94a0, FUN_140731ad0, FUN_140737da0
status: derived
date: 2026-11-18
---

# 0x0533 HousingResidenceValue (S2C)

Updates the local player's edit/ownership privilege state (`residence + 0x1f0`) on an already-cached housing `Residence` record (`HousingResidencePrivilege`; filename kept as `0x0533-HousingResidenceValue.md` for cross-link compatibility).

**Where in the flow:** in world on a housing map after S2C [0x04DF](0x04DF-HousingResidenceRecords.md) has loaded the `Residence` record (for example when a roommate visits a neighbor's plot or when neighbor roommate permissions change live via `0x0518` / `0x0519`). Strictly **S2C** (`FUN_14006c290` at `0x1400775e0..0x14007760c` registers struct size `0x18`, `size = 0`, `write = 0`, `read = FUN_140086e70`; world S2C jump-table case `1331` at `0x1403efea2..0x1403efec3` calls `FUN_1405b1800(*(DAT_140c659f0 + 0x338), msg)`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | u32 | `residence_realm` | 14-bit realm ID of the target `Residence` (`+0x00`, `FUN_14006c090(..., 0x0e)`), matched against `*(uint32_t *)(residence + 0x08)` |
| 1 | 64 | u64 | `residence_id` | 64-bit unique ID of the target `Residence` (`+0x08`, `FUN_14006c120`), matched against `*(uint64_t *)(residence + 0x10)` (`0` returns immediately) |
| 2 | 32 | u32 | `privilege_state` | Edit/ownership privilege state (`+0x10`, `FUN_14006c090(..., 0x20)`), stored at `*(uint32_t *)(residence + 0x1f0)`: `0` = none / revoked, `1` = roommate (may edit decor), `2` = owner |

Types: `u32` = N-bit unsigned integer (`FUN_14006c090`); `u64` = 64-bit unsigned integer (`FUN_14006c120`). Total payload size is **110 bits** (struct size `0x18`).

## Behaviour

### 1. Cache Lookup and `FUN_1405b1800` State Transition

`FUN_1405b1800(mgr, msg)` (`0x1405b1800..0x1405b19a7`, where `mgr = *(DAT_140c659f0 + 0x338) = &DAT_140c7dfb0`, high confidence):
1. Requires `residence_id != 0` (`0x1405b181b`) and scans the loaded `Residence` vector at `mgr + 0x10..0x18` for `residence->realm == residence_realm && residence->id == residence_id`. If not found, returns `0` without side effects — `0x0533` never creates a `Residence` and must follow [0x04DF](0x04DF-HousingResidenceRecords.md).
2. Writes `*(uint32_t *)(residence + 0x1f0) = privilege_state` (`0x1405b1864`) and branches on `(privilege_state - 1U) <= 1` (`0x1405b186d..0x1405b1872`: `DEC EAX; CMP EAX, 1; JBE`):
   - **Privileged states `1` and `2` (`0x1405b18d5..0x1405b1949`):**
     1. Looks up `*(uint32_t *)(residence + 0x40)` (`property_info_id`) in `HousingPropertyInfo.tbl` (`FUN_1402070a0`). If found, looks up `*(uint32_t *)(residence + 0xb8)` (the main plot's `HousingPlotInfo.tbl` ID where `housingPropertyPlotIndex == 0`, cached in `Residence` constructor `FUN_1405a9f40`) via `FUN_140205fa0`, writes `HousingPropertyInfo.worldZoneId` (`row + 0x1c`) to `*(uint32_t *)(world + 0x74f4)`, and if `*(uint32_t *)(world + 0x74f8)` differs from `HousingPlotInfo.worldSocketId` (`row + 0x04`, or `0` on miss), updates `world + 0x74f8` and calls `FUN_14053adc0(world)`.
     2. Fires Apollo Lua event `"HousingOwnershipRecieved"` (Carbine's literal spelling at `0x140afcef8`, no arguments; unused by stock 1.7.8 UI Lua).
   - **All other values (`0`, `>= 3`, `0x1405b1874..0x1405b18d3`):**
     - Compares `residence` with the active residence `FUN_1405b1510(mgr)`. On a match, fires `"HousingPanelControlClose"` (`0x140afd000`), zeroes `world + 0x74f4`, and if `world + 0x74f8 != 0`, zeroes `world + 0x74f8` and calls `FUN_14053adc0(world)`.
3. **Housing panel refresh (`0x1405b1955..0x1405b199b` -> `FUN_14053adc0`):** Scans `mgr + 0x10..0x18` for any community residence (`*(int *)(res + 0x30) == 5`); if none is loaded or `res == residence`, calls `FUN_14053adc0(world)`, which refreshes `"HousingPanelControlClose"` / `"HousingPanelControlOpen"(propertyInfoId, zoneId, bPlayerIsInside)` for `HousingDatachron.lua`, `HousingDecorate.lua`, `HousingRemodel.lua`, `HousingLandscape.lua`, and `HousingList.lua`.

### 2. Exhaustive Binary Audit of Ownership States `1` vs `2` (`residence + 0x1f0`)

A full-binary instruction grep (`InsGrep` for `0x1f0]`) across `WildStar64.exe` proves **no client code distinguishes `residence + 0x1f0 == 1` from `residence + 0x1f0 == 2`** (high confidence):

- **All writers to `residence + 0x1f0` (3 total):**
  1. `FUN_1405a9f40` (`0x1405aa052`, `Residence` constructor, allocation size `0x1f8`): initializes `residence + 0x1f0 = 0`.
  2. `FUN_1405b0f50` (`0x1405b11f3`, S2C [0x04DF](0x04DF-HousingResidenceRecords.md) handler): when `record.owner_character_id == *(DAT_140c635f0 + 0x16a0)` and `record.realm == *(DAT_140c635f0 + 0x1680)`, caches `mgr + 0x28` (`DAT_140c7dfd8`) = `residence` and writes **`*(uint32_t *)(residence + 0x1f0) = 2`**. (Guild/warplot match at `0x1405b0fbd..0x1405b1001` sets `mgr + 0x30` / `DAT_140c7dfe0` without writing `+0x1f0`.)
  3. `FUN_1405b1800` (`0x1405b1864`, S2C `0x0533` handler; also invoked synthetically by `FUN_1404bb790` on S2C `0x0519` op `2` neighbor-removed with `{ident, 3}` when standing on that neighbor's residence).
- **All readers of `residence + 0x1f0` (4 total):**
  1. `FUN_1405b1800` (`0x1405b186d..0x1405b1872`): `(privilege_state - 1U) <= 1` (`1` and `2` take the identical privileged branch).
  2. `FUN_1404b59b0` (`0x1404b59d7`, `HousingLib.SetEditMode`): `CMP dword ptr [RAX + 0x1f0], 1; JGE` — unless `residence == DAT_140c7dfe0` (warplot) or `residence->type == 5` (community), requires signed `*(int32_t *)(residence + 0x1f0) >= 1` before enabling edit mode and sending C2S `0x053C`. Both `1` and `2` pass.
  3. `FUN_140780350` (`0x14078040a`) and `FUN_140780500` (`0x140780582`) (C++ housing action-button controls firing `"HousingButtonCrate"`, `"HousingButtonVendor"`, and `"HousingButtonList"`): for non-community (`type != 5`), non-warplot (`!= DAT_140c7dfe0`) residences, test signed `*(int32_t *)(residence + 0x1f0) >= 1` (`< 1` disables the buttons, and `FUN_140780500` calls `FUN_1404b59b0(mgr, 0)` to exit edit mode). Both `1` and `2` pass.
- **Important server rule — revoke privileges with `0`, never `3`:** Because `FUN_1404b59b0`, `FUN_140780350`, and `FUN_140780500` test signed `*(int32_t *)(residence + 0x1f0) >= 1`, sending `privilege_state = 3` over `0x0533` closes the panel once in `FUN_1405b1800` (`(3 - 1U) > 1`) **but leaves `+0x1f0 == 3 >= 1`**, allowing `SetEditMode(true)` and housing edit buttons to stay enabled! Always send **`privilege_state = 0`** when revoking edit rights.
- **How Owner vs Roommate restrictions are enforced client-side (high confidence):**
  - Client Owner-only restrictions never inspect `residence + 0x1f0`; they test `residence->owner_character_id` (`+0x20`) or `DAT_140c7dfd8` (`mgr + 0x28`):
    - `HousingLib.IsOnMyResidence()` (`FUN_140731ad0`: `residence->owner_character_id == local_character_id`) disables Remodel and Landscape buttons for roommates in `HousingDatachron.lua:87,113-125` (*"-- Roomates can only modify interior & exterior decor, disable the remodel and landscape buttons"*), hides Property Settings in `HousingRemodel.lua:1013`, disables Delete in `HousingList.lua:210`, and gates Community Donate in `HousingDecorate.lua:860,1752`.
    - `Residence:CanDeleteDecor()` (`FUN_1406a94a0`, `HousingDecorate.lua:859,1751,1848`) checks `DAT_140c7dfd8 == residence` (or community officer flag `0x10000000` on `type == 5`).
    - `Residence:GetResidencePrivileges()` (`FUN_1406a9430`, `HousingLib.ResidencePrivileges = { None = 0, Owner = 1, Roommate = 2 }` in `FUN_140737da0`) also ignores `residence + 0x1f0`: it returns `1` (`Owner`) if `residence->owner_character_id == local_character_id`, else `2` (`Roommate`).
  - **Server assignment:** `0x04DF` already sets `+0x1f0 = 2` for the owner's own residence (`FUN_1405b0f50`). Send `0x0533 {ident, 1}` when a roommate (`NeighborPermissionLevel.Roommate == 1` or `Account == 2`) visits or is granted roommate status, and `0x0533 {ident, 0}` when roommate status is revoked (`0` is already the constructor default for unprivileged visitors).

## Second-reading verification

- **Confirmed:** S2C-only registration; 110-bit `{14-bit realm, u64 id, u32 state}` reader (`FUN_140086e70`); cache lookup and `residence + 0x1f0` write in `FUN_1405b1800`; states `1` and `2` setting `world + 0x74f4` / `+0x74f8` and firing `"HousingOwnershipRecieved"`, while other states on the active residence fire `"HousingPanelControlClose"` and reset `world + 0x74f4` / `+0x74f8`; and `0x04DF` (`FUN_1405b0f50`) writing state `2` for the local character's own residence.
- **Corrected / completed:**
  1. **Corrected `+0x1f0` false positives (`0x1404b81d8`, `0x1404b8493`):** Proved via `FUN_1404c0060` (`*(uint32_t *)(decor + 0x1f0) = (sector << 24) | counter`) that `FUN_1404b8110` (`0x1404b81d8`) and `FUN_1404b8440` (`0x1404b8493`) read placed `decor_instance` handles, not `Residence + 0x1f0`, and identified all 3 true writers and 4 true readers (`FUN_1405b1800`, `FUN_1404b59b0`, `FUN_140780350`, `FUN_140780500`).
  2. Proved states `1` (roommate) and `2` (owner) are 100% indistinguishable in C++ readers of `residence + 0x1f0`, documented how Owner vs Roommate UI gates actually use `HousingLib.IsOnMyResidence()` (`FUN_140731ad0`) and `Residence:CanDeleteDecor()` (`FUN_1406a94a0`), and documented why privilege revocation over `0x0533` must send `0` rather than `3`.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`, `HousingPropertyInfo.tbl`, `HousingPlotInfo.tbl`, stock UI Lua):** 110-bit wire layout, `FUN_1405b1800` handler effects, complete C++ writer/reader audit proving `1` and `2` behave identically on `residence + 0x1f0`, Owner vs Roommate UI gating, and `0` revocation requirement.
- **Unproven from client binary alone:**
  1. Whether retail servers sent `1` for roommate and `2` for owner (matching `FUN_1405b0f50`'s local write of `2` and `NeighborPermissionLevel.Roommate == 1`,) or vice versa, and whether retail omitted `0x0533 {ident, 0}` on initial zone-in for unprivileged visitors (live capture verification pending).

## Evidence

- Registry entry: opcode 1331 (`0x0533`, `0x1400775e0..0x14007760c`).
- Capture verification is pending.
