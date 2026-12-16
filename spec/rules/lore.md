---
title: Lore Collection — Datacubes, Chronicles, Volume-Linked Journals, Checklist Bits, 0x00AD Persistence & Per-Player Exhaustion
status: derived
date: 2026-11-21
client_functions:
  - FUN_140008410
  - FUN_140012c10
  - FUN_140200220
  - FUN_1403988d0
  - FUN_14039c430
  - FUN_14039d2c0
  - FUN_14039d4a0
  - FUN_1403b55e0
  - FUN_1403b5ad0
  - FUN_1403b6de0
  - FUN_1403dc280
  - FUN_1403e1400
  - FUN_1403e3350
  - FUN_1403e85d0
  - FUN_1403ec6a0
  - FUN_14042e1b0
  - FUN_140454380
  - FUN_140456960
  - FUN_140459330
  - FUN_14046c300
  - FUN_14046c580
  - FUN_140478fd0
  - FUN_1404792b0
  - FUN_140479560
  - FUN_14047a060
  - FUN_1404a1580
  - FUN_1404a15d0
  - FUN_1404a69a0
  - FUN_1404a6d20
  - FUN_1404a7160
  - FUN_1404a75d0
  - FUN_1404a7b30
  - FUN_1404a7d40
  - FUN_1404a7eb0
  - FUN_1404a7f00
  - FUN_1404a7f50
  - FUN_1404a80b0
  - FUN_1404a8180
  - FUN_1404a8310
  - FUN_1404a8430
  - FUN_1404a8510
  - FUN_1404a85e0
  - FUN_1404a86a0
  - FUN_1404a8700
  - FUN_1404a87d0
  - FUN_1404a88a0
  - FUN_1404a8960
  - FUN_1404a8d30
  - FUN_1404a9450
  - FUN_1404a9b30
  - FUN_1404a9bb0
  - FUN_1404ceb40
  - FUN_1404cedc0
  - FUN_1404cf010
  - FUN_14056c320
  - FUN_14056d330
  - FUN_140608850
  - FUN_140610e70
  - FUN_140755660
  - FUN_140755de0
  - FUN_140755f10
  - FUN_140755f80
  - FUN_140756110
  - FUN_140756220
  - FUN_1407563a0
  - FUN_140756430
  - FUN_1407565b0
  - FUN_140756610
  - FUN_140756790
  - FUN_140756820
  - FUN_140756950
  - FUN_140756ae0
  - FUN_140756d80
  - FUN_140757020
  - FUN_1407572c0
  - FUN_140757330
  - FUN_1407573d0
  - FUN_140757420
tables:
  - Creature2.tbl
  - Datacube.tbl
  - DatacubeVolume.tbl
  - GameFormula.tbl
  - PathScientistDatacubeDiscovery.tbl
  - Prerequisite.tbl
  - Spell4.tbl
  - WorldZone.tbl
  - ZoneCompletion.tbl
ui_addons:
  - ChatLog.lua
  - HUDAlerts.lua
  - LoreWindow.lua
  - ZoneCompletion.lua
related_opcodes:
  - 0x0097
  - 0x00AD
  - 0x00B3
  - 0x00E0
  - 0x00E1
  - 0x00E2
  - 0x0185
  - 0x019B
  - 0x0247
  - 0x0262
  - 0x093B
---

# Lore Collection — Datacubes, Chronicles, Volume-Linked Journals, Checklist Bits, `0x00AD` Persistence & Per-Player Exhaustion (`WildStar64.exe` Build 16042)

This document specifies the **client-side storage trees, `DatacubeLib` Lua queries, `CZoneCompletionManager` category counters, multi-piece bitmask rules, world-transfer (`0x00AD`) persistence, and per-player world-prop interaction lifecycle** for WildStar's Lore subsystem (**Datacubes**, **Tales from Beyond the Fringe / Chronicles**, and **Journals / `DatacubeVolume`s**).

Every claim carries an explicit provenance tag (`[code]`, `[table]`, `[lua]`, `[unproven]`) per [README.md](README.md).

---

## 1. Executive Answers to Key Server Questions

1. **Volume-Linked Journals (`Creature2 37147` -> `DatacubeVolume 34` -> `Datacube 245` *"The Sacred Plan"*): Send ONLY [0x00E2](../protocol/0x00E2-ZoneCompletionJournalUpdate.md), NEVER [0x00E1](../protocol/0x00E1-ZoneCompletionUpdate.md) (`[code][table][lua]`)**
   - `DatacubeLib.GetJournalsForZone(zoneId)` (`FUN_140756430` -> `FUN_1404a8700` + `FUN_140755de0`) iterates the faction's static `zone -> volume` tree (`dcMgr + 0x190` Dom / `+0x290` Exile) and gates every volume strictly on **`dcMgr + 0x430`** (`FUN_1404a8310(dcMgr, volumeId, 1)`), which is populated **exclusively** by `0x00E0.volume_entries` and `0x00E2` `[code]`.
   - When `LoreWindow.lua:464–466` calls `DatacubeLib.GetDatacubesForVolume(34)` (`FUN_140756820` -> `FUN_140755660`) and checks `tCurrArticleData.bIsComplete`, `FUN_1404a7f50(dcMgr, 245)` (`IsDatacubeComplete`) misses `dcMgr + 0x3f0` and **falls back via `dcMgr + 0x08` (`parentVolume = 34`) to `dcMgr + 0x430`**, returning `true` for the first `popcount32(mask)` child `Datacube` rows of volume `34` (`0x1404a7fb8..0x1404a808f`) — **without `245` ever being sent in `0x00E1` or `0x00E0.datacube_entries`** `[code][lua]`.
   - Sending `0x00E1(245, 1)` alongside `0x00E2(34, 1)` causes **two client bugs**: (i) `FUN_1404a7b30` (`0x00E1`) and `FUN_1404a75d0` (`0x00E0` array 0) pass `CZoneCompletionManager` category **`4` (`Datacube`)** for **every** `datacubeTypeEnum != 1` (`0x1404a7c84..0x1404a7c93`), corrupting the zone's Datacube completion count; and (ii) both `FUN_1404a7b30` and `FUN_1404a7d40` locally emit `CombatLogDatacube` (`0x21 = 33`) and `DatacubeUpdated`, producing duplicate chat lines and duplicate HUD alerts `[code][lua]`.

2. **Piece Bit Assignment on Chronicles & Multi-Journal Volumes — Sequential `popcount32` Unlock + Mandatory `unit + 0x35f8 >= 0` on ALL Volumes (`[code][table][unproven]`)**
   - Across `43/44` placed Chronicles and **all `5` placed multi-journal `DatacubeVolume`s**, all $N$ world placements share a **single `Creature2.ID`** `[table]`.
   - Every client reader (`FUN_1404a8310`, `FUN_1404a80b0`, `FUN_1404a7f50`, `FUN_140756110`) unlocks articles strictly by **`popcount32(progress_bitmask)`** in `datacubeId00..15` table order — the client **never** maps bit $b$ to `datacubeId0b` `[code]`.
   - The specific bit index `0..31` stored on a spawned prop (`unit + 0x35f8` from [0x0262](../protocol/0x0262-RegisterWorldUnit.md) Kind `10` `quest_objective_bit_index`, or [0x093B](../protocol/0x093B-UnitAuxiliaryValueUpdate.md)) is tested **only** in `FUN_1404a8180` (`(1u << (unit->checklistIdx_35f8 & 0x1f)) & mask`) to decide whether **that specific world placement** has already been clicked `[code]`. Retail's exact per-coordinate bit numbering is server-only `[unproven]`, so any deterministic `0 .. N-1` assignment per distinct placement of a Chronicle or `DatacubeVolume` behaves identically to retail `[code][unproven]`.
   - **Critical Single-Volume Trap (`Creature2 37147` / `DatacubeVolume 34`):** Even on **1-article** `DatacubeVolume` props (`393` volumes), `FUN_1404a8180` (`0x1404a82db`) **still** tests `1u << (unit->checklistIdx_35f8 & 0x1f)` against `dcMgr + 0x430`! Passing `-1` (`0xff`) in `0x0262` shifts by `(-1) & 0x1f == 31` (`0x80000000`), which never matches `progress_bitmask = 0x00000001` — leaving the interact prompt permanently stuck on! **Every `datacubeVolumeId != 0` unit must spawn with `quest_objective_bit_index = 0` (`0..N-1` for multi-article volumes), never `-1`** `[code]`.

3. **In-World `0x00AD` Transfers: Client Keeps Its Collection (`0x00E0` Need Not Be Resent; Must Follow `0x019B` on Login) (`[code][lua]`)**
   - `CDatacubeManager` (`DAT_140c659b0`), `CZoneCompletionManager` (`DAT_140c65a20`), and `world + 0x1bf0` (player faction pointer) **persist untouched** across in-world [0x00AD WorldEntryPrepare](../protocol/0x00AD-WorldEntryPrepare.md) (`FUN_1403b6de0`); `DAT_140c659b0` is destroyed only on full teardown to login/exit (`FUN_140012c10`) `[code]`.
   - Resending [0x00E0](../protocol/0x00E0-ZoneCompletionSnapshot.md) on in-world `0x00AD` is unnecessary (though harmless while `world + 0x1bf0 != NULL`: `FUN_1404a75d0` wipes and rebuilds `+0x3f0`/`+0x410`/`+0x430` and lore `ZoneCompletion` counts, and `HUDAlerts.lua:309` ignores zero-arg `DatacubeUpdated()`). On **initial world entry** (`character_select -> world`), `world + 0x1bf0` is `NULL` until [0x019B AssignLocalPlayer](../protocol/0x019B-AssignLocalPlayer.md) (`FUN_1403b5ad0`), so **`0x00E0` MUST be sent AFTER `0x019B`** or `FUN_1404a75d0` silently drops all `datacube_entries` (`0x1404a77a9`) and volume `ZoneCompletion` increments (`0x1404a844e`) `[code][lua]`.

4. **Lore Object Exhaustion: Per-Player on the Client, Hidden Automatically by `0x00E0` / `0x00E1` / `0x00E2` (`[code][table][lua]`)**
   - Clicking a lore prop (`Activation 0x26` `Datacube` at `unit + 0x23c4`, handler `FUN_14039d4a0`) sends **C2S [0x0097 ActivateTarget](../protocol/0x0097-ActivateTarget.md)** when `Creature2.spell4IdActivate00 != 0` (`461` lore rows, including STL Journals `37147, 37179, 37181, 37184` with `Spell4 1817`) and **C2S [0x00B3 ActivateUnitNoSpell](../protocol/0x00B3-ActivateUnitNoSpell.md)** when `Creature2.spell4IdActivate00 == 0` (`298` lore rows, including STL Datacubes `37704..37706`) `[code][table]`.
   - **All three** S2C lore handlers (`0x00E0` at `0x1403ee025 -> 0x1403edfeb`, `0x00E1` at `0x1403ee073`, and `0x00E2` at `0x1403ee0bb -> 0x1403edfeb`) set **`*(u32 *)(world + 0x6f98) = 1`** `[code]`. On the next `CWorld::Update` tick, `FUN_140459330` calls `FUN_14046c300(unit, 1, 0)` on every spawned unit: `FUN_1404a8180` now returns non-zero for that player, clearing `unit + 0x23c4 = 0`, detaching the overhead `.m3` icon (`FUN_140478fd0`), removing the world callout/rim highlight (`FUN_1404792b0` -> `FUN_140608850`), and firing `UnitActivationTypeChanged` `[code]`.
   - No unit despawn (`0x0355`) or flag update (`0x0889`) is needed or wanted: the `CUnit` remains in the world for other players, and each player's client hides or shows the prompt **purely per-player** from their own `CDatacubeManager` state `[code]`.

---

## 2. Client Table Census & Strict `Datacube` vs. `DatacubeVolume` Partition `[table]`

### 2.1 `Datacube.tbl` (`765` Rows, `maxid = 887`) & `DatacubeVolume.tbl` (`401` Rows, `maxid = 446`) `[table]`

| `datacubeTypeEnum` | Constant (`DatacubeLib`) | `Datacube.tbl` Rows | `unlockCount` (`+0x2c`) | In `DatacubeVolume.tbl`? | `Creature2.tbl` Link Column | Wire S2C Snapshot / Delta | `ZoneCompletion` Category |
|---|---|---|---|---|---|---|---|
| **`0`** | `DatacubeType_Datacube` | `294` | `0` (`1` click completes) | **Never** (`0` rows) | `datacubeId != 0`, `datacubeVolumeId = 0` (`291` rows across `304` `Creature2`s) | `0x00E0.datacube_entries` / **`0x00E1`** | **`4` (`Datacube`)** |
| **`1`** | `DatacubeType_Chronicle` (*Tales from Beyond the Fringe*) | `45` | `2 .. 14` pieces | **Never** (`0` rows) | `datacubeId != 0`, `datacubeVolumeId = 0` (`44` rows across `45` `Creature2`s; `dc=299` unplaced) | `0x00E0.datacube_entries` / **`0x00E1`** | **`5` (`Tale`)** (once `popcount >= unlockCount`) |
| **`2`** | `DatacubeType_Journal` | `426` (`425` in volumes + `1` unplaced orphan `dc=541` in `WZ 1157`) | `0` | **Yes — `425 / 426`** belong to **exactly one** `DatacubeVolume` (`393` 1-article + `7` multi-article volumes; `vol=63` empty) | **`datacubeId = 0`, `datacubeVolumeId != 0`** (`409` `Creature2` rows; **`0` `Creature2` rows point to a `Journal` via `datacubeId`!**) | `0x00E0.volume_entries` / **`0x00E2`** (**NEVER `0x00E1`!**) | **`6` (`Journal`)** (once `popcount >= volumeChildCount`) |

- **Strict Mutual Exclusivity on `Creature2.tbl` (`759` Lore Rows) `[table]`:**
  - `759` rows in `Creature2.tbl` have `datacubeId != 0` (`350` rows; `1` row points to retired `dc` ID) or `datacubeVolumeId != 0` (`409` rows); **`0` rows set both** `[table]`.
  - `758` of `759` lore rows have `CreationTypeEnum == 10` (`Datacube`, spawned via `0x0262` Kind `10`); `1` row has `CreationTypeEnum == 0` `[table]`.
  - Within every `DatacubeVolume.tbl` row (`datacubeId00..15` at `+0x10..+0x4c`), all child `Datacube` rows share the same `worldZoneId` and `datacubeFactionEnum` (`0 = Both`, `1 = Exile`, `2 = Dominion`; `FUN_1404a8d30` enforces matching `datacubeFactionEnum` at `0x1404a909b`) `[code][table]`.

### 2.2 Stormtalon's Lair (`WorldZone 271`, `World 382`) Complete Lore Table `[code][table]`

Stormtalon's Lair contains **7 lore objects** (`4` volume-linked Journals + `3` standalone Datacubes), all faction `0` (`Both`), unit `factionId = 219`, `CreationTypeEnum = 10` (`0x0262` Kind `10`):

| `Creature2` | Name / Description | `datacubeId` | `datacubeVolumeId` | Child `Datacube` (`type`) | `spell4IdActivate00` (`castTime`) | Required `0x0262` Kind `10` `bit_index` | C2S Click Opcode | S2C Unlock Opcode |
|---|---|---|---|---|---|---|---|---|
| **`37147`** | *JOURNAL: The Sacred Plan* | `0` | **`34`** | `245` (`2` Journal) | `1817` (`2000 ms` on `C2`, `0 ms` on `Spell4`) | **`0`** (**never `-1`!**) | **`0x0097`** | **`0x00E2(34, 0x1)`** |
| **`37179`** | *JOURNAL: Spurned by the Godmaker* | `0` | **`35`** | `246` (`2` Journal) | `1817` (`2000 ms` on `C2`) | **`0`** (**never `-1`!**) | **`0x0097`** | **`0x00E2(35, 0x1)`** |
| **`37184`** | *JOURNAL: The Call of Thunder* | `0` | **`36`** | `247` (`2` Journal) | `1817` (`2000 ms` on `C2`) | **`0`** (**never `-1`!**) | **`0x0097`** | **`0x00E2(36, 0x1)`** |
| **`37181`** | *JOURNAL: Health Station User's Manual* | `0` | **`37`** | `248` (`2` Journal) | `1817` (`3000 ms` on `C2`) | **`0`** (**never `-1`!**) | **`0x0097`** | **`0x00E2(37, 0x1)`** |
| **`37704`** | *DATACUBE: Power Conduit* | **`302`** | `0` | `302` (`0` Datacube) | `0` (no spell) | `-1` or `0` | **`0x00B3`** | **`0x00E1(302, 0x1)`** |
| **`37705`** | *DATACUBE: Elemental Stabilization* | **`303`** | `0` | `303` (`0` Datacube) | `0` (no spell) | `-1` or `0` | **`0x00B3`** | **`0x00E1(303, 0x1)`** |
| **`37706`** | *DATACUBE: Divine Incubation* | **`304`** | `0` | `304` (`0` Datacube) | `0` (no spell) | `-1` or `0` | **`0x00B3`** | **`0x00E1(304, 0x1)`** |

---

## 3. `CDatacubeManager` (`DAT_140c659b0`) Memory Map & `DatacubeLib` Query Routing `[code][table][lua]`

### 3.1 `CDatacubeManager` Static Catalog Trees vs. Dynamic Player Progress Trees `[code]`

`CDatacubeManager` (`DAT_140c659b0`, `0x450` bytes, constructed in `FUN_1404a69a0` -> `FUN_1404a6d20` + `FUN_1404a7160` -> `FUN_1404a8d30`) separates **static table indices** (`+0x08 .. +0x2e8`, built once at startup from `Datacube.tbl`, `DatacubeVolume.tbl`, and `WorldZone.tbl`) from **three dynamic player-progress RB-trees** (`+0x3f0`, `+0x410`, `+0x430`) `[code]`:

| Offset (Dom `166` / Exile `167`) | Type | Populated By | Contents & Readers |
|---|---|---|---|
| **`+0x08`** (hdr `+0x10`, cnt `+0x18`) | `map<u32 dcId, DcRec*>` | `FUN_1404a8d30` (startup) | All valid `Datacube` wrappers (`DcRec = { DatacubeRow* row, VolumeRec* parentVol }`, where `DcRec + 0x08` points to the parent `VolumeRec` for volume-linked Journals!). Read by **`FUN_1404a7f50`** (`IsDatacubeComplete` fallback) and `FUN_1404a86a0` (`GetParentVolume`) `[code]`. |
| `+0x28` (Exile) / `+0x48` (Dom) | `map<u32 dcId, DcRec*>` | `FUN_1404a8d30` (startup) | Faction-filtered `Datacube` lookup (`datacubeFactionEnum` `0,1` Exile; `0,2` Dom). Read by `FUN_1404a9b30` / `FUN_1404a7eb0` (`0x00E0` array 0, `0x00E1`) `[code]`. |
| `+0x68` (Dom) / `+0x88` (Exile) | `map<u32 volId, VolumeRec*>` | `FUN_1404a8d30` (startup) | Faction-filtered `DatacubeVolume` lookup (`VolumeRec + 0x00 = row*`, `+0x10..+0x18 = vector<DcRec*> children`, `+0x28 = factionEnum`). Read by `FUN_1404a9bb0`, `FUN_1404a8430` (`GetVolumeTotal`), `FUN_1404a88a0` (`GetVolumeChildren`), `FUN_140755f80` (`GetVolumes`), `FUN_140757330` (`GetTotalVolumeCount`) `[code]`. |
| `+0xa8` (Exile) / `+0xc8` (Dom) | `map<u32 zoneId, map<u32 dcId, DcRec*>>` | `FUN_1404a8d30` (startup) | Per-zone `datacubeTypeEnum == 0` (`Datacube`) map. Read by `FUN_1404a85e0` -> `GetDatacubesForZone`, `GetTotalDatacubesForZone`, and Scientist `DatacubeDiscovery` (`type 24`) `[code]`. |
| `+0xe8` | `CSoundPlayback*` | `FUN_1404a7160` | Local voiceover player (`PlayDatacubeSound` `FUN_1404a8960`, `StopDatacubeSound` `FUN_140757420`) `[code]`. |
| `+0xf0..+0x1e8` (Dom) / `+0x1f0..+0x2e8` (Exile) | `FactionLoreCatalog` (`0x100`B each, `FUN_1404a6d20`) | `FUN_1404a7160` (startup) | `+0x00`: all `type==0` DCs; `+0x20`: all `type==2` Journals; `+0x40`: all `type==1` Chronicles (`GetTales`); `+0x60`: `set<zoneId>` `ZonesWithDatacubes`; `+0x80`: `set<zoneId>` `ZonesWithJournals`; **`+0xa0` (`dcMgr+0x190` Dom / `+0x290` Exile): `map<zoneId, map<volId, VolumeRec*>>` (`GetJournalsForZone` / `GetTotalJournalsForZone`)**; `+0xc0`: `set<zoneId>` `ZonesWithTales`; `+0xe0`: `map<zoneId, map<dcId, DcRec*>>` (`GetTalesForZone` / `GetTotalTalesForZone`) `[code]`. |
| **`+0x3f0`** (hdr `+0x3f8`, cnt `+0x400`) | **`set<u32 datacubeId>`** | **`0x00E0` array 0 & `0x00E1`** | Completed standalone `Datacube`s (`type == 0`) and **fully completed** `Chronicle`s (`type == 1` with `popcount32(mask) >= unlockCount`). **Never** holds volume-linked Journals `[code]`. |
| **`+0x410`** (hdr `+0x418`, cnt `+0x420`) | **`map<u32 datacubeId, u32 mask>`** | **`0x00E0` array 0 & `0x00E1`** | **Partially completed** `Chronicle`s (`type == 1` with `0 < popcount32(mask) < unlockCount`; erased from `+0x410` and moved to `+0x3f0` once `popcount >= unlockCount` at `0x1404a7c77`) `[code]`. |
| **`+0x430`** (hdr `+0x438`, cnt `+0x440`) | **`map<u32 volumeId, u32 mask>`** | **`0x00E0` array 1 & `0x00E2`** | **All `DatacubeVolume` progress** (both partial and complete, single-article and multi-article). Sole source of truth for Journals `[code]`. |

### 3.2 Complete `DatacubeLib` (`0x140b75710`) Method Table & Tree Dependencies `[code][lua]`

| `#` | Lua Method | C++ Function | Static Tree Read | Dynamic Progress Tree Read | Notes |
|---|---|---|---|---|---|
| `0` | `IsDatacubeComplete(dcId)` | `FUN_140755f10` -> `FUN_1404a7f50` | `+0x08` (`parentVol` fallback) | `+0x3f0`, **else `+0x430`** | Returns `true` for volume child $j < \text{popcount32}(\text{volMask})$ even when absent from `+0x3f0` `[code]`. |
| `1` | `GetVolumes()` | `FUN_140755f80` | `+0x68` / `+0x88` | **`+0x430` only** | Lists volumes with `popcount32(volMask) > 0` `[code]`. |
| `2` | `GetLastUpdatedDatacube(id, bIsVol)` | `FUN_140756110` | `bIsVol=false`: `+0x48`/`+0x28`; `bIsVol=true`: `+0x68`/`+0x88` | `bIsVol=false`: `+0x3f0`/`+0x410`; **`bIsVol=true`: `+0x430`** | For `bIsVol == true`, formats `volume.children[max(popcount32(volMask) - 1, 0)]` via `FUN_140755660` (`HUDAlerts.lua`, `LoreWindow.lua`) `[code][lua]`. |
| `3` | `GetDatacubesForZone(zoneId)` | `FUN_140756220` | `+0xc8` / `+0xa8` | `+0x3f0` | Only returns `type == 0` Datacubes already in `+0x3f0` `[code]`. |
| `4` | `GetTotalDatacubesForZone(zoneId)` | `FUN_1407563a0` | `+0xc8` / `+0xa8` | *(none)* | Total faction `type == 0` Datacubes in `zoneId` `[code]`. |
| `5` | **`GetJournalsForZone(zoneId)`** | **`FUN_140756430`** | **`+0x190` / `+0x290`** (`FUN_1404a8700`) | **`+0x430` ONLY** (`FUN_140755de0` -> `FUN_1404a8310(..., 1)`) | **Omits any volume whose `popcount32` in `+0x430` is `0`!** Returns `{ nDatacubeId = volumeId, strTitle, assetPathImage, bIsComplete, nNumCompleted, nNumTotal }` `[code][lua]`. |
| `6` | `GetTotalJournalsForZone(zoneId)` | `FUN_1407565b0` | `+0x190` / `+0x290` | *(none)* | Total faction `DatacubeVolume`s in `zoneId` `[code]`. |
| `7` | `GetTalesForZone(zoneId)` | `FUN_140756610` | `+0x1d0` / `+0x2d0` | `+0x3f0` or `+0x410` | Returns Chronicles with `bIsComplete` or `nNumCompleted > 0` `[code]`. |
| `8` | `GetTotalTalesForZone(zoneId)` | `FUN_140756790` | `+0x1d0` / `+0x2d0` | *(none)* | Total faction Chronicles in `zoneId` `[code]`. |
| `9` | **`GetDatacubesForVolume(volId)`** | **`FUN_140756820`** | `+0x68` / `+0x88` (`FUN_1404a88a0`) | **`+0x430`** (via `FUN_140755660` -> `FUN_1404a7f50`) | Pushes child `Datacube` articles with `bIsComplete = (childIdx < popcount32(volMask))` (`LoreWindow.lua:464–466`) `[code][lua]`. |
| `10` | `GetTales()` | `FUN_140756950` | `+0x130` / `+0x230` | `+0x3f0` or `+0x410` | All unlocked/partial Chronicles across zones `[code]`. |
| `11..13` | `GetZonesWithDatacubes` / `Journals` / `Tales` | `FUN_140756ae0` / `140756d80` / `140757020` | `+0x150`/`+0x170`/`+0x1b0` (Dom), `+0x250`/`+0x270`/`+0x2b0` (Exile) | *(none)* | Populates `LoreWindow` zone dropdown (`LoreWindow.lua:134–140`) `[code][lua]`. |
| `14..15` | `GetTotalCollectionSize(type)` / `GetTotalVolumeCount()` | `FUN_1407572c0` / `FUN_140757330` | `+0xf0`/`+0x130`/`+0x68` (Dom), `+0x1f0`/`+0x230`/`+0x88` (Exile) | *(none)* | Global collection denominators `[code]`. |
| `16..17` | `PlayDatacubeSound(dcId)` / `StopDatacubeSound()` | `FUN_1407573d0` / `FUN_140757420` | `+0xe8` (`Datacube.soundEventId`) | `+0x3f0` / `+0x430` | Local client audio only (fires `DatacubePlaybackEnded`); zero network packets `[code][lua]`. |

### 3.3 Why `0x00E1` Must Never Be Sent for Volume-Linked Journals (`CZoneCompletionManager` & `CombatLogDatacube`) `[code][table][lua]`

1. **`CZoneCompletionManager` (`DAT_140c65a20`) Category Indices (`FUN_1404cf010` & `ZoneCompletion.lua`) `[code][table][lua]`:**
   - `CZoneCompletionManager` (`DAT_140c65a20 + 0x38`, initialized per-faction in `FUN_1404cedc0` from `ZoneCompletion.tbl`) tracks 7 category counters per `MapZone` (`node + 0x08 + category * 4`, max at `row + 0x0c + category * 4`):
     - `0`: `EpisodeQuest`, `1`: `TaskQuest`, `2`: `Challenge`, `3`: `TaxiNode`, **`4`: `Datacube` (`+0x18`)**, **`5`: `Tale` (`+0x1c`)**, **`6`: `Journal` (`+0x20`)** `[code][table][lua]`.
   - In **`FUN_1404a7b30` (`0x00E1`)** (`0x1404a7c84..0x1404a7c93`) and **`FUN_1404a75d0` (`0x00E0` array 0)** (`0x1404a7907..0x1404a7919`), the category argument `EDX` passed to `FUN_1404cf010` is computed as:
     ```asm
     XOR  EDX, EDX
     CMP  dword ptr [RAX + 0x04], 1   ; Datacube.datacubeTypeEnum == 1 (Chronicle)?
     SETZ DL                          ; DL = 1 for Chronicle, 0 for Datacube AND Journal!
     ADD  EDX, 4                      ; category = 5 (Tale) or 4 (Datacube) -- NEVER 6!
     ```
   - Meanwhile, **`FUN_1404a7d40` (`0x00E2`)** (`0x1404a7dc5: LEA EDX, [R9 + 5] = 6`) and **`FUN_1404a75d0` (`0x00E0` array 1)** (`0x1404a7af9: LEA EDX, [R9 + 6] = 6`) pass **`category = 6` (`Journal`)** whenever `FUN_1404a80b0(dcMgr, volumeId) != 0` (`popcount32(mask) >= volumeChildCount`, reading `worldZoneId` from `volume.children[0]->worldZoneId`) `[code]`.
   - Therefore, sending `0x00E1(245, 1)` for a volume-linked Journal erroneously increments **`Datacube` (`category 4`)** in `ZoneCompletion`!
   - **Manager layout `[code][table]`.** `FUN_1404ce7d0` copies each `ZoneCompletion.tbl` row into a 0x2c-byte entry: `+0x00` `mapZoneId`, `+0x04` the `MapZone` row's `worldZoneId` (0 without the row), `+0x08` `zoneCompletionFactionEnum`, `+0x0c..+0x24` the goals of categories 0..6 (`episodeQuestCount`, `taskQuestCount`, `challengeCount`, 0 for taxi nodes, `datacubeCount`, `taleCount`, `journalCount`), `+0x28` `characterTitleIdReward`. All rows go on `+0x08`; faction 0/1 rows on `+0x10` (Exile) with their goal sum added to `+0x24`, 0/2 rows on `+0x18` (Dominion) and `+0x28`. `FUN_1404cedc0(faction)` (from 0x019B `FUN_1403b5ad0`, skipped while `+0x38` holds entries) keys a counter node per list entry by `worldZoneId` (166 -> `+0x18`, 167 -> `+0x10`). `FUN_1404cf010(category, zone, fire)` finds the node by key, else the first node whose key `zone` lies in (`FUN_1403c9450(zone, key)`); below the goal the counter and `+0x88` rise by one and with `fire` `ZoneCompletionUpdated(mapZoneId)` goes out. Callers: 0x00C7 (`FUN_14048ded0`: category 2 for a first entry with `completion_count > 0`, quietly, and for the running entry stopping with `completion_count == 1`, with the event), the datacube messages, and quest completion (`FUN_1405fbdc0`, state 3: category `FUN_1405533c0(quest) != 0`, the quest's `+0x38` zone).
   - **`GetWorldCompletionPercent` (`FUN_140704bc0` -> `FUN_1404cf1a0`) `[code]`.** 0 without the path manager or a faction other than 166/167 or a zero total. From the faction total and `+0x88`, every node whose map zone record exists adds `W` (`GameFormula` 1015 `dataint0`; 5 without the row, 0 when not positive) to the total and `W * explored` to the done count when the map zone's `flags` bit 0 is clear (`explored` = record `+0x30` `(a, b)`, `a / b` clamped to `[0, 1]`), then the episode `FUN_140491a20(active path, node key, the zone's displayed world)` finds (from the zone up its `WorldZone` parents, a `PathEpisode` row with that `worldZoneId`, `worldId` and `pathTypeEnum`): its completed missions (`FUN_1404a1aa0`) to the done count and its missions open to the player (`FUN_1404cf4f0`, `FUN_1403d7c30(m, player, 0)`: the unit's own path, faction, prerequisite) to the total, both skipping `pathMissionFlags & 0x40`. The result is 100 when equal, 0 with nothing done, else `(u8)(done / total * 100)` raised to 1 and capped at 99.
   - **`GetZoneCompletion(idMapZone)` (`FUN_140704190`) `[code]`.** nil without the path manager or the map zone record. `FUN_1404ceea0` finds the node of the map zone's `WorldZone` or its nearest parent's, retrying with the parent map zone (slot `0x20`) when none. Returns `{ strZoneName, tZoneValues = { [1..7] = { nComplete, nGoal } }, tPathValues = { nComplete, nGoal }, tExplorationValues = { bHideExploration, nComplete, nGoal, nPercent }, tOverallValues = { nComplete, nGoal, nPercent } }`; exploration is `W * percent / 100` of `W` for the node's own map zone, hidden (all 0) when its `flags` bit 0 is set; each `nPercent` is 0 when either side is 0, 100 when equal, else truncated within 1..99.
2. **Local `CombatLogDatacube` (`0x21 = 33`) & `DatacubeUpdated` Emission `[code][lua]`:**
   - Both `FUN_1404a7b30` (`0x00E1` at `0x1404a7cb7..0x1404a7d27`) and `FUN_1404a7d40` (`0x00E2` at `0x1404a7e0f..0x1404a7e87`) locally construct a stack `CombatLogDatacube` event (`type = 0x21 = 33`, vtable `0x140b6f400 -> FUN_140610e70`) and dispatch it through `FUN_14060afe0`, firing Apollo event `CombatLogDatacube({ eDatacubeType, bHasPieces })` (`ChatLog.lua:816`):
     - `0x00E1` sets `eDatacubeType = row->datacubeTypeEnum` (`0` or `1`) and `bHasPieces = false`.
     - `0x00E2` sets `eDatacubeType = 2` (`Journal`) and `bHasPieces = (volume->children.size() > 1)` (`0x1404a7e48`).
   - Because the client synthesizes `CombatLogDatacube` locally inside `0x00E1` and `0x00E2`, **the server must NOT send S2C [0x0247 CombatLog](../protocol/0x0247-CombatLog.md) kind `33` alongside `0x00E1` / `0x00E2`**, and must never send both `0x00E1` and `0x00E2` for the same click `[code][lua]`.

---

## 4. Multi-Piece Bitmasks, Chronicles, Multi-Journal Volumes & `unit + 0x35f8` `[code][table][unproven]`

### 4.1 All Placed Multi-Journal `DatacubeVolume`s (`5` Placed, `2` Unplaced) & Chronicles (`44` Placed, `1` Unplaced) `[table]`

- **Multi-Article `DatacubeVolume.tbl` Rows (`len(children) > 1`, `7` total) `[table]`:**

  | `volumeId` | `WorldZone` | Child `Datacube` IDs (Ordered `datacubeId00..06`) | Count $N$ | Placed `Creature2.ID` (`CreationTypeEnum = 10`) |Valid `0x0262` `bit_index` Range |
  |---|---|---|---|---|---|
  | `1` | `0` *(unused)* | `[53, 54, 55]` | `3` | *(none)* | — |
  | `2` | `0` *(unused)* | `[56, 57, 58]` | `3` | *(none)* | — |
  | **`16`** | `2015` (*Rage Logic*) | `[189, 190, 191, 192, 193, 194, 195]` | **`7`** | **`32270`** (*JOURNAL - Axiom's Log*) | `0 .. 6` |
  | **`29`** | `483` (*Deradune*) | `[214, 215, 216]` | **`3`** | **`33822`** (*JOURNAL: Epitaphs of the Clanlords*) | `0 .. 2` |
  | **`30`** | `1220` (*Skullcano*) | `[222, 223, 224, 225, 226]` | **`5`** | **`33867`** (*[SK] JOURNAL: Mask of Mog-Mog*) | `0 .. 4` |
  | **`145`** | `2015` (*Rage Logic*) | `[404, 405, 406, 407]` | **`4`** | **`22780`** (*Captain Ludell's Log*) | `0 .. 3` |
  | **`432`** | `29` (*Galeras*) | `[861, 862, 863, 864, 865, 866, 867]` | **`7`** | **`73381`** (*JOURNAL - Lord Tiberius's Log*) | `0 .. 6` |

- **Chronicles (`datacubeTypeEnum == 1`, `45` rows, `unlockCount` $\in [2..14]$) `[table]`:**
  - `43` Chronicles reference **exactly `1` `Creature2.ID`** shared across all `unlockCount` world placements (e.g. Northern Wilds `dc=828` `N=2` `C2=72077`; Everstar Grove `dc=606` `N=2` `C2=51350`; Crimson Isle `dc=830` `N=2` `C2=72078`; Levian Bay `dc=607` `N=2` `C2=51351`; Algoroc `dc=294, 295` `N=7` `C2=37476, 37477`; Celestion `dc=432, 515, 526` `N=7` `C2=42669, 44939, 45329`; Deradune `dc=173` `N=7` `C2=31330`, `dc=320, 321` `N=8` `C2=39364, 39376`; Ellevar `dc=540, 549, 557` `N=7` `C2=45862, 46214, 46262`; Galeras `dc=296..298` `N=8` `C2=37479..37481`; Auroria `dc=322, 323, 358` `N=8` `C2=39377, 39378, 40018`; Grimvault `dc=752` `N=14` `C2=65345`).
  - `1` Chronicle (`dc=293` *Duel for Deadeye* in Algoroc `WZ 13`, `N=7`) references `2` `Creature2` rows (`37474` and `72633`); `1` Chronicle (`dc=299` in `WZ 1402`, `N=9`) has `0` `Creature2` rows `[table]`.

### 4.2 How `FUN_1404a8180` Tests `unit + 0x35f8` vs. How `DatacubeLib` Unlocks Pieces `[code][unproven]`

1. **Per-Unit Checklist Bit Test (`FUN_1404a8180`, `0x1404a8180..0x1404a82fc`) `[code]`:**
   ```c
   // Case A: Creature2.datacubeId != 0 (def + 0x7c != 0)
   if (def->datacubeId != 0) {
     DcRec *rec = GetFactionDatacube(dcMgr, def->datacubeId);
     if (!rec) return 0;
     if (IsDatacubeComplete(dcMgr, def->datacubeId)) return 1; // in dcMgr + 0x3f0!
     if (rec->row->datacubeTypeEnum != 0) {                    // partial Chronicle in dcMgr + 0x410
       auto it = dcMgr->partialChronicles_410.find(def->datacubeId);
       if (it != end)
         return (1u << (unit->checklistIdx_35f8 & 0x1f)) & it->second;
     }
     return 0;
   }
   // Case B: Creature2.datacubeVolumeId != 0 (def + 0x80 != 0) -- ALL Volumes (1-piece & multi-piece)!
   if (def->datacubeVolumeId != 0) {
     auto it = dcMgr->volumeMasks_430.find(def->datacubeVolumeId);
     if (it == end) return 0;
     return (1u << (unit->checklistIdx_35f8 & 0x1f)) & it->second;
   }
   ```
   - **Why `unit + 0x35f8` MUST be `0` (not `-1`) on 1-article `DatacubeVolume` props (`[code]`):** `0x0262` Kind `10` (`0x140457669: MOVSX EAX, byte ptr [RBX + 0x0c]; MOV [RDI + 0x35f8], EAX`) sign-extends `i8 quest_objective_bit_index`. If `-1` (`0xff`) is sent, `unit + 0x35f8 == -1`, `(-1) & 0x1f == 31`, and `(1u << 31) & 0x1 == 0` — so `FUN_1404a8180` returns `0` even after `0x00E2(volumeId, 1)`!
   - Conversely, on a completed Chronicle (`popcount32(mask) >= unlockCount`), `IsDatacubeComplete` returns `1` from `dcMgr + 0x3f0` before checking `unit + 0x35f8`, automatically hiding **any** remaining world placements if more than `unlockCount` spawns exist `[code]`.
2. **Article Unlock Order Is Purely `popcount32(mask)` (`[code]`):**
   - `FUN_1404a7f50` (`IsDatacubeComplete` at `0x1404a8056..0x1404a8068`) unlocks `volume->children[0 .. popcount32(mask) - 1]`, and `FUN_140756110` (`GetLastUpdatedDatacube` at `0x1404a8310` -> `0x1407561b2`) displays `volume->children[popcount32(mask) - 1]`.
   - Likewise, `LoreWindow.lua:201` displays partial Chronicles as `nNumCompleted / nNumTotal` (`popcount32(mask) / unlockCount`) until `popcount32(mask) >= unlockCount` unlocks the full text (`FUN_140755660` at `0x140755753` hides text behind localized string `0x298af` while `bIsComplete == false`) `[code][lua]`.
   - **Article table keys (`FUN_140755660`, assembly `LEA R8` string refs `0x140b4c098..0x140b4c168`, `0x140b4c230`) `[code]`:** `nDatacubeId` (row `ID`), `eDatacubeType` (`+0x04`), `nWorldZoneId` and `strZoneName` (the `WorldZone` row the builder requires, `+0x28`), `nVolumeId` (parent volume, `FUN_1404a86a0`, else 0). Complete: `strText` (texts `+0x0c..+0x20` up to the first missing, through the markup builder `FUN_1404db7e0`), `bIsComplete = true`, `bHasSound = soundEventId != 0`, `strTitle` (`+0x08`). Incomplete: `strText` = text `0x298af`, `bIsComplete` / `bHasSound` false, `strTitle` = the title for a Chronicle, else text `0x298af`. Chronicles (`type == 1`) also get `nNumCompleted` (`FUN_1404a8310(id, 0)`: `unlockCount` once complete, else the partial mask's popcount), `nNumTotal` (`unlockCount`) and `strAsset` (`assetPathImage` when complete, else `""`). The zone lists (`GetZonesWith*`, e.g. `FUN_140756d80`) are `{ nZoneId, strName }` per zone of the faction's set with a `WorldZone` row.
3. **Server Bit-Assignment Rule (`[code]` vs. `[unproven]`):**
   - **Proven (`[code]`):** Each distinct world placement $k \in \{0, \dots, M-1\}$ ($M \le 32$) of a Chronicle or `DatacubeVolume` must carry a fixed bit index $b_k \in \{0, \dots, 31\}$ in `0x0262` Kind `10` (`quest_objective_bit_index = b_k`, with `b_0 = 0` for single-placement volumes), and clicking that unit sets `mask |= (1u << b_k)` in the player's saved bitmask sent via `0x00E1` / `0x00E2` / `0x00E0`.
   - **Server-Only (`[unproven]`):** Client `.tbl` files contain no spawn coordinates, so retail's exact coordinate-to-bit permutation across the $N$ world spawns of a Chronicle or multi-journal volume is `[unproven]`. Any deterministic per-spawn ordering (such as sorting placements of the same `datacubeId` / `datacubeVolumeId` by spawn ID or `(x, z, y)` to assign bits `0 .. M-1`) produces **100% identical client UI, ZoneCompletion, and per-prop exhaustion behavior** `[code][unproven]`.

---

## 5. Lifecycle Across `0x00AD WorldEntryPrepare` & `world + 0x1bf0` Ordering `[code][lua]`

1. **Persistence Across In-World `0x00AD` (`FUN_1403b6de0`) `[code]`:**
   - Exhaustive cross-reference trace of `DAT_140c659b0` (`CDatacubeManager`) and `DAT_140c65a20` (`CZoneCompletionManager`) proves:
     - Constructed once at client boot (`FUN_1404a69a0`, `FUN_1404ceb40`) and destroyed **only** in `FUN_140012c10` (`state > 3`, returning to login/exit) `[code]`.
     - `CWorld::~CWorld` (`FUN_1403e3350` at `0x1403e377f..0x1403e37bc`, character logout) stops active datacube audio (`dcMgr + 0xe8`) and clears `CZoneCompletionManager` (`FUN_1404ced10`), leaving `CDatacubeManager` static catalogs intact until the next character's `0x00E0` overwrites `+0x3f0`/`+0x410`/`+0x430` `[code]`.
     - **In-world `0x00AD` (`FUN_1403b6de0`) does NOT call `CWorld::~CWorld` and never touches `DAT_140c659b0` or `DAT_140c65a20`!** Furthermore, `world + 0x1bf0` (player faction pointer) is **not** zeroed by `FUN_1403b6de0` or `FUN_1403b55e0` — it stays valid until refreshed by the destination world's `0x019B` (`FUN_1403b5ad0` at `0x1403b5c60`) `[code]`.
2. **Mandatory Post-`0x019B` Ordering for `0x00E0` on Initial Login & Redundancy on `0x00AD` `[code][lua]`:**
   - On **initial world entry** (`character_select -> world`), `CWorld::CWorld` (`FUN_1403e1400` at `0x1403e2c4c`) initializes `world + 0x1bf0 = NULL`. `0x019B AssignLocalPlayer` (`FUN_1403b5ad0` at `0x1403b5c72..0x1403b5d83`) sets `world + 0x1bf0 = player->initialFaction_110` (`166` Dom / `167` Exile) and populates `CZoneCompletionManager` (`FUN_1404cedc0`).
   - `FUN_1404a75d0` (`0x00E0`) unconditionally clears `+0x3f0`, `+0x410`, `+0x430` and zeroes lore `ZoneCompletion` counts (`+0x18, +0x1c, +0x20`), then **queries `world + 0x1bf0`** for every entry in `datacube_entries` (`0x1404a77a9`) and inside `FUN_1404a80b0 -> FUN_1404a8430` (`0x1404a844e`) for `volume_entries` `[code]`. Sending `0x00E0` **before `0x019B`** on initial login drops every `datacube_entries` element and leaves `ZoneCompletion` lore counters at `0`!
   - On **in-world `0x00AD`**, the client does **not** need `0x00E0` resent. Resending `0x00E0` after `0x019B` is benign (no HUD alert fires because `HUDAlerts.lua:309` returns early when `not idArg`), but omitting it avoids redundant wire traffic and `LoreWindow` tree rebuilds `[code][lua]`.

---

## 6. Per-Player World Prop Interaction & Prompt Removal Lifecycle `[code][table][lua]`

1. **Enabling `Activation 0x26` (`Datacube`) (`FUN_140479560`, `0x140c48c00`) `[code][table]`:**
   - Static descriptor `0x26` (`38`, `@ 0x140c48c00`, copied to `unit + 0x23c0`) defines `id = 0x26`, `bCanInteract = 1`, `bShowCallout = 1`, `bIsHighlightable = 1`, overhead `.m3` paths `@ 0x140b05468` / `0x140b05518`, prompt `localizedTextId = 0x28ace` (`166606`), and callback **`FUN_14039d4a0`** `[code]`.
   - In `FUN_140479560` (`0x140479e10..0x140479e50`), when `(def->datacubeId != 0 || def->datacubeVolumeId != 0)` and **`FUN_1404a8180(dcMgr, unit) == 0`**:
     - Sets **`unit + 0x23c4 = 1`** (`Activation 0x26` active for **all paths**) `[code]`.
     - If `activePathType == 2` (`Scientist`) and `datacubeTypeEnum == 0` (`Datacube`), also sets **`unit + 0x23cc = 1`** (Scientist beam/callout highlight) `[code]`.
   - Meanwhile, generic `Spell` activation (`unit + 0x2724`) explicitly guards on **`def->datacubeId == 0 && def->datacubeVolumeId == 0`** (`0x140479d4b`), ensuring `spell4IdActivate00` (`1817`) never leaves a fallback `Interact` prompt after `0x26` clears `[code]`.
2. **Client Click -> C2S `0x0097` vs. `0x00B3` (`FUN_14039d2c0 -> FUN_14039d4a0 -> FUN_14046c580`) `[code][table]`:**
   - Pressing `F` or right-clicking invokes `FUN_14039d4a0(unit)`, which calls `spellId = FUN_14046c580(unit, local_player)`:
     - **`Creature2.spell4IdActivate00 != 0`** (`461` lore rows: `456` use `Spell4 1817`, `2` use `44247`, `2` use `72033`, `1` uses `35764`; e.g. STL Journals `37147, 37179, 37181, 37184`): `FUN_14046c580` returns `spell4IdActivate00`, selects the target (`0x0185`), and calls `FUN_14039c430` -> **C2S [0x0097 ActivateTarget](../protocol/0x0097-ActivateTarget.md)** (`{ client_cast_id, target_unit_id }`) `[code][table]`.
     - **`Creature2.spell4IdActivate00 == 0`** (`298` lore rows; e.g. STL Datacubes `37704, 37705, 37706`): `FUN_14046c580` returns `0` (`0x14046c680`), so `FUN_14039d4a0` sends **C2S [0x00B3 ActivateUnitNoSpell](../protocol/0x00B3-ActivateUnitNoSpell.md)** (`{ unit_id }`) `[code][table]`.
   - **Server Requirement:** The server's lore interaction entrypoint **must handle both C2S `0x0097` and C2S `0x00B3`** on lore `Creature2` units `[code]`.
3. **Automatic Per-Player Prompt Disappearance (`world + 0x6f98 = 1` -> `FUN_140459330` -> `FUN_14046c300`) `[code]`:**
   - World dispatcher `FUN_1403ec6a0` sets **`*(u32 *)(world + 0x6f98) = 1`** at the end of **all three** lore opcodes:
     - `0x00E0`: `0x1403ee025: JMP 0x1403edfcf` -> `0x1403edfeb: MOV dword ptr [RAX + 0x6f98], 1` `[code]`.
     - `0x00E1`: `0x1403ee073: MOV dword ptr [RAX + 0x6f98], 1` `[code]`.
     - `0x00E2`: `0x1403ee0bb: JMP 0x1403edfe2` -> `0x1403edfeb: MOV dword ptr [RAX + 0x6f98], 1` `[code]`.
   - On the next `CWorld::Update` frame (`FUN_1403e85d0`), `FUN_140459330` sees `*(world + 0x6f98) != 0` and runs `FUN_14046c300(unit, 1, 0)` on every unit (before `0x1403e8feb` zeroes `world + 0x6f98 = 0`):
     1. Resets `unit + 0x1910..0x35c0` (`unit + 0x23c4 = 0`, `unit + 0x23cc = 0`).
     2. Calls `FUN_140479560(unit)` -> `FUN_1404a8180(dcMgr, unit)` now returns non-zero, leaving `unit + 0x23c4 == 0`.
     3. Calls `FUN_14047a060(unit)` -> sets active pointer `unit + 0x1908` to `0x65` (`None`).
     4. Calls `FUN_140478fd0` -> detaches the overhead `.m3` icon from `ModelAttachment 1` (`NAME`), emits `UnitActivationTypeChanged(unit)` and `TargetUnitChanged` (if targeted), and calls `FUN_1404792b0` -> `FUN_140608850(..., show = 0)` to remove the world callout bracket and rim highlight (`unit + 0x35c0 = 0`) `[code]`.
   - If the player already collected the lore entry before `0x0262` spawns the unit (e.g. re-entering a zone), `FUN_14046c300` runs at spawn against `CDatacubeManager` and immediately leaves `unit + 0x23c4 == 0` `[code]`.
   - **Per-Player Scope:** Never despawn (`0x0355`) or globally disable (`0x0889`) a permanent world lore prop when one player clicks it; keeping the `CUnit` spawned lets uncollected party/zone players still see `Activation 0x26` while collected players see an inert 3D prop `[code]`.

---

## 7. Normative Server Checklist & `[unproven]` Boundaries

### 7.1 Must-Match Client Contracts `[code][table][lua]`

1. **Spawn lore units with `0x0262` Kind `10` (`CreationTypeEnum == 10`) and non-negative `quest_objective_bit_index` (`0 .. N-1`, `0` on single-entry volumes) whenever `datacubeVolumeId != 0` or `datacubeTypeEnum == 1`** — never `-1` on `DatacubeVolume` props `[code][table]`.
2. **Accept both C2S `0x0097 ActivateTarget` (`spell4IdActivate00 != 0`) and C2S `0x00B3 ActivateUnitNoSpell` (`spell4IdActivate00 == 0`)** on lore units `[code][table]`.
3. **Route S2C updates strictly by table kind**:
   - `Creature2.datacubeId != 0` (`type == 0` Datacube or `type == 1` Chronicle): send **only `0x00E1(datacubeId, mask)`** (and store in `0x00E0.datacube_entries`), advancing Scientist `DatacubeDiscovery` (`type 24`, `0x06BB`) when `type == 0` completes `[code][table]`.
   - `Creature2.datacubeVolumeId != 0` (`type == 2` Journal volume): send **only `0x00E2(volumeId, mask)`** (and store in `0x00E0.volume_entries`) — **never `0x00E1` for the child `Datacube`**, and **never** emit an extra S2C `0x0247` kind `33` `[code][table][lua]`.
4. **Send `0x00E0` once on initial world entry strictly AFTER `0x0262` (player) + `0x019B AssignLocalPlayer`** (`world + 0x1bf0 != NULL`), and omit redundant `0x00E0` resends on in-world `0x00AD` transfers `[code]`.
5. **Keep world lore units spawned per-zone/instance**; rely on `0x00E0`/`0x00E1`/`0x00E2` (`world + 0x6f98 = 1` -> `FUN_1404a8180`) to hide the interact prompt per-player `[code]`.

### 7.2 Server-Only (`[unproven]`) Details

- **Exact retail coordinate-to-bit (`0 .. N-1`) mapping on multi-placement Chronicles (`44` rows) and multi-journal `DatacubeVolume`s (`5` rows: `16, 29, 30, 145, 432`):** Absent from client `.tbl` files; any stable deterministic `0 .. N-1` assignment per distinct placement of the same `datacubeId` / `datacubeVolumeId` is behaviorally indistinguishable on the client `[code][unproven]`.
- **Activation cast timing on `spell4IdActivate00 != 0` lore props (`Creature2.activateSpellCastTime = 2000 / 3000 ms` vs. `Spell4[1817].castTime = 0`):** Whether retail servers unlocked `0x00E2` after `Creature2.activateSpellCastTime` (`2000 ms` on `37147, 37179, 37184`; `3000 ms` on `37181`) or immediately on `0x0097` (and whether the prop briefly set `Busy` during cast) is server-only `[unproven]`.
